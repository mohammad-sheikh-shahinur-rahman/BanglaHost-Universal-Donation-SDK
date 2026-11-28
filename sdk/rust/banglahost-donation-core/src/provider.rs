//! Provider abstraction, capability negotiation, Patreon & Bangladesh gateway adapters.

use crate::config::{DonationConfiguration, ProviderEntryConfig};
use crate::models::{
    CheckoutRequest, Currency, DonationFrequency, DonorRegion, MinorAmount, SdkError,
};
use crate::security::validate_checkout_url;

/// Explicit capabilities declared by each provider adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderCapabilities {
    pub provider_id: String,
    pub display_name: String,
    pub region: DonorRegion,
    pub enabled: bool,
    pub merchant_approved: bool,
    pub supported_currencies: Vec<Currency>,
    pub supports_one_time: bool,
    pub supports_monthly: bool,
    pub supports_custom_amount: bool,
    pub uses_serverless_session: bool,
    pub limitation_note: String,
    pub cancellation_note: String,
}

/// Common provider abstraction implemented by every payment adapter.
pub trait DonationProvider: Send + Sync {
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn region(&self) -> DonorRegion;
    fn capabilities(&self) -> ProviderCapabilities;

    /// Validates configuration and returns a safe HTTPS checkout URL if supported.
    fn build_checkout_url(
        &self,
        request: &CheckoutRequest,
        rules_min_major: i64,
        rules_max_major: i64,
    ) -> Result<String, SdkError>;
}

/// Official Patreon creator/support page adapter (International).
///
/// Limitations documented honestly:
/// - Monthly membership is natively supported through Patreon's hosted creator/membership page.
/// - One-time support is disabled unless a verified `one_time_checkout_url` and `supports_one_time=true`
///   are configured for an official Patreon commerce/gift offering.
/// - Arbitrary custom amount query parameters are NOT injected because Patreon's public creator URL
///   does not accept arbitrary client-supplied checkout amounts.
pub struct PatreonProvider {
    config: ProviderEntryConfig,
}

impl PatreonProvider {
    pub fn new(config: ProviderEntryConfig) -> Self {
        Self { config }
    }
}

impl DonationProvider for PatreonProvider {
    fn id(&self) -> &str {
        "patreon"
    }

    fn display_name(&self) -> &str {
        "Patreon (International)"
    }

    fn region(&self) -> DonorRegion {
        DonorRegion::International
    }

    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            provider_id: self.id().to_string(),
            display_name: self.display_name().to_string(),
            region: DonorRegion::International,
            enabled: self.config.enabled && self.config.merchant_approved,
            merchant_approved: self.config.merchant_approved,
            supported_currencies: vec![Currency::Usd, Currency::Eur, Currency::Gbp],
            supports_one_time: self.config.supports_one_time
                && !self.config.one_time_checkout_url.trim().is_empty(),
            supports_monthly: self.config.supports_monthly,
            // Static Patreon creator URLs do not reliably support arbitrary custom amounts.
            supports_custom_amount: false,
            uses_serverless_session: false,
            limitation_note: if self.config.supports_one_time
                && !self.config.one_time_checkout_url.trim().is_empty()
            {
                "Checkout opens Patreon in your browser. Tier pricing is managed on Patreon."
                    .to_string()
            } else {
                "Patreon static creator checkout supports monthly membership tiers. One-time and custom amounts are governed by Patreon's hosted tiers."
                    .to_string()
            },
            cancellation_note: "Monthly memberships can be cancelled anytime in your Patreon Membership Settings.".to_string(),
        }
    }

    fn build_checkout_url(
        &self,
        request: &CheckoutRequest,
        rules_min_major: i64,
        rules_max_major: i64,
    ) -> Result<String, SdkError> {
        let caps = self.capabilities();
        ensure_common_preconditions(&caps, request, rules_min_major, rules_max_major)?;

        let raw_url = match request.frequency {
            DonationFrequency::Monthly => self.config.checkout_url.trim(),
            DonationFrequency::OneTime => self.config.one_time_checkout_url.trim(),
        };
        let validated = validate_checkout_url(raw_url, &self.config.allowed_domains)?;
        Ok(validated.raw)
    }
}

/// Bangladesh local payment gateway adapter (SSLCOMMERZ, aamarPay, or approved local gateway).
///
/// Strictly disabled by default until merchant eligibility, written voluntary-support
/// approval, settlement terms, and verified HTTPS endpoints are configured.
pub struct BangladeshGatewayProvider {
    config: ProviderEntryConfig,
}

impl BangladeshGatewayProvider {
    pub fn new(config: ProviderEntryConfig) -> Self {
        Self { config }
    }
}

impl DonationProvider for BangladeshGatewayProvider {
    fn id(&self) -> &str {
        self.config.provider.as_str()
    }

    fn display_name(&self) -> &str {
        match self.config.provider.as_str() {
            "sslcommerz" => "SSLCOMMERZ (Bangladesh)",
            "aamarpay" => "aamarPay (Bangladesh)",
            _ => "Approved Bangladesh Gateway",
        }
    }

    fn region(&self) -> DonorRegion {
        DonorRegion::Bangladesh
    }

    fn capabilities(&self) -> ProviderCapabilities {
        let uses_serverless = !self.config.session_endpoint_url.trim().is_empty();
        ProviderCapabilities {
            provider_id: self.id().to_string(),
            display_name: self.display_name().to_string(),
            region: DonorRegion::Bangladesh,
            enabled: self.config.enabled && self.config.merchant_approved,
            merchant_approved: self.config.merchant_approved,
            supported_currencies: vec![Currency::Bdt],
            supports_one_time: self.config.supports_one_time,
            supports_monthly: self.config.supports_monthly,
            supports_custom_amount: self.config.supports_custom_amount && uses_serverless,
            uses_serverless_session: uses_serverless,
            limitation_note: if !self.config.enabled || !self.config.merchant_approved {
                "Bangladesh gateway is currently unavailable pending merchant approval and gateway configuration."
                    .to_string()
            } else if uses_serverless {
                "BDT checkout session is created via the configured HTTPS serverless endpoint."
                    .to_string()
            } else {
                "Static hosted gateway checkout in BDT. Recurring billing and arbitrary custom amounts require an approved serverless session endpoint."
                    .to_string()
            },
            cancellation_note: "If recurring support is enabled by your gateway mandate, cancel directly through your gateway receipt link or bank/MFS portal.".to_string(),
        }
    }

    fn build_checkout_url(
        &self,
        request: &CheckoutRequest,
        rules_min_major: i64,
        rules_max_major: i64,
    ) -> Result<String, SdkError> {
        let caps = self.capabilities();
        ensure_common_preconditions(&caps, request, rules_min_major, rules_max_major)?;

        // In Phase 1 backend-free mode, return the pre-approved static HTTPS checkout URL.
        // In Phase 2 serverless mode, the host/serverless client calls `session_endpoint_url`
        // to obtain a single-use gateway URL and validates it against `allowed_domains`.
        let candidate = self.config.checkout_url.trim();
        if candidate.is_empty() {
            return Err(SdkError::ProviderUnavailable(
                "No static checkout URL configured; dynamic payment requires Phase 2 serverless session creation."
                    .to_string(),
            ));
        }
        let validated = validate_checkout_url(candidate, &self.config.allowed_domains)?;
        Ok(validated.raw)
    }
}

/// Generic approved hosted provider adapter for future legally approved payment providers.
pub struct GenericApprovedProvider {
    region: DonorRegion,
    config: ProviderEntryConfig,
}

impl GenericApprovedProvider {
    pub fn new(region: DonorRegion, config: ProviderEntryConfig) -> Self {
        Self { region, config }
    }
}

impl DonationProvider for GenericApprovedProvider {
    fn id(&self) -> &str {
        self.config.provider.as_str()
    }

    fn display_name(&self) -> &str {
        self.config.provider.as_str()
    }

    fn region(&self) -> DonorRegion {
        self.region
    }

    fn capabilities(&self) -> ProviderCapabilities {
        let currencies = match self.region {
            DonorRegion::International => vec![Currency::Usd, Currency::Eur, Currency::Gbp],
            DonorRegion::Bangladesh => vec![Currency::Bdt],
        };
        ProviderCapabilities {
            provider_id: self.id().to_string(),
            display_name: self.display_name().to_string(),
            region: self.region,
            enabled: self.config.enabled && self.config.merchant_approved,
            merchant_approved: self.config.merchant_approved,
            supported_currencies: currencies,
            supports_one_time: self.config.supports_one_time,
            supports_monthly: self.config.supports_monthly,
            supports_custom_amount: self.config.supports_custom_amount,
            uses_serverless_session: !self.config.session_endpoint_url.trim().is_empty(),
            limitation_note: "External hosted checkout handled by approved provider.".to_string(),
            cancellation_note: "Recurring contributions can be cancelled through the payment provider."
                .to_string(),
        }
    }

    fn build_checkout_url(
        &self,
        request: &CheckoutRequest,
        rules_min_major: i64,
        rules_max_major: i64,
    ) -> Result<String, SdkError> {
        let caps = self.capabilities();
        ensure_common_preconditions(&caps, request, rules_min_major, rules_max_major)?;
        let validated =
            validate_checkout_url(self.config.checkout_url.trim(), &self.config.allowed_domains)?;
        Ok(validated.raw)
    }
}

fn ensure_common_preconditions(
    caps: &ProviderCapabilities,
    request: &CheckoutRequest,
    rules_min_major: i64,
    rules_max_major: i64,
) -> Result<(), SdkError> {
    if !caps.merchant_approved || !caps.enabled {
        return Err(SdkError::Disabled(format!(
            "{} is disabled or awaiting merchant approval.",
            caps.display_name
        )));
    }
    if request.region != caps.region {
        return Err(SdkError::UnsupportedCapability(format!(
            "{} does not serve {:?} region.",
            caps.display_name, request.region
        )));
    }
    if !caps.supported_currencies.contains(&request.amount.currency) {
        return Err(SdkError::UnsupportedCapability(format!(
            "{} does not support currency {}.",
            caps.display_name,
            request.amount.currency.code()
        )));
    }
    match request.frequency {
        DonationFrequency::OneTime if !caps.supports_one_time => {
            return Err(SdkError::UnsupportedCapability(format!(
                "{} does not support one-time contributions in the current configuration.",
                caps.display_name
            )));
        }
        DonationFrequency::Monthly => {
            if !caps.supports_monthly {
                return Err(SdkError::UnsupportedCapability(format!(
                    "{} does not support monthly recurring contributions.",
                    caps.display_name
                )));
            }
            if !request.recurring_consent_acknowledged {
                return Err(SdkError::Validation(
                    "Explicit donor consent is required before opening a monthly recurring checkout."
                        .to_string(),
                ));
            }
        }
        _ => {}
    }
    if request.is_custom_amount && !caps.supports_custom_amount {
        return Err(SdkError::UnsupportedCapability(format!(
            "{} does not support custom amount checkout in static hosted mode.",
            caps.display_name
        )));
    }

    let min_minor = MinorAmount::from_major(rules_min_major, request.amount.currency)?.minor_units;
    let max_minor = MinorAmount::from_major(rules_max_major, request.amount.currency)?.minor_units;
    if request.amount.minor_units < min_minor || request.amount.minor_units > max_minor {
        return Err(SdkError::Validation(format!(
            "Amount {} {} must be between {} and {}.",
            request.amount.currency.code(),
            request.amount.format_decimal(),
            rules_min_major,
            rules_max_major
        )));
    }

    Ok(())
}

/// Builds the appropriate provider adapter for the selected region from configuration.
pub fn create_provider_for_region(
    config: &DonationConfiguration,
    region: DonorRegion,
) -> Box<dyn DonationProvider> {
    match region {
        DonorRegion::International => {
            let entry = config.providers.international.clone();
            if entry.provider == "patreon" {
                Box::new(PatreonProvider::new(entry))
            } else {
                Box::new(GenericApprovedProvider::new(DonorRegion::International, entry))
            }
        }
        DonorRegion::Bangladesh => {
            let entry = config.providers.bangladesh.clone();
            if matches!(
                entry.provider.as_str(),
                "sslcommerz" | "aamarpay" | "local_gateway"
            ) {
                Box::new(BangladeshGatewayProvider::new(entry))
            } else {
                Box::new(GenericApprovedProvider::new(DonorRegion::Bangladesh, entry))
            }
        }
    }
}
