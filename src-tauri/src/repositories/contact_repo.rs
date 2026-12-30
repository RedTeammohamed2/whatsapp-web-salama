use crate::models::{AppError, Contact, ContactSummary, PageRequest, PaginatedResponse};
use chrono::Utc;
use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct UpsertContactInput {
    pub jid: String,
    pub phone_e164: String,
    pub display_name: String,
    pub about_text: String,
    pub is_group: bool,
    pub unread_count: i64,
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
                INSERT INTO contacts (
                    jid, phone_e164, display_name, about_text, is_group,
                    unread_count, last_message_at, created_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                ON CONFLICT(jid) DO UPDATE SET
                    phone_e164 = CASE
                        WHEN excluded.phone_e164 != '' AND contacts.phone_e164 LIKE 'ID:%' THEN excluded.phone_e164
                        ELSE contacts.phone_e164
                    END,
                    display_name = CASE
                        WHEN excluded.display_name != '' THEN excluded.display_name
                        ELSE contacts.display_name
                    END,
                    about_text = CASE
                        WHEN excluded.about_text != '' THEN excluded.about_text
                        ELSE contacts.about_text
                    END,
                    unread_count = CASE
                        WHEN excluded.unread_count > 0 THEN excluded.unread_count
                        ELSE contacts.unread_count
                    END,
                    last_message_at = MAX(contacts.last_message_at, excluded.last_message_at)
                "#,
            )
            .bind(&item.jid)
            .bind(&item.phone_e164)
            .bind(&item.display_name)
            .bind(&item.about_text)
            .bind(if item.is_group { 1_i64 } else { 0_i64 })
            .bind(item.unread_count)
            .bind(item.last_message_at)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(items.len())
    }

    pub async fn update_profile(
        &self,
        contact_id: i64,
        display_name: &str,
        avatar_url: &str,
        about_text: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            UPDATE contacts
            SET display_name = CASE WHEN ?2 != '' THEN ?2 ELSE display_name END,
                avatar_url = CASE WHEN ?3 != '' THEN ?3 ELSE avatar_url END,
                about_text = CASE WHEN ?4 != '' THEN ?4 ELSE about_text END
            WHERE id = ?1
            "#,
        )
        .bind(contact_id)
        .bind(display_name)
        .bind(avatar_url)
        .bind(about_text)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Saves a batch of fetched WhatsApp avatar URLs in a single transaction.
    pub async fn update_avatars_batch(&self, pairs: &[(i64, String)]) -> Result<usize, AppError> {
        if pairs.is_empty() {
            return Ok(0);
        }
        let mut updated = 0usize;
        let mut tx = self.pool.begin().await?;
        for (id, url) in pairs {
            if url.trim().is_empty() {
                continue;
            }
            let res = sqlx::query("UPDATE contacts SET avatar_url = ?2 WHERE id = ?1")
                .bind(id)
                .bind(url.trim())
                .execute(&mut *tx)
                .await?;
            updated += res.rows_affected() as usize;
        }
        tx.commit().await?;
        Ok(updated)
    }

    pub async fn update_presence_by_jid(
        &self,
        jid: &str,
        is_online: bool,
        last_seen_at: i64,
    ) -> Result<Option<i64>, AppError> {
        let Some(contact) = self.find_by_jid(jid).await? else {
            return Ok(None);
        };
        let ts = if last_seen_at > 0 {
            last_seen_at
        } else if !is_online {
            Utc::now().timestamp()
        } else {
            contact.last_seen_at
        };

        sqlx::query("UPDATE contacts SET is_online = ?2, last_seen_at = ?3 WHERE id = ?1")
            .bind(contact.id)
            .bind(if is_online { 1_i64 } else { 0_i64 })
            .bind(ts)
            .execute(&self.pool)
            .await?;

        Ok(Some(contact.id))
    }

    pub async fn increment_unread(&self, contact_id: i64) -> Result<(), AppError> {
        sqlx::query("UPDATE contacts SET unread_count = unread_count + 1 WHERE id = ?1")
            .bind(contact_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn clear_unread(&self, contact_id: i64) -> Result<(), AppError> {
        sqlx::query("UPDATE contacts SET unread_count = 0 WHERE id = ?1")
            .bind(contact_id)
            .execute(&self.pool)
            .await?;
        Ok(())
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
            SELECT id, jid, phone_e164, display_name, avatar_url, about_text,
                   is_group, filter_mode, custom_prompt_id, unread_count,
                   last_seen_at, is_online, last_message_at, created_at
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
            SELECT id, jid, phone_e164, display_name, avatar_url, about_text,
                   is_group, filter_mode, custom_prompt_id, unread_count,
                   last_seen_at, is_online, last_message_at, created_at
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
                c.avatar_url,
                c.about_text,
                c.is_group,
                c.filter_mode,
                c.custom_prompt_id,
                c.unread_count,
                c.last_seen_at,
                c.is_online,
                c.last_message_at,
                COALESCE(
                    (SELECT m.body FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_preview,
                COALESCE(
                    (SELECT m.direction FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_direction,
                COALESCE(
                    (SELECT m.receipt_status FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_receipt,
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

    /// Lists chats with last message preview, receipt state, and pending count in a single indexed query.
    pub async fn list_paginated(
        &self,
        page_req: PageRequest,
        search: Option<&str>,
        only_pending: bool,
        only_with_messages: bool,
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
            WHERE (?1 IS NULL OR c.display_name LIKE ?1 OR c.phone_e164 LIKE ?1 OR c.about_text LIKE ?1)
              AND (?2 = 0 OR EXISTS (
                    SELECT 1 FROM approval_items a
                    WHERE a.contact_id = c.id AND a.status = 'PENDING'
              ))
              AND (?3 = 0 OR c.last_message_at > 0 OR EXISTS (
                    SELECT 1 FROM messages m WHERE m.contact_id = c.id
              ))
            "#,
        )
        .bind(search_opt.as_deref())
        .bind(if only_pending { 1_i64 } else { 0_i64 })
        .bind(if only_with_messages { 1_i64 } else { 0_i64 })
        .fetch_one(&self.pool)
        .await?;

        let items = sqlx::query_as::<_, ContactSummary>(
            r#"
            SELECT
                c.id,
                c.jid,
                c.phone_e164,
                c.display_name,
                c.avatar_url,
                c.about_text,
                c.is_group,
                c.filter_mode,
                c.custom_prompt_id,
                c.unread_count,
                c.last_seen_at,
                c.is_online,
                c.last_message_at,
                COALESCE(
                    (SELECT m.body FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_preview,
                COALESCE(
                    (SELECT m.direction FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_direction,
                COALESCE(
                    (SELECT m.receipt_status FROM messages m
                     WHERE m.contact_id = c.id
                     ORDER BY m.timestamp DESC, m.id DESC LIMIT 1),
                    ''
                ) AS last_message_receipt,
                COALESCE(
                    (SELECT COUNT(*) FROM approval_items a
                     WHERE a.contact_id = c.id AND a.status = 'PENDING'),
                    0
                ) AS pending_count
            FROM contacts c
            WHERE (?1 IS NULL OR c.display_name LIKE ?1 OR c.phone_e164 LIKE ?1 OR c.about_text LIKE ?1)
              AND (?2 = 0 OR EXISTS (
                    SELECT 1 FROM approval_items a
                    WHERE a.contact_id = c.id AND a.status = 'PENDING'
              ))
              AND (?3 = 0 OR c.last_message_at > 0 OR EXISTS (
                    SELECT 1 FROM messages m WHERE m.contact_id = c.id
              ))
            ORDER BY
                CASE WHEN c.last_message_at > 0 THEN 0 ELSE 1 END ASC,
                c.last_message_at DESC,
                pending_count DESC,
                CASE WHEN c.display_name != '' THEN 0 ELSE 1 END ASC,
                c.display_name COLLATE NOCASE ASC,
                c.id DESC
            LIMIT ?4 OFFSET ?5
            "#,
        )
        .bind(search_opt.as_deref())
        .bind(if only_pending { 1_i64 } else { 0_i64 })
        .bind(if only_with_messages { 1_i64 } else { 0_i64 })
        .bind(v.limit())
        .bind(v.offset())
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse::new(items, v, total_items.0))
    }
}
