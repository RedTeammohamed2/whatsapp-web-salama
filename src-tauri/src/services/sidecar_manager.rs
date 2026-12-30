use crate::models::{AppError, WaConnectionStatus, WaSyncStatus};
use chrono::Utc;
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
    #[serde(default = "default_media_type")]
    pub media_type: String,
    pub quoted_msg_id: Option<String>,
    pub timestamp: i64,
}

fn default_media_type() -> String {
    "text".to_string()
}

fn default_receipt_status() -> String {
    "SENT".to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SyncedWaContact {
    pub jid: String,
    pub display_name: String,
    #[serde(default)]
    pub about: String,
    pub is_group: bool,
    #[serde(default)]
    pub unread_count: i64,
    pub last_message_at: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SyncedWaMessage {
    pub wa_msg_id: String,
    pub chat_jid: String,
    pub display_name: String,
    pub is_group: bool,
    pub from_me: bool,
    pub text: String,
    #[serde(default = "default_media_type")]
    pub media_type: String,
    pub quoted_msg_id: Option<String>,
    #[serde(default = "default_receipt_status")]
    pub receipt_status: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContactsSyncPayload {
    pub contacts: Vec<SyncedWaContact>,
    #[serde(default)]
    pub total_contacts: usize,
    pub is_final: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct HistorySyncPayload {
    pub conversations: Vec<SyncedWaContact>,
    pub messages: Vec<SyncedWaMessage>,
    pub is_final: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SyncStatusPayload {
    pub state: String,
    #[serde(default)]
    pub synced_chats: i64,
    #[serde(default)]
    pub synced_messages: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReceiptPayload {
    pub chat_jid: String,
    pub message_ids: Vec<String>,
    pub status: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PresencePayload {
    pub chat_jid: String,
    pub is_online: bool,
    pub last_seen: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ChatPresencePayload {
    pub chat_jid: String,
    pub state: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContactProfilePayload {
    pub jid: String,
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub avatar_url: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub is_group: bool,
}

#[derive(Debug, Clone)]
pub enum SidecarEvent {
    QrCode { qr_data: String, expires_in_sec: i64 },
    Connected { self_jid: String, push_name: String },
    Disconnected { reason: String },
    IncomingMessage(IncomingWaMessage),
    Receipt(ReceiptPayload),
    Presence(PresencePayload),
    ChatPresence(ChatPresencePayload),
    ContactsSync(ContactsSyncPayload),
    HistorySync(HistorySyncPayload),
    SyncStatus(WaSyncStatus),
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
    sync_status: Arc<RwLock<WaSyncStatus>>,
    events_tx: broadcast::Sender<SidecarEvent>,
}

impl SidecarManager {
    pub fn new(binary_path: PathBuf, session_db_path: PathBuf) -> Self {
        let (events_tx, _) = broadcast::channel(512);
        Self {
            session_db_path,
            binary_path,
            stdin: Arc::new(Mutex::new(None)),
            pending: Arc::new(Mutex::new(PendingMap::new())),
            status: Arc::new(RwLock::new(WaConnectionStatus::default())),
            sync_status: Arc::new(RwLock::new(WaSyncStatus::default())),
            events_tx,
        }
    }

    pub fn has_saved_session(&self) -> bool {
        self.session_db_path
            .metadata()
            .map(|m| m.len() > 0)
            .unwrap_or(false)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<SidecarEvent> {
        self.events_tx.subscribe()
    }

    pub async fn get_status(&self) -> WaConnectionStatus {
        self.status.read().await.clone()
    }

    pub async fn get_sync_status(&self) -> WaSyncStatus {
        self.sync_status.read().await.clone()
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
            .stderr(Stdio::piped());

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

        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(async move {
                let mut err_lines = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = err_lines.next_line().await {
                    if !line.trim().is_empty() {
                        tracing::warn!(stderr = %line, "wa-bridge stderr");
                    }
                }
            });
        }

        *guard = Some(stdin);

        let pending = self.pending.clone();
        let status = self.status.clone();
        let sync_status = self.sync_status.clone();
        let stdin_ref = self.stdin.clone();
        let events_tx = self.events_tx.clone();

        tokio::spawn(async move {
            let mut lines = BufReader::with_capacity(256 * 1024, stdout).lines();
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
                    Self::dispatch_event(method, params, &status, &sync_status, &events_tx).await;
                }
            }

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
        sync_status: &Arc<RwLock<WaSyncStatus>>,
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
            "event:receipt" => {
                if let Ok(payload) = serde_json::from_value::<ReceiptPayload>(params) {
                    let _ = events_tx.send(SidecarEvent::Receipt(payload));
                }
            }
            "event:presence" => {
                if let Ok(payload) = serde_json::from_value::<PresencePayload>(params) {
                    let _ = events_tx.send(SidecarEvent::Presence(payload));
                }
            }
            "event:chat_presence" => {
                if let Ok(payload) = serde_json::from_value::<ChatPresencePayload>(params) {
                    let _ = events_tx.send(SidecarEvent::ChatPresence(payload));
                }
            }
            "event:contacts_sync" => {
                if let Ok(payload) = serde_json::from_value::<ContactsSyncPayload>(params) {
                    let _ = events_tx.send(SidecarEvent::ContactsSync(payload));
                }
            }
            "event:history_sync" => {
                if let Ok(payload) = serde_json::from_value::<HistorySyncPayload>(params) {
                    let _ = events_tx.send(SidecarEvent::HistorySync(payload));
                }
            }
            "event:sync_status" => {
                if let Ok(payload) = serde_json::from_value::<SyncStatusPayload>(params) {
                    let next = {
                        let mut st = sync_status.write().await;
                        st.state = payload.state;
                        if payload.synced_chats > 0 {
                            st.synced_chats = st.synced_chats.max(payload.synced_chats);
                        }
                        if payload.synced_messages > 0 {
                            st.synced_messages += payload.synced_messages;
                        }
                        if st.state == "synced" {
                            st.last_synced_at = Some(Utc::now().timestamp());
                        }
                        st.clone()
                    };
                    let _ = events_tx.send(SidecarEvent::SyncStatus(next));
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

    pub async fn sync_contacts(&self) -> Result<i64, AppError> {
        let res = self.call("sync_contacts", json!({})).await?;
        Ok(res
            .get("synced_contacts")
            .and_then(Value::as_i64)
            .unwrap_or(0))
    }

    pub async fn get_contact_profile(&self, jid: &str) -> Result<ContactProfilePayload, AppError> {
        let res = self
            .call("get_contact_profile", json!({ "jid": jid }))
            .await?;
        serde_json::from_value(res)
            .map_err(|_| AppError::Sidecar("تعذّر قراءة بيانات جهة الاتصال".to_string()))
    }

    pub async fn fetch_avatars(
        &self,
        jids: &[String],
    ) -> Result<HashMap<String, String>, AppError> {
        if jids.is_empty() {
            return Ok(HashMap::new());
        }
        let res = self
            .call("fetch_avatars", json!({ "jids": jids }))
            .await?;
        let map = res
            .get("avatars")
            .and_then(|v| serde_json::from_value::<HashMap<String, String>>(v.clone()).ok())
            .unwrap_or_default();
        Ok(map)
    }

    pub async fn mark_read(&self, jid: &str, message_ids: &[String]) -> Result<(), AppError> {
        if message_ids.is_empty() {
            return Ok(());
        }
        self.call(
            "mark_read",
            json!({ "jid": jid, "message_ids": message_ids }),
        )
        .await
        .map(|_| ())
    }

    pub async fn request_chat_history(
        &self,
        jid: &str,
        oldest_msg_id: &str,
        oldest_from_me: bool,
        oldest_timestamp: i64,
        count: i64,
    ) -> Result<(), AppError> {
        self.call(
            "request_chat_history",
            json!({
                "jid": jid,
                "oldest_msg_id": oldest_msg_id,
                "oldest_from_me": oldest_from_me,
                "oldest_timestamp": oldest_timestamp,
                "count": count,
            }),
        )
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
