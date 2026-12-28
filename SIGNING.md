# Code signing policy (current status)

FerricWeather is currently shipped **unsigned**. Installing in a per-user folder does not make an unsigned application trusted by Windows. We do not remove Mark of the Web, modify SmartScreen/Defender settings, install trust certificates, or bypass security warnings.

The intended signing provider is [SignPath Foundation](https://signpath.org/) for eligible open-source projects. An application and approval are required; FerricWeather does not yet claim a SignPath signature or endorsement.

Preparation:
- MIT-licensed public source, Cargo.lock, third-party notices, release documentation and explicit install/uninstall behaviours.
- Product and version metadata in the application and installer, matching the release version.
- A pinned Rust toolchain and NSIS installer source; the Windows build workflow builds from the checked-out source, runs regression tests and uploads unsigned artifacts.
- No private signing keys or signing credentials are included. Future signing requests will use a verified build from this repository and require manual approval.
- Repository owner and maintainer: [theforkyouguy](https://github.com/theforkyouguy). Proposed signing roles: maintainer/committer, reviewer of contributed changes, and manual release approver. The owner must confirm MFA on GitHub and SignPath and set up these roles before requesting signing.

See [SignPath conditions](https://signpath.org/terms) and [NOTICE.md](NOTICE.md) for our privacy policy and the weather/location providers. The application sends only a search entered by the user, the selected coordinates, and the UTC date required for moon phase; no automatic location detection or telemetry.
