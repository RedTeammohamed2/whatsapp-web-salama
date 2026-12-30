use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, Mutex};
use tokio::task::JoinHandle;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct DebouncedBatch {
    pub batch_id: String,
    pub contact_id: i64,
    pub contact_jid: String,
    pub contact_name: String,
    pub message_ids: Vec<i64>,
    pub combined_text: String,
}

struct PendingBuffer {
    contact_id: i64,
    contact_name: String,
    message_ids: Vec<i64>,
    texts: Vec<String>,
    timer: Option<JoinHandle<()>>,
}

/// Per-contact smart debounce aggregator combining rapid consecutive WhatsApp messages into one AI batch.
#[derive(Clone)]
pub struct DebounceService {
    buffers: Arc<Mutex<HashMap<String, PendingBuffer>>>,
    tx: mpsc::Sender<DebouncedBatch>,
}

impl DebounceService {
    pub fn new(tx: mpsc::Sender<DebouncedBatch>) -> Self {
        Self {
            buffers: Arc::new(Mutex::new(HashMap::new())),
            tx,
        }
    }

    pub async fn enqueue(
        &self,
        contact_id: i64,
        contact_jid: String,
        contact_name: String,
        db_msg_id: i64,
        body: String,
        window_secs: u64,
    ) {
        let clamped_secs = window_secs.clamp(3, 60);
        let mut map = self.buffers.lock().await;

        let entry = map
            .entry(contact_jid.clone())
            .or_insert_with(|| PendingBuffer {
                contact_id,
                contact_name: contact_name.clone(),
                message_ids: Vec::new(),
                texts: Vec::new(),
                timer: None,
            });

        if let Some(prev_timer) = entry.timer.take() {
            prev_timer.abort();
        }
        if !contact_name.is_empty() {
            entry.contact_name = contact_name;
        }
        entry.message_ids.push(db_msg_id);
        entry.texts.push(body);

        let buffers = self.buffers.clone();
        let tx = self.tx.clone();
        let jid_for_task = contact_jid;

        entry.timer = Some(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(clamped_secs)).await;
            let batch = {
                let mut guard = buffers.lock().await;
                guard.remove(&jid_for_task).map(|buf| DebouncedBatch {
                    batch_id: Uuid::new_v4().to_string(),
                    contact_id: buf.contact_id,
                    contact_jid: jid_for_task.clone(),
                    contact_name: buf.contact_name,
                    message_ids: buf.message_ids,
                    combined_text: buf.texts.join("\n"),
                })
            };
            if let Some(b) = batch {
                let _ = tx.send(b).await;
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn test_three_rapid_messages_emit_single_combined_batch() {
        let (tx, mut rx) = mpsc::channel(4);
        let svc = DebounceService::new(tx);
        let jid = "201012345678@s.whatsapp.net".to_string();

        svc.enqueue(1, jid.clone(), "أحمد".into(), 10, "السلام عليكم".into(), 12)
            .await;
        tokio::time::advance(Duration::from_secs(4)).await;
        svc.enqueue(1, jid.clone(), "أحمد".into(), 11, "بكام الباقة؟".into(), 12)
            .await;
        tokio::time::advance(Duration::from_secs(4)).await;
        svc.enqueue(1, jid.clone(), "أحمد".into(), 12, "وهل فيه خصم؟".into(), 12)
            .await;

        tokio::time::advance(Duration::from_secs(11)).await;
        assert!(rx.try_recv().is_err(), "batch must not flush before window elapses");

        tokio::time::advance(Duration::from_secs(2)).await;
        let batch = rx.recv().await.expect("batch emitted");
        assert_eq!(batch.message_ids, vec![10, 11, 12]);
        assert_eq!(
            batch.combined_text,
            "السلام عليكم\nبكام الباقة؟\nوهل فيه خصم؟"
        );
        assert!(rx.try_recv().is_err());
    }
}
