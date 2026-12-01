# NovaTV OS — native preview 0.2
A fullscreen Rust/egui TV-style application for Windows 11 with a native SwiftUI iPhone remote. NovaTV is an independent project, not LG webOS or an official streaming platform.

## Current preview
- Native dashboard, startup animation, app catalog, category shortcuts, clock and white focus outline.
- Installed Windows app activation and Microsoft Store search; no automatic browser fallback.
- Optional system-wide cursor halo; appearance in protected/exclusive fullscreen windows is not guaranteed.
- Monitor power and Windows media controls; requests that the PC remain awake while running.
- Opt-in local TCP remote, random session key, QR pairing, HMAC-SHA256 mutual authentication, nonces and counters. Commands are authenticated, not encrypted. Use a trusted private network only. No port forwarding.
- iPhone remote source with buttons, gyroscope, touchpad, QR scanning and haptics.
- Preview installer and separate opt-in standard TV account setup script.

## Builds
Open the Actions tab. Windows preview runs unit tests and builds novatv.exe and NovaTV-Preview-Setup.exe. The iPhone workflow builds an unsigned NovaRemote.ipa; sign it for your device before installing. The presence of source code or a workflow is not evidence that a build or device test passed.

## First Windows test
1. Download the standalone executable from a successful Windows preview workflow. Do not run the TV-account setup script yet.
2. Launch on your normal account and test the dashboard, keyboard, mouse, and exit button.
3. In Settings, enable Magic Pointer. Test it on the desktop and a regular application.
4. Enable remote pairing on trusted private Wi-Fi. Allow the executable through Windows Firewall for private networks only if required. Do not expose port 47821 to the internet.
5. On the iPhone remote, scan the displayed QR or manually enter the private address and session key. Confirm navigation, volume, pointer movement and disconnection. Revoke the key when finished.
6. Verify screen power and wake behavior on the actual laptop.

## Streaming compatibility
The preview opens a uniquely matching installed Windows app by its Start menu registration. It does not ship third-party streaming applications or bypass DRM. Store searches may find unavailable or web-wrapped applications; inspect the publisher and platform before installing. The official YouTube smart-TV interface, DELTA TV, Netflix TV-style playback and Twitch must be validated individually. No streaming service is marked as verified by NovaTV yet.

## TV account
After the preview is accepted, the separate Setup-TVAccount.ps1 script can create a new password-protected standard account named TV with a sign-in task. It refuses to modify an existing TV account or existing installation directory. It does not replace Windows Explorer or enable automatic login. The preview installer is per-user and does not create accounts. The account setup script has not been tested on a physical Windows machine.
