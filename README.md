<div align="center">

# BanglaHost Universal Donation SDK

**Production-grade, provider-agnostic voluntary developer-support SDK for Windows desktop software.**

[![Windows SDK CI](https://github.com/mohammad-sheikh-shahinur-rahman/BanglaHost-Universal-Donation-SDK/actions/workflows/ci.yml/badge.svg)](https://github.com/mohammad-sheikh-shahinur-rahman/BanglaHost-Universal-Donation-SDK/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/mohammad-sheikh-shahinur-rahman/BanglaHost-Universal-Donation-SDK?display_name=tag)](https://github.com/mohammad-sheikh-shahinur-rahman/BanglaHost-Universal-Donation-SDK/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Platform: Windows](https://img.shields.io/badge/Platform-Windows%20Desktop%20(x64)-0078D4.svg)](#repository-structure)
[![Zero Runtime Dependencies](https://img.shields.io/badge/Runtime%20Dependencies-Zero%20Third--Party-2EA44F.svg)](THIRD_PARTY_NOTICES.md)

</div>

---

## Overview

**BanglaHost Universal Donation SDK** enables Windows desktop applications built with **Rust**, **C / C++**, or **.NET (WPF)** to offer a consistent, transparent, and secure **Support Developer** experience without embedding payment secrets, handling card data, or locking features behind forced paywalls.

### Core Capabilities

| Capability | Details |
| :--- | :--- |
| **Multi-Framework Windows Support** | Native Rust core (`banglahost-donation-core`), C99 ABI DLL (`banglahost_donation_ffi.dll`), Win32 High-DPI dialog (`banglahost-donation-win32`), and .NET 8 WPF UI (`BanglaHost.Donation.Wpf`). |
| **Zero Third-Party Runtime Dependencies** | Built strictly on Rust `std`, Windows OS APIs, .NET 8 BCL/WPF, and Node.js built-ins. |
| **Phase 1: Backend-Free Mode (Default)** | Opens allowlisted HTTPS provider pages in the user's default Windows browser (`ShellExecuteW` / `UseShellExecute = true`). |
| **Phase 2: Optional Serverless Mode** | Independently deployable Node.js / Worker service for server-validated sessions, constant-time HMAC-SHA256 webhooks, and idempotent event handling. |
| **Monetary & State Precision** | Integer minor-unit (`MinorAmount`) math prevents floating-point rounding bugs; explicit `TransactionState` (`NOT_STARTED` -> `CHECKOUT_OPENED`) never fabricates `COMPLETED`. |
| **Regional Provider Routing** | International support via **Patreon**; Bangladesh local gateway interface for **SSLCOMMERZ / aamarPay** (strictly gated until written merchant approval). |
| **Modern Windows UX & Accessibility** | High-DPI (`PerMonitorV2`), Light / Dark / System themes, keyboard navigation (`Tab` / `Enter` / `Esc`), UI Automation labels, and privacy-safe diagnostics export. |

---

## Quick Start

### .NET 8 / WPF

Install from **GitHub Packages** (`https://nuget.pkg.github.com/mohammad-sheikh-shahinur-rahman/index.json`):

```powershell
dotnet add package BanglaHost.Donation.Wpf --version 1.0.0
```

```csharp
using BanglaHost.Donation.Core;
using BanglaHost.Donation.Wpf;

// 1. Initialize on startup from versioned JSON config
DonationSdk.InitializeFromJson(File.ReadAllText("donation.config.json"));

// 2. Open from Help -> Support Developer
CheckoutResult? result = DonationSdk.ShowSupportDialog(
    new HostApplicationInfo
    {
        ApplicationName = "My BanglaHost App",
        ApplicationVersion = "1.0.0",
        CustomAccentColorHex = "#0067C0"
    },
    new SupportDialogOptions
    {
        Owner = this,
        Theme = SupportTheme.System
    });

// 3. Shutdown cleanly on exit
DonationSdk.Shutdown();
```

### Rust (Native Win32)

```rust
use banglahost_donation_core::models::HostApplicationInfo;
use banglahost_donation_core::DonationSdk;
use banglahost_donation_win32::{show_support_dialog, DialogTheme, Win32DialogOptions};

let sdk = DonationSdk::new();
sdk.initialize_from_json(config_json)?;

let host = HostApplicationInfo::new("My Rust Tool", "1.0.0");
sdk.register_host_application(host.clone())?;

let _opened_url = show_support_dialog(
    &sdk,
    &host,
    Win32DialogOptions { theme: DialogTheme::System, parent_hwnd: 0 },
)?;
sdk.shutdown();
```

### C / C++ (C99 FFI)

Link `banglahost_donation_ffi.dll.lib` and include [`banglahost_donation.h`](sdk/rust/banglahost-donation-ffi/include/banglahost_donation.h):

```c
BhDonationHandle* sdk = bh_donation_create();
char err[256];
if (bh_donation_initialize_json(sdk, config_json, err, sizeof(err)) == BH_OK) {
    bh_donation_register_host(sdk, "BanglaHost C++ App", "1.0.0");
}
bh_donation_destroy(sdk);
```

---

## Repository Structure

```text
.
├── .github/                  # CI workflow and issue/PR templates
├── config/                   # Versioned JSON configuration templates (v1 schema)
├── scripts/                  # Release packaging & verification automation (build-release.ps1)
└── sdk/
    ├── rust/
    │   ├── banglahost-donation-core/   # Domain models, validation, providers, security, diagnostics
    │   ├── banglahost-donation-ffi/    # C99 ABI shared/static library & header
    │   ├── banglahost-donation-win32/  # Zero-dependency Win32 High-DPI Light/Dark dialog
    │   └── banglahost-sample-rust/     # Sample Rust host application
    ├── dotnet/
    │   ├── BanglaHost.Donation.Core/   # .NET 8 core SDK + optional native FFI P/Invoke bridge
    │   ├── BanglaHost.Donation.Wpf/    # Reusable WPF Support Developer dialog & themes
    │   ├── BanglaHost.Donation.Tests/  # xUnit core, security, and STA WPF UI tests
    │   └── BanglaHost.SampleHost.Wpf/  # Sample WPF host application
    └── serverless/                     # Optional Phase 2 session & signed webhook service
```

---

## Documentation

| Document | Description |
| :--- | :--- |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Module boundaries, data flow, and multi-language design |
| [PROVIDER_INTEGRATION.md](PROVIDER_INTEGRATION.md) | Patreon & Bangladesh (SSLCOMMERZ / aamarPay) capabilities and legal approval checklist |
| [CONFIGURATION.md](CONFIGURATION.md) | Schema v1 fields, validation rules, and v0-to-v1 migration |
| [INTEGRATION_GUIDE.md](INTEGRATION_GUIDE.md) | Step-by-step setup for .NET WPF, Rust, and C/C++ host apps |
| [SECURITY.md](SECURITY.md) | HTTPS/allowlist enforcement, redaction, and webhook signature verification |
| [PRIVACY.md](PRIVACY.md) | Data minimization guarantees and mandatory user disclosures |
| [TESTING.md](TESTING.md) | Running Rust, .NET/WPF, and serverless automated test suites |
| [RELEASE.md](RELEASE.md) | Building NuGet, native DLL, and sample release artifacts |
| [PRODUCTION_READINESS_AUDIT.md](PRODUCTION_READINESS_AUDIT.md) | Security audit checklist and pre-rollout merchant requirements |
| [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) | Dependency & license audit |
| [CHANGELOG.md](CHANGELOG.md) | Version history |

---

## Building & Testing Locally

Run the unified Windows verification and release packaging script:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release.ps1
```

## License

Released under the [MIT License](LICENSE).
