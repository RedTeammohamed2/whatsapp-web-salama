use crate::models::{AppError, AuditLogEntry, PageRequest, PaginatedResponse};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn list_audit_logs(
    state: State<'_, AppState>,
    page_req: PageRequest,
    level: Option<String>,
) -> Result<PaginatedResponse<AuditLogEntry>, AppError> {
    state
        .approval_service
        .logs
        .list_paginated(page_req, level.as_deref())
        .await
}
