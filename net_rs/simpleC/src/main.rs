use std::net::{TcpStream};
use std::io::{Read, Write};
use std::str::from_utf8;

fn main() {
    match TcpStream::connect("localhost:1234") {
        Ok(mut stream) => {
            println!("Successfully connected to server in port 1234");

        loop{
                let msg = b"Hello!";

                stream.write(msg).unwrap();
                // println!("Sent Hello, awaiting reply...");

                let mut data = [0 as u8; 4]; // using 6 byte buffer
                match stream.read_exact(&mut data) {
                    Ok(_) => {
                        if true {
                            // println!("Reply is ok!");
                            let text = from_utf8(&data).unwrap();
                            println!("Received {} from server", text);
                        } else {
                            let text = from_utf8(&data).unwrap();
                            println!("Unexpected reply: {}", text);
                        }
                    },
                    Err(e) => {
                        println!("Failed to receive data: {}", e);
                    }
                }
            }
        },
        Err(e) => {
            println!("Failed to connect: {}", e);
        }
    }
    println!("Terminated.");
}