//! Yumuşak geçiş: masaüstünün hemen üstüne, açık pencerelerin altına serilen perde.
//! Simgeler dizilirken görünmez; çalıştığın pencereler kararmaz. Yalnızca geçiş sürecinde yaşar.
use crate::win::*;
use std::ptr::null;
use std::time::{Duration, Instant};

pub struct Perde(isize);

unsafe extern "system" fn islev(h: isize, m: u32, w: usize, l: isize) -> isize { DefWindowProcW(h, m, w, l) }

/// Beklerken mesajları işler; yoksa Windows perdeyi "yanıt vermiyor" sayar.
pub fn bekle(ms: u64) {
    let son = Instant::now() + Duration::from_millis(ms);
    loop {
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 { DispatchMessageW(&m); }
        }
        let kalan = son.saturating_duration_since(Instant::now());
        if kalan.is_zero() { return; }
        std::thread::sleep(kalan.min(Duration::from_millis(15)));
    }
}

pub fn animasyon_acik() -> bool {
    let mut a = 1i32;
    unsafe { SystemParametersInfoW(0x1042, 0, (&raw mut a).cast(), 0); }
    a != 0
}

impl Perde {
    pub fn ort() -> Perde {
        if !animasyon_acik() { return Perde(0); }
        unsafe {
            let (inst, ad) = (GetModuleHandleW(null()), w("KatmanPerde"));
            RegisterClassW(&WNDCLASSW {
                style: 0, proc_: islev, ek1: 0, ek2: 0, inst, icon: 0, cursor: 0, brush: CreateSolidBrush(0x120F0E), menu: null(), name: ad.as_ptr(),
            });
            // katmanlı, tıklamayı geçiren, odak almayan, Alt+Tab'da görünmeyen
            let h = CreateWindowExW(0x0808_00A0, ad.as_ptr(), null(), 0x8000_0000, GetSystemMetrics(76), GetSystemMetrics(77),
                GetSystemMetrics(78), GetSystemMetrics(79), 0, 0, inst, null());
            if h == 0 { return Perde(0); }
            SetLayeredWindowAttributes(h, 0, 0, 2);
            SetWindowPos(h, 1, 0, 0, 0, 0, 0x53); // en alta, göster, odaklama
            let p = Perde(h);
            p.gecis(0.0, 1.0, 170);
            p
        }
    }

    fn gecis(&self, a: f32, b: f32, ms: u32) {
        let bas = Instant::now();
        loop {
            let t = (bas.elapsed().as_millis() as f32 / ms as f32).min(1.0);
            let k = t * t * (3.0 - 2.0 * t);
            unsafe { SetLayeredWindowAttributes(self.0, 0, ((a + (b - a) * k) * 255.0) as u8, 2); }
            if t >= 1.0 { return; }
            bekle(10);
        }
    }
}

impl Drop for Perde {
    fn drop(&mut self) {
        if self.0 != 0 { self.gecis(1.0, 0.0, 280); unsafe { DestroyWindow(self.0); } }
    }
}
