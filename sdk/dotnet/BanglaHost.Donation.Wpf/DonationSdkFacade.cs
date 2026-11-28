using System;
using System.Windows;
using BanglaHost.Donation.Core;

namespace BanglaHost.Donation.Wpf;

public enum SupportTheme
{
    System,
    Light,
    Dark
}

public sealed class SupportDialogOptions
{
    public Window? Owner { get; init; }
    public SupportTheme Theme { get; init; } = SupportTheme.System;
    public bool IsNetworkAvailable { get; init; } = true;
}

/// <summary>
/// High-level static integration API for Windows WPF host applications:
/// <code>
/// DonationSdk.Initialize(config);
/// DonationSdk.ShowSupportDialog("Example Software", "1.0.0");
/// </code>
/// </summary>
public static class DonationSdk
{
    private static readonly object InitLock = new();
    private static DonationSdkClient? _client;

    public static DonationSdkClient Client
    {
        get
        {
            lock (InitLock)
            {
                return _client ?? throw new DonationException(
                    DonationErrorCode.NotInitialized,
                    "Call DonationSdk.Initialize(...) before using the SDK.");
            }
        }
    }

    public static void Initialize(DonationConfiguration configuration)
    {
        ArgumentNullException.ThrowIfNull(configuration);
        lock (InitLock)
        {
            _client ??= new DonationSdkClient();
            _client.Initialize(configuration);
        }
    }

    public static void InitializeFromJson(string json)
    {
        lock (InitLock)
        {
            _client ??= new DonationSdkClient();
            _client.InitializeFromJson(json);
        }
    }

    public static ProviderCapabilities GetProviderCapabilities(DonorRegion region) =>
        Client.GetProviderCapabilities(region);

    public static string ExportDiagnosticsJson() => Client.ExportDiagnosticsJson();

    public static CheckoutResult? ShowSupportDialog(
        string applicationName,
        string applicationVersion,
        SupportDialogOptions? options = null)
    {
        HostApplicationInfo host = new()
        {
            ApplicationName = applicationName,
            ApplicationVersion = applicationVersion
        };
        return ShowSupportDialog(host, options);
    }

    public static CheckoutResult? ShowSupportDialog(
        HostApplicationInfo hostApplication,
        SupportDialogOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(hostApplication);
        DonationSdkClient sdk = Client;
        sdk.RegisterHostApplication(hostApplication);

        SupportDialogOptions opts = options ?? new SupportDialogOptions();
        DonationDialogViewModel vm = new(sdk, hostApplication, opts.IsNetworkAvailable);
        DonationDialog dialog = new(vm, opts.Theme);
        if (opts.Owner is not null)
        {
            dialog.Owner = opts.Owner;
            dialog.WindowStartupLocation = WindowStartupLocation.CenterOwner;
        }
        bool? accepted = dialog.ShowDialog();
        return accepted == true ? vm.LastCheckoutResult : null;
    }

    public static void Shutdown()
    {
        lock (InitLock)
        {
            _client?.Shutdown();
            _client = null;
        }
    }
}
