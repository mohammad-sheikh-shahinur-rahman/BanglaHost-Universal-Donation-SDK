# Configuration Reference

Configuration templates live in `config/donation.config.template.json` and `config/donation.config.dev.example.json`.

## Schema v1 Fields

- `schema_version` (`integer`, required in v1; missing defaults to `0` and auto-migrates to `1`): Must be `0` or `1`.
- `environment` (`string`, default `"production"`): One of `"production"`, `"sandbox"`, `"staging"`, `"development"`.
- `brand`:
  - `name` (`string`, default `"BanglaHost"`)
  - `support_url`, `privacy_policy_url`, `terms_url`, `refund_policy_url` (`string`, HTTPS URLs)
  - `accent_color_hex` (`string`, `#RRGGBB`, default `"#0067C0"`)
  - `support_message` (`string`)
- `donation`:
  - `enabled` (`bool`, default `true`)
  - `one_time` (`bool`, default `true`)
  - `monthly` (`bool`, default `true`)
  - `custom_amount` (`bool`, default `true`)
  - `default_currency` (`string`: `"USD"`, `"BDT"`, `"EUR"`, `"GBP"`)
  - `minimum_amount` (`integer`, major units, default `1`, must be `> 0`)
  - `maximum_amount` (`integer`, major units, default `500`, must be `>= minimum_amount` and `<= 100000`)
  - `preset_amounts_usd` (`integer[]`, default `[1, 5, 10, 25, 50]`)
  - `preset_amounts_bdt` (`integer[]`, default `[100, 500, 1000, 2500, 5000]`)
- `providers.international` & `providers.bangladesh`:
  - `enabled` (`bool`, default `false`)
  - `provider` (`string`: `"patreon"`, `"sslcommerz"`, `"aamarpay"`, or approved custom ID)
  - `checkout_url` (`string`, HTTPS URL matching `allowed_domains`)
  - `one_time_checkout_url` (`string`, optional HTTPS URL for one-time support)
  - `session_endpoint_url` (`string`, optional Phase 2 serverless HTTPS endpoint)
  - `supports_one_time`, `supports_monthly`, `supports_custom_amount` (`bool`)
  - `allowed_domains` (`string[]`)
  - `merchant_approved` (`bool`, **must be `true` when `enabled` is `true`**)

## Schema Migration (v0 → v1)

Legacy configurations lacking `schema_version` (and optionally containing a top-level `patreon_url`) are automatically migrated in memory to `schema_version: 1` with `providers.international.enabled = false` until explicitly reviewed, approved, and enabled.
