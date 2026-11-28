using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

namespace BanglaHost.Donation.Core;

public static partial class SecurityGuard
{
    private static readonly string[] ForbiddenQueryTokens =
    {
        "api_key=",
        "apikey=",
        "secret=",
        "store_passwd=",
        "signature_key=",
        "client_secret=",
        "access_token=",
        "card_number=",
        "cvv=",
        "otp="
    };

    public static string ValidateCheckoutUrl(string? rawUrl, IReadOnlyList<string> allowedDomains)
    {
        string trimmed = (rawUrl ?? string.Empty).Trim();
        if (string.IsNullOrEmpty(trimmed))
        {
            throw new DonationException(DonationErrorCode.Security, "Checkout URL is empty.");
        }
        if (trimmed.Length > 2048)
        {
            throw new DonationException(DonationErrorCode.Security, "Checkout URL exceeds maximum permitted length (2048).");
        }
        foreach (char c in trimmed)
        {
            if (char.IsControl(c) || char.IsWhiteSpace(c))
            {
                throw new DonationException(DonationErrorCode.Security, "Checkout URL contains forbidden whitespace or control characters.");
            }
        }
        if (!trimmed.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
        {
            throw new DonationException(DonationErrorCode.Security, "Only HTTPS URLs are permitted for checkout.");
        }
        if (!Uri.TryCreate(trimmed, UriKind.Absolute, out Uri? uri) || uri.Scheme != Uri.UriSchemeHttps)
        {
            throw new DonationException(DonationErrorCode.Security, "Malformed HTTPS checkout URL.");
        }
        if (!string.IsNullOrEmpty(uri.UserInfo))
        {
            throw new DonationException(DonationErrorCode.Security, "URLs containing embedded credentials (userinfo) are rejected.");
        }
        if (uri.Port != 443)
        {
            throw new DonationException(DonationErrorCode.Security, "Non-standard HTTPS ports are not permitted for checkout.");
        }

        string host = uri.Host.ToLowerInvariant();
        if (IsLocalOrIpHost(host) || host == "example.invalid" || host.EndsWith(".invalid", StringComparison.Ordinal))
        {
            throw new DonationException(DonationErrorCode.Security, "Localhost, IP-literal, or placeholder domains are rejected for checkout.");
        }

        string pathAndQueryLower = (uri.PathAndQuery + uri.Fragment).ToLowerInvariant();
        foreach (string token in ForbiddenQueryTokens)
        {
            if (pathAndQueryLower.Contains(token, StringComparison.Ordinal))
            {
                throw new DonationException(DonationErrorCode.Security, "Checkout URL must never embed secrets or payment credentials.");
            }
        }

        if (allowedDomains.Count == 0)
        {
            throw new DonationException(DonationErrorCode.Security, "No allowed domains configured for checkout provider.");
        }

        bool allowed = allowedDomains.Any(pattern =>
        {
            string p = (pattern ?? string.Empty).Trim().ToLowerInvariant();
            if (string.IsNullOrEmpty(p)) return false;
            return host == p || host.EndsWith("." + p, StringComparison.Ordinal);
        });

        if (!allowed)
        {
            throw new DonationException(DonationErrorCode.Security, $"Checkout domain '{host}' is not in the provider allowlist.");
        }

        return trimmed;
    }

    public static string ValidatePolicyUrl(string? rawUrl)
    {
        string trimmed = (rawUrl ?? string.Empty).Trim();
        if (string.IsNullOrEmpty(trimmed))
        {
            throw new DonationException(DonationErrorCode.Validation, "Policy URL cannot be empty.");
        }
        foreach (char c in trimmed)
        {
            if (char.IsControl(c) || char.IsWhiteSpace(c))
            {
                throw new DonationException(DonationErrorCode.Security, "Policy URL contains invalid characters.");
            }
        }
        if (!trimmed.StartsWith("https://", StringComparison.OrdinalIgnoreCase) ||
            !Uri.TryCreate(trimmed, UriKind.Absolute, out Uri? uri) ||
            uri.Scheme != Uri.UriSchemeHttps ||
            !string.IsNullOrEmpty(uri.UserInfo))
        {
            throw new DonationException(DonationErrorCode.Security, "Policy URLs must be valid HTTPS URLs without credentials.");
        }
        string host = uri.Host.ToLowerInvariant();
        if (IsLocalOrIpHost(host) || host.EndsWith(".invalid", StringComparison.Ordinal))
        {
            throw new DonationException(DonationErrorCode.Security, "Policy URL cannot point to localhost, IP literals, or placeholder domains.");
        }
        return trimmed;
    }

    private static bool IsLocalOrIpHost(string host)
    {
        if (host == "localhost" || host.EndsWith(".localhost", StringComparison.Ordinal) || host.EndsWith(".local", StringComparison.Ordinal))
        {
            return true;
        }
        return IPAddress.TryParse(host, out _);
    }

    public static string RedactSensitiveText(string? input)
    {
        if (string.IsNullOrEmpty(input)) return string.Empty;
        string s = SecretKvRegex().Replace(input, "$1[REDACTED]");
        s = PanRegex().Replace(s, "[REDACTED_PAN]");
        return s;
    }

    public static bool VerifyHmacSha256Hex(byte[] secret, byte[] payload, string? signatureHeader)
    {
        if (secret.Length == 0 || string.IsNullOrWhiteSpace(signatureHeader))
        {
            return false;
        }
        string clean = signatureHeader.Trim();
        if (clean.StartsWith("sha256=", StringComparison.OrdinalIgnoreCase))
        {
            clean = clean["sha256=".Length..];
        }
        clean = clean.ToLowerInvariant();
        byte[] computed = HMACSHA256.HashData(secret, payload);
        string expectedHex = Convert.ToHexString(computed).ToLowerInvariant();
        byte[] a = Encoding.ASCII.GetBytes(expectedHex);
        byte[] b = Encoding.ASCII.GetBytes(clean);
        return a.Length == b.Length && CryptographicOperations.FixedTimeEquals(a, b);
    }

    [GeneratedRegex(@"(?i)\b(store_passwd|signature_key|client_secret|api_key|apikey|secret|access_token|authorization|bearer|cvv|otp|password)(\s*[=:]\s*[""']?)([^\s&,""' ;\r\n]+)", RegexOptions.CultureInvariant)]
    private static partial Regex SecretKvRegex();

    [GeneratedRegex(@"\b(?:\d[ -]?){13,19}\b", RegexOptions.CultureInvariant)]
    private static partial Regex PanRegex();
}

/// <summary>Thread-safe idempotency ledger preventing duplicate webhook processing.</summary>
public sealed class IdempotencyLedger
{
    private readonly HashSet<string> _seen = new(StringComparer.Ordinal);
    private readonly object _lock = new();

    public bool RecordOnce(string? eventId)
    {
        string clean = (eventId ?? string.Empty).Trim();
        if (string.IsNullOrEmpty(clean))
        {
            throw new DonationException(DonationErrorCode.Validation, "Webhook event ID cannot be empty.");
        }
        lock (_lock)
        {
            return _seen.Add(clean);
        }
    }
}
