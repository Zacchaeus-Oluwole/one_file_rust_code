use std::sync::Arc;

use axum::{
    extract::State,
    http::{header, HeaderValue, Method, StatusCode},
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use lettre::{
    message::{header::ContentType, Mailbox},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use serde::Deserialize;
use serde_json::json;
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SendRequest {
    email: String,
    subject: String,
    user_name: String,
    phone_number: String,
    message: String,
}

struct AppState {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
    inbox: Mailbox,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let gmail_address = std::env::var("GMAIL_ADDRESS")?;
    let gmail_app_password = std::env::var("GMAIL_APP_PASSWORD")?;

    let mailer = AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.gmail.com")?
        .credentials(Credentials::new(
            gmail_address.clone(),
            gmail_app_password,
        ))
        .build();

    let state = Arc::new(AppState {
        mailer,
        inbox: gmail_address.parse()?,
    });

    let cors = CorsLayer::new()
        .allow_origin(vec![
            HeaderValue::from_static("https://ztechlabs.vercel.app"),
            HeaderValue::from_static("http://127.0.0.1:8080"),
            HeaderValue::from_static("https://www.ztechlabs.org"),
        ])
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true);

    let app = Router::new()
        .route("/send", post(send))
        .layer(cors)
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(5000);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    println!("Server listening on {port}");
    axum::serve(listener, app).await?;

    Ok(())
}

async fn send(
    State(state): State<Arc<AppState>>,
    Json(body): Json<SendRequest>,
) -> impl IntoResponse {
    let sender: Mailbox = match body.email.parse() {
        Ok(m) => m,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string(), "message": "Invalid email address" })),
            )
        }
    };

    let html = format!(
        "<span>Hi there, my name is {}</span><br /><br />\
         <span>Phone number is {}</span><br /><br />\
         <span>{}</span>",
        body.user_name, body.phone_number, body.message
    );

    let email = match Message::builder()
        .from(state.inbox.clone())
        .reply_to(sender)
        .to(state.inbox.clone())
        .subject(body.subject)
        .header(ContentType::TEXT_HTML)
        .body(html)
    {
        Ok(m) => m,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "error": e.to_string(), "message": "Error Sending Email" })),
            )
        }
    };

    match state.mailer.send(email).await {
        Ok(response) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "message": "Email sent successfully",
                "data": response.message().collect::<Vec<_>>().join(" "),
            })),
        ),
        Err(_) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": "Email not sent" })),
        ),
    }
}