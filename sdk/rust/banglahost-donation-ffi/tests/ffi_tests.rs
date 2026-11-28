use std::ffi::{CStr, CString};

use banglahost_donation_ffi::{
    bh_donation_create, bh_donation_destroy, bh_donation_export_diagnostics_json,
    bh_donation_free_string, bh_donation_get_capabilities, bh_donation_initialize_json,
    bh_donation_register_host, bh_donation_version, BhProviderCapabilities,
};

#[test]
fn ffi_lifecycle_and_capabilities_work_safely() {
    unsafe {
        let ver = CStr::from_ptr(bh_donation_version()).to_str().unwrap();
        assert_eq!(ver, "1.0.0");

        let handle = bh_donation_create();
        assert!(!handle.is_null());

        let cfg = CString::new(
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
                }
              }
            }"#,
        )
        .unwrap();
        let mut err = [0i8; 256];
        let rc = bh_donation_initialize_json(handle, cfg.as_ptr(), err.as_mut_ptr(), err.len());
        assert_eq!(rc, 0);

        let name = CString::new("C++ Host").unwrap();
        let app_ver = CString::new("2.0.0").unwrap();
        assert_eq!(
            bh_donation_register_host(handle, name.as_ptr(), app_ver.as_ptr()),
            0
        );

        let mut caps = std::mem::zeroed::<BhProviderCapabilities>();
        assert_eq!(bh_donation_get_capabilities(handle, 0, &mut caps), 0);
        assert_eq!(caps.enabled, 1);
        assert_eq!(caps.supports_monthly, 1);
        assert_eq!(caps.supports_custom_amount, 0);

        let diag = bh_donation_export_diagnostics_json(handle);
        assert!(!diag.is_null());
        let diag_str = CStr::from_ptr(diag).to_str().unwrap();
        assert!(diag_str.contains("C++ Host"));
        bh_donation_free_string(diag);

        bh_donation_destroy(handle);
    }
}
