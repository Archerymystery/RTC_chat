use crate::state::SharedState;
use axum::{
    extract::{
        Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use shared::types::{ChatId, ClientMessage, ServerMessage, UserId};
use tokio::sync::mpsc;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<SharedState>,
    req: Request,
) -> impl IntoResponse {
    println!("Headers:");
    for (key, value) in req.headers() {
        println!("  {}: {:?}", key, value);
    }
    ws.on_upgrade(move |socket| handle_connection(socket, state))
}

async fn handle_connection(socket: WebSocket, state: SharedState) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();

    // state.connections.lock().await.insert(UserId(user_id), tx);
    // println!("User {} connected", user_id);

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });

    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => match serde_json::from_str::<ClientMessage>(&text) {
                Ok(ClientMessage::Private { to_id, message }) => {}

                Err(e) => {
                    // println!("Invalid JSON from user {}: {}", user_id, e);
                }
            },
            Ok(Message::Close(_)) => break,
            Err(e) => {
                // println!("Error from user {}: {}", user_id, e);
                break;
            }
            _ => {}
        }
    }

    // state.connections.lock().await.remove(&UserId(user_id));
    // send_task.abort();
    // println!("User {} disconnected", user_id);
}
