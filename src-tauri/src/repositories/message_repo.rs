use crate::models::{AppError, ChatMessage, PageRequest, PaginatedResponse};
use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct InsertMessageBatchRow {
    pub wa_message_id: String,
    pub contact_id: i64,
    pub direction: String,
    pub body: String,
    pub media_type: String,
    pub quoted_msg_id: Option<String>,
    pub receipt_status: String,
    pub timestamp: i64,
}

#[derive(Clone)]
pub struct MessageRepo {
    pool: SqlitePool,
}

impl MessageRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_message(
        &self,
        wa_message_id: &str,
        contact_id: i64,
        direction: &str,
        body: &str,
        batch_id: Option<&str>,
        timestamp: i64,
    ) -> Result<Option<i64>, AppError> {
        self.insert_rich_message(
            wa_message_id,
            contact_id,
            direction,
            body,
            "text",
            None,
            "SENT",
            batch_id,
            timestamp,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn insert_rich_message(
        &self,
        wa_message_id: &str,
        contact_id: i64,
        direction: &str,
        body: &str,
        media_type: &str,
        quoted_msg_id: Option<&str>,
        receipt_status: &str,
        batch_id: Option<&str>,
        timestamp: i64,
    ) -> Result<Option<i64>, AppError> {
        let res = sqlx::query(
            r#"
            INSERT OR IGNORE INTO messages (
                wa_message_id, contact_id, direction, body, media_type,
                quoted_msg_id, receipt_status, batch_id, timestamp
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
        )
        .bind(wa_message_id)
        .bind(contact_id)
        .bind(direction)
        .bind(body)
        .bind(media_type)
        .bind(quoted_msg_id)
        .bind(receipt_status)
        .bind(batch_id)
        .bind(timestamp)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            return Ok(None);
        }
        Ok(Some(res.last_insert_rowid()))
    }

    /// Bulk-inserts synced history messages inside a single SQLite transaction, ignoring duplicates.
    pub async fn insert_batch(&self, rows: &[InsertMessageBatchRow]) -> Result<usize, AppError> {
        if rows.is_empty() {
            return Ok(0);
        }
        let mut inserted = 0usize;
        let mut tx = self.pool.begin().await?;
        for row in rows {
            let res = sqlx::query(
                r#"
                INSERT OR IGNORE INTO messages (
                    wa_message_id, contact_id, direction, body, media_type,
                    quoted_msg_id, receipt_status, batch_id, timestamp
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, NULL, ?8)
                "#,
            )
            .bind(&row.wa_message_id)
            .bind(row.contact_id)
            .bind(&row.direction)
            .bind(&row.body)
            .bind(&row.media_type)
            .bind(row.quoted_msg_id.as_deref())
            .bind(&row.receipt_status)
            .bind(row.timestamp)
            .execute(&mut *tx)
            .await?;
            if res.rows_affected() > 0 {
                inserted += 1;
            }
        }
        tx.commit().await?;
        Ok(inserted)
    }

    /// Monotonically upgrades delivery/read receipts (`SENT` -> `DELIVERED` -> `READ` -> `PLAYED`).
    pub async fn update_receipt_status(
        &self,
        wa_message_ids: &[String],
        status: &str,
    ) -> Result<usize, AppError> {
        if wa_message_ids.is_empty() {
            return Ok(0);
        }
        let rank = receipt_rank(status);
        let mut updated = 0usize;
        let mut tx = self.pool.begin().await?;
        for wa_id in wa_message_ids {
            let res = sqlx::query(
                r#"
                UPDATE messages
                SET receipt_status = ?2
                WHERE wa_message_id = ?1
                  AND (
                    CASE receipt_status
                        WHEN 'PENDING' THEN 0
                        WHEN 'SENT' THEN 1
                        WHEN 'DELIVERED' THEN 2
                        WHEN 'READ' THEN 3
                        WHEN 'PLAYED' THEN 4
                        ELSE 1
                    END
                  ) < ?3
                "#,
            )
            .bind(wa_id)
            .bind(status)
            .bind(rank)
            .execute(&mut *tx)
            .await?;
            updated += res.rows_affected() as usize;
        }
        tx.commit().await?;
        Ok(updated)
    }

    pub async fn recent_incoming_wa_ids(
        &self,
        contact_id: i64,
        limit: i64,
    ) -> Result<Vec<String>, AppError> {
        let rows: Vec<(String,)> = sqlx::query_as(
            r#"
            SELECT wa_message_id
            FROM messages
            WHERE contact_id = ?1 AND direction = 'IN'
            ORDER BY timestamp DESC, id DESC
            LIMIT ?2
            "#,
        )
        .bind(contact_id)
        .bind(limit.clamp(1, 30))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    pub async fn oldest_message_for_contact(
        &self,
        contact_id: i64,
    ) -> Result<Option<ChatMessage>, AppError> {
        let row = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, wa_message_id, contact_id, direction, body, media_type,
                   quoted_msg_id, receipt_status, batch_id, timestamp
            FROM messages
            WHERE contact_id = ?1
            ORDER BY timestamp ASC, id ASC
            LIMIT 1
            "#,
        )
        .bind(contact_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Returns recent messages for AI context in chronological order (oldest -> newest).
    pub async fn recent_context_for_contact(
        &self,
        contact_id: i64,
        limit: i64,
    ) -> Result<Vec<ChatMessage>, AppError> {
        let mut rows = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, wa_message_id, contact_id, direction, body, media_type,
                   quoted_msg_id, receipt_status, batch_id, timestamp
            FROM messages
            WHERE contact_id = ?1
            ORDER BY timestamp DESC, id DESC
            LIMIT ?2
            "#,
        )
        .bind(contact_id)
        .bind(limit.clamp(1, 50))
        .fetch_all(&self.pool)
        .await?;

        rows.reverse();
        Ok(rows)
    }

    pub async fn list_paginated_for_contact(
        &self,
        contact_id: i64,
        page_req: PageRequest,
    ) -> Result<PaginatedResponse<ChatMessage>, AppError> {
        let v = page_req.validated();
        let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM messages WHERE contact_id = ?1")
            .bind(contact_id)
            .fetch_one(&self.pool)
            .await?;

        let mut rows = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, wa_message_id, contact_id, direction, body, media_type,
                   quoted_msg_id, receipt_status, batch_id, timestamp
            FROM messages
            WHERE contact_id = ?1
            ORDER BY timestamp DESC, id DESC
            LIMIT ?2 OFFSET ?3
            "#,
        )
        .bind(contact_id)
        .bind(v.limit())
        .bind(v.offset())
        .fetch_all(&self.pool)
        .await?;

        rows.reverse();
        Ok(PaginatedResponse::new(rows, v, total.0))
    }
}

fn receipt_rank(status: &str) -> i64 {
    match status {
        "PENDING" => 0,
        "SENT" => 1,
        "DELIVERED" => 2,
        "READ" => 3,
        "PLAYED" => 4,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::{init_db_pool, ContactRepo};

    #[tokio::test]
    async fn test_receipt_status_upgrades_monotonically() {
        let pool = init_db_pool("sqlite::memory:").await.unwrap();
        let contacts = ContactRepo::new(pool.clone());
        let messages = MessageRepo::new(pool.clone());
        let contact = contacts
            .upsert_contact("201012345678@s.whatsapp.net", "+201012345678", "علي", false, 1000)
            .await
            .unwrap();

        messages
            .insert_rich_message("MSG-1", contact.id, "OUT", "أهلاً", "text", None, "SENT", None, 1000)
            .await
            .unwrap();

        assert_eq!(
            messages
                .update_receipt_status(&["MSG-1".to_string()], "DELIVERED")
                .await
                .unwrap(),
            1
        );
        assert_eq!(
            messages
                .update_receipt_status(&["MSG-1".to_string()], "READ")
                .await
                .unwrap(),
            1
        );
        // Delayed DELIVERED must NOT downgrade READ!
        assert_eq!(
            messages
                .update_receipt_status(&["MSG-1".to_string()], "DELIVERED")
                .await
                .unwrap(),
            0
        );

        let list = messages
            .list_paginated_for_contact(contact.id, PageRequest { page: 1, page_size: 10 })
            .await
            .unwrap();
        assert_eq!(list.items[0].receipt_status, "READ");
    }
}
