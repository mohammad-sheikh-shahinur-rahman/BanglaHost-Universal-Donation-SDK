using System;
using System.Threading;
using BanglaHost.Donation.Core;
using BanglaHost.Donation.Wpf;
using Xunit;

namespace BanglaHost.Donation.Tests;

public sealed class WpfUiTests
{
    private const string ConfigJson = """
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
    """;

    private static void RunOnStaThread(Action action)
    {
        Exception? caught = null;
        var thread = new Thread(() =>
        {
            try
            {
                action();
            }
            catch (Exception ex)
            {
                caught = ex;
            }
        });
        thread.SetApartmentState(ApartmentState.STA);
        thread.Start();
        thread.Join();
        if (caught is not null)
        {
            throw new AggregateException(caught);
        }
    }

    [Fact]
    public void ViewModel_HandlesDisabledBangladeshAndOfflineStateGracefully()
    {
        var sdk = new DonationSdkClient(new RecordingLauncher());
        sdk.InitializeFromJson(ConfigJson);
        var host = new HostApplicationInfo { ApplicationName = "TestApp", ApplicationVersion = "1.0.0" };

        var vm = new DonationDialogViewModel(sdk, host, isNetworkAvailable: false);
        Assert.True(vm.ShowOfflineBanner);
        Assert.False(vm.CanContinueCheckout);
        Assert.False(vm.TryLaunchCheckout());
        Assert.True(vm.IsErrorStatus);

        vm.IsNetworkAvailable = true;
        vm.SelectedRegion = DonorRegion.Bangladesh;
        Assert.False(vm.ActiveCapabilities.Enabled);
        Assert.False(vm.CanContinueCheckout);
        Assert.Equal(Currency.Bdt, vm.SelectedCurrency);
        Assert.Contains(vm.PresetOptions, p => p.Label.StartsWith("BDT ", StringComparison.Ordinal));
    }

    [Fact]
    public void WpfDialog_ConstructsCleanlyInLightAndDarkThemesWithAccessibilityNames()
    {
        RunOnStaThread(() =>
        {
            var sdk = new DonationSdkClient(new RecordingLauncher());
            sdk.InitializeFromJson(ConfigJson);
            var host = new HostApplicationInfo
            {
                ApplicationName = "TestWPFApp",
                ApplicationVersion = "1.0.0",
                CustomAccentColorHex = "#0B57D0"
            };
            var vm = new DonationDialogViewModel(sdk, host, isNetworkAvailable: true);

            var lightDialog = new DonationDialog(vm, SupportTheme.Light);
            Assert.NotNull(lightDialog.Resources["DialogBackgroundBrush"]);
            Assert.False(string.IsNullOrEmpty(System.Windows.Automation.AutomationProperties.GetName(lightDialog)));

            var darkDialog = new DonationDialog(vm, SupportTheme.Dark);
            Assert.NotNull(darkDialog.Resources["DialogBackgroundBrush"]);

            lightDialog.Close();
            darkDialog.Close();
        });
    }
}
