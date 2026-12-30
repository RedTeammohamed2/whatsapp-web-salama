use crate::models::{AppError, SavePromptRequest, SystemPrompt};
use chrono::Utc;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct PromptRepo {
    pool: SqlitePool,
}

impl PromptRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_all(&self) -> Result<Vec<SystemPrompt>, AppError> {
        let rows = sqlx::query_as::<_, SystemPrompt>(
            r#"
            SELECT id, title, category, prompt_body, tone, is_default, is_active, created_at, updated_at
            FROM system_prompts
            ORDER BY is_default DESC, updated_at DESC, id DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<SystemPrompt>, AppError> {
        let row = sqlx::query_as::<_, SystemPrompt>(
            r#"
            SELECT id, title, category, prompt_body, tone, is_default, is_active, created_at, updated_at
            FROM system_prompts
            WHERE id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Resolves a contact's custom override prompt if active, otherwise the default active prompt.
    pub async fn get_effective_prompt(&self, contact_id: i64) -> Result<Option<SystemPrompt>, AppError> {
        let row = sqlx::query_as::<_, SystemPrompt>(
            r#"
            SELECT p.id, p.title, p.category, p.prompt_body, p.tone, p.is_default, p.is_active, p.created_at, p.updated_at
            FROM contacts c
            INNER JOIN system_prompts p ON p.id = c.custom_prompt_id
            WHERE c.id = ?1 AND p.is_active = 1
            "#,
        )
        .bind(contact_id)
        .fetch_optional(&self.pool)
        .await?;

        if row.is_some() {
            return Ok(row);
        }

        let default_row = sqlx::query_as::<_, SystemPrompt>(
            r#"
            SELECT id, title, category, prompt_body, tone, is_default, is_active, created_at, updated_at
            FROM system_prompts
            WHERE is_active = 1
            ORDER BY is_default DESC, updated_at DESC
            LIMIT 1
            "#,
        )
        .fetch_optional(&self.pool)
        .await?;
        Ok(default_row)
    }

    pub async fn upsert(&self, req: &SavePromptRequest) -> Result<SystemPrompt, AppError> {
        let now = Utc::now().timestamp();
        let mut tx = self.pool.begin().await?;

        if req.is_default {
            sqlx::query("UPDATE system_prompts SET is_default = 0")
                .execute(&mut *tx)
                .await?;
        }

        let id = if let Some(existing_id) = req.id {
            sqlx::query(
                r#"
                UPDATE system_prompts
                SET title = ?2, category = ?3, prompt_body = ?4, tone = ?5,
                    is_default = CASE WHEN ?6 = 1 THEN 1 ELSE is_default END,
                    is_active = ?7, updated_at = ?8
                WHERE id = ?1
                "#,
            )
            .bind(existing_id)
            .bind(req.title.trim())
            .bind(req.category.trim())
            .bind(req.prompt_body.trim())
            .bind(req.tone.trim())
            .bind(if req.is_default { 1_i64 } else { 0_i64 })
            .bind(if req.is_active { 1_i64 } else { 0_i64 })
            .bind(now)
            .execute(&mut *tx)
            .await?;
            existing_id
        } else {
            let res = sqlx::query(
                r#"
                INSERT INTO system_prompts (title, category, prompt_body, tone, is_default, is_active, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                "#,
            )
            .bind(req.title.trim())
            .bind(req.category.trim())
            .bind(req.prompt_body.trim())
            .bind(req.tone.trim())
            .bind(if req.is_default { 1_i64 } else { 0_i64 })
            .bind(if req.is_active { 1_i64 } else { 0_i64 })
            .bind(now)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            res.last_insert_rowid()
        };

        tx.commit().await?;

        self.find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("system_prompt".to_string()))
    }

    pub async fn set_default(&self, id: i64) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        let mut tx = self.pool.begin().await?;
        sqlx::query("UPDATE system_prompts SET is_default = 0")
            .execute(&mut *tx)
            .await?;
        let res = sqlx::query(
            "UPDATE system_prompts SET is_default = 1, is_active = 1, updated_at = ?2 WHERE id = ?1",
        )
        .bind(id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        if res.rows_affected() == 0 {
            return Err(AppError::NotFound("system_prompt".to_string()));
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        let res = sqlx::query("DELETE FROM system_prompts WHERE id = ?1 AND is_default = 0")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if res.rows_affected() == 0 {
            return Err(AppError::Conflict(
                "لا يمكن حذف القالب الافتراضي أو أن القالب غير موجود".to_string(),
            ));
        }
        Ok(())
    }
}
