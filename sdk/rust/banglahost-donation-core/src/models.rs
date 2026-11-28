//! Core domain types, minor-unit monetary representation, and explicit transaction states.

use std::fmt;

/// Supported ISO-4217 currencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Currency {
    Usd,
    Bdt,
    Eur,
    Gbp,
}

impl Currency {
    /// Parses a currency code (case-insensitive).
    pub fn parse(code: &str) -> Option<Self> {
        match code.trim().to_ascii_uppercase().as_str() {
            "USD" => Some(Self::Usd),
            "BDT" => Some(Self::Bdt),
            "EUR" => Some(Self::Eur),
            "GBP" => Some(Self::Gbp),
            _ => None,
        }
    }

    /// Returns the canonical 3-letter ISO-4217 code.
    pub fn code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Bdt => "BDT",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
        }
    }

    /// Returns the display symbol for UI formatting.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Usd => "$",
            Self::Bdt => "BDT ",
            Self::Eur => "EUR ",
            Self::Gbp => "GBP ",
        }
    }

    /// Returns the number of decimal minor units (2 for all currently supported currencies).
    pub fn minor_unit_digits(self) -> u8 {
        2
    }

    /// Returns the multiplier (100 for 2-decimal currencies).
    pub fn minor_multiplier(self) -> i64 {
        100
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Monetary amount stored exclusively as integer minor units (e.g. cents or paisa).
/// Eliminates IEEE-754 floating-point rounding defects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinorAmount {
    pub minor_units: i64,
    pub currency: Currency,
}

impl MinorAmount {
    /// Creates a `MinorAmount` from integer minor units, rejecting non-positive amounts.
    pub fn from_minor(minor_units: i64, currency: Currency) -> Result<Self, SdkError> {
        if minor_units <= 0 {
            return Err(SdkError::Validation(
                "Amount must be greater than zero.".to_string(),
            ));
        }
        Ok(Self {
            minor_units,
            currency,
        })
    }

    /// Creates a `MinorAmount` from whole major units (e.g., 5 USD -> 500 cents).
    pub fn from_major(major: i64, currency: Currency) -> Result<Self, SdkError> {
        let mult = currency.minor_multiplier();
        let minor = major.checked_mul(mult).ok_or_else(|| {
            SdkError::Validation("Amount overflows monetary bounds.".to_string())
        })?;
        Self::from_minor(minor, currency)
    }

    /// Parses a decimal string cleanly into minor units without using floating-point arithmetic.
    /// Rejects NaN, infinity, negative values, scientific notation, excess precision, or non-ASCII junk.
    pub fn parse_decimal(input: &str, currency: Currency) -> Result<Self, SdkError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(SdkError::Validation("Amount cannot be empty.".to_string()));
        }
        if trimmed.starts_with('-') || trimmed.starts_with('+') {
            return Err(SdkError::Validation(
                "Signed amounts are not allowed; enter a positive value.".to_string(),
            ));
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("nan") || lower.contains("inf") || lower.contains('e') {
            return Err(SdkError::Validation(
                "Invalid numeric format for monetary amount.".to_string(),
            ));
        }

        let mut parts = trimmed.split('.');
        let whole_str = parts.next().unwrap_or("");
        let frac_str = parts.next();
        if parts.next().is_some() {
            return Err(SdkError::Validation(
                "Amount contains multiple decimal points.".to_string(),
            ));
        }

        if whole_str.is_empty() && frac_str.map_or(true, |s| s.is_empty()) {
            return Err(SdkError::Validation("Amount cannot be empty.".to_string()));
        }

        if !whole_str.is_empty() && !whole_str.bytes().all(|b| b.is_ascii_digit()) {
            return Err(SdkError::Validation(
                "Amount must contain only digits and an optional decimal point.".to_string(),
            ));
        }

        let whole: i64 = if whole_str.is_empty() {
            0
        } else {
            whole_str.parse::<i64>().map_err(|_| {
                SdkError::Validation("Whole amount is too large or malformed.".to_string())
            })?
        };

        let digits = currency.minor_unit_digits() as usize;
        let frac_minor: i64 = match frac_str {
            None => 0,
            Some(f) => {
                if f.is_empty() {
                    return Err(SdkError::Validation(
                        "Trailing decimal point without digits is not allowed.".to_string(),
                    ));
                }
                if !f.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(SdkError::Validation(
                        "Fractional amount must contain digits only.".to_string(),
                    ));
                }
                if f.len() > digits {
                    return Err(SdkError::Validation(format!(
                        "{} supports at most {} decimal places.",
                        currency.code(),
                        digits
                    )));
                }
                let mut padded = f.to_string();
                while padded.len() < digits {
                    padded.push('0');
                }
                padded.parse::<i64>().map_err(|_| {
                    SdkError::Validation("Malformed fractional amount.".to_string())
                })?
            }
        };

        let total = whole
            .checked_mul(currency.minor_multiplier())
            .and_then(|w| w.checked_add(frac_minor))
            .ok_or_else(|| SdkError::Validation("Amount overflows monetary bounds.".to_string()))?;

        Self::from_minor(total, currency)
    }

    /// Formats the amount cleanly as major.minor (e.g. `5.00`).
    pub fn format_decimal(self) -> String {
        let mult = self.currency.minor_multiplier();
        let major = self.minor_units / mult;
        let minor = (self.minor_units % mult).abs();
        format!("{}.{:02}", major, minor)
    }
}

/// Supported donation frequencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DonationFrequency {
    OneTime,
    Monthly,
}

impl DonationFrequency {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OneTime => "one_time",
            Self::Monthly => "monthly",
        }
    }
}

/// Donor payment routing region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DonorRegion {
    International,
    Bangladesh,
}

impl DonorRegion {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::International => "international",
            Self::Bangladesh => "bangladesh",
        }
    }
}

/// Explicit payment lifecycle states.
/// Opening a checkout URL transitions only to `CHECKOUT_OPENED`, never `COMPLETED`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)]
pub enum TransactionState {
    NOT_STARTED,
    CHECKOUT_OPENED,
    PENDING,
    COMPLETED,
    FAILED,
    CANCELLED,
    REFUNDED,
    DISPUTED,
    UNKNOWN,
}

impl TransactionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NOT_STARTED => "NOT_STARTED",
            Self::CHECKOUT_OPENED => "CHECKOUT_OPENED",
            Self::PENDING => "PENDING",
            Self::COMPLETED => "COMPLETED",
            Self::FAILED => "FAILED",
            Self::CANCELLED => "CANCELLED",
            Self::REFUNDED => "REFUNDED",
            Self::DISPUTED => "DISPUTED",
            Self::UNKNOWN => "UNKNOWN",
        }
    }
}

/// Host application identity passed to the SDK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostApplicationInfo {
    pub application_name: String,
    pub application_version: String,
    pub custom_support_message: Option<String>,
    pub custom_accent_color_hex: Option<String>,
    pub custom_logo_path: Option<String>,
    pub custom_privacy_policy_url: Option<String>,
}

impl HostApplicationInfo {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            application_name: name.into(),
            application_version: version.into(),
            custom_support_message: None,
            custom_accent_color_hex: None,
            custom_logo_path: None,
            custom_privacy_policy_url: None,
        }
    }
}

/// Request created by UI or host code to initiate external provider checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRequest {
    pub region: DonorRegion,
    pub frequency: DonationFrequency,
    pub amount: MinorAmount,
    pub is_custom_amount: bool,
    pub recurring_consent_acknowledged: bool,
    pub application_name: String,
    pub application_version: String,
}

/// Result returned after preparing or opening external checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutResult {
    pub provider_id: String,
    pub provider_display_name: String,
    pub checkout_url: String,
    pub state: TransactionState,
    pub is_serverless_session: bool,
    pub user_notice: String,
}

/// Structured error type across all SDK layers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SdkError {
    NotInitialized,
    Disabled(String),
    Configuration(String),
    Validation(String),
    Security(String),
    UnsupportedCapability(String),
    ProviderUnavailable(String),
    LaunchFailed(String),
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotInitialized => write!(f, "Donation SDK is not initialized."),
            Self::Disabled(msg) => write!(f, "Donation feature disabled: {msg}"),
            Self::Configuration(msg) => write!(f, "Configuration error: {msg}"),
            Self::Validation(msg) => write!(f, "Validation error: {msg}"),
            Self::Security(msg) => write!(f, "Security rejection: {msg}"),
            Self::UnsupportedCapability(msg) => write!(f, "Unsupported capability: {msg}"),
            Self::ProviderUnavailable(msg) => write!(f, "Provider unavailable: {msg}"),
            Self::LaunchFailed(msg) => write!(f, "Browser launch failed: {msg}"),
        }
    }
}

impl std::error::Error for SdkError {}
