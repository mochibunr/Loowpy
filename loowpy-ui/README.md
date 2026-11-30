# Loowpy UI

The Rust/Freya desktop shell for Loowpy, following the image-led launcher layout and interaction style of OneClient.

## First run

A new profile automatically opens the setup wizard. It collects a preferred data directory and local launcher preferences, then saves them to:

- \`%APPDATA%\\Loowpy\\launcher-ui.json\` on Windows
- \`~/Loowpy/launcher-ui.json\` when no Windows profile directories are available

The wizard creates the selected data directory. Existing Loowpy \`Settings.json\` and Roblox installations are left untouched.

## Run

\`\`\`sh
cargo run --manifest-path loowpy-ui/Cargo.toml
\`\`\`

Useful development overrides:

\`\`\`sh
cargo run --manifest-path loowpy-ui/Cargo.toml -- --screen=wizard
cargo run --manifest-path loowpy-ui/Cargo.toml -- --screen=wizard --wizard-step=2
cargo run --manifest-path loowpy-ui/Cargo.toml -- --screen=home
\`\`\`

## Existing bootstrapper bridge

The Rust shell launches the existing Windows bootstrapper for Player, Studio, advanced settings and activity tracking. The release build places \`Loowpy.UI.exe\` beside \`Loowpy.exe\`.

For development, set \`LOOWPY_LEGACY_LAUNCHER\` to the full path of the existing \`Loowpy.exe\`.

This is an incremental migration: the new shell is Rust/Freya, while Roblox installation, verification, updates and legacy settings still run through the existing .NET backend. The two configuration files are deliberately separate until the backend migration has a tested settings adapter.

## Artwork

The bundled artwork is sourced from Roblox's official press kit: https://about.roblox.com/press-kit. Roblox and the Roblox logo are trademarks of Roblox Corporation.
