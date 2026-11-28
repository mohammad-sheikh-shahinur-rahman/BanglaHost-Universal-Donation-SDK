using System;
using System.Runtime.InteropServices;

namespace BanglaHost.Donation.Core;

/// <summary>
/// Optional P/Invoke bridge to the native Rust `banglahost_donation_ffi.dll` core.
/// Allows .NET host apps to share the exact native Rust engine if deployed alongside the DLL.
/// </summary>
public static class NativeCoreBridge
{
    private const string DllName = "banglahost_donation_ffi";

    [DllImport(DllName, EntryPoint = "bh_donation_version", ExactSpelling = true)]
    private static extern IntPtr NativeVersion();

    [DllImport(DllName, EntryPoint = "bh_donation_create", ExactSpelling = true)]
    public static extern IntPtr Create();

    [DllImport(DllName, EntryPoint = "bh_donation_destroy", ExactSpelling = true)]
    public static extern void Destroy(IntPtr handle);

    [DllImport(DllName, EntryPoint = "bh_donation_initialize_json", ExactSpelling = true)]
    public static extern int InitializeJson(
        IntPtr handle,
        [MarshalAs(UnmanagedType.LPUTF8Str)] string jsonUtf8,
        IntPtr errBuf,
        nuint errCap);

    public static string? TryGetNativeVersion()
    {
        try
        {
            IntPtr ptr = NativeVersion();
            return Marshal.PtrToStringUTF8(ptr);
        }
        catch (DllNotFoundException)
        {
            return null;
        }
    }
}
