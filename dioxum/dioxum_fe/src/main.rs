use dioxus::prelude::*;
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::Message};

fn main() {
    dioxus::launch(App);
}

#[derive(Clone)]
struct WsSender {
    tx: mpsc::UnboundedSender<String>,
}

fn send_message(
    ws_sender: Signal<Option<WsSender>>,
    mut message: Signal<String>,
) {
    let text = message();

    if text.trim().is_empty() {
        return;
    }

    if let Some(sender) = ws_sender().as_ref() {
        let _ = sender.tx.send(text);
        message.set(String::new());
    }
}

#[component]
fn App() -> Element {
    let mut username = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut messages = use_signal(Vec::<String>::new);

    let mut joined = use_signal(|| false);
    let mut ws_sender = use_signal(|| None::<WsSender>);

    rsx! {
        div {
            style: "padding:12px; height:100vh; display:flex; flex-direction:column; gap:12px;",

            h1 { "WebSocket Chat Example" }

            if !joined() {

                input {
                    value: "{username}",
                    placeholder: "Username",

                    oninput: move |evt| {
                        username.set(evt.value());
                    }
                }

                button {
                    onclick: {
                        let username = username;
                        let mut joined = joined;
                        let mut ws_sender = ws_sender;
                        let mut messages = messages;

                        move |_| {
                            let username_value = username();

                            spawn(async move {
                                match connect_async("ws://192.168.1.120:3000/websocket").await {
                                    Ok((socket, _)) => {
                                        let (mut write, mut read) = socket.split();

                                        let (tx, mut rx) = mpsc::unbounded_channel::<String>();

                                        ws_sender.set(Some(WsSender {
                                            tx: tx.clone(),
                                        }));

                                        joined.set(true);

                                        // Send username first
                                        let _ = tx.send(username_value);

                                        // Writer task
                                        spawn(async move {
                                            while let Some(msg) = rx.recv().await {
                                                if write.send(Message::Text(msg.into())).await.is_err() {
                                                    break;
                                                }
                                            }
                                        });

                                        // Reader task
                                        spawn(async move {
                                            while let Some(result) = read.next().await {
                                                match result {
                                                    Ok(Message::Text(text)) => {
                                                        messages.write().push(text.to_string());
                                                    }

                                                    Ok(_) => {}

                                                    Err(err) => {
                                                        messages.write().push(format!("Error: {err}"));
                                                        joined.set(false);
                                                        break;
                                                    }
                                                }
                                            }

                                            joined.set(false);
                                        });
                                    }

                                    Err(err) => {
                                        messages.write().push(format!(
                                            "Connection failed: {err}"
                                        ));
                                    }
                                }
                            });
                        }
                    },

                    "Join Chat"
                }

            } else {

                div {
                    style: "
                        flex:1;
                        overflow-y:auto;
                        border:1px solid gray;
                        padding:8px;
                    ",

                    for msg in messages().iter() {
                        p { "{msg}" }
                    }
                }

                div {
                    style: "display:flex; gap:8px;",

                    input {
                        style: "flex:1;",
                        value: "{message}",
                        placeholder: "Enter message",

                        oninput: move |evt| {
                            message.set(evt.value());
                        },

                        onkeydown: {
                            let ws_sender = ws_sender;
                            let message = message;

                            move |evt| {
                                if evt.key() == Key::Enter {
                                    send_message(ws_sender, message);
                                }
                            }
                        }
                    }

                    button {
                        onclick: {
                            let ws_sender = ws_sender;
                            let message = message;

                            move |_| {
                                send_message(ws_sender, message);
                            }
                        },

                        "Send"
                    }
                }
            }
        }
    }
}