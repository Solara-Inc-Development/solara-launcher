use crate::api::Result;
use serde::Serialize;
use tauri::plugin::TauriPlugin;
use tauri::{Emitter, Runtime};
use tauri_plugin_opener::OpenerExt;
use theseus::prelude::*;

#[derive(Clone, Serialize)]
struct AuthStatusEvent {
    stage: &'static str,
    message: &'static str,
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::<R>::new("auth")
        .invoke_handler(tauri::generate_handler![
            check_reachable,
            login,
            cancel_login,
            remove_user,
            get_default_user,
            set_default_user,
            get_users,
        ])
        .build()
}

/// Checks if the authentication servers are reachable.
#[tauri::command]
pub async fn check_reachable() -> Result<()> {
    minecraft_auth::check_reachable().await?;
    Ok(())
}

/// Authenticate a user with Solara's Microsoft OAuth 2.0 PKCE loopback flow.
#[tauri::command]
pub async fn login<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<Option<Credentials>> {
    Box::pin(async move {
        let open_handle = app.clone();
        let status_handle = app.clone();
        let credentials = minecraft_auth::login_loopback_with_progress(
            |url| {
                let _ = open_handle.opener().open_url(url, None::<&str>);
            },
            |stage, message| {
                let _ = status_handle
                    .emit("solara-auth-status", AuthStatusEvent { stage, message });
            },
        )
        .await?;
        Ok(Some(credentials))
    })
    .await
}

/// Cancel an in-progress Microsoft sign-in flow immediately.
#[tauri::command]
pub async fn cancel_login() -> Result<bool> {
    Ok(minecraft_auth::cancel_login().await)
}

#[tauri::command]
pub async fn remove_user(user: uuid::Uuid) -> Result<()> {
    Ok(minecraft_auth::remove_user(user).await?)
}

#[tauri::command]
pub async fn get_default_user() -> Result<Option<uuid::Uuid>> {
    Ok(minecraft_auth::get_default_user().await?)
}

#[tauri::command]
pub async fn set_default_user(user: uuid::Uuid) -> Result<()> {
    Ok(minecraft_auth::set_default_user(user).await?)
}

/// Get a copy of the list of all user credentials (tokens redacted over IPC).
#[tauri::command]
pub async fn get_users() -> Result<Vec<Credentials>> {
    Ok(minecraft_auth::users().await?)
}
