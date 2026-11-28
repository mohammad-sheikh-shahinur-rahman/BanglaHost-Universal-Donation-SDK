# Changelog

## [1.0.0] - 2026-11-28

### Added
- **Rust Core (`banglahost-donation-core`)**: Integer minor-unit monetary validation, schema v1 config manager with v0-to-v1 migration, strict HTTPS/domain allowlist security guard, `PatreonProvider`, `BangladeshGatewayProvider` (`sslcommerz`/`aamarpay`), `GenericApprovedProvider`, Win32 `ShellExecuteW` browser launcher, secret-redacting diagnostics, and HMAC-SHA256 + idempotency primitives.
- **C99 FFI (`banglahost-donation-ffi`)**: Shared/static library and `banglahost_donation.h` header.
- **Native Win32 UI (`banglahost-donation-win32`)**: Zero-dependency High-DPI Light/Dark accessible Support Developer dialog.
- **.NET 8 SDK & WPF UI (`BanglaHost.Donation.Core`, `BanglaHost.Donation.Wpf`)**: Reusable WPF dialog with Light/Dark/System themes, UI Automation accessibility, PerMonitorV2 High-DPI awareness, and `DonationSdk` static integration facade.
- **Optional Phase 2 Serverless (`sdk/serverless`)**: Node.js/Worker compatible session validator and signed webhook handler.
- **Sample Host Apps**: `banglahost-sample-rust` and `BanglaHost.SampleHost.Wpf`.
- **Full Documentation & Test Suites**: Rust, xUnit (.NET/WPF), and Node test suites.
