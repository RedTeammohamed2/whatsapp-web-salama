use crate::models::{AppError, Contact, ContactSummary, PageRequest, PaginatedResponse};
use chrono::Utc;
use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct UpsertContactInput {
    pub jid: String,
    pub phone_e164: String,
    pub display_name: String,
    pub is_group: bool,
    pub last_message_at: i64,
}

#[derive(Clone)]
pub struct ContactRepo {
    pool: SqlitePool,
}

impl ContactRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn upsert_contact(
        &self,
        jid: &str,
        phone_e164: &str,
        display_name: &str,
        is_group: bool,
        last_message_at: i64,
    ) -> Result<Contact, AppError> {
        let now = Utc::now().timestamp();
        sqlx::query(
            r#"
            INSERT INTO contacts (jid, phone_e164, display_name, is_group, last_message_at, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(jid) DO UPDATE SET
                phone_e164 = CASE
                    WHEN excluded.phone_e164 != '' AND contacts.phone_e164 LIKE 'ID:%' THEN excluded.phone_e164
                    ELSE contacts.phone_e164
                END,
                display_name = CASE
                    WHEN excluded.display_name != '' THEN excluded.display_name
                    ELSE contacts.display_name
                END,
                last_message_at = MAX(contacts.last_message_at, excluded.last_message_at)
            "#,
        )
        .bind(jid)
        .bind(phone_e164)
        .bind(display_name)
        .bind(if is_group { 1_i64 } else { 0_i64 })
        .bind(last_message_at)
        .bind(now)
        .execute(&self.pool)
        .await?;

        self.find_by_jid(jid)
            .await?
            .ok_or_else(|| AppError::NotFound("contact".to_string()))
    }

    /// Bulk-upserts synced WhatsApp contacts/conversations inside a single SQLite transaction.
    pub async fn upsert_batch(&self, items: &[UpsertContactInput]) -> Result<usize, AppError> {
        if items.is_empty() {
            return Ok(0);
        }
        let now = Utc::now().timestamp();
        let mut tx = self.pool.begin().await?;
        for item in items {
            sqlx::query(
                r#"
                INSERT INTO contacts (jid, phone_e164, display_name, is_group, last_message_at, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                ON CONFLICT(jid) DO UPDATE SET
                    phone_e164 = CASE
                        WHEN excluded.phone_e164 != '' AND contacts.phone_e164 LIKE 'ID:%' THEN excluded.phone_e164
                        ELSE contacts.phone_e164
                    END,
                    display_name = CASE
                        WHEN excluded.display_name != '' THEN excluded.display_name
                        ELSE contacts.display_name
                    END,
                    last_message_at = MAX(contacts.last_message_at, excluded.last_message_at)
                "#,
            )
            .bind(&item.jid)
            .bind(&item.phone_e164)
            .bind(&item.display_name)
            .bind(if item.is_group { 1_i64 } else { 0_i64 })
            .bind(item.last_message_at)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(items.len())
    }

    pub async fn touch_last_message(&self, contact_id: i64, timestamp: i64) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE contacts SET last_message_at = MAX(last_message_at, ?2) WHERE id = ?1",
        )
        .bind(contact_id)
        .bind(timestamp)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn find_by_jid(&self, jid: &str) -> Result<Option<Contact>, AppError> {
        let row = sqlx::query_as::<_, Contact>(
            r#"
            SELECT id, jid, phone_e164, display_name, is_group, filter_mode,
                   custom_prompt_id, last_message_at, created_at
            FROM contacts
            WHERE jid = ?1
            "#,
        )
        .bind(jid)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<Contact>, AppError> {
        let row = sqlx::query_as::<_, Contact>(
            r#"
            SELECT id, jid, phone_e164, display_name, is_group, filter_mode,
                   custom_prompt_id, last_message_at, created_at
            FROM contacts
            WHERE id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_summary_by_id(&self, id: i64) -> Result<Option<ContactSummary>, AppError> {
        let row = sqlx::query_as::<_, ContactSummary>(
            r#"
            SELECT
                c.id,
                c.jid,
                c.phone_e164,
                c.display_name,
                c.is_group,
                c.filter_mode,
                c.custom_prompt_id,
                c.last_message_at,
                COALESCE(
                    (SELECT m.body FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_preview,
                COALESCE(
                    (SELECT COUNT(*) FROM approval_items a
                     WHERE a.contact_id = c.id AND a.status = 'PENDING'),
                    0
                ) AS pending_count
            FROM contacts c
            WHERE c.id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn update_filter_mode(
        &self,
        contact_id: i64,
        filter_mode: &str,
        custom_prompt_id: Option<i64>,
    ) -> Result<(), AppError> {
        let res = sqlx::query(
            r#"
            UPDATE contacts
            SET filter_mode = ?2, custom_prompt_id = ?3
            WHERE id = ?1
            "#,
        )
        .bind(contact_id)
        .bind(filter_mode)
        .bind(custom_prompt_id)
        .execute(&self.pool)
        .await?;

        if res.rows_affected() == 0 {
            return Err(AppError::NotFound("contact".to_string()));
        }
        Ok(())
    }

    /// Lists chats with last message preview and pending approval count in a single indexed query (zero N+1).
    pub async fn list_paginated(
        &self,
        page_req: PageRequest,
        search: Option<&str>,
        only_pending: bool,
    ) -> Result<PaginatedResponse<ContactSummary>, AppError> {
        let v = page_req.validated();
        let search_opt = search
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{s}%"));

        let total_items: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM contacts c
            WHERE (?1 IS NULL OR c.display_name LIKE ?1 OR c.phone_e164 LIKE ?1)
              AND (?2 = 0 OR EXISTS (
                    SELECT 1 FROM approval_items a
                    WHERE a.contact_id = c.id AND a.status = 'PENDING'
              ))
            "#,
        )
        .bind(search_opt.as_deref())
        .bind(if only_pending { 1_i64 } else { 0_i64 })
        .fetch_one(&self.pool)
        .await?;

        let items = sqlx::query_as::<_, ContactSummary>(
            r#"
            SELECT
                c.id,
                c.jid,
                c.phone_e164,
                c.display_name,
                c.is_group,
                c.filter_mode,
                c.custom_prompt_id,
                c.last_message_at,
                COALESCE(
                    (SELECT m.body FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_preview,
                COALESCE(
                    (SELECT COUNT(*) FROM approval_items a
                     WHERE a.contact_id = c.id AND a.status = 'PENDING'),
                    0
                ) AS pending_count
            FROM contacts c
            WHERE (?1 IS NULL OR c.display_name LIKE ?1 OR c.phone_e164 LIKE ?1)
              AND (?2 = 0 OR EXISTS (
                    SELECT 1 FROM approval_items a
                    WHERE a.contact_id = c.id AND a.status = 'PENDING'
              ))
            ORDER BY
                pending_count DESC,
                CASE WHEN c.last_message_at > 0 THEN 1 ELSE 0 END DESC,
                c.last_message_at DESC,
                CASE WHEN c.display_name != '' THEN 0 ELSE 1 END ASC,
                c.display_name COLLATE NOCASE ASC,
                c.id DESC
            LIMIT ?3 OFFSET ?4
            "#,
        )
        .bind(search_opt.as_deref())
        .bind(if only_pending { 1_i64 } else { 0_i64 })
        .bind(v.limit())
        .bind(v.offset())
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse::new(items, v, total_items.0))
    }
}
