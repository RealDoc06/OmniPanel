//! The macOS privacy permissions behind Settings, Permissions. Other systems have none to ask for.

use omni_core::{Permission, PermissionStatus};

use crate::Host;

impl Host {
    pub async fn permissions(&self) -> Vec<PermissionStatus> {
        #[cfg(target_os = "macos")]
        {
            let audio = self.audio.clone();
            tokio::task::spawn_blocking(move || macos::read(&audio)).await.unwrap_or_default()
        }
        #[cfg(not(target_os = "macos"))]
        Vec::new()
    }

    /// Waits while the system prompt is up, except for Accessibility: that prompt only
    /// leads to System Settings, so its answer shows up in a later `permissions`.
    pub async fn request_permission(&self, permission: Permission) -> Vec<PermissionStatus> {
        #[cfg(target_os = "macos")]
        {
            let audio = self.audio.clone();
            let _ = tokio::task::spawn_blocking(move || macos::request(&audio, permission)).await;
        }
        #[cfg(not(target_os = "macos"))]
        let _ = permission;
        self.permissions().await
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use omni_actions::keys;
    use omni_audio::AudioController;
    use omni_core::{AudioPermission, Permission, PermissionStatus};

    pub fn read(audio: &AudioController) -> Vec<PermissionStatus> {
        // macOS doesn't tell "never asked" from "turned off" here, and its prompt works for both.
        let accessibility =
            if keys::permitted(false) { AudioPermission::Granted } else { AudioPermission::Undetermined };
        // Before 14.2 macOS has no app volumes, nor the permission for them.
        let system_audio = audio.capabilities();
        let system_audio = (system_audio.per_app_volume || system_audio.permission.is_some())
            .then_some((Permission::SystemAudio, system_audio.permission));
        system_audio
            .into_iter()
            .chain([
                (Permission::Microphone, audio.microphone_permission()),
                (Permission::Accessibility, Some(accessibility)),
                (Permission::Automation, None),
                (Permission::LocalNetwork, None),
            ])
            .map(|(permission, state)| PermissionStatus { permission, state })
            .collect()
    }

    pub fn request(audio: &AudioController, permission: Permission) {
        match permission {
            Permission::SystemAudio => drop(audio.request_permission()),
            Permission::Microphone => drop(audio.request_microphone_permission()),
            Permission::Accessibility => drop(keys::permitted(true)),
            // No prompt of their own: macOS asks when an action first needs them.
            Permission::Automation | Permission::LocalNetwork => {}
        }
    }
}
