use crate::models::{AppError, LogLevel};
use crate::repositories::contact_repo::UpsertContactInput;
use crate::repositories::message_repo::InsertMessageBatchRow;
use crate::repositories::{AuditLogRepo, ContactRepo, MessageRepo};
use crate::services::sidecar_manager::{ContactsSyncPayload, HistorySyncPayload};
use crate::utils::jid_to_contact_identifier;
use std::collections::HashMap;

/// Dedicated SRP service that persists WhatsApp contact and history sync batches
/// transactionally into SQLite without triggering AI automation on historical data.
#[derive(Clone)]
pub struct SyncService {
    pub contacts: ContactRepo,
    pub messages: MessageRepo,
    pub logs: AuditLogRepo,
}

impl SyncService {
    pub fn new(contacts: ContactRepo, messages: MessageRepo, logs: AuditLogRepo) -> Self {
        Self {
            contacts,
            messages,
            logs,
        }
    }

    pub async fn ingest_contacts(&self, payload: ContactsSyncPayload) -> Result<usize, AppError> {
        let mut batch = Vec::with_capacity(payload.contacts.len());
        for c in payload.contacts {
            let Some(phone) = jid_to_contact_identifier(&c.jid) else {
                continue;
            };
            batch.push(UpsertContactInput {
                jid: c.jid,
                phone_e164: phone,
                display_name: c.display_name,
                about_text: c.about,
                is_group: c.is_group,
                unread_count: c.unread_count,
                last_message_at: c.last_message_at,
            });
        }

        let count = self.contacts.upsert_batch(&batch).await?;
        if payload.is_final {
            let reported = if payload.total_contacts > 0 {
                payload.total_contacts
            } else {
                count
            };
            if reported > 0 {
                let _ = self
                    .logs
                    .insert(
                        LogLevel::Info,
                        "wa_sync",
                        &format!("تمت مزامنة {reported} جهة اتصال/محادثة من واتساب"),
                        None,
                    )
                    .await;
            }
        }
        Ok(count)
    }

    pub async fn ingest_history(
        &self,
        payload: HistorySyncPayload,
    ) -> Result<(usize, usize), AppError> {
        let mut contact_map: HashMap<String, UpsertContactInput> = HashMap::new();

        for c in payload.conversations {
            let Some(phone) = jid_to_contact_identifier(&c.jid) else {
                continue;
            };
            contact_map.insert(
                c.jid.clone(),
                UpsertContactInput {
                    jid: c.jid,
                    phone_e164: phone,
                    display_name: c.display_name,
                    about_text: c.about,
                    is_group: c.is_group,
                    unread_count: c.unread_count,
                    last_message_at: c.last_message_at,
                },
            );
        }

        for m in &payload.messages {
            let Some(phone) = jid_to_contact_identifier(&m.chat_jid) else {
                continue;
            };
            contact_map
                .entry(m.chat_jid.clone())
                .and_modify(|e| {
                    if e.display_name.is_empty() && !m.display_name.is_empty() {
                        e.display_name = m.display_name.clone();
                    }
                    if m.timestamp > e.last_message_at {
                        e.last_message_at = m.timestamp;
                    }
                })
                .or_insert_with(|| UpsertContactInput {
                    jid: m.chat_jid.clone(),
                    phone_e164: phone,
                    display_name: m.display_name.clone(),
                    about_text: String::new(),
                    is_group: m.is_group,
                    unread_count: 0,
                    last_message_at: m.timestamp,
                });
        }

        let contacts_vec: Vec<UpsertContactInput> = contact_map.into_values().collect();
        let synced_contacts = self.contacts.upsert_batch(&contacts_vec).await?;

        let mut jid_to_id: HashMap<String, i64> = HashMap::new();
        for c in &contacts_vec {
            if let Ok(Some(row)) = self.contacts.find_by_jid(&c.jid).await {
                jid_to_id.insert(c.jid.clone(), row.id);
            }
        }

        let mut msg_rows = Vec::with_capacity(payload.messages.len());
        for m in payload.messages {
            if let Some(&contact_id) = jid_to_id.get(&m.chat_jid) {
                msg_rows.push(InsertMessageBatchRow {
                    wa_message_id: m.wa_msg_id,
                    contact_id,
                    direction: if m.from_me { "OUT" } else { "IN" }.to_string(),
                    body: m.text,
                    media_type: m.media_type,
                    quoted_msg_id: m.quoted_msg_id,
                    receipt_status: m.receipt_status,
                    timestamp: m.timestamp,
                });
            }
        }

        let inserted_msgs = self.messages.insert_batch(&msg_rows).await?;

        if payload.is_final && (synced_contacts > 0 || inserted_msgs > 0) {
            let _ = self
                .logs
                .insert(
                    LogLevel::Info,
                    "wa_sync",
                    &format!(
                        "تمت مزامنة سجل واتساب ({synced_contacts} محادثة، {inserted_msgs} رسالة)"
                    ),
                    None,
                )
                .await;
        }

        Ok((synced_contacts, inserted_msgs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::PageRequest;
    use crate::repositories::init_db_pool;
    use crate::services::sidecar_manager::{SyncedWaContact, SyncedWaMessage};

    #[tokio::test]
    async fn test_ingest_history_and_contacts_persists_without_duplicates() {
        let pool = init_db_pool("sqlite::memory:").await.unwrap();
        let contacts = ContactRepo::new(pool.clone());
        let messages = MessageRepo::new(pool.clone());
        let logs = AuditLogRepo::new(pool.clone());
        let svc = SyncService::new(contacts.clone(), messages.clone(), logs);

        let (c_count, m_count) = svc
            .ingest_history(HistorySyncPayload {
                conversations: vec![
                    SyncedWaContact {
                        jid: "201012345678@s.whatsapp.net".into(),
                        display_name: "أحمد علي".into(),
                        about: "متاح دائماً".into(),
                        is_group: false,
                        unread_count: 2,
                        last_message_at: 2000,
                    },
                    SyncedWaContact {
                        jid: "status@broadcast".into(),
                        display_name: "Status".into(),
                        about: String::new(),
                        is_group: false,
                        unread_count: 0,
                        last_message_at: 3000,
                    },
                ],
                messages: vec![
                    SyncedWaMessage {
                        wa_msg_id: "HIST-1".into(),
                        chat_jid: "201012345678@s.whatsapp.net".into(),
                        display_name: "أحمد علي".into(),
                        is_group: false,
                        from_me: false,
                        text: "السلام عليكم".into(),
                        media_type: "text".into(),
                        quoted_msg_id: None,
                        receipt_status: "READ".into(),
                        timestamp: 1900,
                    },
                    SyncedWaMessage {
                        wa_msg_id: "HIST-2".into(),
                        chat_jid: "201012345678@s.whatsapp.net".into(),
                        display_name: "أحمد علي".into(),
                        is_group: false,
                        from_me: true,
                        text: "وعليكم السلام".into(),
                        media_type: "text".into(),
                        quoted_msg_id: Some("HIST-1".into()),
                        receipt_status: "READ".into(),
                        timestamp: 2000,
                    },
                ],
                is_final: true,
            })
            .await
            .unwrap();

        assert_eq!(c_count, 1);
        assert_eq!(m_count, 2);

        let (_c2, m2) = svc
            .ingest_history(HistorySyncPayload {
                conversations: vec![],
                messages: vec![SyncedWaMessage {
                    wa_msg_id: "HIST-1".into(),
                    chat_jid: "201012345678@s.whatsapp.net".into(),
                    display_name: "أحمد علي".into(),
                    is_group: false,
                    from_me: false,
                    text: "السلام عليكم".into(),
                    media_type: "text".into(),
                    quoted_msg_id: None,
                    receipt_status: "READ".into(),
                    timestamp: 1900,
                }],
                is_final: true,
            })
            .await
            .unwrap();
        assert_eq!(m2, 0);

        let page = contacts
            .list_paginated(PageRequest { page: 1, page_size: 10 }, None, false, false)
            .await
            .unwrap();
        assert_eq!(page.total_items, 1);
        assert_eq!(page.items[0].last_message_preview, "وعليكم السلام");
        assert_eq!(page.items[0].last_message_receipt, "READ");
        assert_eq!(page.items[0].unread_count, 2);
        assert_eq!(page.items[0].about_text, "متاح دائماً");
    }
}
