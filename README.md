# BanglaHost Universal Donation SDK

Production-grade, provider-agnostic, Windows-only voluntary developer-support SDK for BanglaHost desktop applications.

## Highlights

- **Multi-Framework Windows Support**:
  - **Native Rust Core** (`sdk/rust/banglahost-donation-core`) with zero third-party runtime dependencies.
  - **C99 ABI Shared/Static Library** (`sdk/rust/banglahost-donation-ffi`, `banglahost_donation.h`) for C/C++ and cross-language Windows apps.
  - **Native Win32 Dialog** (`sdk/rust/banglahost-donation-win32`) for pure Rust/C++ desktop applications.
  - **.NET 8+ / WPF SDK** (`sdk/dotnet/BanglaHost.Donation.Core` + `BanglaHost.Donation.Wpf`) with High-DPI (`PerMonitorV2`), Light/Dark/System themes, and UI Automation accessibility.
- **Two-Phase Deployment**:
  - **Phase 1 (Default — Backend-Free)**: Opens validated, provider-hosted HTTPS checkout URLs in the user's default Windows browser (`ShellExecuteW` / `UseShellExecute = true`). Zero secrets in desktop binaries.
  - **Phase 2 (Optional Serverless)**: `sdk/serverless` provides server-validated session creation, constant-time HMAC-SHA256 webhook verification, and idempotent event deduplication.
- **Security & Honesty First**:
  - Strict HTTPS-only + domain allowlist validation; rejects `http://`, `file://`, userinfo, localhost/IP literals, and query credential leaks.
  - Integer minor-unit monetary arithmetic (`MinorAmount`) — no IEEE-754 floating-point currency errors.
  - Explicit `TransactionState` lifecycle (`NOT_STARTED` → `CHECKOUT_OPENED`; never fakes `COMPLETED`).
  - Honest provider capabilities: Bangladesh local gateways (`sslcommerz`, `aamarpay`) are disabled by default until written merchant approval and verified HTTPS configuration are supplied.

## Repository Structure

```text
config/                          Versioned configuration templates
scripts/                         Release build and packaging scripts
sdk/
  rust/                          Rust core, C99 FFI DLL, Win32 UI, and sample Rust host
  dotnet/                        .NET 8 Core, WPF Dialog UI, xUnit tests, and sample WPF host
  serverless/                    Optional Phase 2 Node.js/Worker webhook & session service
```

## Quick Links

- [Architecture](ARCHITECTURE.md)
- [Provider Integration & Merchant Prerequisites](PROVIDER_INTEGRATION.md)
- [Configuration Reference](CONFIGURATION.md)
- [Integration Guide](INTEGRATION_GUIDE.md)
- [Security Specification](SECURITY.md)
- [Privacy & Transparency](PRIVACY.md)
- [Testing Guide](TESTING.md)
- [Release Guide](RELEASE.md)
- [Changelog](CHANGELOG.md)
- [Production Readiness & Security Audit](PRODUCTION_READINESS_AUDIT.md)
