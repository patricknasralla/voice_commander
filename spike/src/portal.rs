use std::pin::Pin;

use anyhow::Result;
use ashpd::desktop::{
    CreateSessionOptions, Session,
    global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut},
};
use futures_util::{Stream, StreamExt, stream};

pub enum Key {
    Press,
    Release,
}

/// Binds one push-to-talk shortcut and yields its press/release events.
/// The returned portal and session must stay alive for events to keep flowing.
pub async fn listen(
    trigger: &str,
) -> Result<(GlobalShortcuts, Session<GlobalShortcuts>, Pin<Box<dyn Stream<Item = Key> + Send>>)> {
    // Unsandboxed apps must claim an app id first, or the portal answers NotAllowed.
    ashpd::register_host_app("ai.visibyl.VoiceCommand".try_into()?).await?;
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session(CreateSessionOptions::default()).await?;
    let shortcut = NewShortcut::new("push-to-talk", "Push to talk").preferred_trigger(trigger);
    let bound = portal
        .bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default())
        .await?
        .response()?;
    for s in bound.shortcuts() {
        eprintln!("bound {} -> {:?}", s.id(), s.trigger_description());
    }
    let presses = portal.receive_activated().await?.map(|_| Key::Press);
    let releases = portal.receive_deactivated().await?.map(|_| Key::Release);
    Ok((portal, session, Box::pin(stream::select(presses, releases))))
}
