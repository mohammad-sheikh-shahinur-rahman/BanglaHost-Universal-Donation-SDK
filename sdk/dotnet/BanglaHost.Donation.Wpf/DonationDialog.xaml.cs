using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Microsoft.Win32;

namespace BanglaHost.Donation.Wpf;

public partial class DonationDialog : Window
{
    public DonationDialogViewModel ViewModel { get; }

    public DonationDialog(DonationDialogViewModel viewModel, SupportTheme theme = SupportTheme.System)
    {
        ViewModel = viewModel ?? throw new ArgumentNullException(nameof(viewModel));
        InitializeComponent();
        DataContext = ViewModel;

        ApplyTheme(theme);
        ApplyBrandOverrides();
    }

    public void ApplyTheme(SupportTheme theme)
    {
        bool useDark = theme switch
        {
            SupportTheme.Dark => true,
            SupportTheme.Light => false,
            _ => DetectWindowsDarkTheme()
        };

        string uri = useDark
            ? "pack://application:,,,/BanglaHost.Donation.Wpf;component/Themes/DarkTheme.xaml"
            : "pack://application:,,,/BanglaHost.Donation.Wpf;component/Themes/LightTheme.xaml";

        Resources.MergedDictionaries.Clear();
        Resources.MergedDictionaries.Add(new ResourceDictionary { Source = new Uri(uri, UriKind.Absolute) });
    }

    private void ApplyBrandOverrides()
    {
        try
        {
            if (ColorConverter.ConvertFromString(ViewModel.AccentColorHex) is Color c)
            {
                Resources["AccentBrush"] = new SolidColorBrush(c);
            }
        }
        catch
        {
            // Keep theme default if invalid hex color was supplied.
        }

        if (!string.IsNullOrWhiteSpace(ViewModel.LogoUri) &&
            Uri.TryCreate(ViewModel.LogoUri, UriKind.RelativeOrAbsolute, out Uri? logoUri))
        {
            try
            {
                BrandLogoImage.Source = new BitmapImage(logoUri);
                BrandLogoImage.Visibility = Visibility.Visible;
            }
            catch
            {
                BrandLogoImage.Visibility = Visibility.Collapsed;
            }
        }
    }

    private static bool DetectWindowsDarkTheme()
    {
        try
        {
            using RegistryKey? key = Registry.CurrentUser.OpenSubKey(
                @"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
            object? val = key?.GetValue("AppsUseLightTheme");
            return val is int i && i == 0;
        }
        catch
        {
            return false;
        }
    }

    private void PresetButton_Click(object sender, RoutedEventArgs e)
    {
        if (sender is Button { Tag: long major })
        {
            ViewModel.SelectedPresetMajor = major;
        }
    }

    private void ContinueButton_Click(object sender, RoutedEventArgs e)
    {
        if (ViewModel.TryLaunchCheckout())
        {
            MessageBox.Show(
                this,
                ViewModel.LastCheckoutResult?.UserNotice ??
                "External checkout opened in your default browser.",
                "External Checkout Opened",
                MessageBoxButton.OK,
                MessageBoxImage.Information);
            DialogResult = true;
            Close();
        }
    }

    private void CancelButton_Click(object sender, RoutedEventArgs e)
    {
        DialogResult = false;
        Close();
    }

    private void PrivacyLink_Click(object sender, RoutedEventArgs e) =>
        ViewModel.OpenPolicy(ViewModel.PrivacyPolicyUrl);

    private void TermsLink_Click(object sender, RoutedEventArgs e) =>
        ViewModel.OpenPolicy(ViewModel.TermsUrl);

    private void RefundLink_Click(object sender, RoutedEventArgs e) =>
        ViewModel.OpenPolicy(ViewModel.RefundPolicyUrl);
}
