use std::net::TcpStream;
use std::io::Read;
use opencv::{
    core::{self, Mat},
    highgui, imgcodecs
};

fn main() {
    loop{
        let mut stream = TcpStream::connect("localhost:1234").expect("H");
        
        let mut datax = Vec::<u8>::new();
        stream.read_to_end(&mut datax).expect("Failed to receive data");
    
        if datax.len() > 0 {

            let mat = imgcodecs::imdecode(
                &core::Mat::from_slice(&datax).expect("msg"),
                imgcodecs::IMREAD_COLOR,
            ).expect("msg");

            // Display the image (optional)
            highgui::imshow("Decoded Image", &mat).expect("msg");
            let key = highgui::wait_key(1).expect("msg");
            if key == 113{
                break;
            }
        }
    }
}