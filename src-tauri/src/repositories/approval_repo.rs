use crate::models::{AppError, ApprovalItemView, ApprovalTargetInfo, PageRequest, PaginatedResponse};
use chrono::Utc;
use sqlx::SqlitePool;

pub struct NewApproval<'a> {
    pub short_code: &'a str,
    pub contact_id: i64,
    pub prompt_id: Option<i64>,
    pub ai_provider: &'a str,
    pub ai_model: &'a str,
    pub source_message_ids_json: &'a str,
    pub source_preview: &'a str,
    pub summary_text: &'a str,
    pub suggested_reply: &'a str,
}

#[derive(Clone)]
pub struct ApprovalRepo {
    pool: SqlitePool,
}

impl ApprovalRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create_pending(&self, input: NewApproval<'_>) -> Result<i64, AppError> {
        let now = Utc::now().timestamp();
        let res = sqlx::query(
            r#"
            INSERT INTO approval_items (
                short_code, contact_id, prompt_id, ai_provider, ai_model,
                source_message_ids_json, source_preview, summary_text, suggested_reply,
                status, created_at
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'PENDING', ?10)
            "#,
        )
        .bind(input.short_code)
        .bind(input.contact_id)
        .bind(input.prompt_id)
        .bind(input.ai_provider)
        .bind(input.ai_model)
        .bind(input.source_message_ids_json)
        .bind(input.source_preview)
        .bind(input.summary_text)
        .bind(input.suggested_reply)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(res.last_insert_rowid())
    }

    pub async fn set_summary_wa_msg_id(
        &self,
        id: i64,
        summary_wa_msg_id: &str,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE approval_items SET summary_wa_msg_id = ?2 WHERE id = ?1")
            .bind(id)
            .bind(summary_wa_msg_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_view_by_id(&self, id: i64) -> Result<Option<ApprovalItemView>, AppError> {
        let row = sqlx::query_as::<_, ApprovalItemView>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.prompt_id, a.ai_provider, a.ai_model,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.summary_wa_msg_id, a.status, a.approved_via, a.error_message,
                a.created_at, a.resolved_at
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE a.id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn get_target_info(&self, id: i64) -> Result<Option<ApprovalTargetInfo>, AppError> {
        let row = sqlx::query_as::<_, ApprovalTargetInfo>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.jid AS contact_jid,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.status
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE a.id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_by_summary_wa_msg_id(
        &self,
        wa_msg_id: &str,
    ) -> Result<Option<ApprovalTargetInfo>, AppError> {
        let row = sqlx::query_as::<_, ApprovalTargetInfo>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.jid AS contact_jid,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.status
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE a.summary_wa_msg_id = ?1
            "#,
        )
        .bind(wa_msg_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_by_short_code(
        &self,
        short_code: &str,
    ) -> Result<Option<ApprovalTargetInfo>, AppError> {
        let normalized = if short_code.starts_with('#') {
            short_code.to_uppercase()
        } else {
            format!("#{}", short_code.to_uppercase())
        };
        let row = sqlx::query_as::<_, ApprovalTargetInfo>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.jid AS contact_jid,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.status
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE a.short_code = ?1
            "#,
        )
        .bind(normalized)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn list_for_contact(
        &self,
        contact_id: i64,
        limit: i64,
    ) -> Result<Vec<ApprovalItemView>, AppError> {
        let rows = sqlx::query_as::<_, ApprovalItemView>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.prompt_id, a.ai_provider, a.ai_model,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.summary_wa_msg_id, a.status, a.approved_via, a.error_message,
                a.created_at, a.resolved_at
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE a.contact_id = ?1
            ORDER BY a.created_at DESC, a.id DESC
            LIMIT ?2
            "#,
        )
        .bind(contact_id)
        .bind(limit.clamp(1, 50))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn list_paginated(
        &self,
        page_req: PageRequest,
        status: Option<&str>,
        search: Option<&str>,
    ) -> Result<PaginatedResponse<ApprovalItemView>, AppError> {
        let v = page_req.validated();
        let status_opt = status.map(str::trim).filter(|s| !s.is_empty());
        let search_opt = search
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!("%{s}%"));

        let total: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*)
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE (?1 IS NULL OR a.status = ?1)
              AND (?2 IS NULL OR c.display_name LIKE ?2 OR c.phone_e164 LIKE ?2 OR a.short_code LIKE ?2)
            "#,
        )
        .bind(status_opt)
        .bind(search_opt.as_deref())
        .fetch_one(&self.pool)
        .await?;

        let items = sqlx::query_as::<_, ApprovalItemView>(
            r#"
            SELECT
                a.id, a.short_code, a.contact_id,
                c.display_name AS contact_name,
                c.phone_e164 AS contact_phone,
                a.prompt_id, a.ai_provider, a.ai_model,
                a.source_preview, a.summary_text, a.suggested_reply, a.final_reply,
                a.summary_wa_msg_id, a.status, a.approved_via, a.error_message,
                a.created_at, a.resolved_at
            FROM approval_items a
            INNER JOIN contacts c ON c.id = a.contact_id
            WHERE (?1 IS NULL OR a.status = ?1)
              AND (?2 IS NULL OR c.display_name LIKE ?2 OR c.phone_e164 LIKE ?2 OR a.short_code LIKE ?2)
            ORDER BY a.created_at DESC, a.id DESC
            LIMIT ?3 OFFSET ?4
            "#,
        )
        .bind(status_opt)
        .bind(search_opt.as_deref())
        .bind(v.limit())
        .bind(v.offset())
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse::new(items, v, total.0))
    }

    /// Atomic lock preventing double-send when Desktop UI and WhatsApp quick-reply race.
    pub async fn try_acquire_sending_lock(
        &self,
        id: i64,
        final_reply: Option<&str>,
        approved_via: &str,
    ) -> Result<bool, AppError> {
        let res = sqlx::query(
            r#"
            UPDATE approval_items
            SET status = 'SENDING',
                final_reply = COALESCE(?2, suggested_reply),
                approved_via = ?3,
                error_message = NULL
            WHERE id = ?1 AND status = 'PENDING'
            "#,
        )
        .bind(id)
        .bind(final_reply)
        .bind(approved_via)
        .execute(&self.pool)
        .await?;

        Ok(res.rows_affected() == 1)
    }

    pub async fn try_retry_failed_lock(&self, id: i64) -> Result<bool, AppError> {
        let res = sqlx::query(
            r#"
            UPDATE approval_items
            SET status = 'SENDING',
                error_message = NULL
            WHERE id = ?1 AND status = 'FAILED'
            "#,
        )
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected() == 1)
    }

    pub async fn mark_sent(&self, id: i64) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        sqlx::query("UPDATE approval_items SET status = 'SENT', resolved_at = ?2 WHERE id = ?1")
            .bind(id)
            .bind(now)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn mark_failed(&self, id: i64, error_message: &str) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE approval_items SET status = 'FAILED', error_message = ?2 WHERE id = ?1",
        )
        .bind(id)
        .bind(error_message)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn mark_rejected(&self, id: i64, via: &str) -> Result<bool, AppError> {
        let now = Utc::now().timestamp();
        let res = sqlx::query(
            r#"
            UPDATE approval_items
            SET status = 'REJECTED', approved_via = ?2, resolved_at = ?3
            WHERE id = ?1 AND status IN ('PENDING', 'FAILED')
            "#,
        )
        .bind(id)
        .bind(via)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected() == 1)
    }

    pub async fn update_draft_reply(&self, id: i64, new_reply: &str) -> Result<bool, AppError> {
        let res = sqlx::query(
            r#"
            UPDATE approval_items
            SET suggested_reply = ?2
            WHERE id = ?1 AND status = 'PENDING'
            "#,
        )
        .bind(id)
        .bind(new_reply)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected() == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::{init_db_pool, ContactRepo};

    async fn setup_repo_with_contact() -> (SqlitePool, ContactRepo, ApprovalRepo, i64) {
        let pool = init_db_pool("sqlite::memory:").await.unwrap();
        let contact_repo = ContactRepo::new(pool.clone());
        let approval_repo = ApprovalRepo::new(pool.clone());
        let contact = contact_repo
            .upsert_contact("201012345678@s.whatsapp.net", "+201012345678", "أحمد", false, 1000)
            .await
            .unwrap();
        (pool, contact_repo, approval_repo, contact.id)
    }

    #[tokio::test]
    async fn test_atomic_sending_lock_prevents_double_approval() {
        let (_pool, _cr, repo, contact_id) = setup_repo_with_contact().await;
        let id = repo
            .create_pending(NewApproval {
                short_code: "#A101",
                contact_id,
                prompt_id: Some(1),
                ai_provider: "gemini",
                ai_model: "gemini-2.5-flash",
                source_message_ids_json: "[1]",
                source_preview: "بكام؟",
                summary_text: "استفسار عن السعر",
                suggested_reply: "أهلاً بك!",
            })
            .await
            .unwrap();

        let (r1, r2) = tokio::join!(
            repo.try_acquire_sending_lock(id, Some("رد 1"), "DESKTOP_UI"),
            repo.try_acquire_sending_lock(id, Some("رد 2"), "WHATSAPP_CMD")
        );

        let winners = [r1.unwrap(), r2.unwrap()].into_iter().filter(|&x| x).count();
        assert_eq!(winners, 1, "exactly one caller must acquire the sending lock");
    }

    #[tokio::test]
    async fn test_approval_pagination_returns_exact_slice_and_totals() {
        let (_pool, _cr, repo, contact_id) = setup_repo_with_contact().await;
        for i in 1..=15 {
            let code = format!("#P{i:03}");
            repo.create_pending(NewApproval {
                short_code: &code,
                contact_id,
                prompt_id: Some(1),
                ai_provider: "gemini",
                ai_model: "gemini-2.5-flash",
                source_message_ids_json: "[]",
                source_preview: "msg",
                summary_text: "sum",
                suggested_reply: "rep",
            })
            .await
            .unwrap();
        }

        let page2 = repo
            .list_paginated(PageRequest { page: 2, page_size: 5 }, Some("PENDING"), None)
            .await
            .unwrap();
        assert_eq!(page2.items.len(), 5);
        assert_eq!(page2.total_items, 15);
        assert_eq!(page2.total_pages, 3);
    }

    #[tokio::test]
    async fn test_find_by_summary_wa_msg_id() {
        let (_pool, _cr, repo, contact_id) = setup_repo_with_contact().await;
        let id = repo
            .create_pending(NewApproval {
                short_code: "#A200",
                contact_id,
                prompt_id: Some(1),
                ai_provider: "openai",
                ai_model: "gpt-4o-mini",
                source_message_ids_json: "[]",
                source_preview: "السلام عليكم",
                summary_text: "تحية",
                suggested_reply: "وعليكم السلام",
            })
            .await
            .unwrap();

        repo.set_summary_wa_msg_id(id, "3EB0SUMMARY99").await.unwrap();
        let found = repo
            .find_by_summary_wa_msg_id("3EB0SUMMARY99")
            .await
            .unwrap()
            .expect("must locate approval by summary message ID");
        assert_eq!(found.short_code, "#A200");
        assert_eq!(found.contact_jid, "201012345678@s.whatsapp.net");
    }
}
