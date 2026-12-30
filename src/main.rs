//! Katman: masaüstü profilleri arasında geçiş.
//!
//! (parametresiz)    paneli açar
//! --ana             ana masaüstüne döner
//! --gec AD          o profile geçer
//! --durum DOSYA     etkin klasörü ve simge yerlerini dosyaya yazar (hiçbir şeyi değiştirmez)
//! --duvar AD RESIM  profilin duvar kağıdını belirler (ana masaüstü için AD yerine *)
//!
//! --dinle / --dur   klavye kısayolu dinleyicisini başlatır / durdurur
//!
//! Panelin kullandığı iç komutlar: --yerlestir, --sil, --esitle, --duvar-sec, --duvar-birak,
//! --program-sec, --tasi, --kopyala. Sona eklenen --sessiz hata penceresini kapatır.
#![windows_subsystem = "windows"]

mod cizim;
mod dil;
mod dinle;
mod kabuk;
mod panel;
mod perde;
mod profil;
mod win;

use profil::{Hata, Profil};

fn komut(a: &[&str]) -> Result<(), Hata> {
    kabuk::baslat();
    let ad = a.get(1).copied();
    let bul = |ad: Option<&str>| -> Result<Profil, Hata> {
        profil::liste().into_iter().find(|p| if p.ana { ad == Some("*") } else { Some(&*p.ad) == ad }).ok_or(Hata::Bulunamadi)
    };
    match a[0] {
        "--ana" => profil::gec(&bul(Some("*"))?),
        "--gec" => profil::gec(&bul(ad)?),
        "--sil" => { profil::sil(&bul(ad)?)?; let _ = profil::esitle(None); Ok(()) }
        "--yerlestir" => profil::yeniden_yerlestir(),
        "--esitle" => profil::esitle(ad),
        "--duvar-sec" => profil::duvar_sec(&bul(ad)?),
        "--duvar-birak" => profil::duvar_birak(&bul(ad)?),
        "--duvar" => profil::duvar_ver(&bul(ad)?, a.get(2).ok_or(Hata::ResimAcilamadi)?),
        "--program-sec" => profil::program_sec(&bul(ad)?),
        "--tasi" => profil::tasi(&bul(ad)?),
        "--kopyala" => profil::kopyala(&bul(ad)?),
        "--durum" => {
            let mut l: Vec<String> = kabuk::simgeleri_oku().map_err(|_| Hata::YerKaydedilemedi)?
                .iter().map(|(a, n)| format!("{a}\t{}\t{}\r\n", n.x, n.y)).collect();
            l.sort();
            std::fs::write(ad.ok_or(Hata::Bulunamadi)?, format!("\u{feff}etkin\t{}\r\n{}", profil::etkin().display(), l.concat()))
                .map_err(|_| Hata::Bulunamadi)
        }
        _ => Err(Hata::Bulunamadi),
    }
}

fn main() {
    let hepsi: Vec<String> = std::env::args().skip(1).collect();
    let sessiz = hepsi.last().is_some_and(|s| s == "--sessiz");
    let a: Vec<&str> = hepsi.iter().map(String::as_str).filter(|s| *s != "--sessiz").collect();
    dil::ayarla(profil::dil_secimi().as_deref());
    if profil::hazirla().is_err() {
        win::mesaj(0, dil::m("err_general"), 0x10);
        std::process::exit(1);
    }
    match a.first() {
        None => return panel::calistir(),
        Some(&"--dinle") => return dinle::calistir(),
        Some(&"--dur") => return dinle::durdur(),
        _ => {}
    }
    let s = komut(&a);
    panel::haber_ver();
    if let Err(h) = s {
        if !sessiz && !matches!(h, Hata::Vazgecildi) { win::mesaj(0, profil::hata_yazisi(h as i32), 0x30); }
        std::process::exit(h as i32);
    }
}
