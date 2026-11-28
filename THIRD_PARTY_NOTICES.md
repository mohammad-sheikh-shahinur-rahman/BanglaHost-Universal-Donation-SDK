# Third-Party Notices and Dependency Audit

BanglaHost Universal Donation SDK is designed with a **zero third-party runtime dependency** architecture for its production libraries.

## Runtime Dependencies

| Component | Runtime Dependencies | License | Notes |
| :--- | :--- | :--- | :--- |
| `banglahost-donation-core` (Rust) | Rust `std` + Windows OS system DLLs (`shell32`, `advapi32`) | MIT / Apache-2.0 (Rust std) | Zero external crates |
| `banglahost-donation-ffi` (C ABI) | `banglahost-donation-core` | MIT | C99-compatible ABI |
| `banglahost-donation-win32` (Rust UI) | Windows OS system DLLs (`user32`, `gdi32`, `comctl32`, `dwmapi`, `uxtheme`) | MIT | Zero external UI crates |
| `BanglaHost.Donation.Core` (.NET 8/10) | .NET 8/10 BCL (`System.Text.Json`, `System.Security.Cryptography`) | MIT | Zero external NuGet packages |
| `BanglaHost.Donation.Wpf` (.NET 8/10) | .NET WindowsDesktop WPF (`PresentationFramework`, `PresentationCore`, `WindowsBase`) | MIT | Zero external NuGet packages |
| `sdk/serverless` (Node.js / Worker) | Node.js built-ins (`node:crypto`, `node:http`) / Web Crypto API | MIT | Zero external npm packages |

## Development / Test-Only Dependencies

| Component | Package | License | Usage |
| :--- | :--- | :--- | :--- |
| `BanglaHost.Donation.Tests` | `Microsoft.NET.Test.Sdk` | MIT | Test runner host (never shipped in SDK runtime) |
| `BanglaHost.Donation.Tests` | `xunit`, `xunit.runner.visualstudio` | Apache-2.0 | Unit and UI test framework (never shipped in SDK runtime) |

No GPL, AGPL, LGPL, or proprietary third-party payment SDK code is included or linked.
