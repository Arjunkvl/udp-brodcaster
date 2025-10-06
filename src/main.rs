use std::io::{Write, stdout};
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::{thread};
use std::time::Duration;
use crossterm::event::{Event, KeyCode, KeyModifiers, poll, read};
use crossterm::{QueueableCommand, cursor, terminal};

fn start_udp_listener(chat:Arc<Mutex<Vec<String>>> ) {
    let socket = UdpSocket::bind("0.0.0.0:2222").unwrap();
    socket.set_broadcast(true).unwrap();
    loop {
        let mut buff: [u8; 100] = [0; 100];
        let (_amt, _adr) = socket.recv_from(&mut buff).unwrap();
        add_to_chat(Arc::clone(&chat),&String::from_utf8(buff.to_vec()).unwrap());
    }
}


fn add_to_chat( chat:Arc<Mutex<Vec<String>>>,prompt:&String) {

    let (_,height)=terminal::size().unwrap();
    let mut chat_lock = chat.lock().unwrap();
    if chat_lock.len() == (height-2) as usize{
        chat_lock.remove(0);
    }
    chat_lock.push(prompt.to_string());
}


fn handle_brodcasting(input_buff:String) {
    let socket = UdpSocket::bind("0.0.0.0:2221").unwrap();
    socket.set_broadcast(true).unwrap();
   // loop {
   //     {
   //         //let _none = stdout_mutx.lock().unwrap();
   //         print!("Enter Your Scream: ");
   //         // stdout().flush().unwrap();
   //         //stdin().read_line(&mut input_buff).unwrap();
   //     }
    socket
        .send_to(input_buff.trim().as_bytes(), "10.0.0.255:2222")
        .unwrap();
       // }
}
fn main() {
    terminal::enable_raw_mode().unwrap();
    let line_chr = "─";
    let (mut width, mut height) = terminal::size().unwrap();
    let mut line = std::iter::repeat(line_chr)
        .take(width as usize)
        .collect::<String>();
    let mut stdout = stdout();
    let mut prompt = String::new();
    let  chat = Arc::new(Mutex::new(vec![]));
    let mut run = true;
    {
        let chat_clone = Arc::clone(&chat);
        thread::spawn(move ||{
            start_udp_listener(chat_clone);
        });
    }
    while run {
        while poll(Duration::ZERO).unwrap() {
            match read().unwrap() {
                Event::Resize(nw, nh) => {
                    width = nw;
                    height = nh;
                    line = std::iter::repeat(line_chr)
                        .take(width as usize)
                        .collect::<String>();
                }
                Event::FocusGained => todo!(),
                Event::FocusLost => todo!(),
                Event::Key(key) => match key.code {
                    KeyCode::Char(x) => {
                        if x == 'c' && key.modifiers.contains(KeyModifiers::CONTROL) {
                            terminal::disable_raw_mode().unwrap();
                            run = false;
                        } else {
                            prompt.push(x);
                        }
                    }
                    KeyCode::Backspace => {
                        prompt.pop();
                    }
                    KeyCode::Enter => {
                        handle_brodcasting(prompt.clone());
                        prompt.clear();
                    }
                    _ => {}
                },
                Event::Mouse(_mouse_event) => todo!(),
                Event::Paste(_) => todo!(),
            }
        }
        stdout
            .queue(terminal::Clear(terminal::ClearType::All))
            .unwrap();
        {
            let chat_lock = chat.lock().unwrap();
            for (row, msg) in chat_lock.iter().enumerate() {
                stdout.queue(cursor::MoveTo(0, row as u16)).unwrap();
                stdout.write(msg.as_bytes()).unwrap();
            }
        }
        stdout.queue(cursor::MoveTo(0, height - 2)).unwrap();
        stdout.write(line.as_bytes()).unwrap();
        stdout.queue(cursor::MoveTo(0, height - 1)).unwrap();
        stdout.write("enter message:".as_bytes()).unwrap();
        stdout.write(prompt.as_bytes()).unwrap();
        stdout.flush().unwrap();
        thread::sleep(Duration::from_millis(33));
    }
    terminal::disable_raw_mode().unwrap();
}
