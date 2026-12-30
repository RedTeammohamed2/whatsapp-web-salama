use crate::models::{AppError, WaConnectionStatus};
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
