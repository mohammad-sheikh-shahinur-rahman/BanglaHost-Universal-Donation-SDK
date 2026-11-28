//! Native Win32 High-DPI accessible Donation Dialog for pure Rust and C/C++ Windows apps.
//! Uses zero external GUI crates; adapts automatically to Windows Dark/Light mode via registry
//! + DWM dark title bar and computes layout in DPI-scaled logical units.

use banglahost_donation_core::models::{
    CheckoutRequest, Currency, DonationFrequency, DonorRegion, HostApplicationInfo, MinorAmount,
    SdkError,
};
use banglahost_donation_core::provider::ProviderCapabilities;
use banglahost_donation_core::DonationSdk;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogTheme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Win32DialogOptions {
    pub theme: DialogTheme,
    pub parent_hwnd: isize,
}

impl Default for Win32DialogOptions {
    fn default() -> Self {
        Self {
            theme: DialogTheme::System,
            parent_hwnd: 0,
        }
    }
}

/// View-model state used by the Win32 dialog and testable headlessly without opening a window.
#[derive(Debug, Clone)]
pub struct Win32DialogState {
    pub app_name: String,
    pub app_version: String,
    pub brand_name: String,
    pub support_message: String,
    pub region: DonorRegion,
    pub frequency: DonationFrequency,
    pub currency: Currency,
    pub selected_preset_major: Option<i64>,
    pub custom_amount_text: String,
    pub use_custom_amount: bool,
    pub recurring_consent_checked: bool,
    pub presets_usd: Vec<i64>,
    pub presets_bdt: Vec<i64>,
    pub intl_caps: ProviderCapabilities,
    pub bd_caps: ProviderCapabilities,
    pub privacy_url: String,
    pub terms_url: String,
    pub refund_url: String,
}

impl Win32DialogState {
    pub fn from_sdk(sdk: &DonationSdk, host: &HostApplicationInfo) -> Result<Self, SdkError> {
        let cfg = sdk.configuration()?;
        let intl_caps = sdk.provider_capabilities(DonorRegion::International)?;
        let bd_caps = sdk.provider_capabilities(DonorRegion::Bangladesh)?;

        let initial_region = if intl_caps.enabled {
            DonorRegion::International
        } else if bd_caps.enabled {
            DonorRegion::Bangladesh
        } else {
            DonorRegion::International
        };

        let active_caps = match initial_region {
            DonorRegion::International => &intl_caps,
            DonorRegion::Bangladesh => &bd_caps,
        };

        let frequency = if active_caps.supports_monthly && !active_caps.supports_one_time {
            DonationFrequency::Monthly
        } else {
            DonationFrequency::OneTime
        };

        let currency = if active_caps
            .supported_currencies
            .contains(&cfg.donation.default_currency)
        {
            cfg.donation.default_currency
        } else {
            active_caps
                .supported_currencies
                .first()
                .copied()
                .unwrap_or(Currency::Usd)
        };

        let default_preset = if currency == Currency::Bdt {
            cfg.donation.preset_amounts_bdt.get(1).copied().or(Some(500))
        } else {
            cfg.donation.preset_amounts_usd.get(1).copied().or(Some(5))
        };

        Ok(Self {
            app_name: host.application_name.clone(),
            app_version: host.application_version.clone(),
            brand_name: cfg.brand.name,
            support_message: host
                .custom_support_message
                .clone()
                .unwrap_or(cfg.brand.support_message),
            region: initial_region,
            frequency,
            currency,
            selected_preset_major: default_preset,
            custom_amount_text: String::new(),
            use_custom_amount: false,
            recurring_consent_checked: false,
            presets_usd: cfg.donation.preset_amounts_usd,
            presets_bdt: cfg.donation.preset_amounts_bdt,
            intl_caps,
            bd_caps,
            privacy_url: host
                .custom_privacy_policy_url
                .clone()
                .unwrap_or(cfg.brand.privacy_policy_url),
            terms_url: cfg.brand.terms_url,
            refund_url: cfg.brand.refund_policy_url,
        })
    }

    pub fn active_capabilities(&self) -> &ProviderCapabilities {
        match self.region {
            DonorRegion::International => &self.intl_caps,
            DonorRegion::Bangladesh => &self.bd_caps,
        }
    }

    pub fn active_presets(&self) -> &[i64] {
        if self.currency == Currency::Bdt {
            &self.presets_bdt
        } else {
            &self.presets_usd
        }
    }

    pub fn build_checkout_request(&self) -> Result<CheckoutRequest, SdkError> {
        let amount = if self.use_custom_amount {
            MinorAmount::parse_decimal(&self.custom_amount_text, self.currency)?
        } else {
            let major = self.selected_preset_major.ok_or_else(|| {
                SdkError::Validation("Please select a preset amount.".to_string())
            })?;
            MinorAmount::from_major(major, self.currency)?
        };

        Ok(CheckoutRequest {
            region: self.region,
            frequency: self.frequency,
            amount,
            is_custom_amount: self.use_custom_amount,
            recurring_consent_acknowledged: self.recurring_consent_checked,
            application_name: self.app_name.clone(),
            application_version: self.app_version.clone(),
        })
    }
}

/// Shows the native Windows Support Developer dialog.
pub fn show_support_dialog(
    sdk: &DonationSdk,
    host: &HostApplicationInfo,
    options: Win32DialogOptions,
) -> Result<Option<String>, SdkError> {
    let state = Win32DialogState::from_sdk(sdk, host)?;
    #[cfg(windows)]
    {
        win32_impl::run_modal_dialog(sdk, state, options)
    }
    #[cfg(not(windows))]
    {
        let _ = (sdk, state, options);
        Err(SdkError::LaunchFailed(
            "Win32 Donation Dialog requires Windows.".to_string(),
        ))
    }
}

#[cfg(windows)]
mod win32_impl {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::Mutex;

    use banglahost_donation_core::models::{Currency, DonationFrequency, DonorRegion, SdkError};
    use banglahost_donation_core::DonationSdk;

    use super::{DialogTheme, Win32DialogOptions, Win32DialogState};

    type Hwnd = isize;
    type Hinstance = isize;
    type Hbrush = isize;
    type Hfont = isize;
    type Wparam = usize;
    type Lparam = isize;
    type Lresult = isize;

    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;
    const WS_BORDER: u32 = 0x0080_0000;
    const BS_PUSHBUTTON: u32 = 0x0000_0000;
    const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;
    const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
    const ES_AUTOHSCROLL: u32 = 0x0080;
    const SS_LEFT: u32 = 0x0000_0000;
    const WM_CREATE: u32 = 0x0001;
    const WM_DESTROY: u32 = 0x0002;
    const WM_CLOSE: u32 = 0x0010;
    const WM_COMMAND: u32 = 0x0111;
    const WM_CTLCOLORSTATIC: u32 = 0x0138;
    const WM_CTLCOLORDLG: u32 = 0x0136;
    const WM_SETFONT: u32 = 0x0030;
    const WM_GETTEXT: u32 = 0x000D;
    const WM_SETTEXT: u32 = 0x000C;
    const BM_GETCHECK: u32 = 0x00F0;
    const BM_SETCHECK: u32 = 0x00F1;
    const SW_SHOW: i32 = 5;
    const MB_OK: u32 = 0x0000_0000;
    const MB_ICONINFORMATION: u32 = 0x0000_0040;
    const MB_ICONWARNING: u32 = 0x0000_0030;

    const ID_BTN_REGION_INTL: usize = 101;
    const ID_BTN_REGION_BD: usize = 102;
    const ID_BTN_FREQ_ONETIME: usize = 103;
    const ID_BTN_FREQ_MONTHLY: usize = 104;
    const ID_PRESET_BASE: usize = 200; // 200..204
    const ID_EDIT_CUSTOM: usize = 210;
    const ID_CHK_CONSENT: usize = 211;
    const ID_LBL_PROVIDER_INFO: usize = 212;
    const ID_BTN_PRIVACY: usize = 213;
    const ID_BTN_REFUND: usize = 214;
    const ID_BTN_CONTINUE: usize = 301;
    const ID_BTN_CANCEL: usize = 302;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: isize,
        h_cursor: isize,
        hbr_background: Hbrush,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: isize,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        w_param: Wparam,
        l_param: Lparam,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: isize,
            instance: Hinstance,
            param: isize,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn UpdateWindow(hwnd: Hwnd) -> i32;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn IsDialogMessageW(hwnd: Hwnd, msg: *mut Msg) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> Lresult;
        fn PostQuitMessage(code: i32);
        fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
        fn EnableWindow(hwnd: Hwnd, enable: i32) -> i32;
        fn SendMessageW(hwnd: Hwnd, msg: u32, w: Wparam, l: Lparam) -> Lresult;
        fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, utype: u32) -> i32;
        fn GetDpiForWindow(hwnd: Hwnd) -> u32;
        fn LoadCursorW(instance: Hinstance, name: isize) -> isize;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn CreateSolidBrush(color: u32) -> Hbrush;
        fn CreateFontW(
            height: i32,
            width: i32,
            esc: i32,
            orient: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strike: u32,
            charset: u32,
            out_prec: u32,
            clip_prec: u32,
            quality: u32,
            pitch: u32,
            face: *const u16,
        ) -> Hfont;
        fn SetTextColor(hdc: isize, color: u32) -> u32;
        fn SetBkColor(hdc: isize, color: u32) -> u32;
    }

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: Hwnd, attr: u32, val: *const u32, size: u32) -> i32;
    }

    struct ActiveDialogContext {
        sdk: *const DonationSdk,
        state: Win32DialogState,
        is_dark: bool,
        bg_brush: Hbrush,
        font: Hfont,
        opened_url: Option<String>,
    }

    static ACTIVE_CTX: Mutex<Option<usize>> = Mutex::new(None);

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn scale(px: i32, dpi: u32) -> i32 {
        (px * dpi as i32) / 96
    }

    pub fn run_modal_dialog(
        sdk: &DonationSdk,
        state: Win32DialogState,
        options: Win32DialogOptions,
    ) -> Result<Option<String>, SdkError> {
        let is_dark = matches!(options.theme, DialogTheme::Dark);
        let bg_color = if is_dark { 0x00202020 } else { 0x00F3F3F3 };
        let bg_brush = unsafe { CreateSolidBrush(bg_color) };
        let font_name = to_wide("Segoe UI");
        let font = unsafe { CreateFontW(-15, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr()) };

        let mut ctx = Box::new(ActiveDialogContext {
            sdk: sdk as *const DonationSdk,
            state,
            is_dark,
            bg_brush,
            font,
            opened_url: None,
        });

        {
            let mut guard = ACTIVE_CTX.lock().unwrap();
            *guard = Some((&mut *ctx as *mut ActiveDialogContext) as usize);
        }

        let cls_name = to_wide("BanglaHostDonationWin32Dialog");
        let wnd_title = to_wide(&format!("Support Developer - {}", ctx.state.app_name));

        unsafe {
            let wc = WndClassExW {
                cb_size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: dialog_wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: 0,
                h_icon: 0,
                h_cursor: LoadCursorW(0, 32512),
                hbr_background: bg_brush,
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: cls_name.as_ptr(),
                h_icon_sm: 0,
            };
            RegisterClassExW(&wc);

            let hwnd = CreateWindowExW(
                0,
                cls_name.as_ptr(),
                wnd_title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
                160,
                120,
                560,
                560,
                options.parent_hwnd,
                0,
                0,
                0,
            );
            if hwnd == 0 {
                *ACTIVE_CTX.lock().unwrap() = None;
                return Err(SdkError::LaunchFailed("Failed to create Win32 dialog window.".to_string()));
            }

            if is_dark {
                let dark_val: u32 = 1;
                let _ = DwmSetWindowAttribute(hwnd, 20, &dark_val, 4);
            }

            ShowWindow(hwnd, SW_SHOW);
            UpdateWindow(hwnd);

            let mut msg = std::mem::zeroed::<Msg>();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                if IsDialogMessageW(hwnd, &mut msg) == 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
        }

        let result = ctx.opened_url.clone();
        *ACTIVE_CTX.lock().unwrap() = None;
        Ok(result)
    }

    extern "system" fn dialog_wnd_proc(
        hwnd: Hwnd,
        msg: u32,
        w_param: Wparam,
        l_param: Lparam,
    ) -> Lresult {
        let ptr_opt = *ACTIVE_CTX.lock().unwrap();
        let Some(ptr_val) = ptr_opt else {
            return unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) };
        };
        let ctx = unsafe { &mut *(ptr_val as *mut ActiveDialogContext) };

        match msg {
            WM_CREATE => {
                build_controls(hwnd, ctx);
                sync_ui_from_state(hwnd, ctx);
                0
            }
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC => {
                unsafe {
                    SetTextColor(w_param as isize, if ctx.is_dark { 0x00F0F0F0 } else { 0x001B1B1B });
                    SetBkColor(w_param as isize, if ctx.is_dark { 0x00202020 } else { 0x00F3F3F3 });
                }
                ctx.bg_brush
            }
            WM_COMMAND => {
                let id = w_param & 0xFFFF;
                handle_command(hwnd, ctx, id);
                0
            }
            WM_CLOSE => {
                unsafe { DestroyWindow(hwnd) };
                0
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }

    fn create_ctrl(
        parent: Hwnd,
        class: &str,
        text: &str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        id: usize,
        dpi: u32,
        font: Hfont,
    ) -> Hwnd {
        let cls = to_wide(class);
        let txt = to_wide(text);
        unsafe {
            let child = CreateWindowExW(
                0,
                cls.as_ptr(),
                txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                scale(x, dpi),
                scale(y, dpi),
                scale(w, dpi),
                scale(h, dpi),
                parent,
                id as isize,
                0,
                0,
            );
            SendMessageW(child, WM_SETFONT, font as usize, 1);
            child
        }
    }

    fn build_controls(hwnd: Hwnd, ctx: &ActiveDialogContext) {
        let dpi = unsafe {
            let d = GetDpiForWindow(hwnd);
            if d == 0 { 96 } else { d }
        };
        let f = ctx.font;

        create_ctrl(
            hwnd,
            "STATIC",
            &format!("Support {} Development", ctx.state.brand_name),
            SS_LEFT,
            20,
            16,
            500,
            24,
            1,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "STATIC",
            &ctx.state.support_message,
            SS_LEFT,
            20,
            46,
            500,
            40,
            2,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "International",
            WS_TABSTOP | BS_PUSHBUTTON,
            20,
            96,
            140,
            30,
            ID_BTN_REGION_INTL,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Bangladesh (BDT)",
            WS_TABSTOP | BS_PUSHBUTTON,
            170,
            96,
            150,
            30,
            ID_BTN_REGION_BD,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "One-Time",
            WS_TABSTOP | BS_PUSHBUTTON,
            20,
            136,
            120,
            30,
            ID_BTN_FREQ_ONETIME,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Monthly",
            WS_TABSTOP | BS_PUSHBUTTON,
            150,
            136,
            120,
            30,
            ID_BTN_FREQ_MONTHLY,
            dpi,
            f,
        );
        for i in 0..5 {
            create_ctrl(
                hwnd,
                "BUTTON",
                "$1",
                WS_TABSTOP | BS_PUSHBUTTON,
                20 + (i as i32) * 96,
                180,
                88,
                32,
                ID_PRESET_BASE + i,
                dpi,
                f,
            );
        }
        create_ctrl(
            hwnd,
            "STATIC",
            "Custom Amount:",
            SS_LEFT,
            20,
            224,
            120,
            22,
            3,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "EDIT",
            "",
            WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL,
            145,
            222,
            140,
            26,
            ID_EDIT_CUSTOM,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "I consent to recurring monthly billing managed externally by the provider.",
            WS_TABSTOP | BS_AUTOCHECKBOX,
            20,
            260,
            500,
            26,
            ID_CHK_CONSENT,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "STATIC",
            "",
            SS_LEFT,
            20,
            296,
            500,
            78,
            ID_LBL_PROVIDER_INFO,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "STATIC",
            "Contributions are voluntary, non-tax-deductible, and processed externally in your browser.",
            SS_LEFT,
            20,
            382,
            500,
            36,
            4,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Privacy Policy",
            WS_TABSTOP | BS_PUSHBUTTON,
            20,
            426,
            120,
            28,
            ID_BTN_PRIVACY,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Refund / Cancel Info",
            WS_TABSTOP | BS_PUSHBUTTON,
            150,
            426,
            150,
            28,
            ID_BTN_REFUND,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Continue to Secure Checkout",
            WS_TABSTOP | BS_DEFPUSHBUTTON,
            20,
            470,
            230,
            34,
            ID_BTN_CONTINUE,
            dpi,
            f,
        );
        create_ctrl(
            hwnd,
            "BUTTON",
            "Cancel",
            WS_TABSTOP | BS_PUSHBUTTON,
            264,
            470,
            100,
            34,
            ID_BTN_CANCEL,
            dpi,
            f,
        );
    }

    fn set_text(hwnd: Hwnd, id: usize, text: &str) {
        let ctrl = unsafe { GetDlgItem(hwnd, id as i32) };
        let w = to_wide(text);
        unsafe { SendMessageW(ctrl, WM_SETTEXT, 0, w.as_ptr() as isize) };
    }

    fn sync_ui_from_state(hwnd: Hwnd, ctx: &ActiveDialogContext) {
        let caps = ctx.state.active_capabilities().clone();
        unsafe {
            EnableWindow(GetDlgItem(hwnd, ID_BTN_FREQ_ONETIME as i32), caps.supports_one_time as i32);
            EnableWindow(GetDlgItem(hwnd, ID_BTN_FREQ_MONTHLY as i32), caps.supports_monthly as i32);
            EnableWindow(GetDlgItem(hwnd, ID_EDIT_CUSTOM as i32), caps.supports_custom_amount as i32);
            EnableWindow(
                GetDlgItem(hwnd, ID_CHK_CONSENT as i32),
                (ctx.state.frequency == DonationFrequency::Monthly && caps.supports_monthly) as i32,
            );
            EnableWindow(GetDlgItem(hwnd, ID_BTN_CONTINUE as i32), caps.enabled as i32);
        }

        let sym = if ctx.state.currency == Currency::Bdt { "BDT " } else { "$" };
        let presets = ctx.state.active_presets().to_vec();
        for i in 0..5 {
            if let Some(v) = presets.get(i) {
                set_text(hwnd, ID_PRESET_BASE + i, &format!("{sym}{v}"));
            }
        }

        let info = format!(
            "Provider: {} | Status: {}\r\n{}",
            caps.display_name,
            if caps.enabled { "Ready (External Browser)" } else { "Disabled / Awaiting Approval" },
            caps.limitation_note
        );
        set_text(hwnd, ID_LBL_PROVIDER_INFO, &info);
    }

    fn handle_command(hwnd: Hwnd, ctx: &mut ActiveDialogContext, id: usize) {
        let sdk = unsafe { &*ctx.sdk };
        match id {
            ID_BTN_REGION_INTL => {
                ctx.state.region = DonorRegion::International;
                ctx.state.currency = Currency::Usd;
                ctx.state.selected_preset_major = ctx.state.presets_usd.get(1).copied();
                sync_ui_from_state(hwnd, ctx);
            }
            ID_BTN_REGION_BD => {
                ctx.state.region = DonorRegion::Bangladesh;
                ctx.state.currency = Currency::Bdt;
                ctx.state.selected_preset_major = ctx.state.presets_bdt.get(1).copied();
                sync_ui_from_state(hwnd, ctx);
            }
            ID_BTN_FREQ_ONETIME => {
                ctx.state.frequency = DonationFrequency::OneTime;
                sync_ui_from_state(hwnd, ctx);
            }
            ID_BTN_FREQ_MONTHLY => {
                ctx.state.frequency = DonationFrequency::Monthly;
                sync_ui_from_state(hwnd, ctx);
            }
            ID_PRESET_BASE..=204 => {
                let idx = id - ID_PRESET_BASE;
                if let Some(val) = ctx.state.active_presets().get(idx).copied() {
                    ctx.state.selected_preset_major = Some(val);
                    ctx.state.use_custom_amount = false;
                }
            }
            ID_BTN_PRIVACY => {
                if !ctx.state.privacy_url.is_empty() {
                    let _ = sdk.open_policy_url(&ctx.state.privacy_url);
                }
            }
            ID_BTN_REFUND => {
                if !ctx.state.refund_url.is_empty() {
                    let _ = sdk.open_policy_url(&ctx.state.refund_url);
                }
            }
            ID_BTN_CONTINUE => {
                let mut buf = [0u16; 64];
                let edit = unsafe { GetDlgItem(hwnd, ID_EDIT_CUSTOM as i32) };
                let len = unsafe { SendMessageW(edit, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as isize) } as usize;
                let custom_txt = String::from_utf16_lossy(&buf[..len.min(buf.len())]).trim().to_string();
                if !custom_txt.is_empty() {
                    ctx.state.use_custom_amount = true;
                    ctx.state.custom_amount_text = custom_txt;
                }

                let chk = unsafe { GetDlgItem(hwnd, ID_CHK_CONSENT as i32) };
                let checked = unsafe { SendMessageW(chk, BM_GETCHECK, 0, 0) } == 1;
                ctx.state.recurring_consent_checked = checked;

                match ctx.state.build_checkout_request().and_then(|req| sdk.start_checkout(&req)) {
                    Ok(res) => {
                        ctx.opened_url = Some(res.checkout_url);
                        let msg = to_wide(&res.user_notice);
                        let cap = to_wide("External Checkout Opened");
                        unsafe { MessageBoxW(hwnd, msg.as_ptr(), cap.as_ptr(), MB_OK | MB_ICONINFORMATION) };
                        unsafe { DestroyWindow(hwnd) };
                    }
                    Err(e) => {
                        let msg = to_wide(&e.to_string());
                        let cap = to_wide("Checkout Notice");
                        unsafe { MessageBoxW(hwnd, msg.as_ptr(), cap.as_ptr(), MB_OK | MB_ICONWARNING) };
                    }
                }
            }
            ID_BTN_CANCEL => {
                let _ = BM_SETCHECK;
                unsafe { DestroyWindow(hwnd) };
            }
            _ => {}
        }
    }
}
