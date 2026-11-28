using System.Windows;
using BanglaHost.Donation.Core;
using BanglaHost.Donation.Wpf;

namespace BanglaHost.SampleHost.Wpf;

public partial class MainWindow : Window
{
    public MainWindow()
    {
        InitializeComponent();
    }

    private void SupportDeveloper_Click(object sender, RoutedEventArgs e)
    {
        SupportTheme theme = ThemeCombo.SelectedIndex switch
        {
            1 => SupportTheme.Light,
            2 => SupportTheme.Dark,
            _ => SupportTheme.System
        };

        CheckoutResult? result = DonationSdk.ShowSupportDialog(
            new HostApplicationInfo
            {
                ApplicationName = "BanglaHost Sample Desktop App",
                ApplicationVersion = "1.0.0",
                CustomSupportMessage = "Voluntary contributions help keep BanglaHost desktop tools maintained and ad-free."
            },
            new SupportDialogOptions
            {
                Owner = this,
                Theme = theme,
                IsNetworkAvailable = true
            });

        LastOutcomeText.Text = result is null
            ? "Support dialog closed without opening checkout."
            : $"State: {result.State} via {result.ProviderDisplayName} ({result.CheckoutUrl})";
    }

    private void ExportDiagnostics_Click(object sender, RoutedEventArgs e)
    {
        string json = DonationSdk.ExportDiagnosticsJson();
        MessageBox.Show(this, json, "Sanitized Diagnostics JSON", MessageBoxButton.OK, MessageBoxImage.Information);
    }
}
