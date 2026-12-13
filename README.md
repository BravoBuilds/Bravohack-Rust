# BRAVOHACK — Rust UI

A standalone Rust desktop interface based on the BRAVOHACK Roblox menu. This repository contains **only the interface and license client**. It does not attach to games, read or write game memory, inject code, automate input, or implement gameplay features.

## Start

Install a stable Rust toolchain from https://rustup.rs/ and run:

```sh
cargo run --release
```

Windows is the primary target. On Linux, egui's native backend may require the distribution's X11/Wayland and OpenGL development packages.

## Interface

The original dark purple palette, BRAVOHACK lettermark, gradient license screen, left navigation, global tab search and empty tab layouts are recreated with native egui widgets. All gameplay tabs are intentionally empty. Settings contains UI scale and sign-out controls; Config contains local UI-only settings import/export.

## License system

The application sends the key and a persistent random installation UUID over HTTPS to the existing BravoHack Cloudflare Worker. It requires the updated Worker to return an installation-bound license, and checks its expiry. It never submits a Roblox account ID or hardware serial number.

The installation ID is stored in this application's per-user local data directory (on Windows, under LocalAppData). The Settings page displays the storage directory. Keep installation.id: deleting it creates a different installation. To reuse an already-claimed installation-bound key from the original client, copy that client's own installation.id into this application's directory **before activating**. Only copy your own ID; it functions as a credential. Existing legacy account-bound keys are not supported in this standalone client. This is installation binding, not uncopyable hardware locking.

Remember key is opt-in. If enabled, the license key is stored locally in the per-user data directory as plaintext, with owner-only permissions on Unix; on Windows it uses the directory's normal user ACLs. Disable it or sign out to remove the saved key. Exported UI settings never contain credentials.

The server-side Worker is not duplicated here. It must already be deployed with installation-binding support; this project does not deploy or modify that service. The UI is not a security boundary for other software.

## Checks

```sh
cargo check
cargo test
```
