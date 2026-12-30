use crate::models::{AppError, AuditLogEntry, LogLevel, PageRequest, PaginatedResponse};
use chrono::Utc;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AuditLogRepo {
    pool: SqlitePool,
}

impl AuditLogRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert(
        &self,
        level: LogLevel,
        module: &str,
        message: &str,
        metadata_json: Option<&str>,
    ) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        sqlx::query(
            r#"
            INSERT INTO audit_logs (level, module, message, metadata_json, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5)
            "#,
        )
        .bind(level.as_str())
        .bind(module)
        .bind(message)
        .bind(metadata_json)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn list_paginated(
        &self,
        page_req: PageRequest,
        level: Option<&str>,
    ) -> Result<PaginatedResponse<AuditLogEntry>, AppError> {
        let v = page_req.validated();
        let level_opt = level.map(str::trim).filter(|s| !s.is_empty());

        let total: (i64,) = sqlx::query_as(
            r#"
            SELECT COUNT(*) FROM audit_logs
            WHERE (?1 IS NULL OR level = ?1)
            "#,
        )
        .bind(level_opt)
        .fetch_one(&self.pool)
        .await?;

        let items = sqlx::query_as::<_, AuditLogEntry>(
            r#"
            SELECT id, level, module, message, metadata_json, created_at
            FROM audit_logs
            WHERE (?1 IS NULL OR level = ?1)
            ORDER BY created_at DESC, id DESC
            LIMIT ?2 OFFSET ?3
            "#,
        )
        .bind(level_opt)
        .bind(v.limit())
        .bind(v.offset())
        .fetch_all(&self.pool)
        .await?;

        Ok(PaginatedResponse::new(items, v, total.0))
    }
}
