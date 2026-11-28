# Provider Integration & Legal Prerequisites

## Decision Logic

1. **International donor** → routes to `providers.international` (e.g., `PatreonProvider`).
2. **Bangladesh donor** → routes to `providers.bangladesh` (e.g., `BangladeshGatewayProvider`).
3. **Unsupported currency / frequency / custom amount** → disabled dynamically in UI and rejected with `UnsupportedCapability` in core.
4. **Provider disabled or unapproved** → UI displays disabled/awaiting-approval notice and blocks checkout launch (`SdkError::Disabled` / `DonationErrorCode.Disabled`).
5. **Network unavailable** → UI displays offline warning and disables checkout launch.

## International Provider: Patreon

### Supported Features (Phase 1 Static Creator URL)
- Opens the official Patreon creator/membership page (`https://www.patreon.com/<creator>`) in the user's default browser.
- Supports **Monthly** recurring memberships configured on Patreon (`supports_monthly: true`).
- Supports `USD`, `EUR`, and `GBP` as handled by Patreon's hosted checkout.

### Limitations & Honest Disclosures
- **One-time support**: Disabled by default (`supports_one_time: false`) unless an officially supported Patreon one-time purchase/support URL (`one_time_checkout_url`) is configured.
- **Custom amounts**: Disabled (`supports_custom_amount: false`) in static URL mode because Patreon's public creator URL does not accept arbitrary client-injected checkout amounts.
- **Tax & Legal**: Contributions support software development; they are **not** charitable tax-deductible donations and are **not** tied to locked premium features.
- **API Policy**: Does not reverse-engineer private Patreon endpoints.

## Bangladesh Providers: SSLCOMMERZ and aamarPay

### Mandatory Pre-Activation Verification Checklist
Neither `sslcommerz` nor `aamarpay` may be activated (`enabled: true`, `merchant_approved: true`) until BanglaHost obtains written merchant confirmation covering:
1. **Merchant Eligibility**: Trade license / sole proprietorship / entity documentation accepted by the gateway.
2. **Voluntary Developer Support Approval**: Written confirmation that accepting voluntary software-development contributions is permitted under the merchant category code (MCC) — **never disguise donations as physical/digital product sales**.
3. **Currency & Card Acceptance**: Confirmation of BDT settlement, local MFS (bKash/Nagad/Rocket), and international Visa/Mastercard acceptance if applicable.
4. **Personal vs Business Settlement**: Confirmation of eligible settlement bank account type.
5. **Recurring Billing Support**: Standard SSLCOMMERZ / aamarPay hosted checkouts are **one-time** by default (`supports_monthly: false`). Recurring billing requires explicit tokenized/mandate approval.
6. **Custom Amount Support**: Requires Phase 2 serverless session creation (`session_endpoint_url`) where the server validates amount bounds and currency (`BDT`) before creating the gateway session (`supports_custom_amount` is automatically forced `false` in Core unless `session_endpoint_url` is configured).
7. **Refund & Dispute Procedures**: Merchant dashboard refund SLA and chargeback handling policy documented in `refund_policy_url`.

> **Important:** Accessibility of an international provider's website from Bangladesh does **not** mean that provider supports local Bangladesh payment rails or BDT settlement.
