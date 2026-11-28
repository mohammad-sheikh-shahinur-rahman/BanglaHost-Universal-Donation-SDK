//! C99 ABI wrapper exposing `banglahost-donation-core` for C, C++, .NET P/Invoke, and other languages.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;

use banglahost_donation_core::models::{
    CheckoutRequest, Currency, DonationFrequency, DonorRegion, HostApplicationInfo, MinorAmount,
    SdkError,
};
use banglahost_donation_core::{DonationSdk, SDK_VERSION};

pub struct BhDonationHandle {
    sdk: DonationSdk,
}

#[repr(C)]
pub struct BhProviderCapabilities {
    pub enabled: c_int,
    pub merchant_approved: c_int,
    pub supports_one_time: c_int,
    pub supports_monthly: c_int,
    pub supports_custom_amount: c_int,
    pub supports_usd: c_int,
    pub supports_bdt: c_int,
    pub supports_eur: c_int,
    pub supports_gbp: c_int,
}

const BH_OK: c_int = 0;
const BH_ERR_NULL_PTR: c_int = -1;
const BH_ERR_INVALID_UTF8: c_int = -2;
const BH_ERR_BUFFER_TOO_SMALL: c_int = -3;
const BH_ERR_NOT_INITIALIZED: c_int = -4;
const BH_ERR_DISABLED: c_int = -5;
const BH_ERR_CONFIG: c_int = -6;
const BH_ERR_VALIDATION: c_int = -7;
const BH_ERR_SECURITY: c_int = -8;
const BH_ERR_UNSUPPORTED: c_int = -9;
const BH_ERR_UNAVAILABLE: c_int = -10;
const BH_ERR_LAUNCH: c_int = -11;

fn map_error(err: &SdkError) -> c_int {
    match err {
        SdkError::NotInitialized => BH_ERR_NOT_INITIALIZED,
        SdkError::Disabled(_) => BH_ERR_DISABLED,
        SdkError::Configuration(_) => BH_ERR_CONFIG,
        SdkError::Validation(_) => BH_ERR_VALIDATION,
        SdkError::Security(_) => BH_ERR_SECURITY,
        SdkError::UnsupportedCapability(_) => BH_ERR_UNSUPPORTED,
        SdkError::ProviderUnavailable(_) => BH_ERR_UNAVAILABLE,
        SdkError::LaunchFailed(_) => BH_ERR_LAUNCH,
    }
}

unsafe fn read_cstr(ptr: *const c_char) -> Result<String, c_int> {
    if ptr.is_null() {
        return Err(BH_ERR_NULL_PTR);
    }
    CStr::from_ptr(ptr)
        .to_str()
        .map(|s| s.to_string())
        .map_err(|_| BH_ERR_INVALID_UTF8)
}

unsafe fn write_buf(text: &str, out_buf: *mut c_char, out_cap: usize) -> c_int {
    if out_buf.is_null() || out_cap == 0 {
        return BH_ERR_NULL_PTR;
    }
    let bytes = text.as_bytes();
    if bytes.len() + 1 > out_cap {
        return BH_ERR_BUFFER_TOO_SMALL;
    }
    ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf as *mut u8, bytes.len());
    *out_buf.add(bytes.len()) = 0;
    BH_OK
}

#[no_mangle]
pub extern "C" fn bh_donation_version() -> *const c_char {
    static VERSION_BYTES: once_cell_or_static::Version = once_cell_or_static::Version;
    let _ = VERSION_BYTES;
    // Null-terminated static version string
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}

mod once_cell_or_static {
    pub struct Version;
}

#[no_mangle]
pub extern "C" fn bh_donation_create() -> *mut BhDonationHandle {
    let handle = Box::new(BhDonationHandle {
        sdk: DonationSdk::new(),
    });
    Box::into_raw(handle)
}

/// # Safety
/// `handle` must be a valid pointer returned by `bh_donation_create` or null.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_destroy(handle: *mut BhDonationHandle) {
    if !handle.is_null() {
        let boxed = Box::from_raw(handle);
        boxed.sdk.shutdown();
    }
}

/// # Safety
/// `handle` and `json_utf8` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_initialize_json(
    handle: *mut BhDonationHandle,
    json_utf8: *const c_char,
    err_buf: *mut c_char,
    err_cap: usize,
) -> c_int {
    if handle.is_null() {
        return BH_ERR_NULL_PTR;
    }
    let json = match read_cstr(json_utf8) {
        Ok(s) => s,
        Err(code) => return code,
    };
    let sdk = &(*handle).sdk;
    match sdk.initialize_from_json(&json) {
        Ok(()) => BH_OK,
        Err(e) => {
            if !err_buf.is_null() && err_cap > 0 {
                let _ = write_buf(&e.to_string(), err_buf, err_cap);
            }
            map_error(&e)
        }
    }
}

/// # Safety
/// `handle`, `app_name`, and `app_version` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_register_host(
    handle: *mut BhDonationHandle,
    app_name: *const c_char,
    app_version: *const c_char,
) -> c_int {
    if handle.is_null() {
        return BH_ERR_NULL_PTR;
    }
    let name = match read_cstr(app_name) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let version = match read_cstr(app_version) {
        Ok(s) => s,
        Err(c) => return c,
    };
    match (*handle)
        .sdk
        .register_host_application(HostApplicationInfo::new(name, version))
    {
        Ok(()) => BH_OK,
        Err(e) => map_error(&e),
    }
}

/// # Safety
/// `handle` and `out_caps` must be valid pointers. `region`: 0 = International, 1 = Bangladesh.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_get_capabilities(
    handle: *mut BhDonationHandle,
    region: c_int,
    out_caps: *mut BhProviderCapabilities,
) -> c_int {
    if handle.is_null() || out_caps.is_null() {
        return BH_ERR_NULL_PTR;
    }
    let r = match region {
        0 => DonorRegion::International,
        1 => DonorRegion::Bangladesh,
        _ => return BH_ERR_VALIDATION,
    };
    match (*handle).sdk.provider_capabilities(r) {
        Ok(caps) => {
            *out_caps = BhProviderCapabilities {
                enabled: caps.enabled as c_int,
                merchant_approved: caps.merchant_approved as c_int,
                supports_one_time: caps.supports_one_time as c_int,
                supports_monthly: caps.supports_monthly as c_int,
                supports_custom_amount: caps.supports_custom_amount as c_int,
                supports_usd: caps.supported_currencies.contains(&Currency::Usd) as c_int,
                supports_bdt: caps.supported_currencies.contains(&Currency::Bdt) as c_int,
                supports_eur: caps.supported_currencies.contains(&Currency::Eur) as c_int,
                supports_gbp: caps.supported_currencies.contains(&Currency::Gbp) as c_int,
            };
            BH_OK
        }
        Err(e) => map_error(&e),
    }
}

/// # Safety
/// `handle`, `currency_code`, `app_name`, `app_version`, `out_url_buf` must be valid pointers.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_start_checkout(
    handle: *mut BhDonationHandle,
    region: c_int,
    frequency: c_int,
    amount_minor: i64,
    currency_code: *const c_char,
    is_custom_amount: c_int,
    recurring_consent: c_int,
    app_name: *const c_char,
    app_version: *const c_char,
    out_url_buf: *mut c_char,
    out_url_cap: usize,
    err_buf: *mut c_char,
    err_cap: usize,
) -> c_int {
    if handle.is_null() {
        return BH_ERR_NULL_PTR;
    }
    let r = match region {
        0 => DonorRegion::International,
        1 => DonorRegion::Bangladesh,
        _ => return BH_ERR_VALIDATION,
    };
    let f = match frequency {
        0 => DonationFrequency::OneTime,
        1 => DonationFrequency::Monthly,
        _ => return BH_ERR_VALIDATION,
    };
    let cur_str = match read_cstr(currency_code) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let currency = match Currency::parse(&cur_str) {
        Some(c) => c,
        None => return BH_ERR_VALIDATION,
    };
    let amount = match MinorAmount::from_minor(amount_minor, currency) {
        Ok(a) => a,
        Err(e) => {
            if !err_buf.is_null() && err_cap > 0 {
                let _ = write_buf(&e.to_string(), err_buf, err_cap);
            }
            return map_error(&e);
        }
    };
    let name = match read_cstr(app_name) {
        Ok(s) => s,
        Err(c) => return c,
    };
    let version = match read_cstr(app_version) {
        Ok(s) => s,
        Err(c) => return c,
    };

    let req = CheckoutRequest {
        region: r,
        frequency: f,
        amount,
        is_custom_amount: is_custom_amount != 0,
        recurring_consent_acknowledged: recurring_consent != 0,
        application_name: name,
        application_version: version,
    };

    match (*handle).sdk.start_checkout(&req) {
        Ok(res) => {
            if !out_url_buf.is_null() && out_url_cap > 0 {
                let w = write_buf(&res.checkout_url, out_url_buf, out_url_cap);
                if w != BH_OK {
                    return w;
                }
            }
            BH_OK
        }
        Err(e) => {
            if !err_buf.is_null() && err_cap > 0 {
                let _ = write_buf(&e.to_string(), err_buf, err_cap);
            }
            map_error(&e)
        }
    }
}

/// # Safety
/// `handle` must be valid. Caller frees the returned pointer with `bh_donation_free_string`.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_export_diagnostics_json(
    handle: *mut BhDonationHandle,
) -> *mut c_char {
    if handle.is_null() {
        return ptr::null_mut();
    }
    let json = (*handle).sdk.export_diagnostics_json();
    match CString::new(json) {
        Ok(cs) => cs.into_raw(),
        Err(_) => ptr::null_mut(),
    }
}

/// # Safety
/// `ptr` must have been allocated by `bh_donation_export_diagnostics_json`.
#[no_mangle]
pub unsafe extern "C" fn bh_donation_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        let _ = CString::from_raw(ptr);
    }
}

#[allow(dead_code)]
fn _version_ref() -> &'static str {
    SDK_VERSION
}
