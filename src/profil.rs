//! Profil = bir klasör. Geçişte dosya taşınmaz; Windows'un "Masaüstü" klasörünün yeri değiştirilir.
//! Klasör düzeni ve dosya biçimleri C# sürümüyle (MasaProfil) aynıdır; ikisi aynı profilleri görür.
use crate::dil::{self, m, mf};
use crate::dinle;
use crate::kabuk::{self, Yerler};
use crate::perde::{bekle, Perde};
use crate::win::*;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const KISAYOL: &str = "Katman.lnk";
const ESKI_KISAYOL: &str = "Masaüstü Profilleri.lnk";
const GIZLI: u32 = 2;

#[derive(Clone)]
pub struct Profil { pub ad: String, pub klasor: PathBuf, pub ana: bool, pub oge: usize, pub ayar: Ayarlar }

/// Masaüstünün kendi ayarları. `tus`: 1-9 = Ctrl+Alt+Shift+rakam, 0 = kullanıcı kapattı, None = hiç açılmadı.
#[derive(Clone, Default, PartialEq)]
pub struct Ayarlar { pub duvar: Option<String>, pub tus: Option<u8>, pub ac: Vec<String> }

pub const EN_FAZLA_PROGRAM: usize = 5;
/// Katmanın üstündeki küçük duvar kağıdının kenarı (piksel).
pub const KUCUK: usize = 128;

/// Alt sürecin çıkış kodları.
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum Hata { YerKaydedilemedi = 10, KlasorDegismedi = 11, SimgeOturmadi = 12, Bulunamadi = 13, Silinemedi = 14, YerYok = 15,
    Mesgul = 16, Slayt = 17, ResimAcilamadi = 18, Tasinamadi = 19, Vazgecildi = 20, Kopyalanamadi = 21, TusDolu = 22 }

pub fn hata_yazisi(kod: i32) -> &'static str {
    m(match kod {
        10 => "err_icons_save", 12 => "err_icons_place", 13 => "err_folder", 14 => "err_delete", 15 => "err_no_places", 16 => "err_busy",
        17 => "err_slideshow", 18 => "err_picture", 19 => "err_move", 22 => "err_shortcut", _ => "err_general",
    })
}
fn ev() -> PathBuf { PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()) }
/// Bütün masaüstlerinin durduğu klasör. İlk sürümün Türkçe adlı klasörü varsa o kullanılmaya devam eder.
pub fn kok() -> PathBuf {
    static K: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    K.get_or_init(|| Some(ev().join("Masaüstü Profilleri")).filter(|e| e.is_dir()).unwrap_or_else(|| ev().join("Katman"))).clone()
}

fn dil_dosyasi() -> PathBuf { ayar().join("dil.txt") }
/// Kullanıcının seçtiği dil; None = Windows'un dili.
pub fn dil_secimi() -> Option<String> { oku(&dil_dosyasi()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) }
pub fn dil_sec(kod: Option<&str>) -> std::io::Result<()> {
    if let Some(k) = kod { fs::write(dil_dosyasi(), k)?; } else if dil_dosyasi().exists() { fs::remove_file(dil_dosyasi())?; }
    dil::ayarla(kod);
    Ok(())
}
fn ayar() -> PathBuf { kok().join(".ayar") }
fn ana_dosya() -> PathBuf { ayar().join("ana-masaustu-yolu.txt") }

pub fn etkin() -> PathBuf {
    kayit_yazi(r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders", "Desktop")
        .map(|s| PathBuf::from(s.trim_end_matches('\\'))).unwrap_or_else(|| ev().join("Desktop"))
}

pub fn esit(a: &Path, b: &Path) -> bool { a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase() }

fn oku(p: &Path) -> Option<String> { fs::read_to_string(p).ok().map(|s| s.trim_start_matches('\u{feff}').to_string()) }

/// İlk çalışmada gerçek masaüstünün yolunu bir kez yazar; sonra hiç değiştirmez.
pub fn hazirla() -> std::io::Result<()> {
    if !ayar().is_dir() {
        fs::create_dir_all(ayar())?;
        unsafe { SetFileAttributesW(w(&ayar().to_string_lossy()).as_ptr(), GIZLI); }
    }
    if ana_dosya().exists() { return Ok(()); }
    let e = etkin();
    let e = if e.starts_with(kok()) { ev().join("Desktop") } else { e };
    fs::write(ana_dosya(), e.to_string_lossy().as_bytes())
}

fn say(k: &Path) -> usize {
    fs::read_dir(k).map_or(0, |d| d.flatten().filter(|f| {
        let ad = f.file_name();
        ad != KISAYOL && ad != ESKI_KISAYOL && f.metadata().is_ok_and(|m| m.file_attributes() & GIZLI == 0)
    }).count())
}

/// Ana masaüstü her zaman ilk sıradadır.
pub fn liste() -> Vec<Profil> {
    let ana = oku(&ana_dosya()).map(|s| PathBuf::from(s.trim())).unwrap_or_else(|| ev().join("Desktop"));
    let mut l = vec![Profil { ad: m("main").into(), oge: say(&ana), klasor: ana, ana: true, ayar: Ayarlar::default() }];
    if let Ok(d) = fs::read_dir(kok()) {
        for f in d.flatten() {
            let Ok(m) = f.metadata() else { continue };
            if !m.is_dir() || m.file_attributes() & GIZLI != 0 || f.file_name().to_string_lossy().starts_with('.') { continue; } // .ayar hiçbir zaman masaüstü sayılmaz
            l.push(Profil { ad: f.file_name().to_string_lossy().into(), oge: say(&f.path()), klasor: f.path(), ana: false, ayar: Ayarlar::default() });
        }
    }
    l[1..].sort_by_key(|p| p.ad.to_lowercase());
    for p in &mut l { p.ayar = ayar_oku(p); }
    l
}

/// Profilin .ayar klasöründeki yan dosyası.
fn yan(p: &Profil, uzanti: &str) -> PathBuf {
    ayar().join(if p.ana { format!("ana.{uzanti}") } else { format!("profil-{}.{uzanti}", p.ad) })
}
fn yer_dosyasi(p: &Profil) -> PathBuf { yan(p, "yerler") }
const YAN_DOSYALAR: [&str; 4] = ["yerler", "yerler.onceki", "ayar", "kucuk"];

fn ayar_oku(p: &Profil) -> Ayarlar {
    let mut a = Ayarlar::default();
    for l in oku(&yan(p, "ayar")).unwrap_or_default().lines() {
        match l.split_once('=') {
            Some(("duvar", d)) => a.duvar = Some(d.into()),
            Some(("tus", t)) => a.tus = t.parse().ok().filter(|t| *t < 10),
            Some(("ac", y)) => a.ac.push(y.into()),
            _ => {}
        }
    }
    a
}

pub fn ayar_yaz(p: &Profil, a: &Ayarlar) -> std::io::Result<()> {
    let mut s = String::new();
    if let Some(d) = &a.duvar { s += &format!("duvar={d}\n"); }
    if let Some(t) = a.tus { s += &format!("tus={t}\n"); }
    for y in &a.ac { s += &format!("ac={y}\n"); }
    let d = yan(p, "ayar");
    fs::write(uzanti_ekle(&d, ".yeni"), s)?;
    fs::rename(uzanti_ekle(&d, ".yeni"), d)
}

/// Ne bir masaüstünün ne de başka bir programın kullandığı ilk rakam; yoksa 0.
pub fn bos_tus(l: &[Profil]) -> u8 {
    (1..10).find(|t| l.iter().all(|p| p.ayar.tus != Some(*t)) && dinle::rakam_bos(*t)).unwrap_or(0)
}

// ---------------- Duvar kağıdı ----------------

/// Tek resim ayarlıysa yolu. Slayt gösterisi ya da Spotlight açıksa None: onları bozup geri getiremeyiz.
fn simdiki_duvar() -> Option<String> {
    if slayt_acik() { return None; }
    kayit_yazi(r"Control Panel\Desktop", "WallPaper")
}
pub fn slayt_acik() -> bool {
    matches!(kayit_sayi(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Wallpapers", "BackgroundType"), Some(2 | 3))
}

/// Kullanıcı duvar kağıdını Windows'tan değiştirdiyse bu masaüstü için hatırlar.
fn duvar_hatirla(p: &Profil, ana: &Profil) {
    let Some(d) = simdiki_duvar() else { return };
    // Kendi resmi olmayan profil, ana masaüstününkini izlemeye devam etsin.
    if !p.ana && p.ayar.duvar.is_none() && ana.ayar.duvar.as_ref() == Some(&d) { return; }
    if p.ayar.duvar.as_ref() != Some(&d) {
        let _ = ayar_yaz(p, &Ayarlar { duvar: Some(d.clone()), ..p.ayar.clone() });
        let _ = fs::remove_file(yan(p, "kucuk"));
    }
    if !yan(p, "kucuk").exists() { kucuk_yaz(p, &d); }
}

fn kucuk_yaz(p: &Profil, resim: &str) -> bool {
    let Some(px) = kabuk::kucuk_resim(resim, KUCUK as i32) else { return false };
    let b: Vec<u8> = px.iter().flat_map(|c| c.to_le_bytes()).collect();
    fs::write(yan(p, "kucuk"), b).is_ok()
}

/// Katmanın üstüne serilecek küçük resim.
pub fn kucuk_oku(p: &Profil) -> Option<Vec<u32>> {
    let b = fs::read(yan(p, "kucuk")).ok().filter(|b| b.len() == KUCUK * KUCUK * 4)?;
    Some(b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], 0])).collect())
}

fn duvar_uygula(p: &Profil, ana: &Profil) {
    let Some(d) = p.ayar.duvar.as_ref().or(ana.ayar.duvar.as_ref()) else { return };
    if !slayt_acik() && simdiki_duvar().as_ref() != Some(d) && Path::new(d).exists() { kabuk::duvar_kagidi_yap(d); }
}

/// Resim seçtirir; bu masaüstü açıksa hemen uygular.
pub fn duvar_sec(p: &Profil) -> Result<(), Hata> {
    if slayt_acik() { return Err(Hata::Slayt); }
    let d = kabuk::dosya_sec(&format!("{} - {}", p.ad, m("wallpaper")), &format!("{}|*.jpg;*.jpeg;*.png;*.bmp|", m("filter_pictures")), &ev().join("Pictures")).ok_or(Hata::Vazgecildi)?;
    duvar_ver(p, &d)
}

pub fn duvar_ver(p: &Profil, resim: &str) -> Result<(), Hata> {
    if slayt_acik() { return Err(Hata::Slayt); }
    if !kucuk_yaz(p, resim) { return Err(Hata::ResimAcilamadi); }
    let a = Ayarlar { duvar: Some(resim.into()), ..p.ayar.clone() };
    ayar_yaz(p, &a).map_err(|_| Hata::ResimAcilamadi)?;
    if esit(&p.klasor, &etkin()) { kabuk::duvar_kagidi_yap(resim); }
    Ok(())
}

/// Profil yeniden ana masaüstünün duvar kağıdını kullanır.
pub fn duvar_birak(p: &Profil) -> Result<(), Hata> {
    let a = Ayarlar { duvar: None, ..p.ayar.clone() };
    ayar_yaz(p, &a).map_err(|_| Hata::Bulunamadi)?;
    let _ = fs::remove_file(yan(p, "kucuk"));
    if esit(&p.klasor, &etkin()) { duvar_uygula(&Profil { ayar: a, ..p.clone() }, &liste()[0]); }
    Ok(())
}

// ---------------- Geçince açılacak programlar ----------------

pub fn program_sec(p: &Profil) -> Result<(), Hata> {
    let menu = PathBuf::from(std::env::var_os("ProgramData").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs");
    let y = kabuk::dosya_sec(&format!("{} - {}", p.ad, m("programs")), &format!("{}|*.lnk;*.exe;*.url|{}|*.*|", m("filter_programs"), m("filter_all")), &menu)
        .ok_or(Hata::Vazgecildi)?;
    let mut a = p.ayar.clone();
    if !a.ac.contains(&y) && a.ac.len() < EN_FAZLA_PROGRAM { a.ac.push(y); }
    ayar_yaz(p, &a).map_err(|_| Hata::Bulunamadi)
}

// ---------------- Sürükle bırak ve kopyalama ----------------

pub fn tasima_listesi() -> PathBuf { ayar().join("tasi.txt") }

/// Panelin yazdığı listedeki öğeleri profile taşır. İlk satır "K" ise kopyalar.
pub fn tasi(p: &Profil) -> Result<(), Hata> {
    let s = oku(&tasima_listesi()).ok_or(Hata::Tasinamadi)?;
    let _ = fs::remove_file(tasima_listesi());
    let mut l = s.lines();
    let kopya = l.next() == Some("K");
    let (exe, ortak) = (std::env::current_exe().unwrap_or_default(), PathBuf::from(std::env::var_os("PUBLIC").unwrap_or_default()));
    let hepsi = liste();
    let (mut tasinan, mut kopyalanan, mut kalan) = (Vec::new(), Vec::new(), false);
    for y in l.map(PathBuf::from) {
        if y.parent().is_some_and(|u| esit(u, &p.klasor)) { continue; } // zaten orada
        // Katman'ı ya da bir masaüstünün kendisini içeren klasör taşınırsa program bozulur.
        if !kopya && exe.starts_with(&y) || hepsi.iter().any(|q| q.klasor.starts_with(&y)) || kok().starts_with(&y) { kalan = true; continue; }
        // Ortak kısayollar bütün kullanıcılarındır: taşınmaz, kopyası konur.
        if kopya || y.starts_with(&ortak) { kopyalanan.push(y); } else { tasinan.push(y); }
    }
    let ok = kabuk::tasi(&tasinan, &p.klasor, false) & kabuk::tasi(&kopyalanan, &p.klasor, true);
    if ok && !kalan { Ok(()) } else { Err(Hata::Tasinamadi) }
}

/// Düzeni kopyalar: kısayollar, simge yerleri, duvar kağıdı, açılacak programlar. Dosya ve klasörler kopyalanmaz.
pub fn kopyala(p: &Profil) -> Result<(), Hata> {
    if esit(&p.klasor, &etkin()) { if let Ok(y) = kabuk::simgeleri_oku() { let _ = yer_kaydet(p, &y); } }
    let taban: String = mf("copy_name", &[&p.ad.chars().take(24).collect::<String>()]).chars().take(36).collect();
    let mut ad = taban.clone();
    let mut n = 2;
    while kok().join(&ad).exists() { ad = format!("{taban} {n}"); n += 1; }
    let y = Profil { klasor: kok().join(&ad), ad, ana: false, oge: 0, ayar: Ayarlar { tus: None, ..p.ayar.clone() } };
    let yap = || -> std::io::Result<()> {
        fs::create_dir(&y.klasor)?;
        yer_sil(&y);
        for f in fs::read_dir(&p.klasor)?.flatten() {
            let u = f.path().extension().map(|u| u.to_string_lossy().to_lowercase()).unwrap_or_default();
            if (u == "lnk" || u == "url") && f.path().is_file() { fs::copy(f.path(), y.klasor.join(f.file_name()))?; }
        }
        for u in ["yerler", "kucuk"] { if yan(p, u).exists() { fs::copy(yan(p, u), yan(&y, u))?; } }
        ayar_yaz(&y, &y.ayar)
    };
    yap().map_err(|_| Hata::Kopyalanamadi)?;
    let _ = esitle(Some(&y.ad));
    Ok(())
}
fn uzanti_ekle(p: &Path, u: &str) -> PathBuf { PathBuf::from(format!("{}{u}", p.display())) }

// Satır biçimi: X <sekme> Y <sekme> yol. Masaüstü klasörünün kendisi "*" yazılır, profilin adı değişse de geçerli kalır.
fn yer_kaydet(p: &Profil, y: &Yerler) -> std::io::Result<()> {
    let on = format!("{}\\", p.klasor.display());
    let mut s = String::from("\u{feff}");
    for (ad, n) in y {
        let ad = match ad.get(..on.len()) { Some(b) if b.to_lowercase() == on.to_lowercase() => format!("*\\{}", &ad[on.len()..]), _ => ad.clone() };
        s += &format!("{}\t{}\t{}\r\n", n.x, n.y, ad);
    }
    let d = yer_dosyasi(p);
    fs::write(uzanti_ekle(&d, ".yeni"), s)?; // yarım yazılmış dosya eskisini bozmasın
    if d.exists() { fs::rename(&d, uzanti_ekle(&d, ".onceki"))?; }
    fs::rename(uzanti_ekle(&d, ".yeni"), d)
}

fn yer_yukle(p: &Profil) -> Yerler {
    let d = yer_dosyasi(p);
    let s = oku(&d).or_else(|| oku(&uzanti_ekle(&d, ".onceki"))).unwrap_or_default();
    s.lines().filter_map(|l| {
        let mut b = l.splitn(3, '\t');
        let n = POINT { x: b.next()?.parse().ok()?, y: b.next()?.parse().ok()? };
        let ad = b.next()?;
        Some((ad.strip_prefix("*\\").map_or_else(|| ad.to_string(), |a| format!("{}\\{a}", p.klasor.display())), n))
    }).collect()
}

/// Gezgin yeni klasörü yükleyene kadar bekler, yerleri koyar ve gerçekten oturduğunu denetler.
fn yerlestir_bekle(yer: &Yerler) -> bool {
    let beklenen: Yerler = yer.iter().filter(|(a, _)| a.starts_with("::") || Path::new(a).exists()).cloned().collect();
    let yerinde = || kabuk::simgeleri_oku().ok()
        .map(|o| (beklenen.iter().all(|(a, _)| kabuk::bul(&o, a).is_some()), beklenen.iter().all(|(a, n)| kabuk::bul(&o, a) == Some(*n))));
    let son = Instant::now() + Duration::from_secs(10);
    let mut deneme = 0;
    while Instant::now() < son {
        bekle(150);
        match yerinde() {
            Some((true, true)) => {
                bekle(400); // Gezgin yükleme bitince yeniden dizebiliyor
                if let Some((_, true)) = yerinde() { return true; }
            }
            Some((true, false)) if deneme < 6 => { deneme += 1; let _ = kabuk::simgeleri_koy(yer); }
            Some((true, false)) => return false, // oturmuyor: kullanıcıyı boşuna bekletme
            _ => {} // görünüm o an yenileniyor
        }
    }
    false
}

pub fn gec(hedef: &Profil) -> Result<(), Hata> {
    let simdi = etkin();
    if esit(&simdi, &hedef.klasor) { return Ok(()); }
    if !hedef.klasor.is_dir() { return Err(Hata::Bulunamadi); }
    unsafe { // aynı anda tek geçiş; kilit süreç bitince kendiliğinden kalkar
        CreateMutexW(std::ptr::null(), 1, w("Katman_gecis").as_ptr());
        if GetLastError() == 183 { return Err(Hata::Mesgul); }
    }
    let l = liste();
    if let Some(eski) = l.iter().find(|p| esit(&p.klasor, &simdi)) {
        let ok = kabuk::simgeleri_oku().is_ok_and(|y| yer_kaydet(eski, &y).is_ok());
        // Yerler kaydedilemiyorsa ana masaüstünden ayrılma: düzen kaybolabilir.
        if !ok && eski.ana { return Err(Hata::YerKaydedilemedi); }
        duvar_hatirla(eski, &l[0]);
    }
    let perde = Perde::ort();
    if !kabuk::masaustu_klasoru_yap(&hedef.klasor) { return Err(Hata::KlasorDegismedi); }
    let l = liste(); // ana masaüstünün duvar kağıdı az önce kaydedilmiş olabilir
    duvar_uygula(l.iter().find(|p| esit(&p.klasor, &hedef.klasor)).unwrap_or(hedef), &l[0]);
    let yer = yer_yukle(hedef);
    let oturdu = if yer.is_empty() { bekle(450); true } else { yerlestir_bekle(&yer) };
    drop(perde);
    for y in &hedef.ayar.ac { kabuk::program_ac(y); }
    if oturdu { Ok(()) } else { Err(Hata::SimgeOturmadi) }
}

pub fn yeniden_yerlestir() -> Result<(), Hata> {
    let e = etkin();
    let l = liste();
    let yer = yer_yukle(l.iter().find(|p| esit(&p.klasor, &e)).ok_or(Hata::Bulunamadi)?);
    if yer.is_empty() { Err(Hata::YerYok) } else if yerlestir_bekle(&yer) { Ok(()) } else { Err(Hata::SimgeOturmadi) }
}

pub fn sil(p: &Profil) -> Result<(), Hata> {
    if p.ana || esit(&p.klasor, &etkin()) || p.klasor.parent() != Some(kok().as_path()) || !kabuk::kutuya_at(&p.klasor) {
        return Err(Hata::Silinemedi);
    }
    yer_sil(p);
    Ok(())
}

fn yer_sil(p: &Profil) {
    for u in YAN_DOSYALAR { let _ = fs::remove_file(yan(p, u)); }
}

pub fn ad_sorunu(ad: &str) -> Option<&'static str> {
    if ad.is_empty() { Some(m("name_bad")) }
    else if ad.chars().count() > 40 { Some(m("name_bad")) }
    else if ad.starts_with('.') || ad.ends_with('.') || ad.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c)) { Some(m("name_bad")) }
    else if kok().join(ad).exists() { Some(m("name_exists")) }
    else { None }
}

pub fn ekle() -> std::io::Result<String> {
    let mut n = 2;
    let adi = |n: i32| mf("profile_name", &[&n.to_string()]);
    while kok().join(adi(n)).exists() { n += 1; }
    let ad = adi(n);
    fs::create_dir(kok().join(&ad))?;
    yer_sil(&Profil { ad: ad.clone(), klasor: kok().join(&ad), ana: false, oge: 0, ayar: Ayarlar::default() }); // aynı adlı eski profilden kalmasın
    Ok(ad)
}

pub fn adlandir(p: &Profil, ad: &str) -> std::io::Result<()> {
    fs::rename(&p.klasor, kok().join(ad))?;
    let yeni = Profil { ad: ad.into(), ..p.clone() };
    for u in YAN_DOSYALAR { let _ = fs::rename(yan(p, u), yan(&yeni, u)); }
    Ok(())
}

// ---------------- Kısayollar ----------------

fn menu() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"Microsoft\Windows\Start Menu\Programs") }
fn acilis_kisayolu() -> PathBuf { menu().join(r"Startup\Katman.lnk") }
fn kayit_dosyasi() -> PathBuf { ayar().join("kisayollar.txt") }

pub fn tuslar_acik(l: &[Profil]) -> bool { l.iter().any(|p| matches!(p.ayar.tus, Some(1..))) }

/// Kısayolların nasıl olması gerektiği; son yazılanla karşılaştırılır.
fn kisayol_ozeti(l: &[Profil]) -> String {
    let mut s = format!("{}\n", std::env::current_exe().unwrap_or_default().display());
    if tuslar_acik(l) { for p in l { s += &format!("{}\t{}\n", p.ad, p.ayar.tus.unwrap_or(0)); } }
    s
}

/// Program taşınmışsa, bir kısayol değişmişse ya da dinleyici durmuşsa true.
pub fn esitleme_gerek(l: &[Profil]) -> bool {
    !menu().join(KISAYOL).exists() || oku(&kayit_dosyasi()).as_deref() != Some(&kisayol_ozeti(l)) || tuslar_acik(l) != dinle::calisiyor()
}

/// Bütün masaüstlerine sırayla rakam verir (ana masaüstü 1).
pub fn tuslari_ac(l: &mut [Profil], hepsi: bool) {
    for i in 0..l.len() {
        if !(hepsi || l[i].ayar.tus.is_none()) { continue; }
        l[i].ayar.tus = None;
        l[i].ayar.tus = Some(bos_tus(l));
        let _ = ayar_yaz(&l[i], &l[i].ayar);
    }
}

/// Başlat menüsündeki ve profillerdeki kısayolları günceller. Klavye kısayolları açıksa dinleyiciyi başlatır ve
/// Windows'la birlikte açılmasını sağlar; kapalıysa ikisini de kaldırır.
pub fn esitle(yeni: Option<&str>) -> Result<(), Hata> {
    let exe = std::env::current_exe().unwrap_or_default();
    let mut l = liste();
    let acik = tuslar_acik(&l);
    if acik { tuslari_ac(&mut l, false); } // sonradan eklenen masaüstü de rakam alsın
    let e = etkin();
    if let Some(p) = l.iter().find(|p| esit(&p.klasor, &e)) { duvar_hatirla(p, &l[0]); }

    const GENEL: &str = "Katman";
    for p in l.iter().filter(|p| !p.ana) {
        let k = p.klasor.join(KISAYOL);
        if k.exists() || Some(&*p.ad) == yeni { let _ = kabuk::kisayol_yaz(&k, &exe, "", GENEL); }
    }
    let ok = kabuk::kisayol_yaz(&menu().join(KISAYOL), &exe, "", GENEL).is_ok();
    let mut tuslar_tam = true;
    if acik {
        let _ = kabuk::kisayol_yaz(&acilis_kisayolu(), &exe, "--dinle", "Katman");
        tuslar_tam = dinle::tazele();
    } else {
        let _ = fs::remove_file(acilis_kisayolu());
        dinle::durdur();
    }
    if ok { let _ = fs::write(kayit_dosyasi(), kisayol_ozeti(&l)); }
    if tuslar_tam { Ok(()) } else { Err(Hata::TusDolu) }
}