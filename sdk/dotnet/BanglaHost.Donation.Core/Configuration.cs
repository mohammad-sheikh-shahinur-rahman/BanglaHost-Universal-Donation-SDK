using System;
using System.Collections.Generic;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace BanglaHost.Donation.Core;

public sealed class BrandConfig
{
    public string Name { get; set; } = "BanglaHost";
    public string SupportUrl { get; set; } = string.Empty;
    public string PrivacyPolicyUrl { get; set; } = string.Empty;
    public string TermsUrl { get; set; } = string.Empty;
    public string RefundPolicyUrl { get; set; } = string.Empty;
    public string AccentColorHex { get; set; } = "#0067C0";
    public string SupportMessage { get; set; } =
        "Contributions are voluntary and support ongoing Windows software development and maintenance.";
}

public sealed class DonationRulesConfig
{
    public bool Enabled { get; set; } = true;
    public bool OneTime { get; set; } = true;
    public bool Monthly { get; set; } = true;
    public bool CustomAmount { get; set; } = true;
    public Currency DefaultCurrency { get; set; } = Currency.Usd;
    public long MinimumAmountMajor { get; set; } = 1;
    public long MaximumAmountMajor { get; set; } = 500;
    public List<long> PresetAmountsUsd { get; set; } = new() { 1, 5, 10, 25, 50 };
    public List<long> PresetAmountsBdt { get; set; } = new() { 100, 500, 1000, 2500, 5000 };
}

public sealed class ProviderEntryConfig
{
    public bool Enabled { get; set; }
    public string Provider { get; set; } = string.Empty;
    public string CheckoutUrl { get; set; } = string.Empty;
    public string OneTimeCheckoutUrl { get; set; } = string.Empty;
    public string SessionEndpointUrl { get; set; } = string.Empty;
    public bool SupportsOneTime { get; set; }
    public bool SupportsMonthly { get; set; }
    public bool SupportsCustomAmount { get; set; }
    public List<string> AllowedDomains { get; set; } = new();
    public bool MerchantApproved { get; set; }

    public static ProviderEntryConfig DefaultInternational() => new()
    {
        Enabled = false,
        Provider = "patreon",
        SupportsOneTime = false,
        SupportsMonthly = true,
        SupportsCustomAmount = false,
        AllowedDomains = new() { "www.patreon.com", "patreon.com" },
        MerchantApproved = false
    };

    public static ProviderEntryConfig DefaultBangladesh() => new()
    {
        Enabled = false,
        Provider = "sslcommerz",
        SupportsOneTime = true,
        SupportsMonthly = false,
        SupportsCustomAmount = false,
        AllowedDomains = new() { "sandbox.sslcommerz.com", "securepay.sslcommerz.com" },
        MerchantApproved = false
    };
}

public sealed class ProvidersConfig
{
    public ProviderEntryConfig International { get; set; } = ProviderEntryConfig.DefaultInternational();
    public ProviderEntryConfig Bangladesh { get; set; } = ProviderEntryConfig.DefaultBangladesh();
}

public sealed class DonationConfiguration
{
    public const int CurrentSchemaVersion = 1;

    public int SchemaVersion { get; set; } = CurrentSchemaVersion;
    public string Environment { get; set; } = "production";
    public BrandConfig Brand { get; set; } = new();
    public DonationRulesConfig Donation { get; set; } = new();
    public ProvidersConfig Providers { get; set; } = new();
    public int? MigratedFromVersion { get; private set; }

    public static DonationConfiguration FromJson(string json)
    {
        if (string.IsNullOrWhiteSpace(json))
        {
            throw new DonationException(DonationErrorCode.Configuration, "Configuration JSON cannot be empty.");
        }

        JsonDocument doc;
        try
        {
            doc = JsonDocument.Parse(json, new JsonDocumentOptions
            {
                MaxDepth = 32,
                CommentHandling = JsonCommentHandling.Disallow,
                AllowTrailingCommas = false
            });
        }
        catch (JsonException ex)
        {
            throw new DonationException(DonationErrorCode.Configuration, $"Invalid configuration JSON: {ex.Message}", ex);
        }

        using (doc)
        {
            JsonElement root = doc.RootElement;
            if (root.ValueKind != JsonValueKind.Object)
            {
                throw new DonationException(DonationErrorCode.Configuration, "Configuration root must be a JSON object.");
            }

            int rawVersion = 0;
            if (root.TryGetProperty("schema_version", out JsonElement verEl))
            {
                if (verEl.ValueKind != JsonValueKind.Number || !verEl.TryGetInt32(out rawVersion))
                {
                    throw new DonationException(DonationErrorCode.Configuration, "schema_version must be an integer.");
                }
            }

            if (rawVersion < 0 || rawVersion > CurrentSchemaVersion)
            {
                throw new DonationException(
                    DonationErrorCode.Configuration,
                    $"Unsupported schema_version {rawVersion}. Supported versions: 0..{CurrentSchemaVersion}.");
            }

            var cfg = new DonationConfiguration
            {
                SchemaVersion = CurrentSchemaVersion,
                MigratedFromVersion = rawVersion < CurrentSchemaVersion ? rawVersion : null
            };

            if (TryGetString(root, "environment", out string? env) && env is not null)
            {
                string norm = env.Trim().ToLowerInvariant();
                if (norm is not ("production" or "sandbox" or "staging" or "development"))
                {
                    throw new DonationException(DonationErrorCode.Configuration, $"Unsupported environment '{env}'.");
                }
                cfg.Environment = norm;
            }

            if (root.TryGetProperty("brand", out JsonElement brandEl))
            {
                if (brandEl.ValueKind != JsonValueKind.Object)
                {
                    throw new DonationException(DonationErrorCode.Configuration, "'brand' must be a JSON object.");
                }
                if (TryGetString(brandEl, "name", out string? bName) && !string.IsNullOrWhiteSpace(bName))
                {
                    cfg.Brand.Name = bName.Trim();
                }
                if (TryGetString(brandEl, "support_url", out string? supUrl) && supUrl is not null)
                {
                    cfg.Brand.SupportUrl = supUrl.Trim();
                }
                if (TryGetString(brandEl, "privacy_policy_url", out string? privUrl) && privUrl is not null)
                {
                    cfg.Brand.PrivacyPolicyUrl = privUrl.Trim();
                }
                if (TryGetString(brandEl, "terms_url", out string? termsUrl) && termsUrl is not null)
                {
                    cfg.Brand.TermsUrl = termsUrl.Trim();
                }
                if (TryGetString(brandEl, "refund_policy_url", out string? refUrl) && refUrl is not null)
                {
                    cfg.Brand.RefundPolicyUrl = refUrl.Trim();
                }
                if (TryGetString(brandEl, "accent_color_hex", out string? accent) && accent is not null)
                {
                    string hex = accent.Trim();
                    if (!Regex.IsMatch(hex, "^#[0-9A-Fa-f]{6}$"))
                    {
                        throw new DonationException(DonationErrorCode.Configuration, "brand.accent_color_hex must be #RRGGBB.");
                    }
                    cfg.Brand.AccentColorHex = hex;
                }
                if (TryGetString(brandEl, "support_message", out string? msg) && !string.IsNullOrWhiteSpace(msg))
                {
                    cfg.Brand.SupportMessage = msg.Trim();
                }
            }

            if (root.TryGetProperty("donation", out JsonElement donEl))
            {
                if (donEl.ValueKind != JsonValueKind.Object)
                {
                    throw new DonationException(DonationErrorCode.Configuration, "'donation' must be a JSON object.");
                }
                if (TryGetBool(donEl, "enabled", out bool en)) cfg.Donation.Enabled = en;
                if (TryGetBool(donEl, "one_time", out bool ot)) cfg.Donation.OneTime = ot;
                if (TryGetBool(donEl, "monthly", out bool mo)) cfg.Donation.Monthly = mo;
                if (TryGetBool(donEl, "custom_amount", out bool ca)) cfg.Donation.CustomAmount = ca;
                if (TryGetString(donEl, "default_currency", out string? curStr) && curStr is not null)
                {
                    if (!CurrencyExtensions.TryParse(curStr, out Currency cur))
                    {
                        throw new DonationException(DonationErrorCode.Configuration, $"Unsupported default_currency '{curStr}'.");
                    }
                    cfg.Donation.DefaultCurrency = cur;
                }
                if (TryGetInt64(donEl, "minimum_amount", out long minA)) cfg.Donation.MinimumAmountMajor = minA;
                if (TryGetInt64(donEl, "maximum_amount", out long maxA)) cfg.Donation.MaximumAmountMajor = maxA;
                if (donEl.TryGetProperty("preset_amounts_usd", out JsonElement pUsd))
                {
                    cfg.Donation.PresetAmountsUsd = ParsePositiveLongArray(pUsd, "preset_amounts_usd");
                }
                if (donEl.TryGetProperty("preset_amounts_bdt", out JsonElement pBdt))
                {
                    cfg.Donation.PresetAmountsBdt = ParsePositiveLongArray(pBdt, "preset_amounts_bdt");
                }
            }

            if (rawVersion == 0 && TryGetString(root, "patreon_url", out string? legacyPatreon) && !string.IsNullOrWhiteSpace(legacyPatreon))
            {
                cfg.Providers.International.CheckoutUrl = legacyPatreon.Trim();
            }

            if (root.TryGetProperty("providers", out JsonElement provEl))
            {
                if (provEl.ValueKind != JsonValueKind.Object)
                {
                    throw new DonationException(DonationErrorCode.Configuration, "'providers' must be a JSON object.");
                }
                if (provEl.TryGetProperty("international", out JsonElement intlEl))
                {
                    ApplyProviderOverrides(cfg.Providers.International, intlEl, "providers.international");
                }
                if (provEl.TryGetProperty("bangladesh", out JsonElement bdEl))
                {
                    ApplyProviderOverrides(cfg.Providers.Bangladesh, bdEl, "providers.bangladesh");
                }
            }

            cfg.Validate();
            return cfg;
        }
    }

    public void Validate()
    {
        if (Donation.MinimumAmountMajor <= 0)
        {
            throw new DonationException(DonationErrorCode.Configuration, "donation.minimum_amount must be greater than 0.");
        }
        if (Donation.MaximumAmountMajor < Donation.MinimumAmountMajor)
        {
            throw new DonationException(DonationErrorCode.Configuration, "donation.maximum_amount must be >= donation.minimum_amount.");
        }
        if (Donation.MaximumAmountMajor > 100_000)
        {
            throw new DonationException(DonationErrorCode.Configuration, "donation.maximum_amount exceeds safety cap (100000).");
        }

        foreach (string link in new[] { Brand.SupportUrl, Brand.PrivacyPolicyUrl, Brand.TermsUrl, Brand.RefundPolicyUrl })
        {
            if (!string.IsNullOrWhiteSpace(link) && !link.Contains("example.invalid", StringComparison.OrdinalIgnoreCase))
            {
                SecurityGuard.ValidatePolicyUrl(link);
            }
        }

        ValidateProvider("international", Providers.International);
        ValidateProvider("bangladesh", Providers.Bangladesh);
    }

    private static void ValidateProvider(string region, ProviderEntryConfig entry)
    {
        if (!entry.Enabled) return;
        if (!entry.MerchantApproved)
        {
            throw new DonationException(
                DonationErrorCode.Configuration,
                $"Provider '{region}' ({entry.Provider}) cannot be enabled without merchant_approved=true.");
        }
        if (string.IsNullOrWhiteSpace(entry.CheckoutUrl) && string.IsNullOrWhiteSpace(entry.SessionEndpointUrl))
        {
            throw new DonationException(
                DonationErrorCode.Configuration,
                $"Enabled provider '{region}' ({entry.Provider}) must specify a verified checkout_url or session_endpoint_url.");
        }
        if (!string.IsNullOrWhiteSpace(entry.CheckoutUrl))
        {
            SecurityGuard.ValidateCheckoutUrl(entry.CheckoutUrl, entry.AllowedDomains);
        }
        if (!string.IsNullOrWhiteSpace(entry.OneTimeCheckoutUrl))
        {
            SecurityGuard.ValidateCheckoutUrl(entry.OneTimeCheckoutUrl, entry.AllowedDomains);
        }
        if (!string.IsNullOrWhiteSpace(entry.SessionEndpointUrl))
        {
            SecurityGuard.ValidatePolicyUrl(entry.SessionEndpointUrl);
        }
    }

    private static void ApplyProviderOverrides(ProviderEntryConfig target, JsonElement el, string path)
    {
        if (el.ValueKind != JsonValueKind.Object)
        {
            throw new DonationException(DonationErrorCode.Configuration, $"'{path}' must be a JSON object.");
        }
        if (TryGetBool(el, "enabled", out bool en)) target.Enabled = en;
        if (TryGetString(el, "provider", out string? prov) && !string.IsNullOrWhiteSpace(prov))
        {
            target.Provider = prov.Trim().ToLowerInvariant();
            if (!el.TryGetProperty("allowed_domains", out _))
            {
                target.AllowedDomains = DefaultDomainsForProvider(target.Provider);
            }
        }
        if (TryGetString(el, "checkout_url", out string? cu) && cu is not null) target.CheckoutUrl = cu.Trim();
        if (TryGetString(el, "one_time_checkout_url", out string? otcu) && otcu is not null) target.OneTimeCheckoutUrl = otcu.Trim();
        if (TryGetString(el, "session_endpoint_url", out string? seu) && seu is not null) target.SessionEndpointUrl = seu.Trim();
        if (TryGetBool(el, "supports_one_time", out bool sot)) target.SupportsOneTime = sot;
        if (TryGetBool(el, "supports_monthly", out bool smo)) target.SupportsMonthly = smo;
        if (TryGetBool(el, "supports_custom_amount", out bool sca)) target.SupportsCustomAmount = sca;
        if (TryGetBool(el, "merchant_approved", out bool ma)) target.MerchantApproved = ma;
        if (el.TryGetProperty("allowed_domains", out JsonElement domEl))
        {
            if (domEl.ValueKind != JsonValueKind.Array)
            {
                throw new DonationException(DonationErrorCode.Configuration, "allowed_domains must be an array.");
            }
            var domains = new List<string>();
            foreach (JsonElement item in domEl.EnumerateArray())
            {
                if (item.ValueKind != JsonValueKind.String)
                {
                    throw new DonationException(DonationErrorCode.Configuration, "allowed_domains items must be strings.");
                }
                string? s = item.GetString();
                if (!string.IsNullOrWhiteSpace(s))
                {
                    domains.Add(s.Trim().ToLowerInvariant());
                }
            }
            target.AllowedDomains = domains;
        }
    }

    private static List<string> DefaultDomainsForProvider(string provider) => provider switch
    {
        "patreon" => new() { "www.patreon.com", "patreon.com" },
        "sslcommerz" => new() { "sandbox.sslcommerz.com", "securepay.sslcommerz.com" },
        "aamarpay" => new() { "sandbox.aamarpay.com", "secure.aamarpay.com" },
        _ => new()
    };

    private static bool TryGetString(JsonElement obj, string key, out string? value)
    {
        value = null;
        if (!obj.TryGetProperty(key, out JsonElement el) || el.ValueKind == JsonValueKind.Null) return false;
        if (el.ValueKind != JsonValueKind.String)
        {
            throw new DonationException(DonationErrorCode.Configuration, $"'{key}' must be a string.");
        }
        value = el.GetString();
        return true;
    }

    private static bool TryGetBool(JsonElement obj, string key, out bool value)
    {
        value = false;
        if (!obj.TryGetProperty(key, out JsonElement el) || el.ValueKind == JsonValueKind.Null) return false;
        if (el.ValueKind is not (JsonValueKind.True or JsonValueKind.False))
        {
            throw new DonationException(DonationErrorCode.Configuration, $"'{key}' must be a boolean.");
        }
        value = el.GetBoolean();
        return true;
    }

    private static bool TryGetInt64(JsonElement obj, string key, out long value)
    {
        value = 0;
        if (!obj.TryGetProperty(key, out JsonElement el) || el.ValueKind == JsonValueKind.Null) return false;
        if (el.ValueKind != JsonValueKind.Number || !el.TryGetInt64(out value))
        {
            throw new DonationException(DonationErrorCode.Configuration, $"'{key}' must be an integer.");
        }
        return true;
    }

    private static List<long> ParsePositiveLongArray(JsonElement arr, string key)
    {
        if (arr.ValueKind != JsonValueKind.Array)
        {
            throw new DonationException(DonationErrorCode.Configuration, $"'{key}' must be an array.");
        }
        var list = new List<long>();
        foreach (JsonElement item in arr.EnumerateArray())
        {
            if (item.ValueKind != JsonValueKind.Number || !item.TryGetInt64(out long v) || v <= 0)
            {
                throw new DonationException(DonationErrorCode.Configuration, $"'{key}' items must be positive integers.");
            }
            list.Add(v);
        }
        return list;
    }
}
