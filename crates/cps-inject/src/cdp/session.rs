//! GEB-L3
//! Input: target webSocketDebuggerUrl and CDP method calls
//! Output: correlated JSON-RPC responses
//! Pos: crates/cps-inject/src/cdp/session.rs

use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio_tungstenite::{connect_async, tungstenite::Message};

pub struct CdpSession {
    write: futures_util::stream::SplitSink<
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
        Message,
    >,
    read: futures_util::stream::SplitStream<
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    >,
    next_id: AtomicU64,
}

impl CdpSession {
    pub async fn connect(ws_url: &str) -> Result<Self> {
        let (stream, _) = connect_async(ws_url)
            .await
            .with_context(|| format!("connect CDP websocket {ws_url}"))?;
        let (write, read) = stream.split();
        Ok(Self {
            write,
            read,
            next_id: AtomicU64::new(1),
        })
    }

    pub async fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let payload = json!({ "id": id, "method": method, "params": params });
        self.write
            .send(Message::Text(payload.to_string().into()))
            .await
            .context("send CDP message")?;
        loop {
            let msg = self
                .read
                .next()
                .await
                .context("read CDP stream ended")?
                .context("read CDP message")?;
            if let Message::Text(text) = msg {
                let value: Value = serde_json::from_str(&text).context("parse CDP json")?;
                if value.get("id").and_then(|v| v.as_u64()) == Some(id) {
                    if let Some(err) = value.get("error") {
                        anyhow::bail!("CDP error for {method}: {err}");
                    }
                    return Ok(value.get("result").cloned().unwrap_or(Value::Null));
                }
            }
        }
    }
}