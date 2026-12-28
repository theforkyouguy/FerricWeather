# FerricWeather

A simple, rust coded weather widget for your desktop.

**A small, native Windows weather & lunar panel.** Built in Rust with a deliberately lightweight Win32 interface. No Electron, browser engine, additional runtime, installer, or WinRust dependency.

[**Download FerricWeather v0.1.0 for Windows x64**](https://github.com/theforkyouguy/FerricWeather/raw/refs/heads/main/downloads/FerricWeather_v0.1.0_Windows_x64.zip) · [SHA-256 checksum](downloads/SHA256.txt)

![Actual antialiased icon pixels and CIELAB colour plane, rendered by the application’s Rust software renderer](assets/icon-lab-preview.png)

*The image above is a renderer preview, not a screenshot of the Windows interface.*

## Features

- Compact weather pill; click to expand and collapse a five-day forecast with current conditions, high/low, and local sunrise/sunset.
- Search your own city or postal code on first run, and select the matching country/region. Right-click **Change location** any time. There is no default location or automatic location detection.
- Lunar phase illustration, named phase, and next full moon countdown from USNO (UTC), with a clearly labelled estimate if unavailable.
- Native translucent window with rounded corners, plus an opaque safe mode.
- 4×4 coverage-sampled weather and moon icons, CIELAB D65 accent picker, live preview, and exact HEX RGB input.
- Automatically reads WinRust colours, theme and font if WinRust is present. Otherwise uses native Windows UI font and the built-in palette.
- Drag to position, optionally lock position, pin above windows, opt into startup for your own Windows account, or reset.

## Quick start

1. Extract the ZIP to a folder you can keep. Run **FerricWeather.exe**. No administrator privileges required. This early build is unsigned; its source and checksum are provided for review.
2. Enter a city or postal code into the first-run location chooser, press **Search**, choose the correct result, and press **Use location**. The local timezone is determined by the coordinates.
3. Click the pill to open or close the forecast. Right-click for preferences and **Exit**.
4. Optional: choose **Accent colour (Lab)** to change the accent. The grey matrix cells are outside the sRGB gamut. Set L* with the side slider or type a six-digit hex value. Click **Apply** to save, **Cancel** to revert, or **Use WinRust**, followed by Apply, to follow its accent again.
5. Optional: choose **Run on startup** to register the executable for the current user; choose it again to remove the entry. If you move the app to another folder, disable the old entry and re-enable from the new location.

For users moving from the old Qualia Weather prototype, close it and disable its old startup entry first. FerricWeather reads the previous local appearance preferences if available, but does not edit the prototype or choose a location on your behalf.

**Demo Forecast.cmd** opens a recorded sample without accessing the network; **Safe Mode.cmd** launches a plain opaque GDI window if layered presentation gives trouble.

## Lightweight by design

- No continuous rendering loop; the native surface updates on user interaction, weather changes, and theme updates.
- One background weather refresh per 15 minutes; USNO phase-table data reused until consumed. Search requests only occur after the user presses the Search button.
- A failed weather request keeps the last valid reading, marks the data offline, and retries after a minute.
- Uses Windows WinHTTP and GDI/AlphaBlend, with native layered-window presentation. The glass surface is translucent, not real-time background blur.

## Build from source

Windows 10/11 x64, stable Rust, and Visual Studio C++ Build Tools for the default MSVC target:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\ferric-weather.exe
```

The portable core tests also run on Linux. `cargo run --example preview --locked` renders the icon/colour-matrix preview to a PPM file.

## Release status

First public preview. The x64 Windows release was cross-built and 21 core regression tests passed, covering presentation alpha, locking, LAB conversions, icon edge coverage, forecast parsing, global city results, safe URL encoding, local timezone request, and null sunrise/sunset on polar dates. Live geocoding and weather API responses were independently checked in East Asia and Australia. The predecessor was visually tested on Windows; the new location chooser and other native interactions still need first-run Windows verification.

## Privacy and attribution

The app never detects your IP location or GPS position. It searches only when asked and saves your selected city/coordinates, accent and window position locally under `%LOCALAPPDATA%\FerricWeather\position.json`. Startup is off by default and only creates/removes the app's own HKCU Run entry if toggled.

Weather: [Open-Meteo](https://open-meteo.com/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Location search: [GeoNames](https://www.geonames.org/) via [Open-Meteo geocoding](https://open-meteo.com/en/docs/geocoding-api). Lunar event times: [USNO](https://aa.usno.navy.mil/data/MoonPhases). The included free API endpoints are intended for non-commercial personal use. See [NOTICE](NOTICE.md) for details and provider terms.

FerricWeather is independent software and is not affiliated with WinRust or its data providers. The application code is open source under the [MIT licence](LICENSE), with third-party notices supplied in [third-party](third-party).
