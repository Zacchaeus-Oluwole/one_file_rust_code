fn main() {
    dotenv().ok();
    match send_email("oluwolezacchaeus59@gmail.com".to_string(), "Zach from rust".to_string()) {
        Ok(_) => println!("Email sent successfully"),
        Err(e) => println!("Error: {e}"),
    }

    println!("Hello, world!");
}


use std::error::Error;

use dotenvy::dotenv;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{Message, SmtpTransport, Transport};

pub fn send_email(email: String, body: String) -> Result<(), Box<dyn Error>> {

    let smtp_host = std::env::var("SMTP_HOST").expect("SMTP_HOST must be set");
    let smtp_port = std::env::var("SMTP_PORT").expect("SMTP_PORT must be set");
    let smtp_user = std::env::var("SMTP_USER").expect("SMTP_USER must be set");
    let smtp_pass = std::env::var("SMTP_PASS").expect("SMTP_PASS must be set");
    let smtp_from = std::env::var("SMTP_FROM").expect("SMTP_FROM must be set");

    // Create the email message
    let email = Message::builder()
        .from(smtp_from.parse().unwrap())
        .to(email.parse().unwrap())
        .subject("Shopping verification code")
        .body(body.to_string())
        .unwrap();

    // Create the SMTP transport with authentication
    let smtp_transport = SmtpTransport::relay(&smtp_host)
        .unwrap()
        // .port(587)
        .credentials(Credentials::new(smtp_user, smtp_pass))
        .build();

    // Send the email
    smtp_transport
        .send(&email)
        .map_err(|err| format!("Failed to send email: {}", err))?;

    Ok(()) // Return Ok(()) if everything is successful

}