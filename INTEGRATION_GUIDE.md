# Integration Guide

## 1. .NET WPF Windows Applications

Add project or NuGet references to `BanglaHost.Donation.Core` and `BanglaHost.Donation.Wpf`.

```csharp
using BanglaHost.Donation.Core;
using BanglaHost.Donation.Wpf;

// On application startup:
DonationSdk.InitializeFromJson(File.ReadAllText("donation.config.json"));

// From a Help -> Support Developer menu item:
CheckoutResult? result = DonationSdk.ShowSupportDialog(
    new HostApplicationInfo
    {
        ApplicationName = "My BanglaHost App",
        ApplicationVersion = "1.0.0",
        CustomAccentColorHex = "#0067C0",
        CustomSupportMessage = "Voluntary support funds updates and maintenance."
    },
    new SupportDialogOptions
    {
        Owner = this,
        Theme = SupportTheme.System // System, Light, or Dark
    });

// On application exit:
DonationSdk.Shutdown();
```

See the complete runnable example in [MainWindow.xaml.cs](file:///j:/SDK/sdk/dotnet/BanglaHost.SampleHost.Wpf/MainWindow.xaml.cs).

## 2. Rust Windows Applications

Add `banglahost-donation-core` and `banglahost-donation-win32` to `Cargo.toml`.

```rust
use banglahost_donation_core::models::HostApplicationInfo;
use banglahost_donation_core::DonationSdk;
use banglahost_donation_win32::{show_support_dialog, DialogTheme, Win32DialogOptions};

let sdk = DonationSdk::new();
sdk.initialize_from_json(config_json)?;
let host = HostApplicationInfo::new("My Rust Tool", "1.0.0");
sdk.register_host_application(host.clone())?;

let _opened_url = show_support_dialog(
    &sdk,
    &host,
    Win32DialogOptions { theme: DialogTheme::System, parent_hwnd: 0 },
)?;
sdk.shutdown();
```

See [main.rs](file:///j:/SDK/sdk/rust/banglahost-sample-rust/src/main.rs).

## 3. C / C++ Windows Applications (C99 FFI)

Link against `banglahost_donation_ffi.dll.lib` (or load `banglahost_donation_ffi.dll` dynamically) and include [banglahost_donation.h](file:///j:/SDK/sdk/rust/banglahost-donation-ffi/include/banglahost_donation.h):

```c
BhDonationHandle* sdk = bh_donation_create();
char err[256];
if (bh_donation_initialize_json(sdk, config_json, err, sizeof(err)) == BH_OK) {
    bh_donation_register_host(sdk, "BanglaHost C++ App", "1.0.0");
}
bh_donation_destroy(sdk);
```
