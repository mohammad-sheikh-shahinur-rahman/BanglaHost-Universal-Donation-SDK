use std::sync::{Arc, Mutex};

use banglahost_donation_core::config::DonationConfiguration;
use banglahost_donation_core::launcher::CheckoutLauncher;
use banglahost_donation_core::models::{
    CheckoutRequest, Currency, DonationFrequency, DonorRegion, HostApplicationInfo, MinorAmount,
    SdkError, TransactionState,
};
use banglahost_donation_core::security::{
    redact_sensitive_text, validate_checkout_url, verify_hmac_sha256_hex, IdempotencyLedger,
};
use banglahost_donation_core::DonationSdk;

#[derive(Default)]
struct RecordingLauncher {
    opened_urls: Mutex<Vec<String>>,
    fail_with: Mutex<Option<String>>,
}

impl CheckoutLauncher for RecordingLauncher {
    fn open_https_url(&self, validated_url: &str) -> Result<(), SdkError> {
        if let Some(err) = self.fail_with.lock().unwrap().clone() {
            return Err(SdkError::LaunchFailed(err));
        }
        self.opened_urls
            .lock()
            .unwrap()
            .push(validated_url.to_string());
        Ok(())
    }
}

fn valid_patreon_monthly_config() -> &'static str {
    r#"{
      "schema_version": 1,
      "environment": "sandbox",
      "brand": {
        "name": "BanglaHost",
        "support_url": "https://www.patreon.com/BanglaHost",
        "privacy_policy_url": "https://www.patreon.com/policy/privacy",
        "terms_url": "https://www.patreon.com/policy/legal",
        "refund_policy_url": "https://support.patreon.com/hc/en-us/articles/360000148306"
      },
      "donation": {
        "enabled": true,
        "one_time": true,
        "monthly": true,
        "custom_amount": true,
        "default_currency": "USD",
        "minimum_amount": 1,
        "maximum_amount": 500
      },
      "providers": {
        "international": {
          "enabled": true,
          "provider": "patreon",
          "checkout_url": "https://www.patreon.com/BanglaHost",
          "supports_one_time": false,
          "supports_monthly": true,
          "supports_custom_amount": false,
          "merchant_approved": true
        },
        "bangladesh": {
          "enabled": false,
          "provider": "sslcommerz",
          "checkout_url": "",
          "merchant_approved": false
        }
      }
    }"#
}

#[test]
fn minor_amount_rejects_invalid_and_parses_exact_decimals() {
    assert_eq!(
        MinorAmount::parse_decimal("25.50", Currency::Usd)
            .unwrap()
            .minor_units,
        2550
    );
    assert_eq!(
        MinorAmount::parse_decimal("100", Currency::Bdt)
            .unwrap()
            .minor_units,
        10000
    );
    assert!(MinorAmount::parse_decimal("0", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("0.00", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("-5", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("NaN", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("Infinity", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("1e5", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("12.345", Currency::Usd).is_err());
    assert!(MinorAmount::parse_decimal("12.", Currency::Usd).is_err());
}

#[test]
fn config_migration_from_v0_and_missing_fields() {
    let legacy = r#"{ "patreon_url": "https://www.patreon.com/BanglaHost" }"#;
    let cfg = DonationConfiguration::from_json_str(legacy).unwrap();
    assert_eq!(cfg.schema_version, 1);
    assert_eq!(cfg.migrated_from_version, Some(0));
    assert!(!cfg.providers.international.enabled);
    assert_eq!(
        cfg.providers.international.checkout_url,
        "https://www.patreon.com/BanglaHost"
    );
    assert_eq!(cfg.donation.minimum_amount_major, 1);
    assert_eq!(cfg.donation.maximum_amount_major, 500);
}

#[test]
fn config_rejects_enabled_provider_without_merchant_approval() {
    let unapproved = r#"{
      "schema_version": 1,
      "providers": {
        "bangladesh": {
          "enabled": true,
          "provider": "sslcommerz",
          "checkout_url": "https://sandbox.sslcommerz.com/gwprocess/v4/api.php",
          "merchant_approved": false
        }
      }
    }"#;
    let err = DonationConfiguration::from_json_str(unapproved).unwrap_err();
    assert!(matches!(err, SdkError::Configuration(_)));
}

#[test]
fn url_validator_rejects_non_https_and_domain_bypass_attempts() {
    let allowed = vec!["www.patreon.com".to_string(), "patreon.com".to_string()];
    assert!(validate_checkout_url("https://www.patreon.com/BanglaHost", &allowed).is_ok());
    assert!(validate_checkout_url("http://www.patreon.com/BanglaHost", &allowed).is_err());
    assert!(validate_checkout_url("file:///C:/Windows/System32/calc.exe", &allowed).is_err());
    assert!(validate_checkout_url("javascript:alert(1)", &allowed).is_err());
    assert!(validate_checkout_url("https://evil-patreon.com/BanglaHost", &allowed).is_err());
    assert!(validate_checkout_url("https://patreon.com.evil.com/BanglaHost", &allowed).is_err());
    assert!(validate_checkout_url("https://user:pass@www.patreon.com/BanglaHost", &allowed).is_err());
    assert!(validate_checkout_url("https://127.0.0.1/BanglaHost", &allowed).is_err());
    assert!(validate_checkout_url(
        "https://www.patreon.com/BanglaHost?api_key=supersecret",
        &allowed
    )
    .is_err());
}

#[test]
fn patreon_monthly_opens_browser_and_marks_checkout_opened_not_completed() {
    let launcher = Arc::new(RecordingLauncher::default());
    let sdk = DonationSdk::with_launcher(launcher.clone());
    sdk.initialize_from_json(valid_patreon_monthly_config())
        .unwrap();
    sdk.register_host_application(HostApplicationInfo::new("BanglaHost App", "1.0.0"))
        .unwrap();

    let req = CheckoutRequest {
        region: DonorRegion::International,
        frequency: DonationFrequency::Monthly,
        amount: MinorAmount::from_major(5, Currency::Usd).unwrap(),
        is_custom_amount: false,
        recurring_consent_acknowledged: true,
        application_name: "BanglaHost App".to_string(),
        application_version: "1.0.0".to_string(),
    };

    let res = sdk.start_checkout(&req).unwrap();
    assert_eq!(res.state, TransactionState::CHECKOUT_OPENED);
    assert_ne!(res.state, TransactionState::COMPLETED);
    assert_eq!(res.checkout_url, "https://www.patreon.com/BanglaHost");
    assert_eq!(
        launcher.opened_urls.lock().unwrap().as_slice(),
        &["https://www.patreon.com/BanglaHost"]
    );
}

#[test]
fn patreon_rejects_monthly_without_consent_and_rejects_custom_amount() {
    let sdk = DonationSdk::with_launcher(Arc::new(RecordingLauncher::default()));
    sdk.initialize_from_json(valid_patreon_monthly_config())
        .unwrap();

    let no_consent = CheckoutRequest {
        region: DonorRegion::International,
        frequency: DonationFrequency::Monthly,
        amount: MinorAmount::from_major(5, Currency::Usd).unwrap(),
        is_custom_amount: false,
        recurring_consent_acknowledged: false,
        application_name: "App".to_string(),
        application_version: "1.0.0".to_string(),
    };
    assert!(matches!(
        sdk.prepare_checkout(&no_consent),
        Err(SdkError::Validation(_))
    ));

    let custom_amt = CheckoutRequest {
        region: DonorRegion::International,
        frequency: DonationFrequency::Monthly,
        amount: MinorAmount::from_major(12, Currency::Usd).unwrap(),
        is_custom_amount: true,
        recurring_consent_acknowledged: true,
        application_name: "App".to_string(),
        application_version: "1.0.0".to_string(),
    };
    assert!(matches!(
        sdk.prepare_checkout(&custom_amt),
        Err(SdkError::UnsupportedCapability(_))
    ));
}

#[test]
fn bangladesh_disabled_provider_cannot_attempt_checkout() {
    let sdk = DonationSdk::with_launcher(Arc::new(RecordingLauncher::default()));
    sdk.initialize_from_json(valid_patreon_monthly_config())
        .unwrap();

    let caps = sdk.provider_capabilities(DonorRegion::Bangladesh).unwrap();
    assert!(!caps.enabled);
    assert!(!caps.merchant_approved);

    let req = CheckoutRequest {
        region: DonorRegion::Bangladesh,
        frequency: DonationFrequency::OneTime,
        amount: MinorAmount::from_major(500, Currency::Bdt).unwrap(),
        is_custom_amount: false,
        recurring_consent_acknowledged: false,
        application_name: "App".to_string(),
        application_version: "1.0.0".to_string(),
    };
    assert!(matches!(
        sdk.start_checkout(&req),
        Err(SdkError::Disabled(_))
    ));
}

#[test]
fn browser_launch_failure_is_propagated_cleanly_and_shutdown_clears_state() {
    let launcher = Arc::new(RecordingLauncher::default());
    *launcher.fail_with.lock().unwrap() = Some("No default browser registered".to_string());
    let sdk = DonationSdk::with_launcher(launcher);
    sdk.initialize_from_json(valid_patreon_monthly_config())
        .unwrap();

    let req = CheckoutRequest {
        region: DonorRegion::International,
        frequency: DonationFrequency::Monthly,
        amount: MinorAmount::from_major(5, Currency::Usd).unwrap(),
        is_custom_amount: false,
        recurring_consent_acknowledged: true,
        application_name: "App".to_string(),
        application_version: "1.0.0".to_string(),
    };
    assert!(matches!(
        sdk.start_checkout(&req),
        Err(SdkError::LaunchFailed(_))
    ));

    sdk.shutdown();
    assert!(matches!(sdk.configuration(), Err(SdkError::NotInitialized)));
}

#[test]
fn webhook_signature_and_idempotency_and_log_redaction() {
    let secret = b"whsec_test_secret_123";
    let payload = br#"{"event_id":"evt_001","status":"COMPLETED","amount_minor":500}"#;
    let sig_bytes = banglahost_donation_core::security::hmac_sha256(secret, payload);
    let sig_hex = format!(
        "sha256={}",
        banglahost_donation_core::security::hex_encode(&sig_bytes)
    );
    assert!(verify_hmac_sha256_hex(secret, payload, &sig_hex));
    assert!(!verify_hmac_sha256_hex(secret, b"tampered", &sig_hex));

    let mut ledger = IdempotencyLedger::new();
    assert!(ledger.record_once("evt_001").unwrap());
    assert!(!ledger.record_once("evt_001").unwrap());

    let redacted = redact_sensitive_text(
        "Attempted call store_passwd=secret12345 card=4111-1111-1111-1111 cvv=999",
    );
    assert!(!redacted.contains("secret12345"));
    assert!(!redacted.contains("4111"));
    assert!(!redacted.contains("999"));
}
