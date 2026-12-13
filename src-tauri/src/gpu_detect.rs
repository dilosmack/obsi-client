use serde::Serialize;
use std::sync::OnceLock;

/// GPU information reported to the frontend.
///
/// `probe_ok` is false when the OpenGL probe could not run (for example on
/// a non-Windows platform, or when context creation failed); in that case
/// the string fields are empty (except for a short explanation stored in
/// `vendor` on non-Windows) and every boolean is false.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub vendor: String,
    pub renderer: String,
    pub gl_version: String,
    pub gl_major: u32,
    pub gl_minor: u32,
    pub integrated: bool,
    pub software: bool,
    pub legacy: bool,
    pub suggested_ultra_low: bool,
    pub probe_ok: bool,
}

static GPU_INFO_CACHE: OnceLock<GpuInfo> = OnceLock::new();

/// Runs the OpenGL probe at most once per application run and caches the
/// result. Never panics: a failed probe yields `probe_ok = false` with
/// empty strings and false booleans.
#[tauri::command]
pub fn get_gpu_info() -> GpuInfo {
    GPU_INFO_CACHE.get_or_init(probe_and_classify).clone()
}

fn empty_gpu_info() -> GpuInfo {
    GpuInfo {
        vendor: String::new(),
        renderer: String::new(),
        gl_version: String::new(),
        gl_major: 0,
        gl_minor: 0,
        integrated: false,
        software: false,
        legacy: false,
        suggested_ultra_low: false,
        probe_ok: false,
    }
}

#[cfg(windows)]
fn probe_and_classify() -> GpuInfo {
    match probe_opengl_strings() {
        Ok((vendor, renderer, gl_version)) => classify_gpu(&vendor, &renderer, &gl_version),
        Err(_) => empty_gpu_info(),
    }
}

#[cfg(not(windows))]
fn probe_and_classify() -> GpuInfo {
    let mut info = empty_gpu_info();
    info.vendor = "unsupported: GPU probe hanya tersedia di Windows".to_string();
    info
}

// ---------------------------------------------------------------------------
// Pure classification (unit-testable without any GL context)
// ---------------------------------------------------------------------------

/// Classifies a GPU from its GL vendor / renderer / version strings.
///
/// Case-insensitive; matching uses the vendor and renderer combined.
/// `probe_ok` is set to true because the caller supplies real probe
/// strings; the failed-probe path builds an empty `GpuInfo` instead.
pub fn classify_gpu(vendor: &str, renderer: &str, gl_version: &str) -> GpuInfo {
    let vendor_lower = vendor.to_lowercase();
    let renderer_lower = renderer.to_lowercase();
    let combined = format!("{vendor_lower} {renderer_lower}");

    let software = contains_any(
        &combined,
        &[
            "llvmpipe",
            "softpipe",
            "swiftshader",
            "microsoft basic render",
        ],
    ) || (vendor_lower.contains("microsoft")
        && (renderer_lower.contains("basic render") || renderer_lower.contains("warp")));

    // Intel iGPUs: renderer names the vendor and an integrated family.
    let intel_integrated = renderer_lower.contains("intel")
        && contains_any(
            &renderer_lower,
            &[
                "hd graphics",
                "uhd graphics",
                "iris",
                "intel(r) graphics",
            ],
        );

    // AMD iGPUs: Radeon Vega / Radeon(TM) Graphics, but never a discrete
    // Radeon RX card (e.g. "AMD Radeon RX Vega 64").
    let amd_integrated = combined.contains("radeon")
        && contains_any(
            &combined,
            &["vega", "radeon(tm) graphics", "radeon graphics"],
        )
        && !combined.contains("radeon rx");

    let apple_silicon = contains_apple_silicon(&combined);

    let integrated = intel_integrated || amd_integrated || apple_silicon;

    let (gl_major, gl_minor) = parse_gl_version(gl_version);
    // Simplified rule: anything below OpenGL 4.3 counts as legacy.
    let legacy = gl_major < 4 || (gl_major == 4 && gl_minor < 3);

    let suggested_ultra_low = integrated || software || legacy;

    GpuInfo {
        vendor: vendor.to_string(),
        renderer: renderer.to_string(),
        gl_version: gl_version.to_string(),
        gl_major,
        gl_minor,
        integrated,
        software,
        legacy,
        suggested_ultra_low,
        probe_ok: true,
    }
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

/// True for "apple m1", "apple m2", ... (Apple Silicon).
fn contains_apple_silicon(combined_lower: &str) -> bool {
    let mut search_from = 0usize;
    while let Some(rel) = combined_lower[search_from..].find("apple m") {
        let idx = search_from + rel + "apple m".len();
        if combined_lower[idx..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
        {
            return true;
        }
        search_from = idx;
    }
    false
}

/// Extracts `(major, minor)` from the first `digit.digit` token in a GL
/// version string such as `"4.6.0 - Build 31.0.101.5333"` or
/// `"3.3.0 NVIDIA 536.23"`. Returns `(0, 0)` when no such token exists.
pub fn parse_gl_version(version: &str) -> (u32, u32) {
    let bytes = version.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i < bytes.len()
                && bytes[i] == b'.'
                && i + 1 < bytes.len()
                && bytes[i + 1].is_ascii_digit()
            {
                let minor_start = i + 1;
                let mut j = minor_start;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if let (Ok(major), Ok(minor)) = (
                    version[start..i].parse::<u32>(),
                    version[minor_start..j].parse::<u32>(),
                ) {
                    return (major, minor);
                }
            }
            continue;
        }
        i += 1;
    }
    (0, 0)
}

// ---------------------------------------------------------------------------
// Windows probe: create a short-lived hidden window + WGL context, read
// GL_VENDOR / GL_RENDERER / GL_VERSION, then tear everything down.
// ---------------------------------------------------------------------------

#[cfg(windows)]
type GlGetStringFn = unsafe extern "system" fn(u32) -> *const u8;

#[cfg(windows)]
struct GlProbeGuard {
    class_wide: Vec<u16>,
    hinstance: windows_sys::Win32::Foundation::HINSTANCE,
    hwnd: windows_sys::Win32::Foundation::HWND,
    hdc: windows_sys::Win32::Graphics::Gdi::HDC,
    glrc: windows_sys::Win32::Graphics::OpenGL::HGLRC,
    registered: bool,
}

#[cfg(windows)]
impl Drop for GlProbeGuard {
    fn drop(&mut self) {
        use windows_sys::Win32::Graphics::Gdi::ReleaseDC;
        use windows_sys::Win32::Graphics::OpenGL::{wglDeleteContext, wglMakeCurrent};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            DestroyWindow, UnregisterClassW,
        };

        // Always tear down in this order: unbind + delete the GL context,
        // release the DC, destroy the window, unregister the class.
        unsafe {
            if !self.glrc.is_null() {
                let _ = wglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut());
                let _ = wglDeleteContext(self.glrc);
                self.glrc = std::ptr::null_mut();
            }
            if !self.hdc.is_null() {
                let _ = ReleaseDC(self.hwnd, self.hdc);
                self.hdc = std::ptr::null_mut();
            }
            if !self.hwnd.is_null() {
                let _ = DestroyWindow(self.hwnd);
                self.hwnd = std::ptr::null_mut();
            }
            if self.registered {
                let _ = UnregisterClassW(self.class_wide.as_ptr(), self.hinstance);
                self.registered = false;
            }
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn gpu_probe_window_proc(
    hwnd: windows_sys::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows_sys::Win32::Foundation::WPARAM,
    lparam: windows_sys::Win32::Foundation::LPARAM,
) -> windows_sys::Win32::Foundation::LRESULT {
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

#[cfg(windows)]
fn probe_opengl_strings() -> Result<(String, String, String), String> {
    use windows_sys::Win32::Foundation::FALSE;
    use windows_sys::Win32::Graphics::Gdi::GetDC;
    use windows_sys::Win32::Graphics::OpenGL::{
        wglCreateContext, wglMakeCurrent, ChoosePixelFormat, SetPixelFormat,
        PIXELFORMATDESCRIPTOR, PFD_DOUBLEBUFFER, PFD_DRAW_TO_WINDOW, PFD_SUPPORT_OPENGL,
        PFD_TYPE_RGBA,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, RegisterClassW, WNDCLASSW,
    };

    const CLASS_NAME: &str = "ObsiClientGpuProbe";
    // GL_VENDOR / GL_RENDERER / GL_VERSION.
    const GL_VENDOR: u32 = 0x1F00;
    const GL_RENDERER: u32 = 0x1F01;
    const GL_VERSION: u32 = 0x1F02;

    let class_wide: Vec<u16> = CLASS_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let hinstance = unsafe {
        windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null())
    };

    let mut wc = WNDCLASSW::default();
    wc.lpfnWndProc = Some(gpu_probe_window_proc);
    wc.hInstance = hinstance;
    wc.lpszClassName = class_wide.as_ptr();

    let atom = unsafe { RegisterClassW(&wc) };
    if atom == 0 {
        return Err("RegisterClassW gagal untuk probe GPU".to_string());
    }

    // From here on the guard owns cleanup on every error path.
    let mut guard = GlProbeGuard {
        class_wide,
        hinstance,
        hwnd: std::ptr::null_mut(),
        hdc: std::ptr::null_mut(),
        glrc: std::ptr::null_mut(),
        registered: true,
    };

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            guard.class_wide.as_ptr(),
            guard.class_wide.as_ptr(),
            0,
            0,
            0,
            1,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            guard.hinstance,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return Err("CreateWindowExW gagal untuk probe GPU".to_string());
    }
    guard.hwnd = hwnd;

    let hdc = unsafe { GetDC(hwnd) };
    if hdc.is_null() {
        return Err("GetDC gagal untuk probe GPU".to_string());
    }
    guard.hdc = hdc;

    let mut pfd = PIXELFORMATDESCRIPTOR::default();
    pfd.nSize = std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16;
    pfd.nVersion = 1;
    pfd.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
    pfd.iPixelType = PFD_TYPE_RGBA;
    pfd.cColorBits = 32;
    pfd.cDepthBits = 24;
    pfd.cStencilBits = 8;

    let pixel_format = unsafe { ChoosePixelFormat(hdc, &pfd) };
    if pixel_format == 0 {
        return Err("ChoosePixelFormat gagal untuk probe GPU".to_string());
    }
    if unsafe { SetPixelFormat(hdc, pixel_format, &pfd) } == FALSE {
        return Err("SetPixelFormat gagal untuk probe GPU".to_string());
    }

    let glrc = unsafe { wglCreateContext(hdc) };
    if glrc.is_null() {
        return Err("wglCreateContext gagal untuk probe GPU".to_string());
    }
    guard.glrc = glrc;
    if unsafe { wglMakeCurrent(hdc, glrc) } == FALSE {
        return Err("wglMakeCurrent gagal untuk probe GPU".to_string());
    }

    let gl_get_string = resolve_gl_get_string()
        .ok_or_else(|| "glGetString tidak ditemukan untuk probe GPU".to_string())?;

    let vendor = unsafe { read_gl_string(gl_get_string, GL_VENDOR) };
    let renderer = unsafe { read_gl_string(gl_get_string, GL_RENDERER) };
    let gl_version = unsafe { read_gl_string(gl_get_string, GL_VERSION) };

    // Guard drops here (context unbound/deleted, DC released, window
    // destroyed, class unregistered) before the caller sees the result.
    drop(guard);

    if vendor.is_empty() && renderer.is_empty() && gl_version.is_empty() {
        return Err("GL probe mengembalikan string kosong".to_string());
    }
    Ok((vendor, renderer, gl_version))
}

/// Resolves `glGetString`, first via `wglGetProcAddress`, then via the
/// `opengl32` module's export table.
#[cfg(windows)]
fn resolve_gl_get_string() -> Option<GlGetStringFn> {
    use windows_sys::Win32::Graphics::OpenGL::wglGetProcAddress;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};

    type RawProc = unsafe extern "system" fn() -> isize;

    let proc_name = b"glGetString\0";
    if let Some(raw) = unsafe { wglGetProcAddress(proc_name.as_ptr()) } {
        // Some ICDs report the pseudo-addresses 1/2/3 instead of a real
        // pointer; only treat plausible addresses as a function.
        let addr: usize = unsafe { std::mem::transmute_copy(&raw) };
        if addr > 3 {
            return Some(unsafe { std::mem::transmute::<RawProc, GlGetStringFn>(raw) });
        }
    }

    let module_name = b"opengl32.dll\0";
    let hmodule = unsafe { GetModuleHandleA(module_name.as_ptr()) };
    if hmodule.is_null() {
        return None;
    }
    let raw = unsafe { GetProcAddress(hmodule, proc_name.as_ptr()) }?;
    Some(unsafe { std::mem::transmute::<RawProc, GlGetStringFn>(raw) })
}

#[cfg(windows)]
unsafe fn read_gl_string(gl_get_string: GlGetStringFn, pname: u32) -> String {
    let ptr = unsafe { gl_get_string(pname) };
    if ptr.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(ptr as *const std::ffi::c_char) }
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intel_hd_4000_is_integrated_and_legacy() {
        let info = classify_gpu("Intel", "Intel HD Graphics 4000", "4.0.0");
        assert!(info.integrated);
        assert!(info.legacy);
        assert!(info.suggested_ultra_low);
        assert!(!info.software);
        assert!(info.probe_ok);
        assert_eq!((info.gl_major, info.gl_minor), (4, 0));
    }

    #[test]
    fn intel_uhd_630_is_integrated_but_not_legacy() {
        let info = classify_gpu("Intel", "Intel(R) UHD Graphics 630", "4.6.0");
        assert!(info.integrated);
        assert!(!info.legacy);
        assert!(info.suggested_ultra_low);
        assert!(!info.software);
        assert_eq!((info.gl_major, info.gl_minor), (4, 6));
    }

    #[test]
    fn intel_iris_xe_is_integrated() {
        let info = classify_gpu("Intel", "Intel(R) Iris(R) Xe Graphics", "4.6.0");
        assert!(info.integrated);
        assert!(!info.legacy);
        assert!(info.suggested_ultra_low);
        assert!(!info.software);
    }

    #[test]
    fn amd_radeon_vega_8_is_integrated() {
        let info = classify_gpu(
            "Advanced Micro Devices, Inc.",
            "AMD Radeon Vega 8 Graphics",
            "4.6.0",
        );
        assert!(info.integrated);
        assert!(!info.legacy);
        assert!(info.suggested_ultra_low);
        assert!(!info.software);
    }

    #[test]
    fn amd_radeon_rx_580_is_discrete() {
        let info = classify_gpu(
            "Advanced Micro Devices, Inc.",
            "AMD Radeon RX 580 Series",
            "4.6.0",
        );
        assert!(!info.integrated);
        assert!(!info.software);
        assert!(!info.legacy);
        assert!(!info.suggested_ultra_low);
    }

    #[test]
    fn nvidia_rtx_4070_is_discrete() {
        let info = classify_gpu(
            "NVIDIA Corporation",
            "NVIDIA GeForce RTX 4070",
            "4.6.0",
        );
        assert!(!info.integrated);
        assert!(!info.software);
        assert!(!info.legacy);
        assert!(!info.suggested_ultra_low);
    }

    #[test]
    fn llvmpipe_is_software() {
        let info = classify_gpu(
            "Mesa",
            "llvmpipe (LLVM 15.0.7, 256 bits)",
            "4.5.0 (Core Profile) Mesa 23.1.0",
        );
        assert!(info.software);
        assert!(info.suggested_ultra_low);
        assert!(!info.integrated);
    }

    #[test]
    fn swiftshader_is_software() {
        let info = classify_gpu("Google Inc.", "SwiftShader Device", "4.6.0");
        assert!(info.software);
        assert!(info.suggested_ultra_low);
        assert!(!info.integrated);
    }

    #[test]
    fn microsoft_basic_render_and_warp_are_software() {
        let basic = classify_gpu("Microsoft", "Microsoft Basic Render Driver", "4.0.0");
        assert!(basic.software);
        let warp = classify_gpu("Microsoft", "WARP", "4.5.0");
        assert!(warp.software);
    }

    #[test]
    fn apple_silicon_is_integrated() {
        let info = classify_gpu("Apple", "Apple M1 Pro", "4.1.0");
        assert!(info.integrated);
    }

    #[test]
    fn parses_gl_version_tokens() {
        assert_eq!(parse_gl_version("4.6.0 - Build 31.0.101.5333"), (4, 6));
        assert_eq!(parse_gl_version("3.3.0 NVIDIA 536.23"), (3, 3));
        assert_eq!(parse_gl_version("4.5.0 (Core Profile) Mesa 24.1.2"), (4, 5));
        assert_eq!(parse_gl_version("OpenGL ES 3.1"), (3, 1));
        assert_eq!(parse_gl_version(""), (0, 0));
        assert_eq!(parse_gl_version("no version here"), (0, 0));
    }

    #[test]
    fn serializes_with_camel_case_keys() {
        let info = classify_gpu("Intel", "Intel HD Graphics 4000", "4.0.0");
        let value = serde_json::to_value(&info).expect("serializes");
        for key in [
            "vendor",
            "renderer",
            "glVersion",
            "glMajor",
            "glMinor",
            "integrated",
            "software",
            "legacy",
            "suggestedUltraLow",
            "probeOk",
        ] {
            assert!(value.get(key).is_some(), "missing key {key}: {value}");
        }
        assert_eq!(value["suggestedUltraLow"], true);
        assert_eq!(value["probeOk"], true);
    }
}
