using System;
using System.Collections.Generic;
using System.Linq;

namespace BanglaHost.Donation.Core;

public sealed class ProviderCapabilities
{
    public string ProviderId { get; init; } = string.Empty;
    public string DisplayName { get; init; } = string.Empty;
    public DonorRegion Region { get; init; }
    public bool Enabled { get; init; }
    public bool MerchantApproved { get; init; }
    public IReadOnlyList<Currency> SupportedCurrencies { get; init; } = Array.Empty<Currency>();
    public bool SupportsOneTime { get; init; }
    public bool SupportsMonthly { get; init; }
    public bool SupportsCustomAmount { get; init; }
    public bool UsesServerlessSession { get; init; }
    public string LimitationNote { get; init; } = string.Empty;
    public string CancellationNote { get; init; } = string.Empty;
}

public interface IDonationProvider
{
    string Id { get; }
    string DisplayName { get; }
    DonorRegion Region { get; }
    ProviderCapabilities GetCapabilities();
    string BuildCheckoutUrl(CheckoutRequest request, long rulesMinMajor, long rulesMaxMajor);
}

internal static class ProviderValidation
{
    public static void EnsurePreconditions(
        ProviderCapabilities caps,
        CheckoutRequest request,
        long rulesMinMajor,
        long rulesMaxMajor)
    {
        if (!caps.MerchantApproved || !caps.Enabled)
        {
            throw new DonationException(
                DonationErrorCode.Disabled,
                $"{caps.DisplayName} is disabled or awaiting merchant approval.");
        }
        if (request.Region != caps.Region)
        {
            throw new DonationException(
                DonationErrorCode.UnsupportedCapability,
                $"{caps.DisplayName} does not serve {request.Region} region.");
        }
        if (!caps.SupportedCurrencies.Contains(request.Amount.Currency))
        {
            throw new DonationException(
                DonationErrorCode.UnsupportedCapability,
                $"{caps.DisplayName} does not support currency {request.Amount.Currency.ToIsoCode()}.");
        }
        if (request.Frequency == DonationFrequency.OneTime && !caps.SupportsOneTime)
        {
            throw new DonationException(
                DonationErrorCode.UnsupportedCapability,
                $"{caps.DisplayName} does not support one-time contributions in the current configuration.");
        }
        if (request.Frequency == DonationFrequency.Monthly)
        {
            if (!caps.SupportsMonthly)
            {
                throw new DonationException(
                    DonationErrorCode.UnsupportedCapability,
                    $"{caps.DisplayName} does not support monthly recurring contributions.");
            }
            if (!request.RecurringConsentAcknowledged)
            {
                throw new DonationException(
                    DonationErrorCode.Validation,
                    "Explicit donor consent is required before opening a monthly recurring checkout.");
            }
        }
        if (request.IsCustomAmount && !caps.SupportsCustomAmount)
        {
            throw new DonationException(
                DonationErrorCode.UnsupportedCapability,
                $"{caps.DisplayName} does not support custom amount checkout in static hosted mode.");
        }

        long minMinor = MinorAmount.FromMajor(rulesMinMajor, request.Amount.Currency).MinorUnits;
        long maxMinor = MinorAmount.FromMajor(rulesMaxMajor, request.Amount.Currency).MinorUnits;
        if (request.Amount.MinorUnits < minMinor || request.Amount.MinorUnits > maxMinor)
        {
            throw new DonationException(
                DonationErrorCode.Validation,
                $"Amount {request.Amount.Currency.ToIsoCode()} {request.Amount.FormatDecimal()} must be between {rulesMinMajor} and {rulesMaxMajor}.");
        }
    }
}

public sealed class PatreonProvider : IDonationProvider
{
    private readonly ProviderEntryConfig _config;

    public PatreonProvider(ProviderEntryConfig config) => _config = config;

    public string Id => "patreon";
    public string DisplayName => "Patreon (International)";
    public DonorRegion Region => DonorRegion.International;

    public ProviderCapabilities GetCapabilities()
    {
        bool supportsOneTime = _config.SupportsOneTime && !string.IsNullOrWhiteSpace(_config.OneTimeCheckoutUrl);
        return new ProviderCapabilities
        {
            ProviderId = Id,
            DisplayName = DisplayName,
            Region = Region,
            Enabled = _config.Enabled && _config.MerchantApproved,
            MerchantApproved = _config.MerchantApproved,
            SupportedCurrencies = new[] { Currency.Usd, Currency.Eur, Currency.Gbp },
            SupportsOneTime = supportsOneTime,
            SupportsMonthly = _config.SupportsMonthly,
            SupportsCustomAmount = false,
            UsesServerlessSession = false,
            LimitationNote = supportsOneTime
                ? "Checkout opens Patreon in your browser. Tier pricing is managed on Patreon."
                : "Patreon static creator checkout supports monthly membership tiers. One-time and custom amounts are governed by Patreon's hosted tiers.",
            CancellationNote = "Monthly memberships can be cancelled anytime in your Patreon Membership Settings."
        };
    }

    public string BuildCheckoutUrl(CheckoutRequest request, long rulesMinMajor, long rulesMaxMajor)
    {
        ProviderCapabilities caps = GetCapabilities();
        ProviderValidation.EnsurePreconditions(caps, request, rulesMinMajor, rulesMaxMajor);
        string raw = request.Frequency == DonationFrequency.Monthly
            ? _config.CheckoutUrl
            : _config.OneTimeCheckoutUrl;
        return SecurityGuard.ValidateCheckoutUrl(raw, _config.AllowedDomains);
    }
}

public sealed class BangladeshGatewayProvider : IDonationProvider
{
    private readonly ProviderEntryConfig _config;

    public BangladeshGatewayProvider(ProviderEntryConfig config) => _config = config;

    public string Id => _config.Provider;
    public string DisplayName => _config.Provider switch
    {
        "sslcommerz" => "SSLCOMMERZ (Bangladesh)",
        "aamarpay" => "aamarPay (Bangladesh)",
        _ => "Approved Bangladesh Gateway"
    };
    public DonorRegion Region => DonorRegion.Bangladesh;

    public ProviderCapabilities GetCapabilities()
    {
        bool usesServerless = !string.IsNullOrWhiteSpace(_config.SessionEndpointUrl);
        return new ProviderCapabilities
        {
            ProviderId = Id,
            DisplayName = DisplayName,
            Region = Region,
            Enabled = _config.Enabled && _config.MerchantApproved,
            MerchantApproved = _config.MerchantApproved,
            SupportedCurrencies = new[] { Currency.Bdt },
            SupportsOneTime = _config.SupportsOneTime,
            SupportsMonthly = _config.SupportsMonthly,
            SupportsCustomAmount = _config.SupportsCustomAmount && usesServerless,
            UsesServerlessSession = usesServerless,
            LimitationNote = (!_config.Enabled || !_config.MerchantApproved)
                ? "Bangladesh gateway is currently unavailable pending merchant approval and gateway configuration."
                : usesServerless
                    ? "BDT checkout session is created via the configured HTTPS serverless endpoint."
                    : "Static hosted gateway checkout in BDT. Recurring billing and arbitrary custom amounts require an approved serverless session endpoint.",
            CancellationNote = "If recurring support is enabled by your gateway mandate, cancel directly through your gateway receipt link or bank/MFS portal."
        };
    }

    public string BuildCheckoutUrl(CheckoutRequest request, long rulesMinMajor, long rulesMaxMajor)
    {
        ProviderCapabilities caps = GetCapabilities();
        ProviderValidation.EnsurePreconditions(caps, request, rulesMinMajor, rulesMaxMajor);
        if (string.IsNullOrWhiteSpace(_config.CheckoutUrl))
        {
            throw new DonationException(
                DonationErrorCode.ProviderUnavailable,
                "No static checkout URL configured; dynamic payment requires Phase 2 serverless session creation.");
        }
        return SecurityGuard.ValidateCheckoutUrl(_config.CheckoutUrl, _config.AllowedDomains);
    }
}

public sealed class GenericApprovedProvider : IDonationProvider
{
    private readonly ProviderEntryConfig _config;

    public GenericApprovedProvider(DonorRegion region, ProviderEntryConfig config)
    {
        Region = region;
        _config = config;
    }

    public string Id => _config.Provider;
    public string DisplayName => _config.Provider;
    public DonorRegion Region { get; }

    public ProviderCapabilities GetCapabilities() => new()
    {
        ProviderId = Id,
        DisplayName = DisplayName,
        Region = Region,
        Enabled = _config.Enabled && _config.MerchantApproved,
        MerchantApproved = _config.MerchantApproved,
        SupportedCurrencies = Region == DonorRegion.Bangladesh
            ? new[] { Currency.Bdt }
            : new[] { Currency.Usd, Currency.Eur, Currency.Gbp },
        SupportsOneTime = _config.SupportsOneTime,
        SupportsMonthly = _config.SupportsMonthly,
        SupportsCustomAmount = _config.SupportsCustomAmount,
        UsesServerlessSession = !string.IsNullOrWhiteSpace(_config.SessionEndpointUrl),
        LimitationNote = "External hosted checkout handled by approved provider.",
        CancellationNote = "Recurring contributions can be cancelled through the payment provider."
    };

    public string BuildCheckoutUrl(CheckoutRequest request, long rulesMinMajor, long rulesMaxMajor)
    {
        ProviderCapabilities caps = GetCapabilities();
        ProviderValidation.EnsurePreconditions(caps, request, rulesMinMajor, rulesMaxMajor);
        return SecurityGuard.ValidateCheckoutUrl(_config.CheckoutUrl, _config.AllowedDomains);
    }
}

public static class ProviderFactory
{
    public static IDonationProvider CreateForRegion(DonationConfiguration config, DonorRegion region)
    {
        if (region == DonorRegion.International)
        {
            ProviderEntryConfig intl = config.Providers.International;
            return intl.Provider == "patreon"
                ? new PatreonProvider(intl)
                : new GenericApprovedProvider(DonorRegion.International, intl);
        }

        ProviderEntryConfig bd = config.Providers.Bangladesh;
        return bd.Provider is "sslcommerz" or "aamarpay" or "local_gateway"
            ? new BangladeshGatewayProvider(bd)
            : new GenericApprovedProvider(DonorRegion.Bangladesh, bd);
    }
}
