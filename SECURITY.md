# Security Specification

## Threat Model & Controls

| Control | Implementation | Verification |
| :--- | :--- | :--- |
| **HTTPS-Only Checkout** | Rejects `http://`, `file://`, `javascript:`, `data:`, non-443 ports, and whitespace/control chars in `validate_checkout_url` / `SecurityGuard.ValidateCheckoutUrl`. | Automated unit tests in Rust & .NET |
| **Domain Allowlisting** | Host must match `allowed_domains` exactly or as a strict subdomain (`host == p \|\| host.ends_with(".p")`), preventing `evil-patreon.com` and `patreon.com.evil.com` bypasses. | Automated security tests |
| **Credential & SSRF Prevention** | Rejects `userinfo@` in URLs, IPv4/IPv6 literals, `.localhost`, `.local`, `.invalid`, and forbidden secret/card query parameters (`api_key=`, `store_passwd=`, `cvv=`, etc.). | Automated security tests |
| **Safe Browser Launch** | Uses Win32 `ShellExecuteW(..., "open", url, ...)` in Rust and `ProcessStartInfo { UseShellExecute = true }` in .NET after validation. Never spawns `cmd.exe`. | Code audit & mock launcher tests |
| **No Embedded Secrets** | Desktop binaries and configs store only public hosted URLs. Gateway merchant passwords/signing keys live strictly in Phase 2 serverless environment variables. | Config validation & static audit |
| **No Card Data Collection** | SDK UI contains zero card, CVV, OTP, or banking password inputs, and never embeds WebViews for payment forms. | UI & codebase audit |
| **Log Redaction** | `redact_sensitive_text` / `SensitiveDataRedactor` strips secret key/value pairs (`store_passwd`, `signature_key`, `api_key`, `bearer`, `cvv`, `otp`) and 13–19 digit PAN sequences. | Automated redaction tests |
| **Webhook Integrity (Phase 2)** | Constant-time HMAC-SHA256 verification (`verify_hmac_sha256_hex` / `CryptographicOperations.FixedTimeEquals` / `crypto.timingSafeEqual`) + idempotent event ledger. | Rust, .NET, and Node tests |
| **Monetary Precision** | All currency calculations use integer minor units (`i64` / `long`), rejecting `NaN`, `Infinity`, scientific notation, negative/zero, and >2 decimal places. | Unit tests in Rust & .NET |
| **JSON DoS Guard** | Configuration parsers enforce maximum nesting depth of 32 and reject trailing data or invalid schema versions. | Configuration tests |
