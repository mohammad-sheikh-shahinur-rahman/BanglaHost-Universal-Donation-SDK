# Contributing to BanglaHost Universal Donation SDK

Thank you for helping improve BanglaHost Universal Donation SDK.

## Security & Compliance Non-Negotiables

Contributions must strictly preserve these invariants:

1. **No card or banking data collection** inside desktop UIs or SDK APIs.
2. **No embedded secrets** (API secrets, store passwords, signing keys) in code, resources, or templates.
3. **No fake payment confirmation** — browser launch transitions only to `CHECKOUT_OPENED`, never `COMPLETED`.
4. **No unapproved provider activation** — Bangladesh local gateways must remain disabled unless `merchant_approved: true` and allowlisted HTTPS endpoints are explicitly configured.
5. **Zero third-party runtime dependencies** unless explicitly reviewed for MIT-compatible licensing and security impact.

## Development Workflow

1. Fork the repository and create a feature branch from `main`.
2. Ensure all automated tests pass before opening a pull request:
   - `cd sdk\rust && cargo test --offline --workspace`
   - `cd sdk\dotnet && dotnet test BanglaHost.Donation.slnx -c Release`
   - `cd sdk\serverless && node --test test\*.test.mjs`
3. Update relevant documentation (`SECURITY.md`, `CONFIGURATION.md`, `CHANGELOG.md`) when changing schemas or security behavior.
