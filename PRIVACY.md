# Privacy & Transparency

## Data Minimization

BanglaHost Universal Donation SDK collects **zero personal donor information** inside the desktop application:
- No donor name, email address, phone number, billing address, or tax ID fields are collected.
- No card numbers, CVV, PINs, OTPs, or banking credentials are ever collected, transmitted, or stored.
- No analytics beacons or unauthorized background network calls are made by the desktop SDK.

## Required User Disclosures (Enforced in UI)

Every support dialog displays clear, plain-language disclosures:
1. Contributions are **voluntary** and support software development and maintenance.
2. **No purchase is required** to use the software.
3. Contributions are **not charitable or tax-deductible** donations.
4. Payments are processed **externally in the user's browser** by the selected third-party provider; provider fees and currency conversion may apply.
5. Monthly recurring contributions require **explicit checkbox consent** before opening checkout and can be cancelled anytime via the provider.
6. Refunds are governed by the external provider's rules and applicable law, with direct links to Privacy Policy, Terms, and Refund/Recurring Info.

## Diagnostics Privacy

When a user exports diagnostics JSON (`export_diagnostics_json` / `ExportDiagnosticsJson`), the payload contains only SDK lifecycle, configuration validation status, provider capability decisions, and sanitized error messages with any accidental credential or card-number patterns redacted.
