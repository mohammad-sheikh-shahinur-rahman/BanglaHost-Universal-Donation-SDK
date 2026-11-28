# Testing Guide

## Automated Test Suites

### 1. Rust Core, FFI & Win32 State Tests
```powershell
cd sdk\rust
cargo test --offline --workspace
```
Covers:
- Integer minor-unit decimal parsing (`NaN`, `Infinity`, negative, zero, scientific notation, >2 decimals).
- v0-to-v1 configuration migration and safe defaults.
- Unapproved provider rejection (`merchant_approved: false`).
- HTTPS/domain allowlist bypass rejection (`http://`, `file://`, `javascript:`, `evil-patreon.com`, `patreon.com.evil.com`, `user:pass@`, `127.0.0.1`, query secrets).
- Patreon monthly consent enforcement and custom-amount restriction.
- Disabled Bangladesh gateway rejection.
- Browser launch error propagation and graceful shutdown.
- HMAC-SHA256 webhook verification, idempotency, and log redaction.
- C99 FFI lifecycle & Win32 dialog state.

### 2. .NET Core & WPF UI Tests
```powershell
cd sdk\dotnet
dotnet test BanglaHost.Donation.slnx -c Release
```
Covers all Core/Security/Provider/Multi-Host behaviors plus STA-thread WPF UI verification of Light/Dark themes, offline banner/blocking, disabled Bangladesh state, BDT presets, and UI Automation accessibility names.

### 3. Optional Phase 2 Serverless Tests
```powershell
cd sdk\serverless
node --test test\*.test.mjs
```
Covers merchant approval enforcement, server-side integer minor-unit validation, constant-time HMAC-SHA256 webhook signature checks, and duplicate event idempotency.

## Payment Testing Policy
- Always use provider sandbox environments (`environment: "sandbox"`).
- Never execute real-money transactions in automated tests.
