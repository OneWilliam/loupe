# Loupe for Windows x64

This unofficial build of [Loupe](https://github.com/IsraelAraujo70/loupe) targets Windows 10 and 11 x64. The app uses GPUI and needs a compatible Direct3D graphics driver. It is unsigned.

## Run

[Download a release](https://github.com/OneWilliam/loupe/releases/latest). Use **Loupe-Setup-x64.exe** to install for your user, or put **Loupe.exe** in a writable directory. Verify the download with `Get-FileHash` against the release's SHA256SUMS.txt. Keep the executable named Loupe.exe.

Connect a Linear workspace in Settings with a personal API key. GitHub token discovery can use an existing GitHub CLI sign-in. To preview the app offline without account discovery, set `$env:LOUPE_OFFLINE = '1'` in a fresh PowerShell session before running `.\Loupe.exe`.

Settings and cache live under `%LOCALAPPDATA%\Loupe`. Windows DPAPI protects saved tokens for the current user. The cache can contain readable issue and review data. Use `LOUPE_DATA_DIR` to isolate a test profile. Build 0.1.0 must be replaced manually once. Release builds check the public fork at startup and hourly without an account token. Choose **Update and restart** in the tab bar or Settings → About. Download progress comes from the actual bytes received. Loupe verifies the GitHub SHA-256, then exits. A helper swaps the executable and restores the prior version if the new process exits before drawing its first window. Close other copies before updating. Local builds, offline sessions and isolated profiles skip automatic checks.

## Build

Install Rust with the x64 MSVC toolchain, Visual Studio C++ build tools and a Windows SDK with `fxc.exe`. From the repository root run `rustup toolchain install`, then `cargo build --release --locked --bin loupe`. The executable is in `target\release`. If SDK discovery fails, set `GPUI_FXC_PATH` to the full path of the x64 compiler.

A change to `windows/VERSION` on main runs the release build and publishes to OneWilliam/loupe after updater tests and a silent install/uninstall check. Ordinary commits and PRs do not run it. Manual Actions builds only publish if requested. The original workflows are archived under `.github/upstream`.

Windows support is experimental. The macOS URL handler and the Unix update installer are unavailable. External Claude Code integrations that expect a Unix shell are unverified.
