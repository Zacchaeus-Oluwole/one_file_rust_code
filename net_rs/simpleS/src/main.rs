use std::thread;
use std::net::{TcpListener, TcpStream, Shutdown};
use std::io::{Read, Write};
use std::str::from_utf8;

fn handle_client(mut stream: TcpStream) {
    let mut data = [0 as u8; 5]; // using 50 byte buffer
    while match stream.read(&mut data) {
        // Ok(size) => {
        Ok(_) => {
            let text = from_utf8(&data).unwrap();
            println!("Received {text} from client");
            // echo everything!
            // stream.write(&data[0..size]).unwrap();
            let msg = &[0 as u8; 4];

            stream.write(msg).unwrap();
            true
        },
        Err(_) => {
            println!("An error occurred, terminating connection with {}", stream.peer_addr().unwrap());
            stream.shutdown(Shutdown::Both).unwrap();
            false
        }
    } {}
}

fn main() {
    // let listener = TcpListener::bind("0.0.0.0:1234").unwrap();
    let listener = TcpListener::bind("localhost:1234").unwrap();
    // accept connections and process them, spawning a new thread for each one
    println!("Server listening on port 1234");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                println!("New connection: {}", stream.peer_addr().unwrap());
                thread::spawn(move|| {
                    // connection succeeded
                    handle_client(stream)
                });
            }
            Err(e) => {
                println!("Error: {}", e);
                /* connection failed */
            }
        }
    }
    // close the socket server
    drop(listener);
}