//! Küçük yazılım çizicisi: kenarı yumuşatılmış şekiller, işaretli uzaklık (SDF) yöntemiyle.
//! Koordinatlar 96 DPI'a göredir; ölçek burada uygulanır. Renkler 0xRRGGBB.
use crate::win::*;

pub type N = (f32, f32);
#[derive(Clone, Copy, PartialEq)]
pub struct R { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl R {
    pub fn icinde(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h }
}
pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R { R { x, y, w, h } }

pub fn karistir(a: u32, b: u32, t: f32) -> u32 {
    let k = |s: u32| { let (x, y) = (((a >> s) & 255) as f32, ((b >> s) & 255) as f32); ((x + (y - x) * t + 0.5) as u32) << s };
    k(16) | k(8) | k(0)
}
pub fn bgr(c: u32) -> u32 { (c >> 16) & 0xFF | c & 0xFF00 | (c & 0xFF) << 16 }

/// `ayna`: sağdan sola yazılan dillerde bütün yerleşim ters çevrilir. Yazılar aynalanmasın diye en son çizilir.
pub struct Tuval<'a> { pub px: &'a mut [u32], pub w: i32, pub h: i32, pub dc: isize, pub s: f32, pub ayna: bool, pub yazilar: Vec<(String, isize, R, u32, bool)> }

impl Tuval<'_> {
    /// Fiziksel piksellerde uzaklık işlevine göre boyar.
    fn boya(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, renk: u32, alfa: f32, uzaklik: impl Fn(f32, f32) -> f32) {
        self.boya_renkli(x0, y0, x1, y1, |_, _| renk, alfa, uzaklik);
    }

    fn boya_renkli(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, renk: impl Fn(f32, f32) -> u32, alfa: f32, uzaklik: impl Fn(f32, f32) -> f32) {
        let (a, b) = ((x0 - 1.0).max(0.0) as i32, (y0 - 1.0).max(0.0) as i32);
        let (c, d) = (((x1 + 2.0) as i32).min(self.w), ((y1 + 2.0) as i32).min(self.h));
        for y in b..d {
            for x in a..c {
                let k = (0.5 - uzaklik(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0) * alfa;
                if k > 0.002 {
                    let p = &mut self.px[(y * self.w + x) as usize];
                    let c = renk(x as f32 + 0.5, y as f32 + 0.5);
                    *p = if k > 0.998 { c } else { karistir(*p, c, k) };
                }
            }
        }
    }

    pub fn temizle(&mut self, renk: u32) { self.px.fill(renk); }

    pub fn kutu(&mut self, k: R, kose: f32, renk: u32, alfa: f32) {
        let s = self.s;
        let (x, y, w, h, q) = (k.x * s, k.y * s, k.w * s, k.h * s, kose * s);
        self.boya(x, y, x + w, y + h, renk, alfa, |px, py| yuvarlak(px, py, x, y, w, h, q));
    }

    pub fn cerceve(&mut self, k: R, kose: f32, kalin: f32, renk: u32) {
        let s = self.s;
        let (x, y, w, h, q, t) = (k.x * s, k.y * s, k.w * s, k.h * s, kose * s, (kalin * s).max(1.0) / 2.0);
        self.boya(x, y, x + w, y + h, renk, 1.0, |px, py| (yuvarlak(px, py, x, y, w, h, q) + t).abs() - t);
    }

    pub fn cizgi(&mut self, a: N, b: N, kalin: f32, renk: u32) {
        let s = self.s;
        let (a, b, t) = ((a.0 * s, a.1 * s), (b.0 * s, b.1 * s), kalin * s / 2.0);
        self.boya(a.0.min(b.0) - t, a.1.min(b.1) - t, a.0.max(b.0) + t, a.1.max(b.1) + t, renk, 1.0, |x, y| parca(x, y, a, b).0 - t);
    }

    /// Köşeleri `kose` kadar yuvarlanmış dörtgen (saat yönünde).
    pub fn dortgen(&mut self, n: [N; 4], kose: f32, renk: u32, alfa: f32) { self.dortgen_renkli(n, kose, |_, _| renk, alfa); }

    /// Kare resmi (n x n) yatık duran karenin üstüne serer; `soluk` kadar `zemin` rengine karıştırır.
    pub fn doku(&mut self, m: N, a: f32, b: f32, kose: f32, resim: &[u32], n: usize, zemin: u32, soluk: f32, alfa: f32) {
        let s = self.s;
        let yon = if self.ayna { -1.0 } else { 1.0 }; // resmin kendisi ters dönmesin
        let (cx, cy, a2, b2, son) = (m.0 * s, m.1 * s, (a + kose) * s, (b + kose * 0.5) * s, (n - 1) as f32);
        self.dortgen_renkli([(m.0, m.1 - b), (m.0 + a, m.1), (m.0, m.1 + b), (m.0 - a, m.1)], kose, move |x, y| {
            let (p, q) = ((x - cx) / a2 * yon, (y - cy) / b2);
            let (u, v) = (((p + q + 1.0) / 2.0 * son).clamp(0.0, son), ((q - p + 1.0) / 2.0 * son).clamp(0.0, son));
            let (i, j) = ((u as usize).min(n - 2), (v as usize).min(n - 2));
            let (fu, fv, o) = (u - i as f32, v - j as f32, j * n + i);
            let c = karistir(karistir(resim[o], resim[o + 1], fu), karistir(resim[o + n], resim[o + n + 1], fu), fv);
            karistir(c & 0xFFFFFF, zemin, soluk)
        }, alfa);
    }

    fn dortgen_renkli(&mut self, n: [N; 4], kose: f32, renk: impl Fn(f32, f32) -> u32, alfa: f32) {
        let s = self.s;
        let n = n.map(|p| (p.0 * s, p.1 * s));
        let q = kose * s;
        let (mut a, mut b, mut c, mut d) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in n { a = a.min(p.0); b = b.min(p.1); c = c.max(p.0); d = d.max(p.1); }
        self.boya_renkli(a - q, b - q, c + q, d + q, renk, alfa, |x, y| {
            let (mut u, mut ic) = (f32::MAX, true);
            for i in 0..4 {
                let (uz, yan) = parca(x, y, n[i], n[(i + 1) % 4]);
                u = u.min(uz);
                ic &= yan >= 0.0;
            }
            (if ic { -u } else { u }) - q
        });
    }

    pub fn yazi(&mut self, s: &str, font: isize, k: R, renk: u32, orta: bool) { self.yazilar.push((s.into(), font, k, renk, orta)); }

    /// Şekiller bitince çağrılır: gerekiyorsa aynalar, sonra yazıları çizer.
    pub fn bitir(&mut self) {
        if self.ayna { for satir in self.px.chunks_exact_mut(self.w as usize) { satir.reverse(); } }
        let o = self.s;
        for (s, font, k, renk, orta) in std::mem::take(&mut self.yazilar) {
            let (mut sol, mut sag) = ((k.x * o) as i32, ((k.x + k.w) * o) as i32);
            if self.ayna { (sol, sag) = (self.w - sag, self.w - sol); }
            let mut rc = RECT { l: sol, t: (k.y * o) as i32, r: sag, b: ((k.y + k.h) * o) as i32 };
            let yon = if self.ayna { 0x2_0000 | if orta { 1 } else { 2 } } else { orta as u32 };
            unsafe {
                SelectObject(self.dc, font);
                SetBkMode(self.dc, 1);
                SetTextColor(self.dc, bgr(renk));
                // tek satır, dikey orta, & işaretini yorumlama, sığmazsa üç nokta; yüksek harfler (Hintçe, Tayca) üstten kesilmesin
                DrawTextW(self.dc, w(&s).as_ptr(), -1, &mut rc, 0x20 | 0x4 | 0x800 | 0x8000 | 0x100 | yon);
            }
        }
        unsafe { GdiFlush(); }
    }
}
fn yuvarlak(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, q: f32) -> f32 {
    let (dx, dy) = ((px - x - w / 2.0).abs() - w / 2.0 + q, (py - y - h / 2.0).abs() - h / 2.0 + q);
    dx.max(dy).min(0.0) + (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() - q
}

/// Noktanın doğru parçasına uzaklığı ve hangi yanında kaldığı.
fn parca(x: f32, y: f32, a: N, b: N) -> (f32, f32) {
    let (ex, ey, vx, vy) = (b.0 - a.0, b.1 - a.1, x - a.0, y - a.1);
    let t = ((vx * ex + vy * ey) / (ex * ex + ey * ey).max(1e-6)).clamp(0.0, 1.0);
    (((vx - ex * t).powi(2) + (vy - ey * t).powi(2)).sqrt(), ex * vy - ey * vx)
}
