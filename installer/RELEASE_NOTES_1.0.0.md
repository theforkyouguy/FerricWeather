# FerricWeather 1.0.0

The first installable release of the lightweight native Rust weather panel.

- Download and run the per-user setup; installs to `%APPDATA%\FerricWeather`, creates a Start menu shortcut, and registers an uninstall entry. No administrator rights required.
- User-selected global locations, five-day forecast and moon countdown, antialiased icons, LAB accent picker, freely selectable installed system typeface, and automatic WinRust theme compatibility.
- Preserves your existing location, colour, typeface and position/lock preferences.
- Optional startup remains disabled by default. Uninstall removes only FerricWeather's own files, shortcuts and matching startup entry; preserving settings is the default.
- Native executable and installer have matching FerricWeather product/version resources, in preparation for public code signing.

**This release is unsigned.** Windows SmartScreen or Smart App Control may still warn or block it. We do not alter any Windows security settings. Source and SHA-256 hashes are included for review. The portable build remains available.

The x64 application compiled and 22 portable regression tests passed; the setup was compiled with NSIS, its payload was extracted and hash-verified, and its asInvoker manifest was inspected. Live installation and uninstallation, and the new Windows-font dialog, require a Windows test before claiming full runtime validation.
