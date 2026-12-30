<p align="center">
  <img src="docs/cover-tr.png" alt="Katman: her iş için ayrı bir masaüstü" width="100%">
</p>

<p align="center"><a href="README.md">English</a> · <b>Türkçe</b></p>

Katman, Windows'ta birden fazla masaüstün olmasını sağlar. Her birinin kendi dosyaları, simge düzeni ve duvar kağıdı olur.

<p align="center">
  <img src="docs/demo.gif" alt="Masaüstleri arasında geçiş" width="800">
</p>

## Neden yaptım?

Masaüstüm dolmuştu. Görev Görünümü'nden yeni masaüstü açıyordum ama aynı simgeler oraya da geliyordu. Ben sadece boş bir masaüstü istiyordum, eskisi de bir tıkla geri gelsin. Bulamayınca Katman'ı yaptım.

## Kurulum

[Releases](../../releases) sayfasından `Katman.exe` dosyasını indir, kalıcı bir klasöre koy, aç. Bu kadar.

Dosya imzalı olmadığı için Windows ilk açılışta uyarabilir. İçin rahat etmezse kod burada, [kendin derle](#derlemek-istersen).

## Neler yapıyor?

- Bir katmana tıklarsın, o masaüstü açılır. Geri dönünce simgeler bıraktığın yerdedir.
- Dosyayı bir katmanın üstüne sürüklersen oraya taşınır.
- Her masaüstüne ayrı duvar kağıdı seçebilirsin.
- "Video"ya geçince OBS de açılsın dersen, açılır.
- İstersen `Ctrl+Alt+Shift+rakam` ile geçersin.
- 32 dil seçeneği var, Windows'un diliyle başlıyor.

Açıkken 2 MB kadar bellek kullanır.

<table>
  <tr>
    <td width="50%"><img src="docs/desk-tr.png" alt="Bir masaüstünün ayarları"></td>
    <td width="50%"><img src="docs/scripts.png" alt="Katman Arapça, Japonca, Hintçe ve Rusça"></td>
  </tr>
</table>

## Sık sorulanlar

**Dosyalarıma bir şey olur mu?**
Geçiş yaparken hiçbir dosya taşınmaz. Her masaüstü aslında bir klasör; Katman, Windows'a hangisini göstereceğini söyler. Asıl masaüstün de kendi yerinde durur.

**Neden bazı simgeler her masaüstünde var?**
Onlar bilgisayardaki bütün kullanıcıların ortak kısayolları. Windows hepsinde gösteriyor.

**Açık pencerelerim de değişiyor mu?**
Hayır, pencereler ve görev çubuğu aynı kalır.

**Windows 10'da çalışır mı?**
Bilmiyorum, yalnızca Windows 11'de denedim. Denersen haber ver.

**Nasıl silerim?**
Önce ana masaüstüne dön, açtıysan klavye kısayollarını kapat. Saklayacağın dosyaları `%USERPROFILE%\Katman` klasöründen al. Sonra o klasörü, `Katman.exe` dosyasını ve Başlat menüsündeki kısayolu sil.

**Katman açılmıyor, başka bir masaüstünde kaldım.**
Dosyaların duruyor. Kayıt Defteri'nde `HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders` altındaki `Desktop` değerini `%USERPROFILE%\Desktop` yap, oturumu kapatıp aç.

## Çeviride yanlış mı gördün?

Olabilir, çoğunu o dili ana dili gibi bilen biri kontrol etmedi. [`diller`](diller) klasöründeki dosyayı düzeltip gönderirsen sevinirim.

## Derlemek istersen

[Rust](https://rustup.rs) ve Visual Studio C++ derleme araçları yeterli. `derle.cmd` dosyasını çalıştır.

## Lisans

Katman herkese bedava. Evde, okulda, iş yerinde kullanabilir, değiştirebilir, paylaşabilirsin. Tek şey: satamazsın.

Ayrıntısı [LICENSE](LICENSE) dosyasında (MIT + Commons Clause).

Yapımcı: **The.Mefa**
