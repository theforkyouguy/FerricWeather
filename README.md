# FerricWeather

A simple, rust coded weather widget for your desktop.

**A small, native Windows weather & lunar panel.** Built in Rust with a deliberately lightweight Win32 interface. No Electron, browser engine, additional runtime, or WinRust dependency. A portable build and a lightweight per-user installer are available.

[**Download the latest Windows x64 release**](https://github.com/theforkyouguy/FerricWeather/releases/latest) · [All releases](https://github.com/theforkyouguy/FerricWeather/releases) · [Code signing policy](SIGNING.md)

![Actual antialiased icon pixels and CIELAB colour plane, rendered by the application’s Rust software renderer](assets/icon-lab-preview.png)

*The image above is a renderer preview, not a screenshot of the Windows interface.*

![Actual screenshot 1](assets/Screenshot%202026-12-28%20215446.png) ![Actual screenshot 1](assets/Screenshot%202026-12-28%20215550.png)

*These however, are. 😎*

## Features

- Compact weather pill; click to smoothly expand and collapse a five-day forecast with current conditions, high/low, and local sunrise/sunset.
- Search your own city or postal code on first run, and select the matching country/region. Right-click **Change location** any time. There is no default location or automatic location detection.
- Lunar phase illustration, named phase, and next full moon countdown from USNO (UTC), with a clearly labelled estimate if unavailable.
- Native translucent window with rounded corners, independently adjustable glass tint (CIELAB/HEX) and 25–100% backdrop opacity, plus an opaque safe mode.
- 4×4 coverage-sampled weather and moon icons, CIELAB D65 accent picker, live preview, and exact HEX RGB input.
- Automatically reads WinRust colours, theme and font if WinRust is present. Otherwise uses native Windows UI font and the built-in palette. Choose any installed typeface via the native Windows font picker, or reset to the inherited font.
- Drag to position, optionally lock position, pin above windows, opt into startup for your own Windows account, or reset.
- Manual **Check for updates** opens the official GitHub release page only with your consent; no automatic downloading or installation.
- UNIX in spirit: It's a tiny tool with a single purpose, you know how it will behave, and you're in full control of its usage and updates. This is only a Windows app however as there are likely a myriad of better options for Linux, Mac OS, and BSD. That said I don't like bullshit in my software and I'm sure you don't either so hey, if you like Pina Coladas...

## Quick start

1. Run the latest **FerricWeather_Setup** executable. It installs to `%APPDATA%\FerricWeather`, creates a current-user Start menu shortcut and registers an uninstall entry. No administrator privileges required. Alternatively, extract the portable ZIP and run FerricWeather.exe. The build is unsigned; Windows may warn, and source and checksums are provided for review. See [Code signing policy](SIGNING.md).
2. Enter a city or postal code into the first-run location chooser, press **Search**, choose the correct result, and press **Use location**. The local timezone is determined by the coordinates.
3. Click the pill to open or close the forecast with a brief eased animation (respects the Windows animation setting). Right-click for preferences and **Exit**.
4. Optional: choose **Accent colour (Lab)** to change the accent. The grey matrix cells are outside the sRGB gamut. Set L* with the side slider or type a six-digit hex value. Click **Apply** to save, **Cancel** to revert, or **Use WinRust**, followed by Apply, to follow its accent again.
5. Optional: right-click **Choose typeface** and select any installed font. Sizes and weights stay adapted to the interface; choose **Use WinRust / Windows font** to reset.
6. Optional: choose **Glass tint & opacity (Lab)** to select a backdrop colour and 25–100% opacity independently of the accent. **Use theme** restores the inherited glass appearance. Turn **Translucent glass** on to see the opacity effect; the toggle and glass preferences are saved.
7. Optional: choose **Run on startup** to register the executable for the current user; choose it again to remove the entry. If you move the app to another folder, disable the old entry and re-enable from the new location.

For users moving from the old Qualia Weather prototype, close it and disable its old startup entry first. FerricWeather reads the previous local appearance preferences if available, but does not edit the prototype or choose a location on your behalf.

**Demo Forecast.cmd** in the portable ZIP opens a recorded sample without accessing the network; **Safe Mode.cmd** launches a plain opaque GDI window if layered presentation gives trouble. Installed users can launch with `--demo --expanded` or `--safe` if needed.

**Uninstall:** Windows Settings → Apps → Installed apps → FerricWeather → Uninstall, or use its Start Menu uninstall shortcut. Only app-owned files, shortcuts, and a matching FerricWeather startup entry are removed. Saved appearance and city preferences are retained unless you explicitly choose to remove them.

## Lightweight by design

- No continuous rendering loop; the native surface updates on user interaction, weather changes, and theme updates. A short-lived timer animates expansion/collapse and stops after the transition.
- One background weather refresh per 15 minutes; USNO phase-table data reused until consumed. Search requests only occur after the user presses the Search button.
- A failed weather request keeps the last valid reading, marks the data offline, and retries after a minute.
- Uses Windows WinHTTP and GDI/AlphaBlend, with native layered-window presentation. The glass surface is translucent, not real-time background blur.

## Build from source

Windows 10/11 x64, Rust 1.101.0, NSIS 3.11, and Visual Studio C++ Build Tools for the default MSVC target. Open an x64 Native Tools prompt so rc.exe is available:

```powershell
cargo +1.101.0 test --locked
cargo +1.101.0 build --release --locked
.\target\release\ferric-weather.exe
```

To build the unsigned installer and hashes, run `pwsh -NoProfile -File installer/Build.ps1` from the developer prompt. The source workflow builds unsigned artifacts for review; SignPath approval and signing are not yet configured.

The portable core tests also run on Linux. `cargo run --example preview --locked` renders the icon/colour-matrix preview to a PPM file.

## Release status

The 1.1.1 release adds smooth expansion/collapse and a manual update check to the independently customisable glass surface. Native Windows CI includes installation/uninstallation smoke tests. See [Windows build and tests](https://github.com/theforkyouguy/FerricWeather/actions/workflows/build.yml) for the exact build result. Core logic and installer verification run in CI; the live transition and update dialog should be verified on an interactive Windows desktop.

## Privacy and attribution

The app never detects your IP location or GPS position. The manual update check sends a request to the public GitHub releases API only when selected; it sends no location or preferences and never installs anything. It searches only when asked and saves your selected city/coordinates, accent, glass preferences, typeface and window position locally under `%LOCALAPPDATA%\FerricWeather\position.json`. Startup is off by default and only creates/removes the app's own HKCU Run entry if toggled.

Weather: [Open-Meteo](https://open-meteo.com/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Location search: [GeoNames](https://www.geonames.org/) via [Open-Meteo geocoding](https://open-meteo.com/en/docs/geocoding-api). Lunar event times: [USNO](https://aa.usno.navy.mil/data/MoonPhases). The included free API endpoints are intended for non-commercial personal use. See [NOTICE](NOTICE.md) for details and provider terms.

FerricWeather is independent software and is not affiliated with WinRust or its data providers. The application code is open source under the [MIT licence](LICENSE), with third-party notices supplied in [third-party](third-party).
