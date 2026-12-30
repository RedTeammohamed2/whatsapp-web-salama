use crate::models::{AiProviderKind, ApiKeyStatus, AppError, AppSettings};
use crate::utils::normalize_e164;
use crate::AppState;
use std::str::FromStr;
use tauri::State;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, AppError> {
    state.approval_service.settings.get_all().await
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    mut settings: AppSettings,
) -> Result<AppSettings, AppError> {
    AiProviderKind::from_str(&settings.ai_provider)
        .map_err(|_| AppError::Validation("مزوّد الذكاء الاصطناعي غير صالح".to_string()))?;

    if !settings.target_summary_phone.trim().is_empty() {
        settings.target_summary_phone = normalize_e164(&settings.target_summary_phone)?;
    } else {
        settings.target_summary_phone.clear();
    }

    settings.debounce_window_secs = settings.debounce_window_secs.clamp(3, 60);
    if settings.theme != "light" && settings.theme != "dark" {
        settings.theme = "dark".to_string();
    }

    state.approval_service.settings.save_all(&settings).await?;
    Ok(settings)
}

#[tauri::command]
pub async fn save_ai_api_key(
    state: State<'_, AppState>,
    provider: String,
    api_key: String,
) -> Result<ApiKeyStatus, AppError> {
    let kind = AiProviderKind::from_str(&provider)
        .map_err(|_| AppError::Validation("مزوّد الذكاء الاصطناعي غير صالح".to_string()))?;
    state.secrets.set_api_key(kind, &api_key)?;
    Ok(state.secrets.get_status(kind))
}

#[tauri::command]
pub async fn delete_ai_api_key(
    state: State<'_, AppState>,
    provider: String,
) -> Result<ApiKeyStatus, AppError> {
    let kind = AiProviderKind::from_str(&provider)
        .map_err(|_| AppError::Validation("مزوّد الذكاء الاصطناعي غير صالح".to_string()))?;
    state.secrets.delete_api_key(kind)?;
    Ok(state.secrets.get_status(kind))
}

#[tauri::command]
pub async fn get_ai_api_key_status(state: State<'_, AppState>) -> Result<Vec<ApiKeyStatus>, AppError> {
    Ok(vec![
        state.secrets.get_status(AiProviderKind::Gemini),
        state.secrets.get_status(AiProviderKind::Openai),
        state.secrets.get_status(AiProviderKind::Deepseek),
    ])
}
