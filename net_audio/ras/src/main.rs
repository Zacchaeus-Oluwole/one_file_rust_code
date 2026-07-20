use std::net::{TcpListener, TcpStream};
use std::io::{self, Read};
use std::thread;
use std::sync::{Arc, Mutex};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{StreamConfig, SampleFormat};

const PORT: u16 = 8080;

fn main() -> anyhow::Result<()> {
    let host = cpal::default_host();
    let output_device = host.default_output_device().expect("Failed to find an output device");
    let config: StreamConfig = output_device.default_output_config()?.into();

    // Use Arc<Mutex<Vec<f32>>> to share audio samples between threads safely
    let audio_samples = Arc::new(Mutex::new(Vec::new()));

    // Set up the output stream to play audio
    let audio_samples_clone = Arc::clone(&audio_samples); // Clone Arc for the stream closure
    let stream = output_device.build_output_stream(
        &config,
        move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
            // Use the cloned Arc to access audio_samples in the closure
            let mut samples = audio_samples_clone.lock().unwrap();
            for sample in data.iter_mut() {
                *sample = samples.pop().unwrap_or(0.0); // Fill with silence if no samples are left
            }
        },
        err_fn,
    )?;
    
    stream.play()?; // Start playing the output stream

    // Create a TCP listener to accept incoming connections
    let listener = TcpListener::bind(format!("0.0.0.0:{}", PORT))?;
    println!("Server listening on port {}", PORT);

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let audio_samples_clone = Arc::clone(&audio_samples); // Clone Arc for each client thread
                thread::spawn(move || {
                    handle_client(stream, audio_samples_clone);
                });
            }
            Err(e) => eprintln!("Error accepting connection: {}", e),
        }
    }

    Ok(())
}

// Handle each client connection
fn handle_client(mut stream: TcpStream, audio_samples: Arc<Mutex<Vec<f32>>>) {
    let mut buffer = [0u8; 4]; // Buffer for one f32
    while let Ok(size) = stream.read(&mut buffer) {
        if size == 0 {
            break; // Connection closed
        }
        let sample = f32::from_le_bytes(buffer); // Convert bytes to f32
        let mut samples = audio_samples.lock().unwrap(); // Lock the mutex to access the samples
        samples.push(sample); // Add sample to shared buffer
    }
}

fn err_fn(err: cpal::StreamError) {
    eprintln!("An error occurred on the output stream: {}", err);
}
