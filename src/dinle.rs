//! Klavye kısayolu dinleyicisi: yalnızca kullanıcı kısayolları açarsa çalışan, arka planda bekleyen küçük süreç.
//! (Kısayol dosyalarının kendi tuş özelliği denendi: Gezgin yaklaşık 3 saniye gecikiyor, bazen hiç açmıyor.)
use crate::profil;
use crate::win::*;
use std::process::Command;
use std::ptr::null;

const SINIF: &str = "KatmanDinle";
const TAZELE: u32 = 0x8003;

fn pencere_bul() -> isize { unsafe { FindWindowW(w(SINIF).as_ptr(), null()) } }
pub fn calisiyor() -> bool { pencere_bul() != 0 }
/// Gerekirse başlatır, ayarları yeniden okutur. Her kısayol alınabildiyse true (başka program tutuyorsa false).
pub fn tazele() -> bool {
    if !calisiyor() {
        let Ok(exe) = std::env::current_exe() else { return false };
        if Command::new(exe).arg("--dinle").spawn().is_err() { return false; }
        for _ in 0..60 { if calisiyor() { break; } std::thread::sleep(std::time::Duration::from_millis(30)); }
    }
    unsafe { SendMessageW(pencere_bul(), TAZELE, 0, 0) == 1 }
}
pub fn durdur() { let h = pencere_bul(); if h != 0 { unsafe { PostMessageW(h, 0x10, 0, 0); } } }

/// Başka bir program aynı kısayolu tutmuyor mu?
pub fn rakam_bos(n: u8) -> bool {
    unsafe { RegisterHotKey(0, 99, 0x4007, 0x30 + n as u32) != 0 && UnregisterHotKey(0, 99) != 0 }
}

/// Rakamları kaydeder; (açık kısayol var mı, hepsi alınabildi mi) döner.
fn kaydet(h: isize) -> (bool, bool) {
    let (mut var, mut tam) = (false, true);
    unsafe {
        for n in 1..10 { UnregisterHotKey(h, n); }
        for p in profil::liste() {
            let Some(n @ 1..) = p.ayar.tus else { continue };
            // Ctrl+Alt+Shift, basılı tutunca tekrarlamaz. Shift gerekli: Türkçe klavyede AltGr+rakam (= Ctrl+Alt) karakter yazar.
            tam &= RegisterHotKey(h, n as i32, 0x4007, 0x30 + n as u32) != 0;
            var = true;
        }
        SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
    (var, tam)
}

unsafe extern "system" fn islev(h: isize, m: u32, wp: usize, l: isize) -> isize {
    match m {
        0x312 => {
            let (Ok(exe), Some(p)) = (std::env::current_exe(), profil::liste().into_iter().find(|p| p.ayar.tus == Some(wp as u8))) else { return 0 };
            let mut k = Command::new(exe);
            if p.ana { k.arg("--ana"); } else { k.args(["--gec", &p.ad]); }
            let _ = k.spawn();
            0
        }
        TAZELE => kaydet(h).1 as isize,
        0x02 => { PostQuitMessage(0); 0 }
        _ => DefWindowProcW(h, m, wp, l),
    }
}

pub fn calistir() {
    unsafe {
        CreateMutexW(null(), 1, w("Katman_dinle").as_ptr());
        if GetLastError() == 183 { return; }
        let (inst, ad) = (GetModuleHandleW(null()), w(SINIF));
        RegisterClassW(&WNDCLASSW { style: 0, proc_: islev, ek1: 0, ek2: 0, inst, icon: 0, cursor: 0, brush: 0, menu: null(), name: ad.as_ptr() });
        let h = CreateWindowExW(0, ad.as_ptr(), null(), 0, 0, 0, 0, 0, 0, 0, inst, null());
        if h == 0 || !kaydet(h).0 { return; }
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 { DispatchMessageW(&m); }
    }
}