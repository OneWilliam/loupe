# Loupe for Windows x64

This unofficial build of [Loupe](https://github.com/IsraelAraujo70/loupe) targets Windows 10 and 11 x64. The app uses GPUI and needs a compatible Direct3D graphics driver. It is unsigned.

## Run

Download the **Loupe-windows-x64** artifact from a successful [Windows run](https://github.com/OneWilliam/loupe/actions/workflows/windows.yml). Sign in to GitHub if prompted. Extract the ZIP, then open `Loupe.exe`. The SHA-256 digest in the run summary should match `Get-FileHash .\Loupe.exe` in PowerShell.

Connect a Linear workspace in Settings with a personal API key. GitHub token discovery can use an existing GitHub CLI sign-in. To preview the app offline without account discovery, set `$env:LOUPE_OFFLINE = '1'` in a fresh PowerShell session before running `.\Loupe.exe`.

Settings and cache live under `%LOCALAPPDATA%\Loupe`. Windows DPAPI protects saved tokens for the current user. The cache can contain readable issue and review data. Use `LOUPE_DATA_DIR` to isolate a test profile. Windows updates are manual. Exit Loupe before replacing the executable.

## Build

Install Rust with the x64 MSVC toolchain, Visual Studio C++ build tools and a Windows SDK with `fxc.exe`. From the repository root run `rustup toolchain install`, then `cargo build --release --locked --bin loupe`. The executable is in `target\release`. If SDK discovery fails, set `GPUI_FXC_PATH` to the full path of the x64 compiler.

The Windows workflow runs only from **Actions → Windows x64 → Run workflow**. Pushes and pull requests do not start builds. The original workflows and Dependabot configuration are parked under `.github/upstream`. This fork does not deploy the website, sign macOS packages or publish releases automatically.

Windows support is experimental. The macOS URL handler and the Unix update installer are unavailable. External Claude Code integrations that expect a Unix shell are unverified.
