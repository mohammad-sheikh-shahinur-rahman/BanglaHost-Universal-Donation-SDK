using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Linq;
using System.Runtime.CompilerServices;
using BanglaHost.Donation.Core;

namespace BanglaHost.Donation.Wpf;

public sealed class PresetOption
{
    public long MajorAmount { get; init; }
    public string Label { get; init; } = string.Empty;
}

public sealed class DonationDialogViewModel : INotifyPropertyChanged
{
    private readonly DonationSdkClient _sdk;
    private readonly DonationConfiguration _config;
    private readonly HostApplicationInfo _host;

    private DonorRegion _selectedRegion;
    private DonationFrequency _selectedFrequency;
    private Currency _selectedCurrency;
    private long? _selectedPresetMajor;
    private string _customAmountText = string.Empty;
    private bool _useCustomAmount;
    private bool _recurringConsentAcknowledged;
    private bool _isNetworkAvailable;
    private bool _isBusy;
    private string _statusMessage = string.Empty;
    private bool _isErrorStatus;

    public DonationDialogViewModel(
        DonationSdkClient sdk,
        HostApplicationInfo host,
        bool isNetworkAvailable = true)
    {
        _sdk = sdk ?? throw new ArgumentNullException(nameof(sdk));
        _host = host ?? throw new ArgumentNullException(nameof(host));
        _config = sdk.GetConfiguration();
        _isNetworkAvailable = isNetworkAvailable;

        InternationalCapabilities = sdk.GetProviderCapabilities(DonorRegion.International);
        BangladeshCapabilities = sdk.GetProviderCapabilities(DonorRegion.Bangladesh);

        _selectedRegion = InternationalCapabilities.Enabled
            ? DonorRegion.International
            : BangladeshCapabilities.Enabled
                ? DonorRegion.Bangladesh
                : DonorRegion.International;

        SyncDefaultsForRegion();
        RefreshPresets();
    }

    public event PropertyChangedEventHandler? PropertyChanged;

    public string BrandName => _config.Brand.Name;
    public string ApplicationName => _host.ApplicationName;
    public string ApplicationVersion => _host.ApplicationVersion;
    public string AccentColorHex => _host.CustomAccentColorHex ?? _config.Brand.AccentColorHex;
    public string? LogoUri => _host.CustomLogoUri;
    public string SupportMessage => _host.CustomSupportMessage ?? _config.Brand.SupportMessage;

    public string PrivacyPolicyUrl => !string.IsNullOrWhiteSpace(_host.CustomPrivacyPolicyUrl)
        ? _host.CustomPrivacyPolicyUrl!
        : _config.Brand.PrivacyPolicyUrl;

    public string TermsUrl => _config.Brand.TermsUrl;
    public string RefundPolicyUrl => _config.Brand.RefundPolicyUrl;

    public bool HasPrivacyLink => IsOpenablePolicyUrl(PrivacyPolicyUrl);
    public bool HasTermsLink => IsOpenablePolicyUrl(TermsUrl);
    public bool HasRefundLink => IsOpenablePolicyUrl(RefundPolicyUrl);

    public ProviderCapabilities InternationalCapabilities { get; }
    public ProviderCapabilities BangladeshCapabilities { get; }

    public ProviderCapabilities ActiveCapabilities => SelectedRegion == DonorRegion.International
        ? InternationalCapabilities
        : BangladeshCapabilities;

    public ObservableCollection<Currency> AvailableCurrencies { get; } = new();
    public ObservableCollection<PresetOption> PresetOptions { get; } = new();

    public CheckoutResult? LastCheckoutResult { get; private set; }

    public bool IsGloballyEnabled => _config.Donation.Enabled;

    public DonorRegion SelectedRegion
    {
        get => _selectedRegion;
        set
        {
            if (_selectedRegion != value)
            {
                _selectedRegion = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(IsInternationalSelected));
                OnPropertyChanged(nameof(IsBangladeshSelected));
                SyncDefaultsForRegion();
                RefreshPresets();
                NotifyCapabilityBindings();
            }
        }
    }

    public bool IsInternationalSelected
    {
        get => SelectedRegion == DonorRegion.International;
        set { if (value) SelectedRegion = DonorRegion.International; }
    }

    public bool IsBangladeshSelected
    {
        get => SelectedRegion == DonorRegion.Bangladesh;
        set { if (value) SelectedRegion = DonorRegion.Bangladesh; }
    }

    public DonationFrequency SelectedFrequency
    {
        get => _selectedFrequency;
        set
        {
            if (_selectedFrequency != value)
            {
                _selectedFrequency = value;
                if (_selectedFrequency == DonationFrequency.OneTime)
                {
                    RecurringConsentAcknowledged = false;
                }
                OnPropertyChanged();
                OnPropertyChanged(nameof(IsOneTimeSelected));
                OnPropertyChanged(nameof(IsMonthlySelected));
                OnPropertyChanged(nameof(RequiresRecurringConsent));
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public bool IsOneTimeSelected
    {
        get => SelectedFrequency == DonationFrequency.OneTime;
        set { if (value) SelectedFrequency = DonationFrequency.OneTime; }
    }

    public bool IsMonthlySelected
    {
        get => SelectedFrequency == DonationFrequency.Monthly;
        set { if (value) SelectedFrequency = DonationFrequency.Monthly; }
    }

    public Currency SelectedCurrency
    {
        get => _selectedCurrency;
        set
        {
            if (_selectedCurrency != value)
            {
                _selectedCurrency = value;
                OnPropertyChanged();
                RefreshPresets();
            }
        }
    }

    public long? SelectedPresetMajor
    {
        get => _selectedPresetMajor;
        set
        {
            _selectedPresetMajor = value;
            if (value.HasValue)
            {
                _useCustomAmount = false;
                OnPropertyChanged(nameof(UseCustomAmount));
            }
            OnPropertyChanged();
            OnPropertyChanged(nameof(CanContinueCheckout));
        }
    }

    public string CustomAmountText
    {
        get => _customAmountText;
        set
        {
            if (_customAmountText != value)
            {
                _customAmountText = value;
                if (!string.IsNullOrWhiteSpace(value))
                {
                    _useCustomAmount = true;
                    _selectedPresetMajor = null;
                    OnPropertyChanged(nameof(UseCustomAmount));
                    OnPropertyChanged(nameof(SelectedPresetMajor));
                }
                OnPropertyChanged();
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public bool UseCustomAmount
    {
        get => _useCustomAmount;
        set
        {
            if (_useCustomAmount != value)
            {
                _useCustomAmount = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public bool RecurringConsentAcknowledged
    {
        get => _recurringConsentAcknowledged;
        set
        {
            if (_recurringConsentAcknowledged != value)
            {
                _recurringConsentAcknowledged = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public bool IsNetworkAvailable
    {
        get => _isNetworkAvailable;
        set
        {
            if (_isNetworkAvailable != value)
            {
                _isNetworkAvailable = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(ShowOfflineBanner));
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public bool ShowOfflineBanner => !IsNetworkAvailable;

    public bool IsBusy
    {
        get => _isBusy;
        private set
        {
            if (_isBusy != value)
            {
                _isBusy = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(CanContinueCheckout));
            }
        }
    }

    public string StatusMessage
    {
        get => _statusMessage;
        private set
        {
            if (_statusMessage != value)
            {
                _statusMessage = value;
                OnPropertyChanged();
                OnPropertyChanged(nameof(HasStatusMessage));
            }
        }
    }

    public bool HasStatusMessage => !string.IsNullOrWhiteSpace(StatusMessage);

    public bool IsErrorStatus
    {
        get => _isErrorStatus;
        private set
        {
            if (_isErrorStatus != value)
            {
                _isErrorStatus = value;
                OnPropertyChanged();
            }
        }
    }

    public bool CanSelectOneTime => IsGloballyEnabled && _config.Donation.OneTime && ActiveCapabilities.Enabled && ActiveCapabilities.SupportsOneTime;
    public bool CanSelectMonthly => IsGloballyEnabled && _config.Donation.Monthly && ActiveCapabilities.Enabled && ActiveCapabilities.SupportsMonthly;
    public bool CanEnterCustomAmount => IsGloballyEnabled && _config.Donation.CustomAmount && ActiveCapabilities.Enabled && ActiveCapabilities.SupportsCustomAmount;
    public bool RequiresRecurringConsent => SelectedFrequency == DonationFrequency.Monthly && CanSelectMonthly;

    public string ProviderDisplayName => ActiveCapabilities.DisplayName;
    public string ProviderStatusText => !IsGloballyEnabled
        ? "Contributions disabled by host configuration."
        : ActiveCapabilities.Enabled
            ? "Available — External browser checkout"
            : "Disabled / Awaiting merchant approval";

    public string ProviderLimitationText => ActiveCapabilities.LimitationNote;
    public string CancellationNoticeText => ActiveCapabilities.CancellationNote;

    public bool CanContinueCheckout =>
        !IsBusy &&
        IsNetworkAvailable &&
        IsGloballyEnabled &&
        ActiveCapabilities.Enabled &&
        (SelectedFrequency == DonationFrequency.OneTime ? CanSelectOneTime : CanSelectMonthly && RecurringConsentAcknowledged);

    public CheckoutRequest BuildRequest()
    {
        MinorAmount amount = UseCustomAmount
            ? MinorAmount.ParseDecimal(CustomAmountText, SelectedCurrency)
            : SelectedPresetMajor.HasValue
                ? MinorAmount.FromMajor(SelectedPresetMajor.Value, SelectedCurrency)
                : throw new DonationException(DonationErrorCode.Validation, "Please select a preset amount.");

        return new CheckoutRequest
        {
            Region = SelectedRegion,
            Frequency = SelectedFrequency,
            Amount = amount,
            IsCustomAmount = UseCustomAmount,
            RecurringConsentAcknowledged = RecurringConsentAcknowledged,
            ApplicationName = _host.ApplicationName,
            ApplicationVersion = _host.ApplicationVersion
        };
    }

    public bool TryLaunchCheckout()
    {
        StatusMessage = string.Empty;
        IsErrorStatus = false;

        if (!IsNetworkAvailable)
        {
            IsErrorStatus = true;
            StatusMessage = "No active internet connection detected. Connect to the internet to open external checkout in your browser.";
            return false;
        }

        IsBusy = true;
        try
        {
            CheckoutRequest req = BuildRequest();
            CheckoutResult result = _sdk.StartCheckout(req);
            LastCheckoutResult = result;
            IsErrorStatus = false;
            StatusMessage = result.UserNotice;
            return true;
        }
        catch (DonationException ex)
        {
            IsErrorStatus = true;
            StatusMessage = ex.Message;
            return false;
        }
        finally
        {
            IsBusy = false;
        }
    }

    public void OpenPolicy(string url)
    {
        try
        {
            _sdk.OpenPolicyUrl(url);
        }
        catch (DonationException ex)
        {
            IsErrorStatus = true;
            StatusMessage = ex.Message;
        }
    }

    private void SyncDefaultsForRegion()
    {
        ProviderCapabilities caps = ActiveCapabilities;
        AvailableCurrencies.Clear();
        foreach (Currency cur in caps.SupportedCurrencies)
        {
            AvailableCurrencies.Add(cur);
        }

        _selectedCurrency = caps.SupportedCurrencies.Contains(_config.Donation.DefaultCurrency)
            ? _config.Donation.DefaultCurrency
            : caps.SupportedCurrencies.FirstOrDefault(Currency.Usd);
        OnPropertyChanged(nameof(SelectedCurrency));

        if (!caps.SupportsOneTime && caps.SupportsMonthly)
        {
            _selectedFrequency = DonationFrequency.Monthly;
        }
        else
        {
            _selectedFrequency = DonationFrequency.OneTime;
        }
        _recurringConsentAcknowledged = false;
        OnPropertyChanged(nameof(SelectedFrequency));
        OnPropertyChanged(nameof(IsOneTimeSelected));
        OnPropertyChanged(nameof(IsMonthlySelected));
        OnPropertyChanged(nameof(RecurringConsentAcknowledged));
    }

    private void RefreshPresets()
    {
        PresetOptions.Clear();
        var list = SelectedCurrency == Currency.Bdt
            ? _config.Donation.PresetAmountsBdt
            : _config.Donation.PresetAmountsUsd;
        string sym = SelectedCurrency.ToDisplaySymbol();
        foreach (long v in list)
        {
            PresetOptions.Add(new PresetOption { MajorAmount = v, Label = $"{sym}{v}" });
        }
        if (PresetOptions.Count > 0)
        {
            _selectedPresetMajor = PresetOptions.Count > 1 ? PresetOptions[1].MajorAmount : PresetOptions[0].MajorAmount;
            _useCustomAmount = false;
        }
        OnPropertyChanged(nameof(SelectedPresetMajor));
        OnPropertyChanged(nameof(UseCustomAmount));
    }

    private void NotifyCapabilityBindings()
    {
        OnPropertyChanged(nameof(ActiveCapabilities));
        OnPropertyChanged(nameof(CanSelectOneTime));
        OnPropertyChanged(nameof(CanSelectMonthly));
        OnPropertyChanged(nameof(CanEnterCustomAmount));
        OnPropertyChanged(nameof(RequiresRecurringConsent));
        OnPropertyChanged(nameof(ProviderDisplayName));
        OnPropertyChanged(nameof(ProviderStatusText));
        OnPropertyChanged(nameof(ProviderLimitationText));
        OnPropertyChanged(nameof(CancellationNoticeText));
        OnPropertyChanged(nameof(CanContinueCheckout));
    }

    private static bool IsOpenablePolicyUrl(string? url) =>
        !string.IsNullOrWhiteSpace(url) &&
        url.StartsWith("https://", StringComparison.OrdinalIgnoreCase) &&
        !url.Contains("example.invalid", StringComparison.OrdinalIgnoreCase);

    private void OnPropertyChanged([CallerMemberName] string? name = null) =>
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
}
