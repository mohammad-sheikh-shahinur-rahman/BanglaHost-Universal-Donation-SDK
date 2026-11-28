using System;

namespace BanglaHost.Donation.Core;

/// <summary>
/// Main BanglaHost Universal Donation SDK coordinator for .NET Windows applications.
/// </summary>
public sealed class DonationSdkClient
{
    public const string SdkVersion = "1.0.0";

    private readonly object _stateLock = new();
    private readonly DiagnosticsLogger _logger = new(256);
    private readonly ICheckoutLauncher _launcher;
    private DonationConfiguration? _config;
    private HostApplicationInfo? _hostApp;

    public DonationSdkClient() : this(new WindowsBrowserLauncher()) { }

    public DonationSdkClient(ICheckoutLauncher launcher)
    {
        _launcher = launcher ?? throw new ArgumentNullException(nameof(launcher));
    }

    public bool IsInitialized
    {
        get
        {
            lock (_stateLock)
            {
                return _config is not null;
            }
        }
    }

    public void Initialize(DonationConfiguration configuration)
    {
        ArgumentNullException.ThrowIfNull(configuration);
        configuration.Validate();

        if (configuration.MigratedFromVersion is int orig)
        {
            _logger.Log(
                DiagnosticLevel.Info,
                "config.migration",
                $"Migrated configuration schema from version {orig} to {configuration.SchemaVersion}.");
        }

        _logger.Log(
            DiagnosticLevel.Info,
            "sdk.lifecycle",
            $"Initialized BanglaHost Donation SDK v{SdkVersion} (env={configuration.Environment}).");

        lock (_stateLock)
        {
            _config = configuration;
        }
    }

    public void InitializeFromJson(string json)
    {
        try
        {
            DonationConfiguration cfg = DonationConfiguration.FromJson(json);
            Initialize(cfg);
        }
        catch (DonationException ex)
        {
            _logger.Log(DiagnosticLevel.Error, "config.validation", ex.Message);
            throw;
        }
    }

    public void RegisterHostApplication(HostApplicationInfo host)
    {
        ArgumentNullException.ThrowIfNull(host);
        if (string.IsNullOrWhiteSpace(host.ApplicationName))
        {
            throw new DonationException(DonationErrorCode.Validation, "Host application name cannot be empty.");
        }
        if (!string.IsNullOrWhiteSpace(host.CustomPrivacyPolicyUrl))
        {
            SecurityGuard.ValidatePolicyUrl(host.CustomPrivacyPolicyUrl);
        }

        lock (_stateLock)
        {
            if (_config is null)
            {
                throw new DonationException(DonationErrorCode.NotInitialized, "Donation SDK is not initialized.");
            }
            _hostApp = host;
        }

        _logger.Log(
            DiagnosticLevel.Info,
            "sdk.host",
            $"Registered host application '{host.ApplicationName}' v{host.ApplicationVersion}.");
    }

    public DonationConfiguration GetConfiguration()
    {
        lock (_stateLock)
        {
            return _config ?? throw new DonationException(DonationErrorCode.NotInitialized, "Donation SDK is not initialized.");
        }
    }

    public HostApplicationInfo? GetHostApplication()
    {
        lock (_stateLock)
        {
            return _hostApp;
        }
    }

    public ProviderCapabilities GetProviderCapabilities(DonorRegion region)
    {
        DonationConfiguration cfg = GetConfiguration();
        return ProviderFactory.CreateForRegion(cfg, region).GetCapabilities();
    }

    public CheckoutResult PrepareCheckout(CheckoutRequest request)
    {
        ArgumentNullException.ThrowIfNull(request);
        DonationConfiguration cfg = GetConfiguration();
        if (!cfg.Donation.Enabled)
        {
            _logger.Log(DiagnosticLevel.Warn, "checkout.disabled", "Checkout attempted while donations are globally disabled.");
            throw new DonationException(DonationErrorCode.Disabled, "Voluntary contributions are disabled in configuration.");
        }

        IDonationProvider provider = ProviderFactory.CreateForRegion(cfg, request.Region);
        ProviderCapabilities caps = provider.GetCapabilities();
        try
        {
            string url = provider.BuildCheckoutUrl(request, cfg.Donation.MinimumAmountMajor, cfg.Donation.MaximumAmountMajor);
            return new CheckoutResult
            {
                ProviderId = caps.ProviderId,
                ProviderDisplayName = caps.DisplayName,
                CheckoutUrl = url,
                State = TransactionState.NOT_STARTED,
                IsServerlessSession = caps.UsesServerlessSession,
                UserNotice = "Checkout will open in your default browser. Payment processing, confirmation, and receipts are handled externally by the provider."
            };
        }
        catch (DonationException ex)
        {
            _logger.Log(DiagnosticLevel.Warn, "checkout.rejected", ex.Message);
            throw;
        }
    }

    public CheckoutResult StartCheckout(CheckoutRequest request)
    {
        CheckoutResult prepared = PrepareCheckout(request);
        _logger.Log(
            DiagnosticLevel.Info,
            "checkout.launch",
            $"Opening external browser checkout for provider={prepared.ProviderId} region={request.Region} currency={request.Amount.Currency.ToIsoCode()} frequency={request.Frequency}.");

        try
        {
            _launcher.OpenHttpsUrl(prepared.CheckoutUrl);
        }
        catch (DonationException ex)
        {
            _logger.Log(DiagnosticLevel.Error, "checkout.launch_failed", ex.Message);
            throw;
        }

        return new CheckoutResult
        {
            ProviderId = prepared.ProviderId,
            ProviderDisplayName = prepared.ProviderDisplayName,
            CheckoutUrl = prepared.CheckoutUrl,
            State = TransactionState.CHECKOUT_OPENED,
            IsServerlessSession = prepared.IsServerlessSession,
            UserNotice = prepared.UserNotice
        };
    }

    public void OpenPolicyUrl(string url)
    {
        try
        {
            string validated = SecurityGuard.ValidatePolicyUrl(url);
            _launcher.OpenHttpsUrl(validated);
        }
        catch (DonationException ex)
        {
            _logger.Log(DiagnosticLevel.Warn, "policy.url_rejected", ex.Message);
            throw;
        }
    }

    public string ExportDiagnosticsJson()
    {
        string env;
        lock (_stateLock)
        {
            env = _config?.Environment ?? "uninitialized";
        }
        return _logger.ExportSanitizedJson(SdkVersion, env);
    }

    public void Shutdown()
    {
        _logger.Log(DiagnosticLevel.Info, "sdk.lifecycle", "Shutting down BanglaHost Donation SDK gracefully.");
        lock (_stateLock)
        {
            _config = null;
            _hostApp = null;
        }
    }
}
