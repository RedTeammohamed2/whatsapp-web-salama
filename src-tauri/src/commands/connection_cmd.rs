use crate::models::{AppError, WaConnectionStatus, WaSyncStatus};
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn wa_connect(state: State<'_, AppState>) -> Result<(), AppError> {
    state.sidecar.connect().await
}

#[tauri::command]
pub async fn wa_disconnect(state: State<'_, AppState>) -> Result<(), AppError> {
    state.sidecar.disconnect().await
}

#[tauri::command]
pub async fn wa_logout(state: State<'_, AppState>) -> Result<(), AppError> {
    state.sidecar.logout().await
}

#[tauri::command]
pub async fn wa_get_status(state: State<'_, AppState>) -> Result<WaConnectionStatus, AppError> {
    Ok(state.sidecar.get_status().await)
}

#[tauri::command]
pub async fn wa_get_sync_status(state: State<'_, AppState>) -> Result<WaSyncStatus, AppError> {
    Ok(state.sidecar.get_sync_status().await)
}

#[tauri::command]
pub async fn wa_sync_now(state: State<'_, AppState>) -> Result<i64, AppError> {
    state.sidecar.sync_contacts().await
}
