# Changelog

## 1.1.1 — Transition polish

- Eased 160 ms expand and 140 ms collapse transitions, with a clipped forecast and fully readable header. Respects Windows animation accessibility settings; animation timer stops when idle.
- Optional manual release check, opening only the official GitHub releases page with consent; no automatic download, installation or telemetry.

## 1.1.0 — Glass customisation

- Independent CIELAB/HEX glass tint, 25–100% opacity slider and persisted translucent/solid preference.
- Existing colours, font and location are retained; reset glass settings to inherit the theme.
- Native Windows CI checks the installer payload, product metadata, installation and uninstallation.

## 1.0.0 — Installable release

- Per-user NSIS installer to Roaming AppData, Start menu shortcuts and uninstall entry; preserves preferences.
- Native installed-font picker with reset to WinRust/system font.
- Application and installer version resources, and documented unsigned build process for future SignPath approval.

## 0.1.0 — Initial public preview

- Global city/postal-code search and explicit first-run location selection; no automatic geolocation.
- Native Windows desktop weather pill and detailed five-day forecast; local sunrise/sunset and correct lunar phase.
- Custom CIELAB accent, 4x4 coverage-sampled native weather icons and optional per-user startup.
- Persistent position lock and accent, WinRust theme-file compatibility, and reliable explicit translucent surface with a solid safe mode.
