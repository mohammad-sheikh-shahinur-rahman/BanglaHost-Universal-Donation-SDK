using System;
using System.Collections.Generic;
using System.Text;
using BanglaHost.Donation.Core;
using Xunit;

namespace BanglaHost.Donation.Tests;

internal sealed class RecordingLauncher : ICheckoutLauncher
{
    public List<string> OpenedUrls { get; } = new();
    public string? FailWithMessage { get; set; }

    public void OpenHttpsUrl(string validatedUrl)
    {
        if (!string.IsNullOrEmpty(FailWithMessage))
        {
            throw new DonationException(DonationErrorCode.LaunchFailed, FailWithMessage);
        }
        OpenedUrls.Add(validatedUrl);
    }
}

public sealed class DonationSdkTests
{
    private const string SandboxPatreonConfig = """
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
    }
    """;

    [Fact]
    public void MinorAmount_ValidatesDecimalPrecisionAndRejectsInvalidValues()
    {
        Assert.Equal(2550, MinorAmount.ParseDecimal("25.50", Currency.Usd).MinorUnits);
        Assert.Equal(10000, MinorAmount.ParseDecimal("100", Currency.Bdt).MinorUnits);

        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("0", Currency.Usd));
        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("-10", Currency.Usd));
        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("NaN", Currency.Usd));
        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("Infinity", Currency.Usd));
        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("1e4", Currency.Usd));
        Assert.Throws<DonationException>(() => MinorAmount.ParseDecimal("5.123", Currency.Usd));
    }

    [Fact]
    public void Config_MigratesFromV0AndAppliesSafeDefaults()
    {
        DonationConfiguration cfg = DonationConfiguration.FromJson("""{ "patreon_url": "https://www.patreon.com/BanglaHost" }""");
        Assert.Equal(1, cfg.SchemaVersion);
        Assert.Equal(0, cfg.MigratedFromVersion);
        Assert.False(cfg.Providers.International.Enabled);
        Assert.Equal("https://www.patreon.com/BanglaHost", cfg.Providers.International.CheckoutUrl);
        Assert.Equal(1, cfg.Donation.MinimumAmountMajor);
        Assert.Equal(500, cfg.Donation.MaximumAmountMajor);
    }

    [Fact]
    public void Config_RejectsUnapprovedEnabledProvider()
    {
        string bad = """
        {
          "schema_version": 1,
          "providers": {
            "bangladesh": {
              "enabled": true,
              "provider": "sslcommerz",
              "checkout_url": "https://sandbox.sslcommerz.com/gwprocess/v4/api.php",
              "merchant_approved": false
            }
          }
        }
        """;
        var ex = Assert.Throws<DonationException>(() => DonationConfiguration.FromJson(bad));
        Assert.Equal(DonationErrorCode.Configuration, ex.ErrorCode);
    }

    [Fact]
    public void Security_RejectsNonHttpsDomainBypassAndCredentialInjection()
    {
        string[] allowed = { "www.patreon.com", "patreon.com" };
        Assert.Equal("https://www.patreon.com/BanglaHost", SecurityGuard.ValidateCheckoutUrl("https://www.patreon.com/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("http://www.patreon.com/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("file:///C:/calc.exe", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("https://evil-patreon.com/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("https://patreon.com.evil.com/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("https://user:pass@www.patreon.com/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("https://127.0.0.1/BanglaHost", allowed));
        Assert.Throws<DonationException>(() => SecurityGuard.ValidateCheckoutUrl("https://www.patreon.com/BanglaHost?secret=leak", allowed));
    }

    [Fact]
    public void Checkout_OpensExternalBrowserAndTransitionsOnlyToCheckoutOpened()
    {
        var launcher = new RecordingLauncher();
        var sdk = new DonationSdkClient(launcher);
        sdk.InitializeFromJson(SandboxPatreonConfig);
        sdk.RegisterHostApplication(new HostApplicationInfo { ApplicationName = "HostApp", ApplicationVersion = "1.0.0" });

        CheckoutResult res = sdk.StartCheckout(new CheckoutRequest
        {
            Region = DonorRegion.International,
            Frequency = DonationFrequency.Monthly,
            Amount = MinorAmount.FromMajor(5, Currency.Usd),
            IsCustomAmount = false,
            RecurringConsentAcknowledged = true,
            ApplicationName = "HostApp",
            ApplicationVersion = "1.0.0"
        });

        Assert.Equal(TransactionState.CHECKOUT_OPENED, res.State);
        Assert.NotEqual(TransactionState.COMPLETED, res.State);
        Assert.Single(launcher.OpenedUrls);
    }

    [Fact]
    public void Diagnostics_RedactsSecretsAndCardNumbers()
    {
        string redacted = SecurityGuard.RedactSensitiveText("store_passwd=topsecret123 card=4111 1111 1111 1111 cvv=123");
        Assert.DoesNotContain("topsecret123", redacted);
        Assert.DoesNotContain("4111", redacted);
        Assert.DoesNotContain("123", redacted);
    }

    [Fact]
    public void Webhook_VerifiesHmacSignatureAndEnforcesIdempotency()
    {
        byte[] secret = Encoding.UTF8.GetBytes("whsec_unit_test");
        byte[] payload = Encoding.UTF8.GetBytes("""{"event_id":"evt_100","state":"COMPLETED"}""");
        string sig = "sha256=" + Convert.ToHexString(System.Security.Cryptography.HMACSHA256.HashData(secret, payload)).ToLowerInvariant();

        Assert.True(SecurityGuard.VerifyHmacSha256Hex(secret, payload, sig));
        Assert.False(SecurityGuard.VerifyHmacSha256Hex(secret, Encoding.UTF8.GetBytes("tampered"), sig));

        var ledger = new IdempotencyLedger();
        Assert.True(ledger.RecordOnce("evt_100"));
        Assert.False(ledger.RecordOnce("evt_100"));
    }

    [Fact]
    public void MultiHost_And_Shutdown_Behavior()
    {
        var sdkA = new DonationSdkClient(new RecordingLauncher());
        var sdkB = new DonationSdkClient(new RecordingLauncher());
        sdkA.InitializeFromJson(SandboxPatreonConfig);
        sdkB.InitializeFromJson(SandboxPatreonConfig);

        sdkA.RegisterHostApplication(new HostApplicationInfo { ApplicationName = "Product A", ApplicationVersion = "1.0.0" });
        sdkB.RegisterHostApplication(new HostApplicationInfo { ApplicationName = "Product B", ApplicationVersion = "2.1.0" });

        Assert.Equal("Product A", sdkA.GetHostApplication()?.ApplicationName);
        Assert.Equal("Product B", sdkB.GetHostApplication()?.ApplicationName);

        sdkA.Shutdown();
        Assert.False(sdkA.IsInitialized);
        Assert.True(sdkB.IsInitialized);
    }
}
