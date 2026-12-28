# FerricWeather 1.1.0

- Right-click **Glass tint & opacity (Lab)** for independent background colour and 25–100% opacity; choose a tint via CIELAB or HEX and preview before applying. **Use theme** resets to the inherited appearance. The background is translucent, not a blur effect.
- Existing preferences are preserved; the opaque/translucent toggle now persists. Accent colour, fonts, and weather data are unchanged.
- Standard Windows x64 per-user setup and portable ZIP, with SHA-256 hashes.
- Built from public source using the pinned Windows CI pipeline with core tests, native compilation, installer payload and install/uninstall smoke tests. The interactive glass picker still needs hands-on visual testing.

**Unsigned release.** Windows may still warn or block it. Signing has not been granted; see the [Code signing policy](https://github.com/theforkyouguy/FerricWeather/blob/main/SIGNING.md).
