using System;
using System.IO;
using System.Windows;
using BanglaHost.Donation.Wpf;

namespace BanglaHost.SampleHost.Wpf;

public partial class App : Application
{
    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);
        string configPath = Path.Combine(AppContext.BaseDirectory, "donation.config.dev.example.json");
        if (File.Exists(configPath))
        {
            DonationSdk.InitializeFromJson(File.ReadAllText(configPath));
        }
        else
        {
            DonationSdk.InitializeFromJson("""
            {
              "schema_version": 1,
              "environment": "sandbox",
              "brand": {
                "name": "BanglaHost",
                "support_url": "https://www.patreon.com/BanglaHost",
                "privacy_policy_url": "https://www.patreon.com/policy/privacy",
                "terms_url": "https://www.patreon.com/policy/legal",
                "refund_policy_url": "https://support.patreon.com/hc/en-us/articles/360000148306"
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
                  "merchant_approved": false
                }
              }
            }
            """);
        }
    }

    protected override void OnExit(ExitEventArgs e)
    {
        DonationSdk.Shutdown();
        base.OnExit(e);
    }
}
