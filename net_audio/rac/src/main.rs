use std::net::TcpStream;
use std::io::{self, Write};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{StreamConfig};

fn main() -> anyhow::Result<()> {
    let host = cpal::default_host();
    let input_device = host.default_input_device().expect("Failed to find an input device");
    let config: StreamConfig = input_device.default_input_config()?.into();

    // Create a TCP connection to the server
    let mut stream = TcpStream::connect("127.0.0.1:8080")?;
    
    // Set up the input stream
    let input_stream = input_device.build_input_stream(
        &config,
        move |data: &[f32], _: &cpal::InputCallbackInfo| {
            let bytes: &[u8] = bytemuck::cast_slice(data);
            if let Err(e) = stream.write_all(bytes) {
                eprintln!("Failed to send audio data: {}", e);
            }
        },
        err_fn,
    )?;

    input_stream.play()?; // Start capturing audio

    // Keep the main thread alive to prevent the program from exiting
    loop {
        std::thread::park();
    }
}

fn err_fn(err: cpal::StreamError) {
    eprintln!("An error occurred on the input stream: {}", err);
}
