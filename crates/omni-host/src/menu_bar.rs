//! What the menu bar panel shows and does: devices with their levels, the mixer, and
//! the buttons the user put there.

use base64::Engine;
use omni_audio::{AudioController, AudioError};
use omni_core::{ActionOutcome, AudioDirection, Config, Control, ControlKind, MenuBarState};

use crate::dispatch::Origin;
use crate::feedback::AudioSnapshot;
use crate::{Host, Result};

/// A control with the ids of its profile and page.
fn find_control<'a>(config: &'a Config, id: &str) -> Option<(&'a str, &'a str, &'a Control)> {
    config.profiles.iter().find_map(|profile| {
        profile.pages.iter().find_map(|page| {
            let control = page.controls.iter().find(|c| c.id == id)?;
            Some((profile.id.as_str(), page.id.as_str(), control))
        })
    })
}

impl Host {
    pub async fn menu_bar(&self) -> Result<MenuBarState> {
        let audio = self.audio.clone();
        let (speakers, microphones, mixer) = tokio::task::spawn_blocking(move || {
            let devices = |direction| audio.device_levels(direction).unwrap_or_default();
            (devices(AudioDirection::Output), devices(AudioDirection::Input), audio.mixer())
        })
        .await?;
        let config = self.config();
        // The feedback loop only reads audio while a deck needs it: use what was just read.
        let snapshot = AudioSnapshot {
            master: mixer.master,
            mic: mixer.mic,
            apps: mixer.apps.clone(),
            devices: mixer.devices.clone(),
        };
        let states = self.state_context(&config).with_audio(snapshot);
        let buttons = config
            .settings
            .menu_bar
            .buttons
            .iter()
            .filter_map(|id| find_control(&config, id))
            .map(|(profile, page, control)| states.state_for(control, profile, page))
            .collect();
        Ok(MenuBarState { speakers, microphones, mixer, buttons })
    }

    /// Runs a button like its keyboard shortcut would: page changes move the devices on its layout.
    pub async fn press_button(&self, id: &str) -> Result<ActionOutcome> {
        let found = {
            let config = self.config();
            find_control(&config, id).and_then(|(profile, _, control)| match &control.kind {
                ControlKind::Button { action: Some(action) } => Some((profile.to_string(), action.clone())),
                _ => None,
            })
        };
        let (profile_id, action) = found.ok_or_else(|| anyhow::anyhow!("this button no longer exists"))?;
        let outcome = self.run_control(Origin::Hotkey { profile_id: &profile_id }, id, &action).await;
        self.feedback.notify_one();
        outcome
    }

    pub async fn set_default_device(&self, direction: AudioDirection, id: String) -> Result<()> {
        self.change_audio(move |audio| audio.set_default_device(direction, &id)).await
    }

    pub async fn set_device_volume(&self, direction: AudioDirection, id: String, value: f32) -> Result<()> {
        self.change_audio(move |audio| audio.set_device_volume(direction, &id, value)).await
    }

    pub async fn set_device_muted(&self, direction: AudioDirection, id: String, muted: bool) -> Result<()> {
        self.change_audio(move |audio| audio.set_device_muted(direction, &id, muted)).await
    }

    async fn change_audio(
        &self,
        change: impl FnOnce(&AudioController) -> std::result::Result<(), AudioError> + Send + 'static,
    ) -> Result<()> {
        let audio = self.audio.clone();
        tokio::task::spawn_blocking(move || change(&audio)).await??;
        self.feedback.notify_one();
        Ok(())
    }

    /// An app's icon as a data URL.
    pub async fn app_icon(&self, app: String) -> Option<String> {
        let audio = self.audio.clone();
        let png = tokio::task::spawn_blocking(move || audio.app_icon(&app)).await.ok()??;
        Some(format!("data:image/png;base64,{}", base64::prelude::BASE64_STANDARD.encode(png)))
    }
}

#[cfg(test)]
mod tests {
    use omni_core::{Action, MenuBarSettings, SettingsPatch};

    use super::*;
    use crate::tests::start_host;

    #[tokio::test]
    async fn chosen_buttons_run_and_report_their_state() {
        let host = start_host().await;
        let id = {
            let mut profile = host.config().profiles[0].clone();
            let control = &mut profile.pages[0].controls[0];
            let nothing = || Box::new(Action::Delay { ms: 0 });
            control.kind = ControlKind::Button { action: Some(Action::Toggle { on: nothing(), off: nothing() }) };
            let id = control.id.clone();
            host.save_profile(profile).unwrap();
            id
        };
        // A button deleted since it was chosen is skipped, not an error.
        let patch = serde_json::json!({ "menuBar": { "buttons": ["gone", id] } });
        host.patch_settings(serde_json::from_value::<SettingsPatch>(patch).unwrap()).unwrap();
        assert_eq!(host.config().settings.menu_bar.speakers, MenuBarSettings::default().speakers);

        let active = |state: MenuBarState| state.buttons.iter().map(|b| (b.id.clone(), b.active)).collect::<Vec<_>>();
        assert_eq!(active(host.menu_bar().await.unwrap()), [(id.clone(), false)]);
        host.press_button(&id).await.unwrap();
        assert_eq!(active(host.menu_bar().await.unwrap()), [(id, true)]);
        assert!(host.press_button("gone").await.is_err());
        host.shutdown().await;
    }
}
