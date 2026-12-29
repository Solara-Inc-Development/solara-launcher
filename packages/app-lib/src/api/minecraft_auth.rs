//! Authentication flow interface

use anyhow::Context;
use reqwest::StatusCode;

use crate::State;
use crate::state::{Credentials, MinecraftLoginFlow};
use crate::util::fetch::INSECURE_REQWEST_CLIENT;

#[tracing::instrument]
pub async fn check_reachable() -> crate::Result<()> {
    let resp = INSECURE_REQWEST_CLIENT
        .get("https://sessionserver.mojang.com/session/minecraft/hasJoined")
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await?;
    if resp.status() == StatusCode::NO_CONTENT {
        return Ok(());
    }
    resp.error_for_status()?;
    Ok(())
}

#[tracing::instrument]
pub async fn begin_login() -> crate::Result<MinecraftLoginFlow> {
    let state = State::get().await?;

    crate::state::login_begin(&state.pool).await
}

#[tracing::instrument]
pub async fn finish_login(
    code: &str,
    flow: MinecraftLoginFlow,
) -> crate::Result<Credentials> {
    let state = State::get().await?;

    let credentials =
        crate::state::login_finish(code, flow, &state.pool).await?;

    if let Err(error) =
        crate::onboarding_checklist::mark_logged_into_minecraft().await
    {
        tracing::warn!(
            "Failed to mark Minecraft login in onboarding checklist: {error}"
        );
    }

    Ok(credentials)
}

pub async fn login_loopback<F>(open_url: F) -> crate::Result<Credentials>
where
    F: FnOnce(&str),
{
    login_loopback_with_progress(open_url, |_, _| {}).await
}

pub async fn login_loopback_with_progress<F, P>(
    open_url: F,
    on_stage: P,
) -> crate::Result<Credentials>
where
    F: FnOnce(&str),
    P: FnMut(&'static str, &'static str),
{
    let state = State::get().await?;
    let credentials = crate::state::login_with_loopback_progress(
        open_url,
        on_stage,
        &state.pool,
    )
    .await?;

    if let Err(error) =
        crate::onboarding_checklist::mark_logged_into_minecraft().await
    {
        tracing::warn!(
            "Failed to mark Minecraft login in onboarding checklist: {error}"
        );
    }

    Ok(credentials)
}

pub async fn cancel_login() -> bool {
    crate::state::cancel_active_login().await
}

#[tracing::instrument]
pub async fn get_default_user() -> crate::Result<Option<uuid::Uuid>> {
    let state = State::get().await?;
    // Read active user directly from local DB without blocking on network token refresh.
    let user = Credentials::get_active(&state.pool).await?;
    Ok(user.map(|user| user.offline_profile.id))
}

#[tracing::instrument]
pub async fn set_default_user(user: uuid::Uuid) -> crate::Result<()> {
    let state = State::get().await?;
    let users = Credentials::get_all(&state.pool).await?;
    let (_, mut user) = users
        .remove(&user)
        .context(format!("tried to get nonexistent user with ID {user}"))?;

    user.active = true;
    user.upsert(&state.pool).await?;

    Ok(())
}

/// Remove a user account from the database
#[tracing::instrument]
pub async fn remove_user(uuid: uuid::Uuid) -> crate::Result<()> {
    let state = State::get().await?;

    let users = Credentials::get_all(&state.pool).await?;

    if let Some((uuid, user)) = users.remove(&uuid) {
        Credentials::remove(uuid, &state.pool).await?;

        if user.active
            && let Some((_, mut user)) = users.into_iter().next()
        {
            user.active = true;
            user.upsert(&state.pool).await?;
        }
    }

    Ok(())
}

/// Get a copy of the list of all user credentials
#[tracing::instrument]
pub async fn users() -> crate::Result<Vec<Credentials>> {
    let state = State::get().await?;
    let users = Credentials::get_all(&state.pool).await?;
    Ok(users.into_iter().map(|x| x.1).collect())
}

/// Used only within the desktop process. Never expose a session as an IPC result.
pub async fn native_session() -> anyhow::Result<(
    String,
    String,
    String,
    std::path::PathBuf,
    std::path::PathBuf,
)> {
    let state = State::get().await?;
    let account = Credentials::get_default_credential(&state.pool)
        .await?
        .context("No active account")?;
    let profile = account
        .verify_native_profile()
        .await
        .context("Online profile required")?;
    Ok((
        profile.name,
        profile.id.to_string(),
        account.access_token,
        state.directories.assets_dir(),
        state.directories.version_dir("26.4.1").join("26.4.1.jar"),
    ))
}
