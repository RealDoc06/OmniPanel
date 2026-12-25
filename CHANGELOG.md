# Changelog

## 0.1.0-alpha.6

- macOS: clicking the menu bar icon opens a panel with your speakers, microphones and app volumes, the voice changer and
  any of your buttons. Choose what it shows in **Settings → Menu bar**. The old menu is on right-click.
- macOS: **Settings → Permissions** shows every permission OmniPanel uses and whether it is allowed, with a button to
  allow it or open its page in System Settings.

## 0.1.0-alpha.5

- Every HTTPS request (AI providers, HTTP and Home Assistant actions, update checks) prefers post-quantum key exchange
  (X25519MLKEM768) over TLS 1.3, the same on every OS. Servers without it fall back to classical key exchange.
- Linux: certificates from `SSL_CERT_FILE` or `SSL_CERT_DIR` replace the system ones instead of adding to them.

## 0.1.0-alpha.4

- macOS: the Sound screen asks for the System Audio Recording permission with an **Allow** button, and links to System
  Settings if it was denied.
- The **Set up** link in Share app sound (and other links to a section) scrolls every time it is clicked.
- The macOS DMG is notarized and stapled too, not just the app inside it.

## 0.1.0-alpha.3

- The macOS app is signed with a Developer ID and notarized by Apple, so it opens without a Gatekeeper warning.

## 0.1.0-alpha.2

- Auto-update: OmniPanel checks for a new version at launch and once a day, and installs it from Settings → Updates.
  deb and rpm installs get a link to the new package.
- Choose the speaker and the microphone of each app in Sound, or with a button. Linux does both, macOS the speaker;
  Windows not yet.
- Share an app's sound into your microphone, from the Sound screen or a deck button, so a call hears what you are
  hearing (macOS 14.2+ and Linux; not on Windows yet).

## 0.1.0-alpha.1

First public alpha.

- Any phone, tablet or browser works as a deck over Wi-Fi, or USB on Android.
- Redesigned desktop app with four places (Devices, Buttons, Sound, Settings) and a guided first run.
- Actions: per-app and master volume, mic mute, voice changer, apps and URLs, hotkeys and text, media keys, scripts,
  OBS Studio, Home Assistant, HTTP requests, system actions, multi-actions, toggles, pages and profiles.
- AI assistant that builds a button from a description (OpenAI, Anthropic, Ollama, OpenRouter, or OpenAI-compatible).
- Installers for Windows (NSIS), Linux x86_64 and arm64 (deb, rpm) and Linux x86_64 (AppImage). macOS builds come
  from the release workflow.

Builds are unsigned. See the README for install notes and known limitations.
