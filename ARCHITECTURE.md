# Architecture

## Design Overview

BanglaHost Universal Donation SDK separates **policy, validation, security, and provider capabilities** from **host UI rendering**, allowing multiple Windows desktop products (Rust, C++, .NET WPF) to share identical behavioral and security invariants.

```text
+-------------------------------------------------------------------+
|                   Host Windows Application                        |
|          (Help -> Support Developer / Diagnostics Export)         |
+---------------------------+---------------------------------------+
                            |
        +-------------------+-------------------+
        v                                       v
+-----------------------+             +-----------------------------+
|  .NET WPF Adapter     |             |  Win32 Native Dialog (Rust) |
|  BanglaHost.Donation  |             |  banglahost-donation-win32  |
|  .Wpf (Light/Dark)    |             |  (Per-DPI, DWM Dark Mode)   |
+-----------+-----------+             +--------------+--------------+
            |                                        |
            v                                        v
+-----------------------+             +-----------------------------+
|  .NET Core SDK        |  P/Invoke   |  Rust Core Engine           |
|  BanglaHost.Donation  |<- optional->|  banglahost-donation-core   |
|  .Core                |  via C ABI  |  + banglahost-donation-ffi  |
+-----------+-----------+             +--------------+--------------+
            |                                        |
            +-------------------+--------------------+
                                v
          +-------------------------------------------+
          |  Safe External Browser Launcher (HTTPS)   |
          |  Win32 ShellExecuteW / UseShellExecute    |
          +---------------------+---------------------+
                                |
          +---------------------+---------------------+
          v                                           v
+-----------------------+             +-----------------------------+
| Phase 1: Hosted URLs  |             | Phase 2 (Optional):         |
| Patreon / Approved GW |             | sdk/serverless (HMAC/Idemp) |
+-----------------------+             +-----------------------------+
```

## Logical Modules

1. **Donation Core** (`models.rs` / `Models.cs`, `lib.rs` / `DonationSdk.cs`):
   - `MinorAmount` integer minor units (`i64` / `long`).
   - `TransactionState` (`NOT_STARTED`, `CHECKOUT_OPENED`, `PENDING`, `COMPLETED`, `FAILED`, `CANCELLED`, `REFUNDED`, `DISPUTED`, `UNKNOWN`).
   - `DonationSdk` / `DonationSdkClient` lifecycle (`Initialize`, `RegisterHostApplication`, `GetProviderCapabilities`, `PrepareCheckout`, `StartCheckout`, `Shutdown`).
2. **Configuration Manager** (`config.rs` / `Configuration.cs`):
   - Schema v1 validation, missing-field safe defaults, depth-limited JSON parsing (`MaxDepth = 32`), and automatic v0-to-v1 migration.
   - Enforces `merchant_approved = true` and allowlist-verified HTTPS URLs before any provider can be enabled.
3. **Provider Abstraction** (`provider.rs` / `Providers.cs`):
   - `DonationProvider` / `IDonationProvider` interface returning explicit `ProviderCapabilities`.
   - `PatreonProvider`, `BangladeshGatewayProvider`, and `GenericApprovedProvider`.
4. **Checkout Launcher & Security Guard** (`launcher.rs`, `security.rs` / `CheckoutLauncher.cs`, `Security.cs`):
   - Strict HTTPS validation, domain allowlist matching, no `cmd.exe` shell invocation, no embedded credentials, no embedded WebView payment collection.
5. **Diagnostics & Logging** (`diagnostics.rs` / `Diagnostics.cs`):
   - Ring-buffered structured event log with automatic regex/pattern redaction of API keys, secrets, tokens, CVV/OTP, and 13–19 digit card numbers.
6. **Optional Phase 2 Serverless** (`sdk/serverless/src/index.mjs`):
   - Independently deployable session creator and HMAC-SHA256 webhook verifier with idempotent event ledger.
