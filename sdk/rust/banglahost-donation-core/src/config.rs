//! Versioned configuration manager with schema validation, safe defaults, and v0->v1 migration.

use std::collections::BTreeMap;

use crate::json::{parse_json, JsonValue};
use crate::models::{Currency, SdkError};
use crate::security::{validate_checkout_url, validate_policy_url};

pub const CURRENT_SCHEMA_VERSION: i64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrandConfig {
    pub name: String,
    pub support_url: String,
    pub privacy_policy_url: String,
    pub terms_url: String,
    pub refund_policy_url: String,
    pub accent_color_hex: String,
    pub support_message: String,
}

impl Default for BrandConfig {
    fn default() -> Self {
        Self {
            name: "BanglaHost".to_string(),
            support_url: String::new(),
            privacy_policy_url: String::new(),
            terms_url: String::new(),
            refund_policy_url: String::new(),
            accent_color_hex: "#0067C0".to_string(),
            support_message: "Contributions are voluntary and support ongoing Windows software development and maintenance.".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DonationRulesConfig {
    pub enabled: bool,
    pub one_time: bool,
    pub monthly: bool,
    pub custom_amount: bool,
    pub default_currency: Currency,
    pub minimum_amount_major: i64,
    pub maximum_amount_major: i64,
    pub preset_amounts_usd: Vec<i64>,
    pub preset_amounts_bdt: Vec<i64>,
}

impl Default for DonationRulesConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            one_time: true,
            monthly: true,
            custom_amount: true,
            default_currency: Currency::Usd,
            minimum_amount_major: 1,
            maximum_amount_major: 500,
            preset_amounts_usd: vec![1, 5, 10, 25, 50],
            preset_amounts_bdt: vec![100, 500, 1000, 2500, 5000],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderEntryConfig {
    pub enabled: bool,
    pub provider: String,
    pub checkout_url: String,
    pub one_time_checkout_url: String,
    pub session_endpoint_url: String,
    pub supports_one_time: bool,
    pub supports_monthly: bool,
    pub supports_custom_amount: bool,
    pub allowed_domains: Vec<String>,
    pub merchant_approved: bool,
}

impl ProviderEntryConfig {
    pub fn default_international() -> Self {
        Self {
            enabled: false,
            provider: "patreon".to_string(),
            checkout_url: String::new(),
            one_time_checkout_url: String::new(),
            session_endpoint_url: String::new(),
            supports_one_time: false,
            supports_monthly: true,
            supports_custom_amount: false,
            allowed_domains: vec!["www.patreon.com".to_string(), "patreon.com".to_string()],
            merchant_approved: false,
        }
    }

    pub fn default_bangladesh() -> Self {
        Self {
            enabled: false,
            provider: "sslcommerz".to_string(),
            checkout_url: String::new(),
            one_time_checkout_url: String::new(),
            session_endpoint_url: String::new(),
            supports_one_time: true,
            supports_monthly: false,
            supports_custom_amount: false,
            allowed_domains: vec![
                "sandbox.sslcommerz.com".to_string(),
                "securepay.sslcommerz.com".to_string(),
            ],
            merchant_approved: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvidersConfig {
    pub international: ProviderEntryConfig,
    pub bangladesh: ProviderEntryConfig,
}

impl Default for ProvidersConfig {
    fn default() -> Self {
        Self {
            international: ProviderEntryConfig::default_international(),
            bangladesh: ProviderEntryConfig::default_bangladesh(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DonationConfiguration {
    pub schema_version: i64,
    pub environment: String,
    pub brand: BrandConfig,
    pub donation: DonationRulesConfig,
    pub providers: ProvidersConfig,
    pub migrated_from_version: Option<i64>,
}

impl Default for DonationConfiguration {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            environment: "production".to_string(),
            brand: BrandConfig::default(),
            donation: DonationRulesConfig::default(),
            providers: ProvidersConfig::default(),
            migrated_from_version: None,
        }
    }
}

impl DonationConfiguration {
    /// Parses, migrates (if v0/legacy), applies safe defaults, and validates a JSON configuration string.
    pub fn from_json_str(raw: &str) -> Result<Self, SdkError> {
        let parsed = parse_json(raw).map_err(|e| SdkError::Configuration(e.to_string()))?;
        let root = parsed
            .as_object()
            .ok_or_else(|| SdkError::Configuration("Configuration root must be a JSON object.".to_string()))?;

        let raw_version = match root.get("schema_version") {
            None => 0, // Legacy unversioned config -> migrate v0 -> v1
            Some(v) => v.as_i64().ok_or_else(|| {
                SdkError::Configuration("schema_version must be an integer.".to_string())
            })?,
        };

        if raw_version < 0 || raw_version > CURRENT_SCHEMA_VERSION {
            return Err(SdkError::Configuration(format!(
                "Unsupported schema_version {raw_version}. Supported versions: 0..={CURRENT_SCHEMA_VERSION}."
            )));
        }

        let mut cfg = Self::default();
        cfg.schema_version = CURRENT_SCHEMA_VERSION;
        if raw_version < CURRENT_SCHEMA_VERSION {
            cfg.migrated_from_version = Some(raw_version);
        }

        if let Some(env) = get_opt_string(root, "environment")? {
            let e = env.trim().to_ascii_lowercase();
            if !matches!(e.as_str(), "production" | "sandbox" | "staging" | "development") {
                return Err(SdkError::Configuration(format!(
                    "Unsupported environment '{env}'."
                )));
            }
            cfg.environment = e;
        }

        if let Some(brand_val) = root.get("brand") {
            let brand_obj = brand_val
                .as_object()
                .ok_or_else(|| SdkError::Configuration("'brand' must be a JSON object.".to_string()))?;
            if let Some(v) = get_opt_string(brand_obj, "name")? {
                if !v.trim().is_empty() {
                    cfg.brand.name = v.trim().to_string();
                }
            }
            if let Some(v) = get_opt_string(brand_obj, "support_url")? {
                cfg.brand.support_url = v.trim().to_string();
            }
            if let Some(v) = get_opt_string(brand_obj, "privacy_policy_url")? {
                cfg.brand.privacy_policy_url = v.trim().to_string();
            }
            if let Some(v) = get_opt_string(brand_obj, "terms_url")? {
                cfg.brand.terms_url = v.trim().to_string();
            }
            if let Some(v) = get_opt_string(brand_obj, "refund_policy_url")? {
                cfg.brand.refund_policy_url = v.trim().to_string();
            }
            if let Some(v) = get_opt_string(brand_obj, "accent_color_hex")? {
                if is_valid_hex_color(v.trim()) {
                    cfg.brand.accent_color_hex = v.trim().to_string();
                } else {
                    return Err(SdkError::Configuration(
                        "brand.accent_color_hex must be #RRGGBB.".to_string(),
                    ));
                }
            }
            if let Some(v) = get_opt_string(brand_obj, "support_message")? {
                if !v.trim().is_empty() {
                    cfg.brand.support_message = v.trim().to_string();
                }
            }
        }

        if let Some(don_val) = root.get("donation") {
            let don_obj = don_val
                .as_object()
                .ok_or_else(|| SdkError::Configuration("'donation' must be a JSON object.".to_string()))?;
            if let Some(b) = get_opt_bool(don_obj, "enabled")? {
                cfg.donation.enabled = b;
            }
            if let Some(b) = get_opt_bool(don_obj, "one_time")? {
                cfg.donation.one_time = b;
            }
            if let Some(b) = get_opt_bool(don_obj, "monthly")? {
                cfg.donation.monthly = b;
            }
            if let Some(b) = get_opt_bool(don_obj, "custom_amount")? {
                cfg.donation.custom_amount = b;
            }
            if let Some(c) = get_opt_string(don_obj, "default_currency")? {
                cfg.donation.default_currency = Currency::parse(&c).ok_or_else(|| {
                    SdkError::Configuration(format!("Unsupported default_currency '{c}'."))
                })?;
            }
            if let Some(min_v) = get_opt_i64(don_obj, "minimum_amount")? {
                cfg.donation.minimum_amount_major = min_v;
            }
            if let Some(max_v) = get_opt_i64(don_obj, "maximum_amount")? {
                cfg.donation.maximum_amount_major = max_v;
            }
            if let Some(arr) = don_obj.get("preset_amounts_usd") {
                cfg.donation.preset_amounts_usd = parse_positive_i64_array(arr, "preset_amounts_usd")?;
            }
            if let Some(arr) = don_obj.get("preset_amounts_bdt") {
                cfg.donation.preset_amounts_bdt = parse_positive_i64_array(arr, "preset_amounts_bdt")?;
            }
        }

        // Legacy v0 support: top-level `patreon_url` field gets migrated cleanly into providers.international
        if raw_version == 0 {
            if let Some(legacy_url) = get_opt_string(root, "patreon_url")? {
                if !legacy_url.trim().is_empty() {
                    cfg.providers.international.checkout_url = legacy_url.trim().to_string();
                }
            }
        }

        if let Some(prov_val) = root.get("providers") {
            let prov_obj = prov_val
                .as_object()
                .ok_or_else(|| SdkError::Configuration("'providers' must be a JSON object.".to_string()))?;
            if let Some(intl_val) = prov_obj.get("international") {
                let intl_obj = intl_val.as_object().ok_or_else(|| {
                    SdkError::Configuration("'providers.international' must be a JSON object.".to_string())
                })?;
                apply_provider_overrides(&mut cfg.providers.international, intl_obj)?;
            }
            if let Some(bd_val) = prov_obj.get("bangladesh") {
                let bd_obj = bd_val.as_object().ok_or_else(|| {
                    SdkError::Configuration("'providers.bangladesh' must be a JSON object.".to_string())
                })?;
                apply_provider_overrides(&mut cfg.providers.bangladesh, bd_obj)?;
            }
        }

        cfg.validate()?;
        Ok(cfg)
    }

    pub fn validate(&self) -> Result<(), SdkError> {
        if self.donation.minimum_amount_major <= 0 {
            return Err(SdkError::Configuration(
                "donation.minimum_amount must be greater than 0.".to_string(),
            ));
        }
        if self.donation.maximum_amount_major < self.donation.minimum_amount_major {
            return Err(SdkError::Configuration(
                "donation.maximum_amount must be >= donation.minimum_amount.".to_string(),
            ));
        }
        if self.donation.maximum_amount_major > 100_000 {
            return Err(SdkError::Configuration(
                "donation.maximum_amount exceeds safety cap (100000).".to_string(),
            ));
        }

        for url in [
            &self.brand.support_url,
            &self.brand.privacy_policy_url,
            &self.brand.terms_url,
            &self.brand.refund_policy_url,
        ] {
            if !url.is_empty() && !url.contains("example.invalid") {
                validate_policy_url(url)?;
            }
        }

        validate_provider_entry("international", &self.providers.international)?;
        validate_provider_entry("bangladesh", &self.providers.bangladesh)?;
        Ok(())
    }
}

fn validate_provider_entry(region: &str, entry: &ProviderEntryConfig) -> Result<(), SdkError> {
    if !entry.enabled {
        return Ok(());
    }
    if !entry.merchant_approved {
        return Err(SdkError::Configuration(format!(
            "Provider '{region}' ({}) cannot be enabled without merchant_approved=true.",
            entry.provider
        )));
    }
    if entry.checkout_url.trim().is_empty() && entry.session_endpoint_url.trim().is_empty() {
        return Err(SdkError::Configuration(format!(
            "Enabled provider '{region}' ({}) must specify a verified checkout_url or session_endpoint_url.",
            entry.provider
        )));
    }
    if !entry.checkout_url.trim().is_empty() {
        validate_checkout_url(&entry.checkout_url, &entry.allowed_domains)?;
    }
    if !entry.one_time_checkout_url.trim().is_empty() {
        validate_checkout_url(&entry.one_time_checkout_url, &entry.allowed_domains)?;
    }
    if !entry.session_endpoint_url.trim().is_empty() {
        validate_policy_url(&entry.session_endpoint_url)?;
    }
    Ok(())
}

fn apply_provider_overrides(
    target: &mut ProviderEntryConfig,
    obj: &BTreeMap<String, JsonValue>,
) -> Result<(), SdkError> {
    if let Some(b) = get_opt_bool(obj, "enabled")? {
        target.enabled = b;
    }
    if let Some(s) = get_opt_string(obj, "provider")? {
        if !s.trim().is_empty() {
            target.provider = s.trim().to_ascii_lowercase();
            // Apply safe default domain allowlist when provider changes and allowed_domains wasn't explicitly set
            if !obj.contains_key("allowed_domains") {
                target.allowed_domains = default_domains_for_provider(&target.provider);
            }
        }
    }
    if let Some(s) = get_opt_string(obj, "checkout_url")? {
        target.checkout_url = s.trim().to_string();
    }
    if let Some(s) = get_opt_string(obj, "one_time_checkout_url")? {
        target.one_time_checkout_url = s.trim().to_string();
    }
    if let Some(s) = get_opt_string(obj, "session_endpoint_url")? {
        target.session_endpoint_url = s.trim().to_string();
    }
    if let Some(b) = get_opt_bool(obj, "supports_one_time")? {
        target.supports_one_time = b;
    }
    if let Some(b) = get_opt_bool(obj, "supports_monthly")? {
        target.supports_monthly = b;
    }
    if let Some(b) = get_opt_bool(obj, "supports_custom_amount")? {
        target.supports_custom_amount = b;
    }
    if let Some(b) = get_opt_bool(obj, "merchant_approved")? {
        target.merchant_approved = b;
    }
    if let Some(arr_val) = obj.get("allowed_domains") {
        let arr = arr_val
            .as_array()
            .ok_or_else(|| SdkError::Configuration("allowed_domains must be an array.".to_string()))?;
        let mut domains = Vec::new();
        for item in arr {
            let s = item
                .as_str()
                .ok_or_else(|| SdkError::Configuration("allowed_domains items must be strings.".to_string()))?;
            if !s.trim().is_empty() {
                domains.push(s.trim().to_ascii_lowercase());
            }
        }
        target.allowed_domains = domains;
    }
    Ok(())
}

fn default_domains_for_provider(provider: &str) -> Vec<String> {
    match provider {
        "patreon" => vec!["www.patreon.com".to_string(), "patreon.com".to_string()],
        "sslcommerz" => vec![
            "sandbox.sslcommerz.com".to_string(),
            "securepay.sslcommerz.com".to_string(),
        ],
        "aamarpay" => vec![
            "sandbox.aamarpay.com".to_string(),
            "secure.aamarpay.com".to_string(),
        ],
        _ => Vec::new(),
    }
}

fn get_opt_string(obj: &BTreeMap<String, JsonValue>, key: &str) -> Result<Option<String>, SdkError> {
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_str()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| SdkError::Configuration(format!("'{key}' must be a string."))),
    }
}

fn get_opt_bool(obj: &BTreeMap<String, JsonValue>, key: &str) -> Result<Option<bool>, SdkError> {
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_bool()
            .map(Some)
            .ok_or_else(|| SdkError::Configuration(format!("'{key}' must be a boolean."))),
    }
}

fn get_opt_i64(obj: &BTreeMap<String, JsonValue>, key: &str) -> Result<Option<i64>, SdkError> {
    match obj.get(key) {
        None | Some(JsonValue::Null) => Ok(None),
        Some(v) => v
            .as_i64()
            .map(Some)
            .ok_or_else(|| SdkError::Configuration(format!("'{key}' must be an integer."))),
    }
}

fn parse_positive_i64_array(val: &JsonValue, key: &str) -> Result<Vec<i64>, SdkError> {
    let arr = val
        .as_array()
        .ok_or_else(|| SdkError::Configuration(format!("'{key}' must be an array.")))?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let n = item
            .as_i64()
            .ok_or_else(|| SdkError::Configuration(format!("'{key}' items must be integers.")))?;
        if n <= 0 {
            return Err(SdkError::Configuration(format!(
                "'{key}' items must be positive."
            )));
        }
        out.push(n);
    }
    Ok(out)
}

fn is_valid_hex_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].bytes().all(|b| b.is_ascii_hexdigit())
}
