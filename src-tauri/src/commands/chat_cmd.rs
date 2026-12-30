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
    only_with_messages: Option<bool>,
) -> Result<PaginatedResponse<ContactSummary>, AppError> {
    state
        .approval_service
        .contacts
        .list_paginated(
            page_req,
            search.as_deref(),
            only_pending,
            only_with_messages.unwrap_or(false),
        )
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

/// Fetches live WhatsApp avatar, About/Bio (or group topic), and subscribes to presence updates.
#[tauri::command]
pub async fn fetch_contact_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<ContactSummary, AppError> {
    let contact = state
        .approval_service
        .contacts
        .find_by_id(contact_id)
        .await?
        .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

    if let Ok(profile) = state.sidecar.get_contact_profile(&contact.jid).await {
        let _ = state
            .approval_service
            .contacts
            .update_profile(
                contact.id,
                &profile.display_name,
                &profile.avatar_url,
                &profile.about,
            )
            .await;
    }

    let summary = state
        .approval_service
        .contacts
        .get_summary_by_id(contact.id)
        .await?
        .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

    let _ = app.emit("contact:profile_updated", &summary);
    Ok(summary)
}

/// Automatically hydrates WhatsApp profile picture URLs for visible sidebar contacts,
/// skipping any contact already cached in SQLite or already checked this session.
#[tauri::command]
pub async fn hydrate_contact_avatars(
    app: AppHandle,
    state: State<'_, AppState>,
    contact_ids: Vec<i64>,
) -> Result<usize, AppError> {
    if contact_ids.is_empty() {
        return Ok(0);
    }

    let mut targets: Vec<(i64, String)> = Vec::new();
    {
        let mut checked = state.avatar_checked.lock().await;
        for id in contact_ids.into_iter().take(20) {
            if checked.contains(&id) {
                continue;
            }
            if let Ok(Some(c)) = state.approval_service.contacts.find_by_id(id).await {
                checked.insert(id);
                if c.avatar_url.trim().is_empty() {
                    targets.push((c.id, c.jid));
                }
            }
        }
    }

    if targets.is_empty() {
        return Ok(0);
    }

    let jids: Vec<String> = targets.iter().map(|(_, j)| j.clone()).collect();
    let Ok(avatars) = state.sidecar.fetch_avatars(&jids).await else {
        return Ok(0);
    };

    let pairs: Vec<(i64, String)> = targets
        .into_iter()
        .filter_map(|(id, jid)| avatars.get(&jid).cloned().map(|url| (id, url)))
        .collect();

    if pairs.is_empty() {
        return Ok(0);
    }

    let updated = state
        .approval_service
        .contacts
        .update_avatars_batch(&pairs)
        .await?;
    if updated > 0 {
        let _ = app.emit("contact:profile_updated", updated);
    }
    Ok(updated)
}

/// Marks a chat as read locally and sends WhatsApp read receipts for recent incoming messages.
#[tauri::command]
pub async fn mark_chat_read(
    app: AppHandle,
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<(), AppError> {
    let Some(contact) = state
        .approval_service
        .contacts
        .find_by_id(contact_id)
        .await?
    else {
        return Ok(());
    };

    state
        .approval_service
        .contacts
        .clear_unread(contact.id)
        .await?;

    let incoming_ids = state
        .approval_service
        .messages
        .recent_incoming_wa_ids(contact.id, 15)
        .await?;
    if !incoming_ids.is_empty() {
        let _ = state.sidecar.mark_read(&contact.jid, &incoming_ids).await;
    }

    let _ = app.emit("chats:synced", 0);
    Ok(())
}

/// Requests older messages for a chat from the user's primary WhatsApp phone (On-Demand History Sync).
#[tauri::command]
pub async fn request_older_messages(
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<(), AppError> {
    let contact = state
        .approval_service
        .contacts
        .find_by_id(contact_id)
        .await?
        .ok_or_else(|| AppError::NotFound("contact".to_string()))?;

    let oldest = state
        .approval_service
        .messages
        .oldest_message_for_contact(contact.id)
        .await?;

    let (oldest_id, from_me, ts) = match oldest {
        Some(m) => (m.wa_message_id, m.direction == "OUT", m.timestamp),
        None => (String::new(), false, Utc::now().timestamp()),
    };

    state
        .sidecar
        .request_chat_history(&contact.jid, &oldest_id, from_me, ts, 50)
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
    quoted_msg_id: Option<String>,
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

    let cleaned_quote = quoted_msg_id
        .map(|q| q.trim().to_string())
        .filter(|q| !q.is_empty());

    state.approval_service.rate_limiter.acquire_slot().await;
    let _ = state.sidecar.send_typing(&contact.jid, "composing").await;
    tokio::time::sleep(OutboundRateLimiter::random_typing_delay()).await;

    let wa_msg_id = state
        .sidecar
        .send_message(&contact.jid, trimmed, cleaned_quote.as_deref())
        .await?;
    let now = Utc::now().timestamp();
    let msg_id = state
        .approval_service
        .messages
        .insert_rich_message(
            &wa_msg_id,
            contact.id,
            "OUT",
            trimmed,
            "text",
            cleaned_quote.as_deref(),
            "SENT",
            None,
            now,
        )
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
        media_type: "text".to_string(),
        quoted_msg_id: cleaned_quote,
        receipt_status: "SENT".to_string(),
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
