use crate::models::{AppError, AppSettings};
use chrono::Utc;
use sqlx::SqlitePool;
use std::collections::HashMap;

#[derive(Clone)]
pub struct SettingsRepo {
    pool: SqlitePool,
}

impl SettingsRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<AppSettings, AppError> {
        let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM app_settings")
            .fetch_all(&self.pool)
            .await?;
        let map: HashMap<String, String> = rows.into_iter().collect();
        let d = AppSettings::default();

        Ok(AppSettings {
            ai_provider: map.get("ai_provider").cloned().unwrap_or(d.ai_provider),
            gemini_model: map.get("gemini_model").cloned().unwrap_or(d.gemini_model),
            openai_model: map.get("openai_model").cloned().unwrap_or(d.openai_model),
            deepseek_model: map.get("deepseek_model").cloned().unwrap_or(d.deepseek_model),
            target_summary_phone: map
                .get("target_summary_phone")
                .cloned()
                .unwrap_or(d.target_summary_phone),
            debounce_window_secs: map
                .get("debounce_window_secs")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(d.debounce_window_secs)
                .clamp(3, 60),
            ignore_groups: map
                .get("ignore_groups")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(d.ignore_groups),
            filter_policy: map.get("filter_policy").cloned().unwrap_or(d.filter_policy),
            confirm_before_send: map
                .get("confirm_before_send")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(d.confirm_before_send),
            theme: map.get("theme").cloned().unwrap_or(d.theme),
        })
    }

    pub async fn set_key(&self, key: &str, value: &str) -> Result<(), AppError> {
        let now = Utc::now().timestamp();
        sqlx::query(
            r#"
            INSERT INTO app_settings (key, value, updated_at)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
            "#,
        )
        .bind(key)
        .bind(value)
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn save_all(&self, s: &AppSettings) -> Result<(), AppError> {
        let pairs = [
            ("ai_provider", s.ai_provider.as_str()),
            ("gemini_model", s.gemini_model.as_str()),
            ("openai_model", s.openai_model.as_str()),
            ("deepseek_model", s.deepseek_model.as_str()),
            ("target_summary_phone", s.target_summary_phone.as_str()),
            ("filter_policy", s.filter_policy.as_str()),
            ("theme", s.theme.as_str()),
        ];
        let mut tx = self.pool.begin().await?;
        let now = Utc::now().timestamp();
        for (k, v) in pairs {
            sqlx::query(
                r#"
                INSERT INTO app_settings (key, value, updated_at)
                VALUES (?1, ?2, ?3)
                ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
                "#,
            )
            .bind(k)
            .bind(v)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        for (k, v) in [
            ("debounce_window_secs", s.debounce_window_secs.clamp(3, 60).to_string()),
            ("ignore_groups", s.ignore_groups.to_string()),
            ("confirm_before_send", s.confirm_before_send.to_string()),
        ] {
            sqlx::query(
                r#"
                INSERT INTO app_settings (key, value, updated_at)
                VALUES (?1, ?2, ?3)
                ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at
                "#,
            )
            .bind(k)
            .bind(v)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}
