//! Gezgin (COM) ile konuşan kısım: simge yerleri, kısayol, geri dönüşüm kutusu.
//! Yalnızca kısa ömürlü alt süreçte çalışır; panel bu kütüphaneleri hiç yüklemez.
use crate::win::*;
use std::ffi::c_void;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

/// Tam yol (ya da "::{...}" sistem simgesi) ve yeri.
pub type Yerler = Vec<(String, POINT)>;

type P = *mut c_void;
const fn eski(a: u32) -> GUID { GUID(a, 0, 0, [0xC0, 0, 0, 0, 0, 0, 0, 0x46]) }

const SHELL_WINDOWS: GUID = GUID(0x9BA05972, 0xF6A8, 0x11CF, [0xA4, 0x42, 0x00, 0xA0, 0xC9, 0x0A, 0x8F, 0x39]);
const I_SHELL_WINDOWS: GUID = GUID(0x85CB6900, 0x4D95, 0x11CF, [0x96, 0x0C, 0x00, 0x80, 0xC7, 0xF4, 0xEE, 0x85]);
const I_SERVICE_PROVIDER: GUID = GUID(0x6D5140C1, 0x7436, 0x11CE, [0x80, 0x34, 0x00, 0xAA, 0x00, 0x60, 0x09, 0xFA]);
const S_TOP_BROWSER: GUID = GUID(0x4C96BE40, 0x915C, 0x11CF, [0x99, 0xD3, 0x00, 0xAA, 0x00, 0x4A, 0xE8, 0x37]);
const I_SHELL_BROWSER: GUID = eski(0x000214E2);
const I_SHELL_FOLDER: GUID = eski(0x000214E6);
const I_FOLDER_VIEW: GUID = GUID(0xCDE725B0, 0xCCC9, 0x4519, [0x91, 0x7E, 0x32, 0x5D, 0x72, 0xFA, 0xB4, 0xCE]);
const SHELL_LINK: GUID = eski(0x00021401);
const I_SHELL_LINK: GUID = eski(0x000214F9);
const I_PERSIST_FILE: GUID = eski(0x0000010B);

/// COM nesnesi; kapsam bitince bırakılır.
struct Com(P);
impl Drop for Com {
    fn drop(&mut self) { unsafe { self.f::<unsafe extern "system" fn(P) -> u32>(2)(self.0); } }
}
impl Com {
    /// Arayüzün `i` sıradaki işlevi. T, o işlevin gerçek imzası olmalıdır.
    unsafe fn f<T: Copy>(&self, i: usize) -> T { std::mem::transmute_copy(&*(*(self.0 as *const *const P)).add(i)) }

    fn al(hr: i32, p: P) -> Result<Com, i32> { if hr >= 0 && !p.is_null() { Ok(Com(p)) } else { Err(hr) } }

    fn yarat(c: &GUID, i: &GUID, ctx: u32) -> Result<Com, i32> {
        let mut p = null_mut();
        let hr = unsafe { CoCreateInstance(c, null(), ctx, i, &mut p) };
        Com::al(hr, p)
    }
    fn sor(&self, i: &GUID) -> Result<Com, i32> {
        let mut p = null_mut();
        let hr = unsafe { self.f::<unsafe extern "system" fn(P, *const GUID, *mut P) -> i32>(0)(self.0, i, &mut p) };
        Com::al(hr, p)
    }
}

fn tamam(hr: i32) -> Result<(), i32> { if hr >= 0 { Ok(()) } else { Err(hr) } }

pub fn baslat() { unsafe { CoInitializeEx(null(), 2); } }

#[repr(C)]
struct Variant { tur: u16, bos: [u16; 3], deger: [u64; 2] }

/// Masaüstünün simge görünümü (IFolderView).
fn gorunum() -> Result<Com, i32> {
    unsafe {
        let sw = Com::yarat(&SHELL_WINDOWS, &I_SHELL_WINDOWS, 5)?;
        let konum = Variant { tur: 3, bos: [0; 3], deger: [0; 2] };
        let kok = Variant { tur: 0, bos: [0; 3], deger: [0; 2] };
        let (mut h, mut d) = (0i32, null_mut());
        let hr = sw.f::<unsafe extern "system" fn(P, *const Variant, *const Variant, i32, *mut i32, i32, *mut P) -> i32>(15)(
            sw.0, &konum, &kok, 8, &mut h, 1, &mut d);
        let hizmet = Com::al(hr, d)?.sor(&I_SERVICE_PROVIDER)?;
        let mut b = null_mut();
        let hr = hizmet.f::<unsafe extern "system" fn(P, *const GUID, *const GUID, *mut P) -> i32>(3)(
            hizmet.0, &S_TOP_BROWSER, &I_SHELL_BROWSER, &mut b);
        let tarayici = Com::al(hr, b)?;
        let mut v = null_mut();
        let hr = tarayici.f::<unsafe extern "system" fn(P, *mut P) -> i32>(15)(tarayici.0, &mut v);
        Com::al(hr, v)?.sor(&I_FOLDER_VIEW)
    }
}

fn gez(v: &Com, mut gor: impl FnMut(String, P) -> Result<(), i32>) -> Result<(), i32> {
    unsafe {
        let mut f = null_mut();
        let hr = v.f::<unsafe extern "system" fn(P, *const GUID, *mut P) -> i32>(5)(v.0, &I_SHELL_FOLDER, &mut f);
        let klasor = Com::al(hr, f)?;
        let mut n = 0i32;
        tamam(v.f::<unsafe extern "system" fn(P, u32, *mut i32) -> i32>(7)(v.0, 2, &mut n))?;
        for i in 0..n {
            let mut pidl = null_mut();
            tamam(v.f::<unsafe extern "system" fn(P, i32, *mut P) -> i32>(6)(v.0, i, &mut pidl))?;
            let mut sr = [0u64; 40]; // STRRET
            let mut ad = [0u16; 1024];
            let mut r = tamam(klasor.f::<unsafe extern "system" fn(P, P, u32, *mut c_void) -> i32>(11)(
                klasor.0, pidl, 0x8000, sr.as_mut_ptr().cast()));
            if r.is_ok() { r = tamam(StrRetToBufW(sr.as_mut_ptr().cast(), pidl, ad.as_mut_ptr(), 1024)); }
            if r.is_ok() { r = gor(coz(&ad), pidl); }
            CoTaskMemFree(pidl);
            r?;
        }
    }
    Ok(())
}

pub fn simgeleri_oku() -> Result<Yerler, i32> {
    let v = gorunum()?;
    let mut l = Vec::new();
    gez(&v, |ad, pidl| {
        let mut n = POINT::default();
        tamam(unsafe { v.f::<unsafe extern "system" fn(P, P, *mut POINT) -> i32>(11)(v.0, pidl, &mut n) })?;
        l.push((ad, n));
        Ok(())
    })?;
    Ok(l)
}

/// Kayıtta olmayan yeni bir simge, kayıtlı bir simgenin yerini kapmış olabilir. O zaman yeni simge,
/// yerini kaptığı simgenin şu anki yerine gider (orası da istenen bir yerse zinciri izler).
fn hedefler(simdi: &Yerler, yer: &Yerler) -> Yerler {
    simdi.iter().filter_map(|(ad, n)| {
        if let Some(h) = bul(yer, ad) { return Some((ad.clone(), h)); }
        let mut h = *n;
        for _ in 0..simdi.len() {
            let Some(isteyen) = simdi.iter().find(|(a, _)| bul(yer, a) == Some(h)) else { break };
            h = isteyen.1;
        }
        (h != *n).then(|| (ad.clone(), h))
    }).collect()
}

pub fn simgeleri_koy(yer: &Yerler) -> Result<(), i32> {
    let hedef = hedefler(&simgeleri_oku()?, yer);
    let v = gorunum()?;
    gez(&v, |ad, pidl| {
        let Some(n) = bul(&hedef, &ad) else { return Ok(()) };
        tamam(unsafe {
            v.f::<unsafe extern "system" fn(P, u32, *const P, *const POINT, u32) -> i32>(16)(v.0, 1, &pidl, &n, 0x80)
        })
    })
}

/// Windows dosya adları gibi büyük/küçük harf ayırmadan arar.
pub fn bul(yer: &Yerler, ad: &str) -> Option<POINT> {
    let k = ad.to_lowercase();
    yer.iter().find(|(a, _)| a == ad || a.to_lowercase() == k).map(|x| x.1)
}

pub fn kisayol_yaz(lnk: &Path, hedef: &Path, arg: &str, aciklama: &str) -> Result<(), i32> {
    let (exe, yol) = (w(&hedef.to_string_lossy()), w(&lnk.to_string_lossy()));
    unsafe {
        let l = Com::yarat(&SHELL_LINK, &I_SHELL_LINK, 1)?;
        type Yazi = unsafe extern "system" fn(P, *const u16) -> i32;
        tamam(l.f::<Yazi>(20)(l.0, exe.as_ptr()))?;
        tamam(l.f::<Yazi>(7)(l.0, w(aciklama).as_ptr()))?;
        tamam(l.f::<Yazi>(11)(l.0, w(arg).as_ptr()))?;
        tamam(l.f::<unsafe extern "system" fn(P, *const u16, i32) -> i32>(17)(l.0, exe.as_ptr(), 0))?;
        let d = l.sor(&I_PERSIST_FILE)?;
        tamam(d.f::<unsafe extern "system" fn(P, *const u16, i32) -> i32>(6)(d.0, yol.as_ptr(), 1))
    }
}

/// Kısayolun gösterdiği dosya.
fn kisayol_hedefi(lnk: &Path) -> Option<String> {
    let mut b = [0u16; 1024];
    unsafe {
        let l = Com::yarat(&SHELL_LINK, &I_SHELL_LINK, 1).ok()?;
        let d = l.sor(&I_PERSIST_FILE).ok()?;
        tamam(d.f::<unsafe extern "system" fn(P, *const u16, u32) -> i32>(5)(d.0, w(&lnk.to_string_lossy()).as_ptr(), 0)).ok()?;
        tamam(l.f::<unsafe extern "system" fn(P, *mut u16, i32, P, u32) -> i32>(3)(l.0, b.as_mut_ptr(), 1024, null_mut(), 0)).ok()?;
    }
    Some(coz(&b)).filter(|s| !s.is_empty())
}

fn dosya_islemi(islev: u32, kaynak: &[PathBuf], hedef: Option<&Path>, flags: u16) -> bool {
    let mut k: Vec<u16> = kaynak.iter().flat_map(|y| w(&y.to_string_lossy())).collect();
    k.push(0); // liste iki sıfırla biter
    let h = hedef.map(|h| { let mut h = w(&h.to_string_lossy()); h.push(0); h });
    let mut o = SHFILEOPSTRUCTW {
        hwnd: 0, islev, from: k.as_ptr(), to: h.as_ref().map_or(null(), |h| h.as_ptr()), flags, iptal: 0, esleme: null_mut(), baslik: null(),
    };
    unsafe { SHFileOperationW(&mut o) == 0 && o.iptal == 0 }
}

/// Kalıcı silmez; sığmazsa Windows kendisi sorar.
pub fn kutuya_at(yol: &Path) -> bool { dosya_islemi(3, &[yol.into()], None, 0x40 | 0x10 | 0x4 | 0x4000) }

/// Taşır ya da kopyalar. Aynı adlı dosyanın üstüne yazmaz, yenisine başka ad verir.
pub fn tasi(kaynak: &[PathBuf], hedef: &Path, kopya: bool) -> bool {
    kaynak.is_empty() || dosya_islemi(if kopya { 2 } else { 1 }, kaynak, Some(hedef), 0x40 | 0x8 | 0x200)
}

/// Programı açar; zaten çalışıyorsa ikincisini açmaz.
pub fn program_ac(yol: &str) {
    let p = Path::new(yol);
    let hedef = if yol.to_lowercase().ends_with(".lnk") { kisayol_hedefi(p) } else { Some(yol.into()) };
    let exe = hedef.as_deref().and_then(|h| Path::new(h).file_name()).map(|a| a.to_string_lossy().to_lowercase()).unwrap_or_default();
    if exe.ends_with(".exe") && calisiyor(&exe) { return; }
    unsafe { ShellExecuteW(0, null(), w(yol).as_ptr(), null(), null(), 1); }
}

fn calisiyor(exe: &str) -> bool {
    unsafe {
        let h = CreateToolhelp32Snapshot(2, 0);
        let mut p: PROCESSENTRY32W = std::mem::zeroed();
        p.cb = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let (mut var, mut ok) = (false, Process32FirstW(h, &mut p) != 0);
        while ok && !var { var = coz(&p.exe).to_lowercase() == exe; ok = Process32NextW(h, &mut p) != 0; }
        CloseHandle(h);
        var
    }
}

/// `suzgec`: "Ad|*.x;*.y|". Vazgeçilirse None.
pub fn dosya_sec(baslik: &str, suzgec: &str, klasor: &Path) -> Option<String> {
    let mut b = [0u16; 2048];
    let s: Vec<u16> = w(suzgec).iter().map(|&c| if c == b'|' as u16 { 0 } else { c }).collect();
    let (t, k) = (w(baslik), w(&klasor.to_string_lossy()));
    unsafe {
        let mut o: OPENFILENAMEW = std::mem::zeroed();
        o.cb = std::mem::size_of::<OPENFILENAMEW>() as u32;
        o.suzgec = s.as_ptr();
        o.sira = 1;
        o.dosya = b.as_mut_ptr();
        o.dosya_n = 2048;
        o.klasor = k.as_ptr();
        o.baslik = t.as_ptr();
        o.flags = 0x1000 | 0x800 | 0x8 | 0x4 | 0x10_0000 | 0x8_0000; // var olan dosya, kısayolun kendisini ver
        (GetOpenFileNameW(&mut o) != 0).then(|| coz(&b))
    }
}

pub fn duvar_kagidi_yap(yol: &str) -> bool { unsafe { SystemParametersInfoW(20, 0, w(yol).as_mut_ptr().cast(), 3) != 0 } }

/// Resmin ortasından kare alıp n x n küçültür (0xRRGGBB).
pub fn kucuk_resim(yol: &str, n: i32) -> Option<Vec<u32>> {
    let mut px = vec![0u32; (n * n) as usize];
    unsafe {
        let mut j = 0usize;
        if GdiplusStartup(&mut j, &[1, 0, 0], null_mut()) != 0 { return None; }
        let (mut im, mut hedef, mut g) = (null_mut(), null_mut(), null_mut());
        if GdipCreateBitmapFromFile(w(yol).as_ptr(), &mut im) != 0 { return None; }
        let (mut en, mut boy) = (0u32, 0u32);
        GdipGetImageWidth(im, &mut en);
        GdipGetImageHeight(im, &mut boy);
        let k = en.min(boy) as i32;
        let mut ok = k > 0 && GdipCreateBitmapFromScan0(n, n, n * 4, 0x22009, px.as_mut_ptr().cast(), &mut hedef) == 0;
        ok = ok && GdipGetImageGraphicsContext(hedef, &mut g) == 0;
        if ok {
            GdipSetInterpolationMode(g, 6); // yüksek kaliteli
            ok = GdipDrawImageRectRectI(g, im, 0, 0, n, n, (en as i32 - k) / 2, (boy as i32 - k) / 2, k, k, 2, null(), null(), null()) == 0;
            GdipDeleteGraphics(g);
        }
        if !hedef.is_null() { GdipDisposeImage(hedef); }
        GdipDisposeImage(im);
        ok.then_some(px)
    }
}

pub fn masaustu_klasoru_yap(yol: &Path) -> bool {
    const MASAUSTU: GUID = GUID(0xB4BFCC3A, 0xDB2C, 0x424C, [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41]);
    unsafe {
        if SHSetKnownFolderPath(&MASAUSTU, 0, 0, w(&yol.to_string_lossy()).as_ptr()) < 0 { return false; }
        SHChangeNotify(0x0800_0000, 0x1000, null(), null());
    }
    true
}
