use std::process::Command;

fn main() {
    let final_output = "final_output.mp4";
    merge_audio_video(final_output);
}

fn merge_audio_video(output_file: &str) -> String {
    const PATHA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/audiofinal.wav");
    const PATHV: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/videofinal.mp4");
    let output = Command::new("ffmpeg")
        .arg("-i")
        .arg(PATHV)     // Input video file
        .arg("-i")
        .arg(PATHA)      // Input audio file
        .arg("-c:v")
        .arg("copy")
        .arg("-c:a")
        .arg("aac")
        .arg(output_file)      // Output file
        .output()
        .expect("Failed to execute ffmpeg");

    if output.status.success() {
        format!("Successfully merged audio and video into {}", output_file)
    } else {
        format!("FFmpeg error: {}", String::from_utf8_lossy(&output.stderr))
    }
}



// use std::process::Command;

// fn main() {
//     let output = Command::new("ffmpeg")
//         .arg("-i")
//         .arg("output.mp4")     // Input video file
//         .arg("-i")
//         .arg("audio.wav")      // Input audio file
//         .arg("-c:v")
//         .arg("copy")
//         .arg("-c:a")
//         .arg("aac")
//         .arg("final_output.mp4") // Output file
//         .output()
//         .expect("Failed to execute ffmpeg");

//     if output.status.success() {
//         println!("Successfully merged audio and video into final_output.mp4");
//     } else {
//         eprintln!("FFmpeg error: {}", String::from_utf8_lossy(&output.stderr));
//     }
// }

