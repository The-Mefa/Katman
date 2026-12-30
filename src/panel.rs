//! Panel: solda katman yığını, sağda masaüstü listesi ya da seçilen masaüstünün ayarları.
//! Denetim yok, her şey çizilir (ad kutusu hariç). Kabuk işleri ayrı süreçte yapılır; panelin belleği küçük kalır.
use crate::cizim::*;
use crate::dil::{self, m as c, mf, DILLER};
use crate::perde::animasyon_acik;
use crate::profil::{self, Ayarlar, Profil, EN_FAZLA_PROGRAM, KUCUK};
use crate::win::*;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::process::{Child, Command};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicPtr, Ordering};

const EN: f32 = 680.0;
const BOY: f32 = 440.0;
const STIL: u32 = 0x00CA_0000 | 0x0200_0000; // başlık, sistem menüsü, küçültme, alt pencereyi kırp
const SX: f32 = 316.0;
const SW: f32 = 340.0;
const SATIR: f32 = 54.0;
const LISTE_Y: f32 = 100.0;
const GORUNEN: usize = 4; // ana masaüstünün altında aynı anda görünen profil
const DIL_SATIR: f32 = 32.0;
const DIL_GORUNEN: usize = 10; // iki sütunlu listede aynı anda görünen satır
const PROG_Y: f32 = LISTE_Y + 3.0 * SATIR - 2.0;
const AD_BITTI: u32 = 0x8001;
const HABER: u32 = 0x8002;
const RENKLER: [u32; 6] = [0xEF7B5D, 0x2FB5A0, 0x9A86F0, 0x4FA3E8, 0xE0709F, 0xA0BE4A];

#[derive(Clone, Copy, PartialEq)]
enum Eylem { Gec(usize), Ad(usize), Sil(usize), Klasor(usize), Ekle, Yerlestir, Ayar(usize), Geri, Duvar(usize), DuvarBirak(usize), Tus(usize), Prog(usize), ProgSil(usize, usize), Kopyala(usize), Ayarlar, Dil(usize) }

struct Renk { zemin: u32, kart: u32, cizgi: u32, yazi: u32, soluk: u32 }

/// `kritik`: bitmeden pencere kapanmasın. `bilgi`: başarıyla bitince gösterilir.
struct Is { surec: Child, yazi: String, kritik: bool, bilgi: String, inen: Option<usize> }

/// Yığındaki bir katmanın görünüşü ve hareketi.
struct Katman {
    renk: u32, kucuk: Option<Vec<u32>>, oge: usize,
    cek: f32,  // 1 = açık, yığından dışarı kaymış
    kalk: f32, // 1 = farenin altında, hafif yükselmiş
    y: f32,    // yığındaki yeri; komşu eklenip silinince kayarak değişir
    dus: f32,  // 1'den 0'a: yukarıdan inerken geçen süre
}

struct App {
    h: isize, s: f32, koyu: bool, canli: bool,
    liste: Vec<Profil>, kat: Vec<Katman>, giden: Vec<(Katman, f32)>, etkin: usize, hedef: usize,
    fare: Option<Eylem>, odak: Option<usize>, kaydir: usize, ayrinti: Option<usize>, bilgi: String,
    ayarlar: bool, dil_kay: usize, dil_odak: Option<usize>, // Ayarlar sayfası; dil 0 = Windows'un dili, sonrası DILLER sırası
    is_: Option<Is>, edit: isize, edit_i: usize, edit_proc: isize, firca: isize, font: [isize; 4],
}

static APP: AtomicPtr<App> = AtomicPtr::new(null_mut());

/// Yalnızca arayüz iş parçacığında kullanılır. Mesaj döngüsü çalıştıran çağrılar (MessageBox,
/// DestroyWindow...) sırasında elde başvuru tutulmamalı; o çağrılardan sonra yeniden alınmalı.
fn app() -> &'static mut App { unsafe { &mut *APP.load(Ordering::Relaxed) } }

fn renkler(koyu: bool) -> Renk {
    if koyu { Renk { zemin: 0x16181D, kart: 0x22252C, cizgi: 0x363A44, yazi: 0xF3F4F6, soluk: 0xA3A8B4 } }
    else { Renk { zemin: 0xF1F3F6, kart: 0xFFFFFF, cizgi: 0xD5D9E0, yazi: 0x1A1C21, soluk: 0x5A606C } }
}

/// Yere değip iki kez hafifçe seken iniş: 0'da yukarıda, 1'de yerinde.
fn sekme(t: f32) -> f32 {
    let f = |b: f32, y: f32| 7.5625 * (t - b).powi(2) + y;
    if t < 0.3636 { f(0.0, 0.0) } else if t < 0.7272 { f(0.5454, 0.75) } else if t < 0.9090 { f(0.8181, 0.9375) } else { f(0.9545, 0.984375) }
}

fn dosya_adi(y: &str) -> String { Path::new(y).file_stem().map_or(y.into(), |a| dil::adi(&a.to_string_lossy())) }

/// Alt süreçlerdeki ad: ana masaüstü "*" ile gösterilir (dosya adında kullanılamaz, karışmaz).
fn kod(p: &Profil) -> &str { if p.ana { "*" } else { &p.ad } }

impl App {
    fn yukle(&mut self) {
        let eski: Vec<Profil> = std::mem::replace(&mut self.liste, profil::liste());
        let ayri = self.ayrinti.and_then(|i| eski.get(i)).map(|p| p.klasor.clone());
        self.ayrinti = ayri.and_then(|k| self.liste.iter().position(|p| p.klasor == k));
        let e = profil::etkin();
        self.etkin = self.liste.iter().position(|p| profil::esit(&p.klasor, &e)).unwrap_or(usize::MAX);
        self.hedef = self.etkin;

        let mut onceki: Vec<Option<Katman>> = std::mem::take(&mut self.kat).into_iter().map(Some).collect();
        let mut kullanilan = vec![0xF2B84B];
        for i in 0..self.liste.len() {
            let p = &self.liste[i];
            // Renk addan gelir, profil eklenince ötekilerinki değişmesin; çakışırsa boş olana geç.
            let renk = if p.ana { 0xF2B84B } else {
                let mut n = p.ad.bytes().fold(7usize, |t, b| t.wrapping_mul(31).wrapping_add(b as usize)) % 6;
                for _ in 0..6 { if kullanilan.contains(&RENKLER[n]) { n = (n + 1) % 6; } }
                kullanilan.push(RENKLER[n]);
                RENKLER[n]
            };
            let var = eski.iter().position(|q| q.klasor == p.klasor).and_then(|j| onceki.get_mut(j)).and_then(Option::take);
            let yeni = !eski.is_empty() && self.canli;
            let k = var.unwrap_or(Katman {
                renk, kucuk: None, oge: 0, cek: (i == self.etkin) as u8 as f32, kalk: 0.0, y: self.katman_y(i), dus: if yeni { 1.0 } else { 0.0 },
            });
            self.kat.push(Katman { renk, kucuk: profil::kucuk_oku(p), oge: p.oge, ..k });
        }
        if self.canli { self.giden.extend(onceki.into_iter().flatten().map(|k| (k, 0.0))); }

        self.kaydir = self.kaydir.min(self.liste.len().saturating_sub(1 + GORUNEN));
        if self.odak.is_some_and(|o| o >= self.liste.len()) { self.odak = None; }
        self.canlandir();
    }

    fn ciz(&self) { unsafe { InvalidateRect(self.h, null(), 0); } }

    /// Hareketi başlatır; her şey yerine oturunca zamanlayıcı kendini kapatır.
    fn canlandir(&mut self) {
        if self.canli { unsafe { SetTimer(self.h, 1, 16, 0); } }
        else {
            for i in 0..self.kat.len() {
                let y = self.katman_y(i);
                let k = &mut self.kat[i];
                (k.cek, k.kalk, k.y, k.dus) = ((i == self.hedef) as u8 as f32, 0.0, y, 0.0);
            }
        }
        self.ciz();
    }

    fn adim(&mut self) {
        let suruyor = std::cell::Cell::new(false);
        let yaklas = |v: &mut f32, h: f32, hiz: f32, esik: f32| {
            if (h - *v).abs() > esik { *v += (h - *v) * hiz; suruyor.set(true); } else { *v = h; }
        };
        let ustte = match self.fare { Some(Eylem::Gec(i)) => Some(i), _ => self.ayrinti };
        for i in 0..self.kat.len() {
            let y = self.katman_y(i);
            let k = &mut self.kat[i];
            yaklas(&mut k.cek, (i == self.hedef) as u8 as f32, 0.2, 0.004);
            yaklas(&mut k.kalk, (ustte == Some(i)) as u8 as f32, 0.25, 0.01);
            yaklas(&mut k.y, y, 0.18, 0.1);
            if k.dus > 0.0 { k.dus = (k.dus - 0.028).max(0.0); suruyor.set(true); }
        }
        for g in &mut self.giden { g.1 += 0.05; suruyor.set(true); }
        self.giden.retain(|g| g.1 < 1.0);
        if !suruyor.get() { unsafe { KillTimer(self.h, 1); } }
        self.ciz();
    }

    fn satir_yeri(&self, i: usize) -> Option<R> {
        let n = if i == 0 { 0 } else if i > self.kaydir && i <= self.kaydir + GORUNEN { i - self.kaydir } else { return None };
        Some(r(SX, LISTE_Y + n as f32 * SATIR, SW, SATIR - 4.0))
    }

    /// Tıklanabilir alanlar; sonra gelen üsttedir.
    fn alanlar(&self) -> Vec<(R, Eylem)> {
        let mut l = Vec::new();
        for i in (0..self.liste.len()).rev() { l.push((self.katman_alani(i), Eylem::Gec(i))); }
        l.push((r(30.0, BOY - 52.0, 240.0, 32.0), Eylem::Yerlestir));
        l.push((r(20.0, 16.0, 150.0, 32.0), Eylem::Ayarlar));
        if self.ayarlar {
            l.push((r(SX - 6.0, 24.0, 32.0, 32.0), Eylem::Geri));
            for n in self.dil_kay * 2..((self.dil_kay + DIL_GORUNEN) * 2).min(DILLER.len() + 1) {
                let g = n - self.dil_kay * 2;
                l.push((r(SX + (g % 2) as f32 * (SW / 2.0), LISTE_Y + (g / 2) as f32 * DIL_SATIR, SW / 2.0 - 4.0, DIL_SATIR - 2.0), Eylem::Dil(n)));
            }
            return l;
        }
        let Some(a) = self.ayrinti else {
            for i in 0..self.liste.len() {
                let Some(k) = self.satir_yeri(i) else { continue };
                l.push((k, Eylem::Gec(i)));
                l.push((r(k.x + k.w - 76.0, k.y + 9.0, 32.0, 32.0), Eylem::Ayar(i)));
                l.push((r(k.x + k.w - 40.0, k.y + 9.0, 32.0, 32.0), Eylem::Klasor(i)));
            }
            let n = self.liste.len().min(1 + GORUNEN) as f32;
            l.push((r(SX, LISTE_Y + n * SATIR, SW, SATIR - 4.0), Eylem::Ekle));
            return l;
        };
        let p = &self.liste[a];
        l.push((r(SX - 6.0, 24.0, 32.0, 32.0), Eylem::Geri));
        if a > 0 {
            l.push((r(SX + SW - 76.0, 24.0, 32.0, 32.0), Eylem::Ad(a)));
            l.push((r(SX + SW - 40.0, 24.0, 32.0, 32.0), Eylem::Sil(a)));
        }
        let satir = |n: f32| r(SX, LISTE_Y + n * SATIR, SW, SATIR - 4.0);
        l.push((satir(0.0), Eylem::Duvar(a)));
        if p.ayar.duvar.is_some() && a > 0 { l.push((r(SX + SW - 40.0, LISTE_Y + 9.0, 32.0, 32.0), Eylem::DuvarBirak(a))); }
        l.push((satir(1.0), Eylem::Tus(a)));
        l.push((satir(2.0), Eylem::Prog(a)));
        for n in 0..p.ayar.ac.len() { l.push((r(SX + SW - 36.0, PROG_Y + n as f32 * 24.0, 24.0, 24.0), Eylem::ProgSil(a, n))); }
        l.push((r(SX, BOY - 52.0, SW, 32.0), Eylem::Kopyala(a)));
        l
    }

    fn bul(&self, x: f32, y: f32) -> Option<Eylem> { self.alanlar().iter().rev().find(|a| a.0.icinde(x, y)).map(|a| a.1) }

    /// Bırakılan dosyanın gideceği masaüstü.
    fn birakma_yeri(&self, x: f32, y: f32) -> Option<usize> {
        match self.bul(x, y)? { Eylem::Gec(i) | Eylem::Ayar(i) | Eylem::Klasor(i) => Some(i), _ => self.ayrinti.filter(|_| x >= SX) }
    }

    // ---------------- Katman yığını ----------------

    fn katman_y(&self, i: usize) -> f32 {
        let n = self.liste.len();
        let ara = if n > 1 { (190.0 / (n - 1) as f32).min(46.0) } else { 0.0 };
        192.0 - ara * (n - 1) as f32 / 2.0 + ara * i as f32
    }

    fn katman_alani(&self, i: usize) -> R {
        let c = self.kat.get(i).map_or(0.0, |k| k.cek);
        r(134.0 + c * 34.0 - 64.0, self.katman_y(i) - 20.0, 128.0, 40.0)
    }

    fn katman_ciz(&self, t: &mut Tuval, k: &Katman, z: &Renk, giden: f32) {
        let (a, b) = (100.0, 50.0);
        // Açık katman yığından listeye doğru kayar; silinen sola kayıp solar; yeni gelen yukarıdan iner.
        let x = 134.0 + k.cek * 34.0 - giden * giden * 150.0;
        let y = k.y + k.cek * 2.0 - k.kalk * 9.0 - (1.0 - sekme(1.0 - k.dus)) * 230.0;
        let alfa = (1.0 - giden) * ((1.0 - k.dus) * 5.0).min(1.0);
        let soluk = (1.0 - k.cek) * (0.62 - 0.3 * k.kalk.max(0.0));
        let renk = karistir(k.renk, z.kart, soluk);
        let kose = |dy: f32| [(x, y - b + dy), (x + a, y + dy), (x, y + b + dy), (x - a, y + dy)];
        t.dortgen(kose(13.0 + k.kalk * 6.0), 5.0, 0x000000, alfa * if self.koyu { 0.28 } else { 0.10 });
        t.dortgen(kose(6.0), 5.0, karistir(renk, 0x000000, 0.35), alfa);
        let isaret = match &k.kucuk {
            Some(px) => {
                t.dortgen(kose(0.0), 5.0, renk, alfa); // resmin çevresinde katmanın rengi ince bir kenar olarak kalır
                t.doku((x, y), a - 4.0, b - 2.0, 3.0, px, KUCUK, z.kart, soluk, alfa);
                karistir(0xFFFFFF, z.kart, soluk)
            }
            None => { t.dortgen(kose(0.0), 5.0, renk, alfa); karistir(renk, if self.koyu { 0x000000 } else { 0xFFFFFF }, 0.45) }
        };
        // Üstündeki kareler içindeki simgeleri anlatır: boş masaüstünün üstü boştur.
        for n in 0..k.oge.min(12) {
            let (u, v) = ((n / 4) as f32 * 0.2 - 0.74, (n % 4) as f32 * 0.2 - 0.74); // düzlemde sütun, satır
            let iz = |u: f32, v: f32| (x + (u - v) * a / 2.0, y + (u + v) * b / 2.0);
            t.dortgen([iz(u, v), iz(u + 0.1, v), iz(u + 0.1, v + 0.1), iz(u, v + 0.1)], 0.8, isaret, alfa * 0.9);
        }
    }

    // ---------------- Çizim ----------------

    fn boya(&self, t: &mut Tuval) {
        let z = renkler(self.koyu);
        t.temizle(z.zemin);
        for (k, g) in &self.giden { self.katman_ciz(t, k, &z, *g); }
        for k in self.kat.iter().rev() { self.katman_ciz(t, k, &z, 0.0); }
        let alan = self.alanlar();
        let ust = self.fare == Some(Eylem::Ayarlar) || self.ayarlar;
        if ust { t.kutu(r(20.0, 16.0, 150.0, 32.0), 6.0, z.kart, 1.0); }
        disli(t, 38.0, 32.0, if ust { z.yazi } else { z.soluk });
        t.yazi(c("settings"), self.font[2], r(56.0, 16.0, 110.0, 32.0), if ust { z.yazi } else { z.soluk }, false);
        let alt = if let Some(i) = &self.is_ { i.yazi.clone() } else if !self.bilgi.is_empty() { self.bilgi.clone() }
            else { self.ipucu().unwrap_or_else(|| self.durum()) };
        if self.ayarlar { self.ayarlar_ciz(t, &alt, &alan, &z); }
        else { match self.ayrinti { Some(i) => self.ayrinti_ciz(t, i, &alt, &alan, &z), None => self.liste_ciz(t, &alt, &alan, &z) } }

        let (k, ust) = (r(30.0, BOY - 52.0, 240.0, 32.0), self.fare == Some(Eylem::Yerlestir));
        self.genis_dugme(t, k, c("restore"), ust, &z);
    }

    fn durum(&self) -> String {
        match self.ayrinti {
            _ if self.ayarlar => c("language").into(),
            Some(i) if i != self.etkin => c("desk_settings").into(),
            None if self.etkin == usize::MAX => String::new(),
            _ => c("active").into(),
        }
    }

    fn liste_ciz(&self, t: &mut Tuval, alt: &str, alan: &[(R, Eylem)], z: &Renk) {
        let [baslik, kalin, normal, kucuk] = self.font;
        t.yazi(&dil::adi(self.liste.get(self.etkin).map_or("Katman", |p| &p.ad)), baslik, r(SX, 20.0, SW, 40.0), z.yazi, false);
        t.yazi(alt, normal, r(SX, 60.0, SW, 22.0), z.soluk, false);
        for i in 0..self.liste.len() {
            let Some(k) = self.satir_yeri(i) else { continue };
            let p = &self.liste[i];
            let ust = matches!(self.fare, Some(Eylem::Gec(n) | Eylem::Ayar(n) | Eylem::Klasor(n)) if n == i);
            if i == self.etkin || ust { t.kutu(k, 8.0, z.kart, 1.0); }
            if self.odak == Some(i) { t.cerceve(k, 8.0, 2.0, z.yazi); }
            // Yığındaki katmanın küçüğü
            let (cx, cy) = (k.x + 26.0, k.y + 25.0);
            t.dortgen([(cx, cy - 6.0), (cx + 12.0, cy), (cx, cy + 6.0), (cx - 12.0, cy)], 1.5, self.kat[i].renk, 1.0);
            t.yazi(&dil::adi(&p.ad), kalin, r(k.x + 52.0, k.y + 6.0, SW - 140.0, 20.0), z.yazi, false);
            let mut s = if p.oge == 0 { c("empty").to_string() } else { mf("items", &[&p.oge.to_string()]) };
            if let Some(n @ 1..) = p.ayar.tus { s += &format!("  ·  {}", dil::soldan(&format!("Ctrl+Alt+Shift+{n}"))); }
            t.yazi(&s, kucuk, r(k.x + 52.0, k.y + 27.0, SW - 140.0, 16.0), z.soluk, false);
            self.simge(t, k.x + k.w - 60.0, k.y + 25.0, Eylem::Ayar(i), AYAR, z);
            self.simge(t, k.x + k.w - 24.0, k.y + 25.0, Eylem::Klasor(i), KLASOR, z);
        }
        let diger = self.liste.len() - 1;
        if diger > GORUNEN {
            let (y, h) = (LISTE_Y + SATIR, SATIR * GORUNEN as f32 - 4.0);
            let b = h * GORUNEN as f32 / diger as f32;
            t.kutu(r(SX + SW + 8.0, y + (h - b) * self.kaydir as f32 / (diger - GORUNEN) as f32, 4.0, b), 2.0, z.cizgi, 1.0);
        }
        if let Some((k, _)) = alan.iter().find(|a| a.1 == Eylem::Ekle) {
            if self.fare == Some(Eylem::Ekle) { t.kutu(*k, 8.0, z.kart, 1.0); }
            sekil(t, k.x + 26.0, k.y + 25.0, ARTI, 1.8, z.yazi);
            t.yazi(c("new"), normal, r(k.x + 52.0, k.y, 240.0, k.h), z.yazi, false);
        }
    }

    fn ayarlar_ciz(&self, t: &mut Tuval, alt: &str, alan: &[(R, Eylem)], z: &Renk) {
        t.yazi(c("settings"), self.font[0], r(SX + 34.0, 20.0, SW - 40.0, 40.0), z.yazi, false);
        t.yazi(alt, self.font[2], r(SX, 60.0, SW, 22.0), z.soluk, false);
        let yapim = dil::soldan(concat!("Katman ", env!("CARGO_PKG_VERSION"), "  ·  The.Mefa"));
        t.yazi(&yapim, self.font[3], r(SX + SW - 160.0, 60.0, 160.0, 22.0), z.soluk, true);
        let secim = profil::dil_secimi();
        let secili = secim.and_then(|s| DILLER.iter().position(|d| d.kod == s)).map_or(0, |i| i + 1);
        for (k, e) in alan {
            match *e {
                Eylem::Geri => self.simge(t, k.x + 16.0, k.y + 16.0, *e, GERI, z),
                Eylem::Dil(n) => {
                    if n == secili || self.fare == Some(*e) { t.kutu(*k, 6.0, z.kart, 1.0); }
                    if self.dil_odak == Some(n) { t.cerceve(*k, 6.0, 2.0, z.yazi); }
                    if n == secili { sekil(t, k.x + 15.0, k.y + 15.0, if dil::sagdan() { TIK_TERS } else { TIK }, 1.8, z.yazi); }
                    let ad = if n == 0 { c("language_auto") } else { DILLER[n - 1].ad() };
                    t.yazi(ad, self.font[2], r(k.x + 30.0, k.y, k.w - 34.0, k.h), if n == secili { z.yazi } else { z.soluk }, false);
                }
                _ => {}
            }
        }
        let (n, h) = (DILLER.len() / 2 + 1, DIL_SATIR * DIL_GORUNEN as f32);
        let b = h * DIL_GORUNEN as f32 / n as f32;
        t.kutu(r(SX + SW + 8.0, LISTE_Y + (h - b) * self.dil_kay as f32 / (n - DIL_GORUNEN) as f32, 4.0, b), 2.0, z.cizgi, 1.0);
    }

    fn ayrinti_ciz(&self, t: &mut Tuval, i: usize, alt: &str, alan: &[(R, Eylem)], z: &Renk) {
        let [baslik, kalin, normal, kucuk] = self.font;
        let p = &self.liste[i];
        if self.edit == 0 { t.yazi(&dil::adi(&p.ad), baslik, r(SX + 34.0, 20.0, SW - if i > 0 { 116.0 } else { 40.0 }, 40.0), z.yazi, false); }
        else { t.kutu(r(SX + 32.0, 24.0, SW - 116.0, 32.0), 6.0, z.kart, 1.0); }
        t.yazi(alt, normal, r(SX, 60.0, SW, 22.0), z.soluk, false);
        for (k, e) in alan {
            let ust = self.fare == Some(*e);
            let (cx, cy) = (k.x + k.w / 2.0, k.y + k.h / 2.0);
            let mut satir = |sekli: &[Kesik], ad: &str, aciklama: &str| {
                if ust { t.kutu(*k, 8.0, z.kart, 1.0); }
                sekil(t, k.x + 26.0, cy, sekli, 1.6, z.yazi);
                t.yazi(ad, kalin, r(k.x + 52.0, k.y + 6.0, SW - 100.0, 20.0), z.yazi, false);
                t.yazi(aciklama, kucuk, r(k.x + 52.0, k.y + 27.0, SW - 100.0, 16.0), z.soluk, false);
            };
            match *e {
                Eylem::Duvar(_) => satir(RESIM, c("wallpaper"), &match &p.ayar.duvar {
                    Some(d) => dosya_adi(d),
                    None if p.ana => "Windows".into(),
                    None => c("wallpaper_same").into(),
                }),
                Eylem::Tus(_) => satir(TUS, c("shortcut"), &match p.ayar.tus { Some(n @ 1..) => dil::soldan(&format!("Ctrl+Alt+Shift+{n}")), _ => c("off").into() }),
                Eylem::Prog(_) => satir(ARTI, c("programs"), &match p.ayar.ac.len() { 0 => c("programs_hint").to_string(), n => format!("{n} / {EN_FAZLA_PROGRAM}") }),
                Eylem::ProgSil(_, n) => {
                    t.yazi(&dosya_adi(&p.ayar.ac[n]), normal, r(SX + 52.0, k.y, SW - 100.0, k.h), z.soluk, false);
                    if ust { t.kutu(*k, 5.0, z.cizgi, 1.0); }
                    sekil(t, cx, cy, CARPI, 1.4, if ust { z.yazi } else { z.soluk });
                }
                Eylem::DuvarBirak(_) => self.simge(t, cx, cy, *e, CARPI, z),
                Eylem::Geri => self.simge(t, cx, cy, *e, GERI, z),
                Eylem::Ad(_) => self.simge(t, cx, cy, *e, KALEM, z),
                Eylem::Sil(_) => self.simge(t, cx, cy, *e, COP, z),
                Eylem::Kopyala(_) => self.genis_dugme(t, *k, c("copy"), ust, z),
                _ => {}
            }
        }
    }

    fn genis_dugme(&self, t: &mut Tuval, k: R, s: &str, ust: bool, z: &Renk) {
        t.kutu(k, 6.0, if ust { z.kart } else { z.zemin }, 1.0);
        t.cerceve(k, 6.0, 1.0, z.cizgi);
        t.yazi(s, self.font[2], k, if ust { z.yazi } else { z.soluk }, true);
    }

    fn simge(&self, t: &mut Tuval, x: f32, y: f32, e: Eylem, s: &[Kesik], z: &Renk) {
        let ust = self.fare == Some(e);
        if ust { t.kutu(r(x - 16.0, y - 16.0, 32.0, 32.0), 6.0, z.cizgi, 1.0); }
        sekil(t, x, y, s, 1.5, if ust { z.yazi } else { z.soluk });
    }

    /// Farenin üstünde durduğu şeyin ne yapacağı; ayrı ipucu balonu gerekmez.
    fn ipucu(&self) -> Option<String> {
        Some(match self.fare? {
            Eylem::Gec(i) if i == self.etkin => return None,
            Eylem::Gec(i) => mf("go", &[&self.liste.get(i)?.ad]),
            Eylem::Klasor(i) => dil::soldan(&self.liste.get(i)?.klasor.display().to_string()),
            Eylem::Ad(_) => c("rename").into(),
            Eylem::Sil(_) => c("delete").into(),
            Eylem::Ekle => c("files_stay").into(),
            Eylem::Ayar(_) => c("tip_settings").into(),
            Eylem::DuvarBirak(_) => c("wallpaper_reset").into(),
            Eylem::Kopyala(_) => c("tip_copy").into(),
            _ => return None,
        })
    }

    fn baslat(&mut self, arg: &[&str], yazi: String, kritik: bool) {
        let Ok(exe) = std::env::current_exe() else { return };
        match Command::new(exe).args(arg).arg("--sessiz").spawn() {
            Ok(surec) => {
                self.is_ = Some(Is { surec, yazi, kritik, bilgi: String::new(), inen: None });
                self.bilgi.clear();
                unsafe { SetTimer(self.h, 2, 40, 0); }
                self.ciz();
            }
            Err(_) => uyar(c("err_general")),
        }
    }

    fn bilgi_ver(&mut self, s: String) { self.bilgi = s; unsafe { SetTimer(self.h, 3, 4000, 0); } self.ciz(); }

    fn yazi_tipleri(&mut self) {
        let f = |px: f32, ad: &str, kalin: i32| unsafe {
            let ad = if dil::font().is_empty() { ad } else { dil::font() };
            CreateFontW(-(px * self.s).round() as i32, 0, 0, 0, kalin, 0, 0, 0, 1, 0, 0, 5, 0, w(ad).as_ptr())
        };
        let y = [f(26.0, "Segoe UI Variable Display Semib", 600), f(14.0, "Segoe UI Variable Text Semibold", 600),
            f(14.0, "Segoe UI Variable Text", 400), f(12.0, "Segoe UI Variable Small", 400)];
        for e in std::mem::replace(&mut self.font, y) { unsafe { DeleteObject(e); } }
    }

    fn gorunum(&mut self) {
        self.koyu = kayit_sayi(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme") == Some(0);
        let z = renkler(self.koyu);
        let (koyu, zemin) = (self.koyu as u32, bgr(z.zemin));
        unsafe {
            DwmSetWindowAttribute(self.h, 20, (&raw const koyu).cast(), 4);
            DwmSetWindowAttribute(self.h, 35, (&raw const zemin).cast(), 4);
            DeleteObject(self.firca);
            self.firca = CreateSolidBrush(bgr(z.kart));
        }
        self.canli = animasyon_acik(); // Windows'taki "Animasyon efektleri" ayarı
        self.ciz();
    }
}

// ---------------- Simgeler: merkezden uzaklıkla verilen çizgiler ----------------

type Kesik = (N, N);
const TIK_TERS: &[Kesik] = &[((4.5, 0.0), (1.5, 3.5)), ((1.5, 3.5), (-5.0, -3.5))]; // aynalanınca düz görünür
const TIK: &[Kesik] = &[((-4.5, 0.0), (-1.5, 3.5)), ((-1.5, 3.5), (5.0, -3.5))];
const ARTI: &[Kesik] = &[((-6.0, 0.0), (6.0, 0.0)), ((0.0, -6.0), (0.0, 6.0))];
const CARPI: &[Kesik] = &[((-4.0, -4.0), (4.0, 4.0)), ((-4.0, 4.0), (4.0, -4.0))];
const GERI: &[Kesik] = &[((-6.0, 0.0), (6.0, 0.0)), ((-6.0, 0.0), (-1.0, -5.0)), ((-6.0, 0.0), (-1.0, 5.0))];
const KALEM: &[Kesik] = &[((-6.0, 6.0), (-5.0, 2.5)), ((-6.0, 6.0), (-2.5, 5.0)), ((-5.0, 2.5), (3.0, -5.5)), ((-2.5, 5.0), (5.5, -3.0)), ((3.0, -5.5), (5.5, -3.0))];
const COP: &[Kesik] = &[((-6.0, -4.0), (6.0, -4.0)), ((-2.0, -6.5), (2.0, -6.5)), ((-4.5, -4.0), (-3.7, 6.0)), ((4.5, -4.0), (3.7, 6.0)), ((-3.7, 6.0), (3.7, 6.0))];
const KLASOR: &[Kesik] = &[((-7.0, 5.5), (-7.0, -5.0)), ((-7.0, -5.0), (-2.0, -5.0)), ((-2.0, -5.0), (0.0, -3.0)), ((0.0, -3.0), (7.0, -3.0)), ((7.0, -3.0), (7.0, 5.5)), ((7.0, 5.5), (-7.0, 5.5))];
const AYAR: &[Kesik] = &[((-7.0, -3.5), (0.5, -3.5)), ((3.0, -6.0), (3.0, -1.0)), ((5.5, -3.5), (7.0, -3.5)), ((-7.0, 3.5), (-5.5, 3.5)), ((-3.0, 1.0), (-3.0, 6.0)), ((-0.5, 3.5), (7.0, 3.5))];
const RESIM: &[Kesik] = &[((-8.0, -6.0), (8.0, -6.0)), ((8.0, -6.0), (8.0, 6.0)), ((8.0, 6.0), (-8.0, 6.0)), ((-8.0, 6.0), (-8.0, -6.0)), ((-8.0, 4.0), (-3.0, -1.0)), ((-3.0, -1.0), (2.0, 4.0)), ((0.5, 2.5), (3.5, 0.0)), ((3.5, 0.0), (8.0, 4.0)), ((3.5, -3.0), (3.6, -3.0))];
const TUS: &[Kesik] = &[((-8.0, -5.0), (8.0, -5.0)), ((8.0, -5.0), (8.0, 5.0)), ((8.0, 5.0), (-8.0, 5.0)), ((-8.0, 5.0), (-8.0, -5.0)), ((-4.5, -1.5), (-4.4, -1.5)), ((0.0, -1.5), (0.1, -1.5)), ((4.5, -1.5), (4.6, -1.5)), ((-3.5, 2.0), (3.5, 2.0))];

fn sekil(t: &mut Tuval, x: f32, y: f32, s: &[Kesik], kalin: f32, renk: u32) {
    for (a, b) in s { t.cizgi((x + a.0, y + a.1), (x + b.0, y + b.1), kalin, renk); }
}

/// Dişli çark
fn disli(t: &mut Tuval, x: f32, y: f32, renk: u32) {
    t.cerceve(r(x - 5.0, y - 5.0, 10.0, 10.0), 5.0, 1.6, renk);
    for i in 0..8 {
        let (s, k) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        t.cizgi((x + k * 5.6, y + s * 5.6), (x + k * 7.4, y + s * 7.4), 2.0, renk);
    }
}

fn uyar(s: &str) { let h = app().h; mesaj(h, s, 0x30); }

// ---------------- Eylemler ----------------

fn yap(e: Eylem) {
    ad_bitir(true);
    let a = app();
    if a.is_.is_some() { return; }
    a.bilgi.clear();
    match e {
        Eylem::Gec(i) if i != a.etkin && i < a.liste.len() => {
            let ad = a.liste[i].ad.clone();
            a.hedef = i;
            a.canlandir();
            let yazi = mf("opening", &[&ad]);
            if i == 0 { a.baslat(&["--ana"], yazi, true) } else { a.baslat(&["--gec", &ad], yazi, true) }
        }
        Eylem::Gec(_) => {}
        Eylem::Ayar(i) => { a.ayrinti = Some(i); a.fare = None; a.canlandir(); }
        Eylem::Geri => { a.ayrinti = None; a.ayarlar = false; a.fare = None; a.canlandir(); }
        Eylem::Ayarlar => {
            a.ayarlar = !a.ayarlar;
            (a.ayrinti, a.dil_odak, a.dil_kay) = (None, None, 0);
            a.canlandir();
        }
        Eylem::Dil(n) => {
            if profil::dil_sec(n.checked_sub(1).map(|i| DILLER[i].kod)).is_err() { uyar(c("err_general")); return; }
            a.yazi_tipleri();
            a.yukle(); // ana masaüstünün adı da çevrilir
        }
        Eylem::Ad(i) => {
            if i == a.etkin { uyar(c("err_active")); return; }
            a.ayrinti = Some(i);
            ad_ac(i);
        }
        Eylem::Sil(i) => {
            if i == a.etkin { uyar(c("err_active")); return; }
            let (h, ad, n) = (a.h, a.liste[i].ad.clone(), a.liste[i].oge);
            let s = if n == 0 { mf("ask_delete", &[&ad]) } else { mf("ask_delete_items", &[&ad, &n.to_string()]) };
            if mesaj(h, &s, 0x124) == 6 { app().baslat(&["--sil", &ad], c("wait").into(), true); }
        }
        Eylem::Klasor(i) => {
            // explorer.exe çıkış kodu anlamsızdır (başarılıyken de 1 döner), o yüzden beklenmez.
            let Some(p) = a.liste.get(i) else { return };
            if !p.klasor.is_dir() { uyar(c("err_folder")); }
            else if Command::new("explorer.exe").arg(&p.klasor).spawn().is_err() { uyar(c("err_general")); }
        }
        Eylem::Ekle => match profil::ekle() {
            Ok(ad) => {
                a.baslat(&["--esitle", &ad], c("wait").into(), false); // geri dönüş kısayolu ve klavye kısayolu
                a.yukle();
                let i = a.liste.iter().position(|p| p.ad == ad).unwrap_or(0);
                if i > a.kaydir + GORUNEN { a.kaydir = i - GORUNEN; } else if i <= a.kaydir { a.kaydir = i.saturating_sub(1); }
            }
            Err(_) => uyar(c("err_general")),
        },
        Eylem::Yerlestir => {
            let h = a.h;
            let s = c("ask_restore");
            if mesaj(h, s, 0x24) == 6 { app().baslat(&["--yerlestir"], c("wait").into(), true); }
        }
        Eylem::Duvar(i) => { let k = kod(&a.liste[i]).to_string(); a.baslat(&["--duvar-sec", &k], c("wait").into(), false); }
        Eylem::DuvarBirak(i) => { let k = kod(&a.liste[i]).to_string(); a.baslat(&["--duvar-birak", &k], c("wait").into(), true); }
        Eylem::Prog(i) => {
            if a.liste[i].ayar.ac.len() >= EN_FAZLA_PROGRAM { return; }
            let k = kod(&a.liste[i]).to_string();
            a.baslat(&["--program-sec", &k], c("wait").into(), false);
        }
        Eylem::ProgSil(i, n) => {
            let mut y = a.liste[i].ayar.clone();
            y.ac.remove(n);
            ayar_kaydet(i, y);
        }
        Eylem::Tus(_) if !profil::tuslar_acik(&a.liste) => {
            let h = a.h;
            let s = c("ask_shortcuts");
            if mesaj(h, s, 0x24) != 6 { return; }
            let a = app();
            profil::tuslari_ac(&mut a.liste, true);
            a.baslat(&["--esitle"], c("wait").into(), false);
        }
        Eylem::Tus(i) => {
            let mut y = a.liste[i].ayar.clone();
            y.tus = Some(if matches!(y.tus, Some(1..)) { 0 } else { profil::bos_tus(&a.liste) });
            if y.tus == Some(0) && a.liste[i].ayar.tus == Some(0) { uyar(c("err_digits")); return; }
            if ayar_kaydet(i, y) { app().baslat(&["--esitle"], c("wait").into(), false); }
        }
        Eylem::Kopyala(i) => {
            let (h, ad, k) = (a.h, a.liste[i].ad.clone(), kod(&a.liste[i]).to_string());
            let s = mf("ask_copy", &[&ad]);
            if mesaj(h, &s, 0x24) == 6 { app().baslat(&["--kopyala", &k], c("wait").into(), true); }
        }
    }
}

fn ayar_kaydet(i: usize, y: Ayarlar) -> bool {
    let a = app();
    let ok = profil::ayar_yaz(&a.liste[i], &y).is_ok();
    if ok { a.liste[i].ayar = y; a.fare = None; a.ciz(); } else { uyar(c("err_general")); }
    ok
}

fn is_bak() {
    let a = app();
    let Some(i) = &a.is_ else { return };
    if unsafe { WaitForSingleObject(i.surec.as_raw_handle() as isize, 0) } != 0 { return; }
    unsafe { KillTimer(a.h, 2); }
    let mut i = a.is_.take().unwrap();
    let kod = i.surec.wait().ok().and_then(|k| k.code()).unwrap_or(-1);
    a.yukle();
    match kod {
        0 => {
            if let Some(k) = i.inen.and_then(|n| a.kat.get_mut(n)) { k.kalk = -0.9; } // ağırlık binmiş gibi çöker
            if !i.bilgi.is_empty() { a.bilgi_ver(i.bilgi); }
        }
        20 => {} // seçmekten vazgeçti
        _ => uyar(profil::hata_yazisi(kod)),
    }
}

/// Gezgin'den bırakılan dosyalar. DROPFILES yapısı doğrudan okunur, kabuk kütüphanesi yüklenmez.
unsafe fn birakildi(h: isize) {
    let (n, p) = (GlobalSize(h), GlobalLock(h));
    if p.is_null() || n < 20 { return; }
    let sayi = |o: usize| p.add(o).cast::<u32>().read_unaligned();
    let (bas, x, y, genis) = (sayi(0) as usize, sayi(4) as i32, sayi(8) as i32, sayi(16) != 0);
    let mut yollar = Vec::new();
    if genis && bas < n {
        let u: Vec<u16> = (bas..n - 1).step_by(2).map(|o| p.add(o).cast::<u16>().read_unaligned()).collect();
        yollar = u.split(|c| *c == 0).take_while(|s| !s.is_empty()).map(String::from_utf16_lossy).collect();
    }
    GlobalUnlock(h);
    GlobalFree(h);
    let a = app();
    if a.is_.is_some() || yollar.is_empty() { return; }
    let Some(i) = a.birakma_yeri(ayna_x(x as f32 / a.s), y as f32 / a.s) else { a.bilgi_ver(c("drop_here").into()); return };
    let kopya = GetAsyncKeyState(0x11) < 0;
    let s = format!("{}\n{}", if kopya { "K" } else { "T" }, yollar.join("\n"));
    if std::fs::write(profil::tasima_listesi(), s).is_err() { uyar(c("err_general")); return; }
    let (k, ad, n) = (kod(&a.liste[i]).to_string(), a.liste[i].ad.clone(), yollar.len());
    a.baslat(&["--tasi", &k], c("wait").into(), true);
    if let Some(is_) = &mut a.is_ { is_.inen = Some(i); is_.bilgi = mf("done", &[&format!("{ad} ({n})")]); }
}

// ---------------- Ad değiştirme ----------------

fn ad_ac(i: usize) {
    let a = app();
    a.canlandir();
    let (s, h, font, ad) = (a.s, a.h, a.font[1], w(&a.liste[i].ad));
    let o = |v: f32| (v * s) as i32;
    unsafe {
        let e = CreateWindowExW(if dil::sagdan() { 0x3000 } else { 0 }, w("EDIT").as_ptr(), ad.as_ptr(), 0x5000_0080,
            o(if dil::sagdan() { EN - SX - 40.0 - (SW - 132.0) } else { SX + 40.0 }), o(30.0), o(SW - 132.0), o(20.0), h, 1, 0, null());
        if e == 0 { return; }
        let a = app();
        a.edit = e;
        a.edit_i = i;
        a.edit_proc = SetWindowLongPtrW(e, -4, edit_proc as *const () as isize);
        SendMessageW(e, 0x30, font as usize, 1);
        SendMessageW(e, 0xC5, 40, 0);   // en fazla 40 karakter
        SendMessageW(e, 0xB1, 0, -1);   // hepsini seç
        SetFocus(e);
    }
    app().ciz();
}

fn ad_bitir(kaydet: bool) {
    let a = app();
    if a.edit == 0 { return; }
    let (e, i, h) = (std::mem::take(&mut a.edit), a.edit_i, a.h);
    let mut b = [0u16; 64];
    unsafe {
        GetWindowTextW(e, b.as_mut_ptr(), 64);
        DestroyWindow(e);
        SetFocus(h);
    }
    let a = app();
    let ad = coz(&b).trim().to_string();
    let mut sorun = None;
    if let Some(p) = a.liste.get(i).filter(|p| kaydet && ad != p.ad) {
        sorun = match profil::ad_sorunu(&ad) {
            // Yalnızca büyük/küçük harf değişiyorsa "zaten var" sayılmaz.
            Some(s) if ad.to_lowercase() != p.ad.to_lowercase() => Some(s),
            _ => profil::adlandir(p, &ad).err().map(|_| c("err_rename")),
        };
        if sorun.is_none() {
            let yeni = p.klasor.with_file_name(&ad);
            a.liste[i].klasor = yeni; // aynı katman sayılsın: silinip yeniden düşmesin
        }
    }
    a.yukle();
    if a.is_.is_none() && profil::esitleme_gerek(&a.liste) { a.baslat(&["--esitle"], c("wait").into(), false); }
    if let Some(s) = sorun { uyar(s); }
}

unsafe extern "system" fn edit_proc(h: isize, m: u32, wp: usize, l: isize) -> isize {
    let (ust, eski) = (app().h, app().edit_proc);
    match (m, wp) {
        (0x100, 13) => { PostMessageW(ust, AD_BITTI, 1, 0); return 0; }
        (0x100, 27) => { PostMessageW(ust, AD_BITTI, 0, 0); return 0; }
        (0x102, 13 | 27) => return 0, // bip sesi çıkmasın
        (0x8, _) => { PostMessageW(ust, AD_BITTI, 1, 0); }
        _ => {}
    }
    CallWindowProcW(eski, h, m, wp, l)
}

// ---------------- Pencere ----------------

fn tus(k: usize) {
    let a = app();
    let ctrl = unsafe { GetKeyState(0x11) } < 0;
    if a.ayarlar {
        let (n, i) = (DILLER.len() + 1, a.dil_odak);
        let ileri = if dil::sagdan() { 0x25 } else { 0x27 }; // aynalı görünümde sol ok ileri gider
        let y = match k {
            0x1B | 0x08 => return yap(Eylem::Geri),
            0x0D | 0x20 => { if let Some(i) = i { yap(Eylem::Dil(i)); } return; }
            0x28 => i.map_or(0, |i| if i + 2 < n { i + 2 } else { i }),
            0x26 => i.map_or(0, |i| if i >= 2 { i - 2 } else { i }),
            0x25 | 0x27 => i.map_or(0, |i| if k == ileri { (i + 1).min(n - 1) } else { i.saturating_sub(1) }),
            _ => return,
        };
        a.dil_odak = Some(y);
        a.dil_kay = a.dil_kay.clamp((y / 2 + 1).saturating_sub(DIL_GORUNEN), y / 2);
        return a.ciz();
    }
    if let Some(i) = a.ayrinti {
        match k {
            0x1B | 0x08 => yap(Eylem::Geri), // Esc, geri silme
            0x71 if i > 0 => yap(Eylem::Ad(i)),
            0x2E if i > 0 => yap(Eylem::Sil(i)),
            0x45 if ctrl => yap(Eylem::Klasor(i)),
            _ => {}
        }
        return;
    }
    let n = a.liste.len();
    match (k, a.odak) {
        (0x28 | 0x26 | 0x09, o) => { // aşağı, yukarı, Tab
            let geri = k == 0x26 || k == 0x09 && unsafe { GetKeyState(0x10) } < 0;
            let i = match o { None => 0, Some(i) if geri => (i + n - 1) % n, Some(i) => (i + 1) % n };
            a.odak = Some(i);
            if i > a.kaydir + GORUNEN { a.kaydir = i - GORUNEN; } else if i > 0 && i <= a.kaydir { a.kaydir = i - 1; }
            a.ciz();
        }
        (0x0D | 0x20, Some(i)) => yap(Eylem::Gec(i)),
        (0x27, Some(i)) => yap(Eylem::Ayar(i)),          // sağ ok
        (0x71, Some(i)) if i > 0 => yap(Eylem::Ad(i)),   // F2
        (0x2E, Some(i)) if i > 0 => yap(Eylem::Sil(i)),  // Delete
        (0x45, Some(i)) if ctrl => yap(Eylem::Klasor(i)), // Ctrl+E
        (0x4E, _) if ctrl => yap(Eylem::Ekle), // Ctrl+N
        _ => {}
    }
}

/// Sağdan sola dillerde ekran aynalıdır; fare konumu da çevrilir.
fn ayna_x(x: f32) -> f32 { if dil::sagdan() { EN - x } else { x } }

unsafe fn boya_mesaji(h: isize) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let dc = BeginPaint(h, &mut ps);
    let mut rc = RECT::default();
    GetClientRect(h, &mut rc);
    if rc.r > 0 && rc.b > 0 {
        // Tuval yalnızca çizim süresince var; ekrandaki kopyayı Windows tutar.
        let bi = BITMAPINFO { size: 40, w: rc.r, h: -rc.b, planes: 1, bits: 32, comp: 0, isize_: 0, xp: 0, yp: 0, used: 0, imp: 0, renk: 0 };
        let mut bits = null_mut();
        let mdc = CreateCompatibleDC(dc);
        let bmp = CreateDIBSection(mdc, &bi, 0, &mut bits, 0, 0);
        if bmp != 0 {
            let eski = SelectObject(mdc, bmp);
            let px = std::slice::from_raw_parts_mut(bits, (rc.r * rc.b) as usize);
            let a = app();
            let mut t = Tuval { px, w: rc.r, h: rc.b, dc: mdc, s: a.s, ayna: dil::sagdan(), yazilar: Vec::new() };
            a.boya(&mut t);
            t.bitir();
            BitBlt(dc, 0, 0, rc.r, rc.b, mdc, 0, 0, 0xCC0020);
            SelectObject(mdc, eski);
            DeleteObject(bmp);
        }
        DeleteDC(mdc);
    }
    EndPaint(h, &ps);
}

unsafe extern "system" fn pencere(h: isize, m: u32, wp: usize, l: isize) -> isize {
    if APP.load(Ordering::Relaxed).is_null() { return DefWindowProcW(h, m, wp, l); }
    let konum = |s: f32| (ayna_x((l as i16) as f32 / s), ((l >> 16) as i16) as f32 / s);
    match m {
        0x0F => { boya_mesaji(h); return 0; }
        0x14 => return 1, // zemini silme: titreme olmasın
        0x06 | HABER => { // öne gelince ya da klavye kısayoluyla geçilince tazelen
            let a = app();
            if (m == HABER || wp & 0xFFFF != 0) && a.edit == 0 && a.is_.is_none() { a.yukle(); }
        }
        0x05 if wp == 1 => { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX); }
        0x200 => {
            let a = app();
            let (x, y) = konum(a.s);
            let y = a.bul(x, y);
            if y != a.fare { a.fare = y; a.canlandir(); }
            let mut t = TRACKMOUSEEVENT { cb: 24, flags: 2, hwnd: h, sure: 0 };
            TrackMouseEvent(&mut t);
        }
        0x2A3 => { let a = app(); a.fare = None; a.canlandir(); }
        0x20 if l & 0xFFFF == 1 && app().fare.is_some() => { SetCursor(LoadCursorW(0, 32649 as *const u16)); return 1; }
        0x201 => {
            let a = app();
            a.odak = None;
            let (x, y) = konum(a.s);
            match a.bul(x, y) { Some(e) => yap(e), None => ad_bitir(true) }
            return 0;
        }
        0x20A => {
            ad_bitir(true);
            let a = app();
            if a.ayarlar {
                let son = DILLER.len() / 2 + 1 - DIL_GORUNEN;
                a.dil_kay = if (wp >> 16) as i16 > 0 { a.dil_kay.saturating_sub(1) } else { (a.dil_kay + 1).min(son) };
                a.fare = None;
                a.ciz();
                return 0;
            }
            let son = a.liste.len().saturating_sub(1 + GORUNEN);
            a.kaydir = if (wp >> 16) as i16 > 0 { a.kaydir.saturating_sub(1) } else { (a.kaydir + 1).min(son) };
            a.ciz();
            return 0;
        }
        0x100 => { tus(wp); return 0; }
        0x113 => {
            match wp {
                1 => app().adim(),
                2 => is_bak(),
                _ => { let a = app(); KillTimer(h, 3); a.bilgi.clear(); a.ciz(); }
            }
            return 0;
        }
        0x133 => { // ad kutusunun renkleri
            let a = app();
            let z = renkler(a.koyu);
            SetTextColor(wp as isize, bgr(z.yazi));
            SetBkColor(wp as isize, bgr(z.kart));
            return a.firca;
        }
        0x233 => { ad_bitir(true); birakildi(wp as isize); return 0; }
        0x1A => app().gorunum(), // tema değişti
        0x2E0 => { // başka ölçekli ekrana taşındı
            ad_bitir(false);
            let a = app();
            a.s = (wp & 0xFFFF) as f32 / 96.0;
            a.yazi_tipleri();
            let y = &*(l as *const RECT);
            SetWindowPos(h, 0, y.l, y.t, y.r - y.l, y.b - y.t, 0x14);
            return 0;
        }
        AD_BITTI => { ad_bitir(wp == 1); return 0; }
        0x10 if app().is_.as_ref().is_some_and(|i| i.kritik) => return 0, // geçiş bitmeden kapanma
        0x02 => { PostQuitMessage(0); return 0; }
        _ => {}
    }
    DefWindowProcW(h, m, wp, l)
}

/// Alt süreç işini bitirince açık olan paneli tazeler (klavye kısayoluyla geçişte de).
pub fn haber_ver() {
    unsafe {
        let h = FindWindowW(w("KatmanPencere").as_ptr(), null());
        if h != 0 { PostMessageW(h, HABER, 0, 0); }
    }
}

pub fn calistir() {
    unsafe {
        let sinif = w("KatmanPencere");
        CreateMutexW(null(), 1, w("Katman_tek").as_ptr());
        if GetLastError() == 183 {
            let h = FindWindowW(sinif.as_ptr(), null());
            if IsIconic(h) != 0 { ShowWindow(h, 9); }
            SetForegroundWindow(h);
            return;
        }
        let inst = GetModuleHandleW(null());
        RegisterClassW(&WNDCLASSW {
            style: 0, proc_: pencere, ek1: 0, ek2: 0, inst, icon: LoadIconW(inst, 1 as *const u16),
            cursor: LoadCursorW(0, 32512 as *const u16), brush: 0, menu: null(), name: sinif.as_ptr(),
        });
        let dpi = GetDpiForSystem();
        let s = dpi as f32 / 96.0;
        let mut k = RECT { l: 0, t: 0, r: (EN * s) as i32, b: (BOY * s) as i32 };
        AdjustWindowRectExForDpi(&mut k, STIL, 0, 0, dpi);
        let (en, boy) = (k.r - k.l, k.b - k.t);
        let (x, y) = ((GetSystemMetrics(0) - en) / 2, (GetSystemMetrics(1) - boy) / 2);
        // 0x10: sürüklenen dosyaları kabul eder
        let h = CreateWindowExW(0x10, sinif.as_ptr(), w("Katman").as_ptr(), STIL, x, y, en, boy, 0, 0, inst, null());
        if h == 0 { mesaj(0, c("err_general"), 0x10); return; }
        let a = Box::new(App {
            h, s: GetDpiForWindow(h) as f32 / 96.0, koyu: true, canli: true, liste: Vec::new(), kat: Vec::new(), giden: Vec::new(),
            etkin: 0, hedef: 0, fare: None, odak: None, kaydir: 0, ayrinti: None, bilgi: String::new(), ayarlar: false, dil_kay: 0, dil_odak: None,
            is_: None, edit: 0, edit_i: 0, edit_proc: 0, firca: 0, font: [0; 4],
        });
        APP.store(Box::into_raw(a), Ordering::Relaxed); // program boyunca yaşar
        let a = app();
        a.yazi_tipleri();
        a.gorunum();
        a.yukle();
        ShowWindow(h, 5);
        let a = app();
        if profil::esitleme_gerek(&a.liste) { a.baslat(&["--esitle"], c("wait").into(), false); }

        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, 0, 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
