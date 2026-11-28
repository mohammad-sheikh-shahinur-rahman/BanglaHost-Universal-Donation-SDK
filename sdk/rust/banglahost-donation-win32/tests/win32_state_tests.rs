use banglahost_donation_core::models::{Currency, DonationFrequency, DonorRegion, HostApplicationInfo};
use banglahost_donation_core::DonationSdk;
use banglahost_donation_win32::Win32DialogState;

#[test]
fn win32_dialog_state_adapts_capabilities_and_bdt_presets() {
    let sdk = DonationSdk::new();
    sdk.initialize_from_json(
        r#"{
          "schema_version": 1,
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
              "merchant_approved": false
            }
          }
        }"#,
    )
    .unwrap();

    let host = HostApplicationInfo::new("Rust Host", "1.0.0");
    let mut state = Win32DialogState::from_sdk(&sdk, &host).unwrap();
    assert_eq!(state.region, DonorRegion::International);
    assert_eq!(state.frequency, DonationFrequency::Monthly);
    assert_eq!(state.currency, Currency::Usd);
    assert!(!state.active_capabilities().supports_custom_amount);

    state.region = DonorRegion::Bangladesh;
    state.currency = Currency::Bdt;
    assert!(!state.active_capabilities().enabled);
    assert_eq!(state.active_presets(), &[100, 500, 1000, 2500, 5000]);
}
