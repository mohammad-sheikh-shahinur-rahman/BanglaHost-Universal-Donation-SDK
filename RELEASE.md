# Release Guide

## Building Release Artifacts

Run the automated release script from the repository root:

```powershell
.\scripts\build-release.ps1
```

This script:
1. Runs all Rust, .NET, and Serverless automated test suites (aborting on any failure).
2. Builds Rust Release targets (`banglahost_donation_core`, `banglahost_donation_ffi.dll`, `banglahost_donation_win32`, `banglahost-sample-rust.exe`).
3. Packs `.NET` NuGet packages (`BanglaHost.Donation.Core.1.0.0.nupkg` and `BanglaHost.Donation.Wpf.1.0.0.nupkg`) and builds `BanglaHost.SampleHost.Wpf`.
4. Stages all release artifacts, C99 header (`banglahost_donation.h`), config templates, license, and notices into `dist/`.

## Versioning Policy

- Follows Semantic Versioning (`MAJOR.MINOR.PATCH`).
- `schema_version` in configuration is incremented only for breaking schema changes, with forward migration preserved.
