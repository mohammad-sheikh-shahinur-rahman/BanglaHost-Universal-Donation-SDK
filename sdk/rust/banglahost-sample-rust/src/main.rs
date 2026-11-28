//! Sample Windows Rust host application showing initialization, Support Developer flow,
//! capability inspection, and graceful shutdown.

use banglahost_donation_core::models::{DonorRegion, HostApplicationInfo};
use banglahost_donation_core::DonationSdk;
use banglahost_donation_win32::{show_support_dialog, DialogTheme, Win32DialogOptions};

const SAMPLE_CONFIG: &str = include_str!("../../../../config/donation.config.dev.example.json");

fn main() {
    let sdk = DonationSdk::new();
    if let Err(err) = sdk.initialize_from_json(SAMPLE_CONFIG) {
        eprintln!("Failed to initialize Donation SDK: {err}");
        std::process::exit(1);
    }

    let host = HostApplicationInfo {
        application_name: "BanglaHost Sample Utility (Rust)".to_string(),
        application_version: "1.0.0".to_string(),
        custom_support_message: Some(
            "Support continued Windows performance and security updates for BanglaHost Sample Utility."
                .to_string(),
        ),
        custom_accent_color_hex: Some("#0067C0".to_string()),
        custom_logo_path: None,
        custom_privacy_policy_url: Some("https://www.patreon.com/policy/privacy".to_string()),
    };

    if let Err(err) = sdk.register_host_application(host.clone()) {
        eprintln!("Failed to register host app: {err}");
        std::process::exit(1);
    }

    if let Ok(intl) = sdk.provider_capabilities(DonorRegion::International) {
        println!("International provider: {} (enabled={})", intl.display_name, intl.enabled);
    }
    if let Ok(bd) = sdk.provider_capabilities(DonorRegion::Bangladesh) {
        println!("Bangladesh provider: {} (enabled={})", bd.display_name, bd.enabled);
    }

    let launch_ui = std::env::args().any(|a| a == "--gui");
    if launch_ui {
        match show_support_dialog(
            &sdk,
            &host,
            Win32DialogOptions {
                theme: DialogTheme::Light,
                parent_hwnd: 0,
            },
        ) {
            Ok(Some(url)) => println!("External checkout opened in default browser: {url}"),
            Ok(None) => println!("Support dialog closed by user."),
            Err(err) => eprintln!("Dialog error: {err}"),
        }
    } else {
        println!("Run with --gui to open the native Win32 Support Developer dialog.");
    }

    println!("\nSanitized Diagnostics:\n{}", sdk.export_diagnostics_json());
    sdk.shutdown();
}
