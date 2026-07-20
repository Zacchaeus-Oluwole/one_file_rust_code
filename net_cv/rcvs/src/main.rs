use opencv::{
    core::{Mat, Vector},
    highgui, imgcodecs, prelude::*, videoio,
};

use std::net::TcpListener;
use std::io::Write;

fn main() {

    let listener = TcpListener::bind("localhost:1234").unwrap();
    // accept connections and process them, spawning a new thread for each one
    println!("Server listening on port 1234");

    let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY).expect("Failed to get video capture");
    let _ = highgui::named_window("Window", highgui::WINDOW_FULLSCREEN);
    let mut frame = Mat::default();

    loop {
        let (mut stream, _) = listener.accept().expect("Failed to accept connection");
        
        cam.read(&mut frame).expect("Failed to accept connection");
        let mut buf = Vector::new();
        let _ = imgcodecs::imencode(".jpg", &frame, &mut buf, &Vector::new());
        let buf_as_mut_slice = buf.as_mut_slice();


        stream.write_all(buf_as_mut_slice).unwrap();
        // stream.write_all(&image_data).unwrap();
        // stream.flush().unwrap();
    }
}