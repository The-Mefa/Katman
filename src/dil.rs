//! Diller. Yazılar `diller/*.txt` dosyalarında durur ve derlenirken exe'nin içine girer.
//! Yeni dil eklemek için: dosyayı kopyala, çevir, aşağıdaki tabloya bir satır ekle, `cargo test` çalıştır.
use crate::win::GetUserDefaultUILanguage;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Dil {
    pub kod: &'static str,
    metin: &'static str,
    /// Windows'un birincil dil numarası.
    lang: u16,
    /// Bu yazı için en uygun yazı tipi; boşsa Segoe UI Variable.
    font: &'static str,
    sagdan: bool,
}

macro_rules! dil {
    ($k:literal, $l:literal) => { dil!($k, $l, "", false) };
    ($k:literal, $l:literal, $f:literal) => { dil!($k, $l, $f, false) };
    ($k:literal, $l:literal, $f:literal, $s:literal) => {
        Dil { kod: $k, metin: include_str!(concat!("../diller/", $k, ".txt")), lang: $l, font: $f, sagdan: $s }
    };
}

/// Ayarlar sayfasındaki sıra: Türkçe, sonra dillerin kendi adlarına göre alfabetik; Latin dışı yazılar sonda.
pub static DILLER: [Dil; 32] = [
    dil!("tr", 0x1F), dil!("az", 0x2C), dil!("id", 0x21), dil!("cs", 0x05), dil!("da", 0x06),
    dil!("de", 0x07), dil!("en", 0x09), dil!("es", 0x0A), dil!("fr", 0x0C), dil!("it", 0x10),
    dil!("hu", 0x0E), dil!("nl", 0x13), dil!("nb", 0x14), dil!("pl", 0x15), dil!("pt", 0x16),
    dil!("ro", 0x18), dil!("fi", 0x0B), dil!("sv", 0x1D), dil!("vi", 0x2A), dil!("el", 0x08),
    dil!("bg", 0x02), dil!("ru", 0x19), dil!("uk", 0x22), dil!("he", 0x0D, "Segoe UI", true), dil!("ar", 0x01, "Segoe UI", true),
    dil!("fa", 0x29, "Segoe UI", true), dil!("hi", 0x39, "Nirmala UI"), dil!("th", 0x1E, "Leelawadee UI"), dil!("ja", 0x11, "Yu Gothic UI"), dil!("ko", 0x12, "Malgun Gothic"),
    dil!("zh-CN", 0x04, "Microsoft YaHei UI"), dil!("zh-TW", 0x04, "Microsoft JhengHei UI"),
];

/// Çevirisi olmayan Windows dilleri ve eksik yazılar için.
const INGILIZCE: usize = 6;

static SECILI: AtomicUsize = AtomicUsize::new(INGILIZCE);

impl Dil {
    fn bul(&self, anahtar: &str) -> Option<&'static str> {
        self.metin.lines().find_map(|l| l.strip_prefix(anahtar)?.strip_prefix('='))
    }
    /// Dilin kendi dilindeki adı.
    pub fn ad(&self) -> &'static str { self.bul("@name").unwrap_or(self.kod) }
}

pub fn simdiki() -> &'static Dil { &DILLER[SECILI.load(Ordering::Relaxed)] }
pub fn sagdan() -> bool { simdiki().sagdan }
pub fn font() -> &'static str { simdiki().font }

/// `kod` boşsa ya da tanınmıyorsa Windows'un diliyle başlar.
pub fn ayarla(kod: Option<&str>) {
    let i = kod.and_then(|k| DILLER.iter().position(|d| d.kod == k)).unwrap_or_else(|| windows_dili(unsafe { GetUserDefaultUILanguage() }));
    SECILI.store(i, Ordering::Relaxed);
}

fn windows_dili(id: u16) -> usize {
    let geleneksel = matches!(id, 0x0404 | 0x0C04 | 0x1404 | 0x7C04); // Tayvan, Hong Kong, Makao
    DILLER.iter().position(|d| if geleneksel { d.kod == "zh-TW" } else { d.lang == id & 0x3FF }).unwrap_or(INGILIZCE)
}

/// Seçili dildeki yazı; çevirisi eksikse İngilizcesi.
pub fn m(anahtar: &str) -> &'static str { simdiki().bul(anahtar).or_else(|| DILLER[INGILIZCE].bul(anahtar)).unwrap_or("?") }

/// {0} ve {1} yerlerine değerleri koyar.
pub fn mf(anahtar: &str, d: &[&str]) -> String { doldur(m(anahtar), d) }

fn doldur(s: &str, d: &[&str]) -> String {
    let mut c = String::new();
    let mut kalan = s;
    while let Some(i) = kalan.find('{') {
        c += &kalan[..i];
        match kalan[i..].as_bytes() {
            [b'{', n @ b'0'..=b'9', b'}', ..] => { c += d.get((n - b'0') as usize).unwrap_or(&""); kalan = &kalan[i + 3..]; }
            _ => { c.push('{'); kalan = &kalan[i + 1..]; }
        }
    }
    c + kalan
}

/// Sağdan sola dillerde yol ve tuş adları ters dizilmesin.
pub fn soldan(s: &str) -> String { if sagdan() { format!("\u{202A}{s}\u{202C}") } else { s.into() } }

/// Kullanıcının verdiği adlar: içinde sağdan sola harf yoksa soldan sağa gösterilir ("01 resim" bozulmasın).
pub fn adi(s: &str) -> String {
    if s.chars().any(|c| matches!(c, '\u{0590}'..='\u{08FF}' | '\u{FB1D}'..='\u{FEFC}')) { s.into() } else { soldan(s) }
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::win::*;

    fn anahtarlar() -> Vec<&'static str> { DILLER[INGILIZCE].metin.lines().filter(|l| !l.starts_with('#')).filter_map(|l| Some(l.split_once('=')?.0)).collect() }

    #[test]
    fn her_dilde_her_yazi_var() {
        for d in &DILLER {
            for k in anahtarlar() {
                let (en, y) = (DILLER[INGILIZCE].bul(k).unwrap(), d.bul(k).unwrap_or_else(|| panic!("{}: {k} eksik", d.kod)));
                assert!(!y.trim().is_empty(), "{}: {k} bos", d.kod);
                for t in ["{0}", "{1}"] { assert_eq!(en.contains(t), y.contains(t), "{}: {k} icinde {t}", d.kod); }
            }
            assert_eq!(d.metin.lines().filter(|l| l.contains('=') && !l.starts_with('#')).count(), anahtarlar().len(), "{}: fazla ya da eksik satir", d.kod);
        }
    }

    #[test]
    fn windows_dilinden_secim() {
        let k = |id| DILLER[windows_dili(id)].kod;
        assert_eq!([k(0x041F), k(0x0409), k(0x0816), k(0x0804), k(0x0404), k(0x0C04), k(0x0C0A), k(0x0401)], ["tr", "en", "pt", "zh-CN", "zh-TW", "zh-TW", "es", "ar"]);
        assert_eq!(k(0x0436), "en"); // çevirisi olmayan dil
        assert_eq!((DILLER[INGILIZCE].kod, DILLER[0].kod), ("en", "tr"));
    }

    #[test]
    fn yer_tutucular() {
        assert_eq!(doldur("a {0} b {1} {x", &["{1}", "2"]), "a {1} b 2 {x"); // adın içindeki {1} yeniden doldurulmaz
    }

    /// Yazılar ayrılan yere sığıyor mu? Gerçek yazı tipleriyle ölçer; sığmayan "…" ile kesilirdi.
    #[test]
    fn yazilar_sigiyor() {
        let yer: [(&str, i32, i32, &[&str]); 7] = [
            ("Display Semib", 600, 300, &["main", "settings"]),
            ("Text", 400, 110, &["settings"]),
            ("Text", 400, 340, &["active", "desk_settings", "files_stay", "tip_settings", "wallpaper_reset", "tip_copy", "wait", "drop_here", "delete", "rename", "language", "copy"]),
            ("Text", 400, 232, &["restore"]),
            ("Text", 400, 280, &["new"]),
            ("Text Semibold", 600, 240, &["wallpaper", "shortcut", "programs"]),
            ("Small", 400, 240, &["wallpaper_same", "programs_hint", "off", "empty"]),
        ];
        let mut sorun = Vec::new();
        unsafe {
            let dc = CreateCompatibleDC(0);
            for d in &DILLER {
                for (tur, kalin, en, l) in yer {
                    let ad = if d.font.is_empty() { format!("Segoe UI Variable {tur}") } else { d.font.into() };
                    let px = match tur { "Small" => 12, "Display Semib" => 26, _ => 14 };
                    let f = CreateFontW(-px, 0, 0, 0, kalin, 0, 0, 0, 1, 0, 0, 5, 0, w(&ad).as_ptr());
                    let eski = SelectObject(dc, f);
                    for k in l {
                        let mut r = RECT::default();
                        DrawTextW(dc, w(d.bul(k).unwrap()).as_ptr(), -1, &mut r, 0x420); // yalnızca ölç, tek satır
                        if r.r > en { sorun.push(format!("{} {k}: {} > {en}", d.kod, r.r)); }
                    }
                    SelectObject(dc, eski);
                    DeleteObject(f);
                }
            }
        }
        assert!(sorun.is_empty(), "sigmayan yazilar:\n{}", sorun.join("\n"));
    }
}
