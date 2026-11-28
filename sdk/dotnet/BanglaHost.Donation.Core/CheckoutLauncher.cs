using System;
using System.Diagnostics;

namespace BanglaHost.Donation.Core;

public interface ICheckoutLauncher
{
    void OpenHttpsUrl(string validatedUrl);
}

public sealed class WindowsBrowserLauncher : ICheckoutLauncher
{
    public void OpenHttpsUrl(string validatedUrl)
    {
        if (string.IsNullOrWhiteSpace(validatedUrl) ||
            !validatedUrl.StartsWith("https://", StringComparison.OrdinalIgnoreCase))
        {
            throw new DonationException(DonationErrorCode.Security, "Refusing to launch non-HTTPS URL.");
        }

        foreach (char c in validatedUrl)
        {
            if (char.IsControl(c) || char.IsWhiteSpace(c))
            {
                throw new DonationException(DonationErrorCode.Security, "Refusing to launch malformed URL.");
            }
        }

        try
        {
            using var process = Process.Start(new ProcessStartInfo
            {
                FileName = validatedUrl,
                UseShellExecute = true
            });
        }
        catch (Exception ex)
        {
            throw new DonationException(
                DonationErrorCode.LaunchFailed,
                $"Default browser could not be opened: {ex.Message}",
                ex);
        }
    }
}
