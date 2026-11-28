using System;
using System.Globalization;

namespace BanglaHost.Donation.Core;

/// <summary>Supported ISO-4217 currencies.</summary>
public enum Currency
{
    Usd,
    Bdt,
    Eur,
    Gbp
}

public static class CurrencyExtensions
{
    public static string ToIsoCode(this Currency currency) => currency switch
    {
        Currency.Usd => "USD",
        Currency.Bdt => "BDT",
        Currency.Eur => "EUR",
        Currency.Gbp => "GBP",
        _ => throw new ArgumentOutOfRangeException(nameof(currency))
    };

    public static string ToDisplaySymbol(this Currency currency) => currency switch
    {
        Currency.Usd => "$",
        Currency.Bdt => "BDT ",
        Currency.Eur => "EUR ",
        Currency.Gbp => "GBP ",
        _ => ""
    };

    public static bool TryParse(string? code, out Currency currency)
    {
        switch (code?.Trim().ToUpperInvariant())
        {
            case "USD":
                currency = Currency.Usd;
                return true;
            case "BDT":
                currency = Currency.Bdt;
                return true;
            case "EUR":
                currency = Currency.Eur;
                return true;
            case "GBP":
                currency = Currency.Gbp;
                return true;
            default:
                currency = Currency.Usd;
                return false;
        }
    }
}

/// <summary>
/// Monetary amount represented strictly as integer minor units (cents/paisa).
/// Avoids floating-point rounding bugs.
/// </summary>
public readonly record struct MinorAmount(long MinorUnits, Currency Currency)
{
    public static MinorAmount FromMinor(long minorUnits, Currency currency)
    {
        if (minorUnits <= 0)
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount must be greater than zero.");
        }
        return new MinorAmount(minorUnits, currency);
    }

    public static MinorAmount FromMajor(long majorUnits, Currency currency)
    {
        try
        {
            long minor = checked(majorUnits * 100L);
            return FromMinor(minor, currency);
        }
        catch (OverflowException)
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount exceeds supported monetary bounds.");
        }
    }

    public static MinorAmount ParseDecimal(string? input, Currency currency)
    {
        string trimmed = (input ?? string.Empty).Trim();
        if (string.IsNullOrEmpty(trimmed))
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount cannot be empty.");
        }
        if (trimmed.StartsWith('-') || trimmed.StartsWith('+'))
        {
            throw new DonationException(DonationErrorCode.Validation, "Signed amounts are not allowed; enter a positive value.");
        }

        string lower = trimmed.ToLowerInvariant();
        if (lower.Contains("nan", StringComparison.Ordinal) ||
            lower.Contains("inf", StringComparison.Ordinal) ||
            lower.Contains('e', StringComparison.Ordinal))
        {
            throw new DonationException(DonationErrorCode.Validation, "Invalid numeric format for monetary amount.");
        }

        string[] parts = trimmed.Split('.');
        if (parts.Length > 2)
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount contains multiple decimal points.");
        }

        string wholeStr = parts[0];
        string? fracStr = parts.Length == 2 ? parts[1] : null;
        if (string.IsNullOrEmpty(wholeStr) && string.IsNullOrEmpty(fracStr))
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount cannot be empty.");
        }

        foreach (char c in wholeStr)
        {
            if (c < '0' || c > '9')
            {
                throw new DonationException(DonationErrorCode.Validation, "Amount must contain digits and an optional decimal point.");
            }
        }

        long whole = 0;
        if (!string.IsNullOrEmpty(wholeStr) &&
            !long.TryParse(wholeStr, NumberStyles.None, CultureInfo.InvariantCulture, out whole))
        {
            throw new DonationException(DonationErrorCode.Validation, "Whole amount is too large or malformed.");
        }

        long fracMinor = 0;
        if (fracStr is not null)
        {
            if (fracStr.Length == 0)
            {
                throw new DonationException(DonationErrorCode.Validation, "Trailing decimal point without digits is not allowed.");
            }
            if (fracStr.Length > 2)
            {
                throw new DonationException(DonationErrorCode.Validation, $"{currency.ToIsoCode()} supports at most 2 decimal places.");
            }
            foreach (char c in fracStr)
            {
                if (c < '0' || c > '9')
                {
                    throw new DonationException(DonationErrorCode.Validation, "Fractional amount must contain digits only.");
                }
            }
            string padded = fracStr.PadRight(2, '0');
            fracMinor = long.Parse(padded, NumberStyles.None, CultureInfo.InvariantCulture);
        }

        try
        {
            long total = checked(whole * 100L + fracMinor);
            return FromMinor(total, currency);
        }
        catch (OverflowException)
        {
            throw new DonationException(DonationErrorCode.Validation, "Amount exceeds supported monetary bounds.");
        }
    }

    public string FormatDecimal()
    {
        long major = MinorUnits / 100;
        long minor = Math.Abs(MinorUnits % 100);
        return string.Create(CultureInfo.InvariantCulture, $"{major}.{minor:D2}");
    }
}

public enum DonationFrequency
{
    OneTime,
    Monthly
}

public enum DonorRegion
{
    International,
    Bangladesh
}

/// <summary>Explicit transaction lifecycle states. Opening checkout transitions only to CHECKOUT_OPENED.</summary>
public enum TransactionState
{
    NOT_STARTED,
    CHECKOUT_OPENED,
    PENDING,
    COMPLETED,
    FAILED,
    CANCELLED,
    REFUNDED,
    DISPUTED,
    UNKNOWN
}

public enum DonationErrorCode
{
    NotInitialized,
    Disabled,
    Configuration,
    Validation,
    Security,
    UnsupportedCapability,
    ProviderUnavailable,
    LaunchFailed
}

public sealed class DonationException : Exception
{
    public DonationErrorCode ErrorCode { get; }

    public DonationException(DonationErrorCode errorCode, string message) : base(message)
    {
        ErrorCode = errorCode;
    }

    public DonationException(DonationErrorCode errorCode, string message, Exception inner) : base(message, inner)
    {
        ErrorCode = errorCode;
    }
}

public sealed class HostApplicationInfo
{
    public string ApplicationName { get; init; } = string.Empty;
    public string ApplicationVersion { get; init; } = "1.0.0";
    public string? CustomSupportMessage { get; init; }
    public string? CustomAccentColorHex { get; init; }
    public string? CustomLogoUri { get; init; }
    public string? CustomPrivacyPolicyUrl { get; init; }
}

public sealed class CheckoutRequest
{
    public DonorRegion Region { get; init; }
    public DonationFrequency Frequency { get; init; }
    public MinorAmount Amount { get; init; }
    public bool IsCustomAmount { get; init; }
    public bool RecurringConsentAcknowledged { get; init; }
    public string ApplicationName { get; init; } = string.Empty;
    public string ApplicationVersion { get; init; } = string.Empty;
}

public sealed class CheckoutResult
{
    public string ProviderId { get; init; } = string.Empty;
    public string ProviderDisplayName { get; init; } = string.Empty;
    public string CheckoutUrl { get; init; } = string.Empty;
    public TransactionState State { get; init; } = TransactionState.NOT_STARTED;
    public bool IsServerlessSession { get; init; }
    public string UserNotice { get; init; } = string.Empty;
}
