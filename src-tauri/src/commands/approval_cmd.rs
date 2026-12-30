use crate::models::{AppError, ApprovalItemView, ApprovedVia, PageRequest, PaginatedResponse};
use crate::AppState;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn list_approvals(
    state: State<'_, AppState>,
    page_req: PageRequest,
    status: Option<String>,
    search: Option<String>,
) -> Result<PaginatedResponse<ApprovalItemView>, AppError> {
    state
        .approval_service
        .approvals
        .list_paginated(page_req, status.as_deref(), search.as_deref())
        .await
}

#[tauri::command]
pub async fn list_contact_approvals(
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<Vec<ApprovalItemView>, AppError> {
    state
        .approval_service
        .approvals
        .list_for_contact(contact_id, 10)
        .await
}

#[tauri::command]
pub async fn approve_item(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    edited_reply: Option<String>,
) -> Result<ApprovalItemView, AppError> {
    state
        .approval_service
        .approve_and_send(&app, id, edited_reply, ApprovedVia::DesktopUi)
        .await
}

#[tauri::command]
pub async fn reject_item(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> Result<ApprovalItemView, AppError> {
    state
        .approval_service
        .reject(&app, id, ApprovedVia::DesktopUi)
        .await
}

#[tauri::command]
pub async fn clarify_item(state: State<'_, AppState>, id: i64) -> Result<String, AppError> {
    state.approval_service.clarify_item(id).await
}

#[tauri::command]
pub async fn regenerate_draft(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    instruction: Option<String>,
) -> Result<ApprovalItemView, AppError> {
    state
        .approval_service
        .regenerate_draft(&app, id, instruction)
        .await
}

#[tauri::command]
pub async fn retry_failed_item(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> Result<ApprovalItemView, AppError> {
    state.approval_service.retry_failed(&app, id).await
}

#[tauri::command]
pub async fn summarize_chat_now(
    app: AppHandle,
    state: State<'_, AppState>,
    contact_id: i64,
) -> Result<ApprovalItemView, AppError> {
    state
        .approval_service
        .summarize_contact_now(&app, contact_id)
        .await
}
