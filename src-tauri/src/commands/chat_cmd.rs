use crate::models::{
    AppError, ChatMessage, ContactSummary, FilterMode, PageRequest, PaginatedResponse,
};
use crate::services::OutboundRateLimiter;
use crate::AppState;
use chrono::Utc;
use std::str::FromStr;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub async fn list_chats(
    state: State<'_, AppState>,
    page_req: PageRequest,
    search: Option<String>,
    only_pending: bool,
) -> Result<PaginatedResponse<ContactSummary>, AppError> {
    state
        .approval_service
        .contacts
        .list_paginated(page_req, search.as_deref(), only_pending)
        .await
}

#[tauri::command]
pub async fn get_contact(
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<Option<ContactSummary>, AppError> {
    state
        .approval_service
        .contacts
        .get_summary_by_id(contact_id)
        .await
}

#[tauri::command]
pub async fn list_chat_messages(
    state: State<'_, AppState>,
    contact_id: i64,
    page_req: PageRequest,
) -> Result<PaginatedResponse<ChatMessage>, AppError> {
    state
        .approval_service
        .messages
        .list_paginated_for_contact(contact_id, page_req)
        .await
}

#[tauri::command]
pub async fn send_manual_message(
    app: AppHandle,
    state: State<'_, AppState>,
    contact_id: i64,
    text: String,
) -> Result<ChatMessage, AppError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("لا يمكن إرسال رسالة فارغة".to_string()));
    }
    let contact = state
        .approval_service
        .contacts
        .find_by_id(contact_id)
        .await?
        .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

    state.approval_service.rate_limiter.acquire_slot().await;
    let _ = state.sidecar.send_typing(&contact.jid, "composing").await;
    tokio::time::sleep(OutboundRateLimiter::random_typing_delay()).await;

    let wa_msg_id = state.sidecar.send_message(&contact.jid, trimmed, None).await?;
    let now = Utc::now().timestamp();
    let msg_id = state
        .approval_service
        .messages
        .insert_message(&wa_msg_id, contact.id, "OUT", trimmed, None, now)
        .await?
        .unwrap_or(0);
    let _ = state
        .approval_service
        .contacts
        .touch_last_message(contact.id, now)
        .await;

    let msg = ChatMessage {
        id: msg_id,
        wa_message_id: wa_msg_id,
        contact_id: contact.id,
        direction: "OUT".to_string(),
        body: trimmed.to_string(),
        batch_id: None,
        timestamp: now,
    };
    let _ = app.emit("message:received", &msg);
    Ok(msg)
}

#[tauri::command]
pub async fn update_contact_filter(
    state: State<'_, AppState>,
    contact_id: i64,
    filter_mode: String,
    custom_prompt_id: Option<i64>,
) -> Result<(), AppError> {
    let parsed = FilterMode::from_str(&filter_mode)
        .map_err(|_| AppError::Validation("وضع الفلترة غير صالح".to_string()))?;
    state
        .approval_service
        .contacts
        .update_filter_mode(contact_id, parsed.as_str(), custom_prompt_id)
        .await
}
