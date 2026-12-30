use crate::models::{AppError, WaConnectionStatus};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};
use tokio::sync::{broadcast, oneshot, Mutex, RwLock};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IncomingWaMessage {
    pub wa_msg_id: String,
    pub sender_jid: String,
    pub sender_name: String,
    pub is_group: bool,
    pub from_me: bool,
    pub text: String,
    pub quoted_msg_id: Option<String>,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub enum SidecarEvent {
    QrCode { qr_data: String, expires_in_sec: i64 },
    Connected { self_jid: String, push_name: String },
    Disconnected { reason: String },
    IncomingMessage(IncomingWaMessage),
    Error(String),
}

type PendingMap = HashMap<String, oneshot::Sender<Result<Value, String>>>;

/// Manages the isolated Go `wa-bridge` sidecar exclusively over stdin/stdout NDJSON-RPC (zero open ports).
#[derive(Clone)]
pub struct SidecarManager {
    session_db_path: PathBuf,
    binary_path: PathBuf,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
    pending: Arc<Mutex<PendingMap>>,
    status: Arc<RwLock<WaConnectionStatus>>,
    events_tx: broadcast::Sender<SidecarEvent>,
}

impl SidecarManager {
    pub fn new(binary_path: PathBuf, session_db_path: PathBuf) -> Self {
        let (events_tx, _) = broadcast::channel(256);
        Self {
            session_db_path,
            binary_path,
            stdin: Arc::new(Mutex::new(None)),
            pending: Arc::new(Mutex::new(PendingMap::new())),
            status: Arc::new(RwLock::new(WaConnectionStatus::default())),
            events_tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<SidecarEvent> {
        self.events_tx.subscribe()
    }

    pub async fn get_status(&self) -> WaConnectionStatus {
        self.status.read().await.clone()
    }

    async fn ensure_spawned(&self) -> Result<(), AppError> {
        let mut guard = self.stdin.lock().await;
        if guard.is_some() {
            return Ok(());
        }

        if !self.binary_path.exists() {
            return Err(AppError::Sidecar(
                "ملف جسر واتساب (wa-bridge) غير موجود".to_string(),
            ));
        }

        let mut cmd = Command::new(&self.binary_path);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());

        #[cfg(windows)]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| AppError::Sidecar(format!("فشل تشغيل جسر واتساب: {e}")))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::Sidecar("تعذّر فتح stdin".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Sidecar("تعذّر فتح stdout".to_string()))?;

        *guard = Some(stdin);

        let pending = self.pending.clone();
        let status = self.status.clone();
        let stdin_ref = self.stdin.clone();
        let events_tx = self.events_tx.clone();

        tokio::spawn(async move {
            let mut lines = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                if line.trim().is_empty() {
                    continue;
                }
                let Ok(val) = serde_json::from_str::<Value>(&line) else {
                    continue;
                };

                if let Some(id) = val.get("id").and_then(Value::as_str) {
                    if let Some(tx) = pending.lock().await.remove(id) {
                        if let Some(err) = val.get("error") {
                            let msg = err
                                .get("message")
                                .and_then(Value::as_str)
                                .unwrap_or("sidecar error")
                                .to_string();
                            let _ = tx.send(Err(msg));
                        } else {
                            let result = val.get("result").cloned().unwrap_or(Value::Null);
                            let _ = tx.send(Ok(result));
                        }
                    }
                    continue;
                }

                if let Some(method) = val.get("method").and_then(Value::as_str) {
                    let params = val.get("params").cloned().unwrap_or(Value::Null);
                    Self::dispatch_event(method, params, &status, &events_tx).await;
                }
            }

            // Sidecar exited: clear stdin and fail pending calls.
            *stdin_ref.lock().await = None;
            let mut map = pending.lock().await;
            for (_, tx) in map.drain() {
                let _ = tx.send(Err("توقف جسر واتساب".to_string()));
            }
            {
                let mut st = status.write().await;
                st.state = "disconnected".to_string();
                st.qr_data = None;
            }
            let _ = events_tx.send(SidecarEvent::Disconnected {
                reason: "process_exit".to_string(),
            });
        });

        Ok(())
    }

    async fn dispatch_event(
        method: &str,
        params: Value,
        status: &Arc<RwLock<WaConnectionStatus>>,
        events_tx: &broadcast::Sender<SidecarEvent>,
    ) {
        match method {
            "event:qr_code" => {
                if let Some(qr_data) = params.get("qr_data").and_then(Value::as_str) {
                    let expires = params
                        .get("expires_in_sec")
                        .and_then(Value::as_i64)
                        .unwrap_or(60);
                    {
                        let mut st = status.write().await;
                        st.state = "qr_ready".to_string();
                        st.qr_data = Some(qr_data.to_string());
                        st.last_error = None;
                    }
                    let _ = events_tx.send(SidecarEvent::QrCode {
                        qr_data: qr_data.to_string(),
                        expires_in_sec: expires,
                    });
                }
            }
            "event:connected" => {
                let self_jid = params
                    .get("self_jid")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let push_name = params
                    .get("push_name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                {
                    let mut st = status.write().await;
                    st.state = "connected".to_string();
                    st.self_jid = Some(self_jid.clone());
                    st.push_name = Some(push_name.clone());
                    st.qr_data = None;
                    st.last_error = None;
                }
                let _ = events_tx.send(SidecarEvent::Connected {
                    self_jid,
                    push_name,
                });
            }
            "event:disconnected" => {
                let reason = params
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or("unknown")
                    .to_string();
                {
                    let mut st = status.write().await;
                    st.state = "disconnected".to_string();
                    st.qr_data = None;
                }
                let _ = events_tx.send(SidecarEvent::Disconnected { reason });
            }
            "event:incoming_message" => {
                if let Ok(msg) = serde_json::from_value::<IncomingWaMessage>(params) {
                    let _ = events_tx.send(SidecarEvent::IncomingMessage(msg));
                }
            }
            "event:error" => {
                let message = params
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("خطأ غير معروف في جسر واتساب")
                    .to_string();
                {
                    let mut st = status.write().await;
                    st.last_error = Some(message.clone());
                }
                let _ = events_tx.send(SidecarEvent::Error(message));
            }
            _ => {}
        }
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value, AppError> {
        self.ensure_spawned().await?;
        let id = Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id.clone(), tx);

        let payload = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let line = format!("{payload}\n");

        {
            let mut guard = self.stdin.lock().await;
            let stdin = guard.as_mut().ok_or(AppError::WhatsAppDisconnected)?;
            if let Err(e) = stdin.write_all(line.as_bytes()).await {
                self.pending.lock().await.remove(&id);
                return Err(AppError::Sidecar(e.to_string()));
            }
            let _ = stdin.flush().await;
        }

        match tokio::time::timeout(std::time::Duration::from_secs(30), rx).await {
            Ok(Ok(Ok(val))) => Ok(val),
            Ok(Ok(Err(msg))) => Err(AppError::Sidecar(msg)),
            Ok(Err(_)) => Err(AppError::WhatsAppDisconnected),
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err(AppError::Sidecar("انتهت مهلة انتظار استجابة جسر واتساب".to_string()))
            }
        }
    }

    pub async fn connect(&self) -> Result<(), AppError> {
        {
            let mut st = self.status.write().await;
            st.state = "connecting".to_string();
            st.last_error = None;
        }
        let path_str = self.session_db_path.to_string_lossy().to_string();
        self.call("connect", json!({ "session_db_path": path_str }))
            .await
            .map(|_| ())
    }

    pub async fn disconnect(&self) -> Result<(), AppError> {
        self.call("disconnect", json!({})).await.map(|_| ())
    }

    pub async fn logout(&self) -> Result<(), AppError> {
        self.call("logout", json!({})).await.map(|_| ())
    }

    pub async fn send_typing(&self, jid: &str, state: &str) -> Result<(), AppError> {
        self.call("send_typing", json!({ "jid": jid, "state": state }))
            .await
            .map(|_| ())
    }

    pub async fn send_message(
        &self,
        jid: &str,
        text: &str,
        quoted_msg_id: Option<&str>,
    ) -> Result<String, AppError> {
        let res = self
            .call(
                "send_message",
                json!({
                    "jid": jid,
                    "text": text,
                    "quoted_msg_id": quoted_msg_id,
                }),
            )
            .await?;
        res.get("wa_msg_id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| AppError::Sidecar("لم يرجع واتساب معرّف الرسالة".to_string()))
    }
}
