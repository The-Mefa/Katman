//! Kullanılan Windows işlevlerinin tanımları. Tanıtıcılar (HWND, HDC...) isize olarak tutulur.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use std::ffi::c_void;

pub type WndProc = unsafe extern "system" fn(isize, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct RECT { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct POINT { pub x: i32, pub y: i32 }
#[repr(C)]
pub struct MSG { pub hwnd: isize, pub msg: u32, pub w: usize, pub l: isize, pub time: u32, pub pt: POINT, pub ozel: u32 }
#[repr(C)]
pub struct WNDCLASSW {
    pub style: u32, pub proc_: WndProc, pub ek1: i32, pub ek2: i32, pub inst: isize, pub icon: isize,
    pub cursor: isize, pub brush: isize, pub menu: *const u16, pub name: *const u16,
}
#[repr(C)]
pub struct PAINTSTRUCT { pub dc: isize, pub sil: i32, pub rc: RECT, pub a: i32, pub b: i32, pub c: [u8; 32] }
#[repr(C)]
pub struct BITMAPINFO {
    pub size: u32, pub w: i32, pub h: i32, pub planes: u16, pub bits: u16, pub comp: u32,
    pub isize_: u32, pub xp: i32, pub yp: i32, pub used: u32, pub imp: u32, pub renk: u32,
}
#[repr(C)]
pub struct TRACKMOUSEEVENT { pub cb: u32, pub flags: u32, pub hwnd: isize, pub sure: u32 }
#[repr(C)]
pub struct SHFILEOPSTRUCTW {
    pub hwnd: isize, pub islev: u32, pub from: *const u16, pub to: *const u16, pub flags: u16,
    pub iptal: i32, pub esleme: *mut c_void, pub baslik: *const u16,
}
#[repr(C)]
pub struct OPENFILENAMEW {
    pub cb: u32, pub hwnd: isize, pub inst: isize, pub suzgec: *const u16, pub ozel: *mut u16, pub ozel_n: u32, pub sira: u32,
    pub dosya: *mut u16, pub dosya_n: u32, pub ad: *mut u16, pub ad_n: u32, pub klasor: *const u16, pub baslik: *const u16,
    pub flags: u32, pub a: u16, pub b: u16, pub uzanti: *const u16, pub veri: isize, pub kanca: isize, pub sablon: *const u16,
    pub c: isize, pub d: u32, pub ex: u32,
}
#[repr(C)]
pub struct PROCESSENTRY32W {
    pub cb: u32, pub kullanim: u32, pub pid: u32, pub yigin: usize, pub modul: u32, pub is_parcasi: u32, pub ust: u32,
    pub oncelik: i32, pub flags: u32, pub exe: [u16; 260],
}
#[repr(C)]
pub struct GUID(pub u32, pub u16, pub u16, pub [u8; 8]);

#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(c: *const WNDCLASSW) -> u16;
    pub fn CreateWindowExW(ex: u32, sinif: *const u16, ad: *const u16, stil: u32, x: i32, y: i32, w: i32, h: i32,
        ust: isize, menu: isize, inst: isize, p: *const c_void) -> isize;
    pub fn DefWindowProcW(h: isize, m: u32, w: usize, l: isize) -> isize;
    pub fn CallWindowProcW(p: isize, h: isize, m: u32, w: usize, l: isize) -> isize;
    pub fn DestroyWindow(h: isize) -> i32;
    pub fn ShowWindow(h: isize, c: i32) -> i32;
    pub fn GetMessageW(m: *mut MSG, h: isize, a: u32, b: u32) -> i32;
    pub fn TranslateMessage(m: *const MSG) -> i32;
    pub fn DispatchMessageW(m: *const MSG) -> isize;
    pub fn PostMessageW(h: isize, m: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageW(h: isize, m: u32, w: usize, l: isize) -> isize;
    pub fn PostQuitMessage(c: i32);
    pub fn BeginPaint(h: isize, p: *mut PAINTSTRUCT) -> isize;
    pub fn EndPaint(h: isize, p: *const PAINTSTRUCT) -> i32;
    pub fn InvalidateRect(h: isize, r: *const RECT, sil: i32) -> i32;
    pub fn GetClientRect(h: isize, r: *mut RECT) -> i32;
    pub fn GetDpiForWindow(h: isize) -> u32;
    pub fn GetDpiForSystem() -> u32;
    pub fn AdjustWindowRectExForDpi(r: *mut RECT, stil: u32, menu: i32, ex: u32, dpi: u32) -> i32;
    pub fn SetWindowPos(h: isize, a: isize, x: i32, y: i32, w: i32, hh: i32, f: u32) -> i32;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn SystemParametersInfoW(a: u32, b: u32, p: *mut c_void, f: u32) -> i32;
    pub fn LoadCursorW(i: isize, ad: *const u16) -> isize;
    pub fn LoadIconW(i: isize, ad: *const u16) -> isize;
    pub fn PeekMessageW(m: *mut MSG, h: isize, a: u32, b: u32, sil: u32) -> i32;
    pub fn SetLayeredWindowAttributes(h: isize, renk: u32, alfa: u8, f: u32) -> i32;
    pub fn GetAsyncKeyState(k: i32) -> i16;
    pub fn RegisterHotKey(h: isize, id: i32, mod_: u32, vk: u32) -> i32;
    pub fn UnregisterHotKey(h: isize, id: i32) -> i32;
    pub fn SetCursor(c: isize) -> isize;
    pub fn SetTimer(h: isize, id: usize, ms: u32, p: usize) -> usize;
    pub fn KillTimer(h: isize, id: usize) -> i32;
    pub fn TrackMouseEvent(t: *mut TRACKMOUSEEVENT) -> i32;
    pub fn MessageBoxW(h: isize, s: *const u16, b: *const u16, t: u32) -> i32;
    pub fn FindWindowW(s: *const u16, b: *const u16) -> isize;
    pub fn SetForegroundWindow(h: isize) -> i32;
    pub fn IsIconic(h: isize) -> i32;
    pub fn SetFocus(h: isize) -> isize;
    pub fn SetWindowLongPtrW(h: isize, i: i32, v: isize) -> isize;
    pub fn GetWindowTextW(h: isize, s: *mut u16, n: i32) -> i32;
    pub fn GetKeyState(k: i32) -> i16;
    pub fn DrawTextW(dc: isize, s: *const u16, n: i32, r: *mut RECT, f: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: isize) -> isize;
    pub fn CreateDIBSection(dc: isize, b: *const BITMAPINFO, u: u32, bits: *mut *mut u32, s: isize, o: u32) -> isize;
    pub fn SelectObject(dc: isize, o: isize) -> isize;
    pub fn DeleteObject(o: isize) -> i32;
    pub fn DeleteDC(dc: isize) -> i32;
    pub fn BitBlt(d: isize, x: i32, y: i32, w: i32, h: i32, s: isize, sx: i32, sy: i32, rop: u32) -> i32;
    pub fn SetBkMode(dc: isize, m: i32) -> i32;
    pub fn SetBkColor(dc: isize, c: u32) -> u32;
    pub fn SetTextColor(dc: isize, c: u32) -> u32;
    pub fn CreateSolidBrush(c: u32) -> isize;
    pub fn GdiFlush() -> i32;
    pub fn CreateFontW(h: i32, w: i32, e: i32, o: i32, kalin: i32, i: u32, u: u32, s: u32, cs: u32, op: u32, cp: u32,
        q: u32, pf: u32, ad: *const u16) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(s: *const u16) -> isize;
    pub fn CreateMutexW(a: *const c_void, sahip: i32, ad: *const u16) -> isize;
    pub fn GetLastError() -> u32;
    pub fn GetUserDefaultUILanguage() -> u16;
    pub fn WaitForSingleObject(h: isize, ms: u32) -> u32;
    pub fn GlobalLock(h: isize) -> *const u8;
    pub fn GlobalUnlock(h: isize) -> i32;
    pub fn GlobalFree(h: isize) -> isize;
    pub fn GlobalSize(h: isize) -> usize;
    pub fn CreateToolhelp32Snapshot(f: u32, pid: u32) -> isize;
    pub fn Process32FirstW(h: isize, p: *mut PROCESSENTRY32W) -> i32;
    pub fn Process32NextW(h: isize, p: *mut PROCESSENTRY32W) -> i32;
    pub fn CloseHandle(h: isize) -> i32;
    pub fn SetFileAttributesW(s: *const u16, a: u32) -> i32;
    pub fn GetCurrentProcess() -> isize;
    pub fn SetProcessWorkingSetSize(p: isize, a: usize, b: usize) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    pub fn RegGetValueW(k: isize, alt: *const u16, ad: *const u16, f: u32, tur: *mut u32, v: *mut c_void, n: *mut u32) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(h: isize, a: u32, v: *const c_void, n: u32) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn SHSetKnownFolderPath(id: *const GUID, f: u32, j: isize, yol: *const u16) -> i32;
    pub fn SHChangeNotify(o: i32, f: u32, a: *const c_void, b: *const c_void);
    pub fn SHFileOperationW(o: *mut SHFILEOPSTRUCTW) -> i32;
    pub fn ShellExecuteW(h: isize, eylem: *const u16, dosya: *const u16, arg: *const u16, dizin: *const u16, goster: i32) -> isize;
}

#[link(name = "comdlg32")]
extern "system" { pub fn GetOpenFileNameW(o: *mut OPENFILENAMEW) -> i32; }

#[link(name = "gdiplus")]
extern "system" {
    pub fn GdiplusStartup(j: *mut usize, g: *const [usize; 3], c: *mut c_void) -> i32;
    pub fn GdipCreateBitmapFromFile(yol: *const u16, b: *mut *mut c_void) -> i32;
    pub fn GdipCreateBitmapFromScan0(w: i32, h: i32, satir: i32, bicim: i32, px: *mut u8, b: *mut *mut c_void) -> i32;
    pub fn GdipGetImageWidth(b: *mut c_void, n: *mut u32) -> i32;
    pub fn GdipGetImageHeight(b: *mut c_void, n: *mut u32) -> i32;
    pub fn GdipGetImageGraphicsContext(b: *mut c_void, g: *mut *mut c_void) -> i32;
    pub fn GdipSetInterpolationMode(g: *mut c_void, m: i32) -> i32;
    pub fn GdipDrawImageRectRectI(g: *mut c_void, b: *mut c_void, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32,
        birim: i32, oz: *const c_void, geri: *const c_void, veri: *const c_void) -> i32;
    pub fn GdipDeleteGraphics(g: *mut c_void) -> i32;
    pub fn GdipDisposeImage(b: *mut c_void) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoInitializeEx(p: *const c_void, f: u32) -> i32;
    pub fn CoCreateInstance(c: *const GUID, o: *const c_void, ctx: u32, i: *const GUID, p: *mut *mut c_void) -> i32;
    pub fn CoTaskMemFree(p: *const c_void);
}

#[link(name = "shlwapi")]
extern "system" {
    pub fn StrRetToBufW(sr: *mut c_void, pidl: *const c_void, s: *mut u16, n: u32) -> i32;
}

/// Sonu sıfırlı UTF-16.
pub fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

pub fn coz(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())])
}

const HKCU: isize = 0x80000001u32 as i32 as isize;

/// Yol değişkenleri (%USERPROFILE% gibi) açılmış olarak döner.
pub fn kayit_yazi(yol: &str, ad: &str) -> Option<String> {
    let mut b = [0u16; 1024];
    let mut n = 2048u32;
    let r = unsafe { RegGetValueW(HKCU, w(yol).as_ptr(), w(ad).as_ptr(), 2, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut n) };
    (r == 0).then(|| coz(&b)).filter(|s| !s.is_empty())
}

pub fn kayit_sayi(yol: &str, ad: &str) -> Option<u32> {
    let (mut v, mut n) = (0u32, 4u32);
    let r = unsafe { RegGetValueW(HKCU, w(yol).as_ptr(), w(ad).as_ptr(), 0x10, std::ptr::null_mut(), (&mut v as *mut u32).cast(), &mut n) };
    (r == 0).then_some(v)
}

pub fn mesaj(h: isize, s: &str, tur: u32) -> i32 {
    let yon = if crate::dil::sagdan() { 0x18_0000 } else { 0 }; // sağa yasla, sağdan sola oku
    unsafe { MessageBoxW(h, w(s).as_ptr(), w("Katman").as_ptr(), tur | yon) }
}
