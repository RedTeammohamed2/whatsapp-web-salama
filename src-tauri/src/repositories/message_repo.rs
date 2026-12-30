use crate::models::{AppError, ChatMessage, PageRequest, PaginatedResponse};
use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct InsertMessageBatchRow {
    pub wa_message_id: String,
    pub contact_id: i64,
    pub direction: String,
    pub body: String,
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

    pub async fn insert_message(
        &self,
        wa_message_id: &str,
        contact_id: i64,
        direction: &str,
        body: &str,
        batch_id: Option<&str>,
        timestamp: i64,
    ) -> Result<Option<i64>, AppError> {
        let res = sqlx::query(
            r#"
            INSERT OR IGNORE INTO messages (wa_message_id, contact_id, direction, body, batch_id, timestamp)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            "#,
        )
        .bind(wa_message_id)
        .bind(contact_id)
        .bind(direction)
        .bind(body)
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
                INSERT OR IGNORE INTO messages (wa_message_id, contact_id, direction, body, batch_id, timestamp)
                VALUES (?1, ?2, ?3, ?4, NULL, ?5)
                "#,
            )
            .bind(&row.wa_message_id)
            .bind(row.contact_id)
            .bind(&row.direction)
            .bind(&row.body)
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

    /// Returns recent messages for AI context in chronological order (oldest -> newest).
    pub async fn recent_context_for_contact(
        &self,
        contact_id: i64,
        limit: i64,
    ) -> Result<Vec<ChatMessage>, AppError> {
        let mut rows = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, wa_message_id, contact_id, direction, body, batch_id, timestamp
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
        let total: (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM messages WHERE contact_id = ?1",
        )
        .bind(contact_id)
        .fetch_one(&self.pool)
        .await?;

        let mut rows = sqlx::query_as::<_, ChatMessage>(
            r#"
            SELECT id, wa_message_id, contact_id, direction, body, batch_id, timestamp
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
