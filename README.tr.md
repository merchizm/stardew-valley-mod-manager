# Stardew Valley Mod Yöneticisi

Tauri ve TypeScript ile geliştirilmiş, pixel-art stilinde modern bir Stardew Valley mod yönetim uygulaması.

[🇺🇸 English README](README.md)

## ✨ Özellikler

- **🎮 Oyun Entegrasyonu**: Steam Stardew Valley kurulumunu otomatik algılar veya manuel klasör seçimine izin verir
- **📦 Mod Yönetimi**: Modları tara, etkinleştir, devre dışı bırak ve güvenli şekilde sil (geçici çöp klasöründen kurtarılabilir)
- **👤 Profil & Modpack Sistemi**: Farklı mod paketleri için profiller oluştur, düzenle, kopyala ve tek tıkla geçiş yap
- **🔍 SMAPI & Vanilla Başlatma**: Ana panelden oyunu aktif modlarla SMAPI üzerinden veya modsuz (Vanilla) başlat
- **🎨 Çoklu Tema**: 4 pixel-art teması arasından seç (Varsayılan, Barbie, Karanlık, Minecraft)
- **🌍 Çok Dilli**: Yeniden başlatma gerektirmeden anında Türkçe ve İngilizce geçişi
- **⚡ Hızlı ve Güvenli**: Düşük kaynak kullanımı ve güvenlik için Tauri v2 ve Rust backend
- **🖥️ Platformlar Arası**: Windows, macOS ve Linux desteği

## 🚀 Kurulum

### Gereksinimler

- Steam üzerinden yüklenmiş **Stardew Valley**
- **SMAPI** (modlar için gerekli) - [Resmi siteden indir](https://smapi.io/)

### İndirme

1. [Sürümler](../../releases) sayfasına git
2. İşletim sisteminiz için kurulum dosyasını indirin:
   - **Windows**: `stardew-valley-mod-manager_x.x.x_x64-setup.exe`
   - **macOS**: `stardew-valley-mod-manager_x.x.x_x64.dmg`
   - **Linux**: `stardew-valley-mod-manager_x.x.x_amd64.AppImage`
3. Uygulamayı kurun ve çalıştırın

## 📖 Nasıl Kullanılır

### İlk Başlatma

1. **Oyun Algılama**: Uygulama Stardew Valley kurulumunuzu otomatik algılar (farklı bir dizindeyse **Ayarlar → Gözat** üzerinden elle seçip kaydedebilirsiniz)
2. **SMAPI Kontrolü**: SMAPI'nin kurulu ve düzgün yapılandırılmış olup olmadığını kontrol eder
3. **Mod & Profil Senkronizasyonu**: `Mods/` ve `DeactivatedMods/` klasörlerindeki modları otomatik tarar ve aktif profilinizle eşler

### Mod Yönetimi

#### 📥 Mod Kurulumu

1. [Nexus Mods](https://www.nexusmods.com/stardewvalley)'dan mod dosyalarını (`.zip` veya klasörler) indirin
2. Mod klasörlerini `Stardew Valley/Mods/` dizinine çıkarın
3. Yeni modları taramak için uygulamada **Yenile** butonuna tıklayın
4. Geçerli modlar **Etkin Modlar** bölümünde görünecek

#### ✅ Modları Etkinleştirme/Devre Dışı Bırakma

- **Etkin Modlar**: `Mods/` klasöründe bulunur - oyunda çalışırlar
- **Devre Dışı Modlar**: `DeactivatedMods/` klasöründe bulunur - devre dışıdırlar
- Modları durumlar arasında taşımak için **Devre Dışı Bırak** veya **Etkinleştir** butonlarına tıklayın
- Değişiklikler oyunu bir sonraki başlatışınızda etkili olur

#### 🗑️ Mod Silme

- Herhangi bir modda **Sil** butonuna tıklayın
- Modlar geçici bir klasöre taşınır (kurtarılabilir)
- Açılır penceredeki silme işlemini onaylayın

#### 📋 Mod Detayları

- Mod bilgilerini görüntülemek için **Detaylar** butonuna tıklayın
- Sürüm, yazar, açıklama ve dosya detaylarını görün
- Bağımlılıkları ve değişiklikleri görüntüleyin (mevcut olduğunda)

### Navigasyon

#### 🏠 Ana Sayfa
- Mod kurulumunuza genel bakış
- SMAPI durum göstergesi
- Hızlı istatistikler (mod sayısı, çakışmalar)
- Hızlı başlatma butonları

#### 📦 Modlar
- Kapsamlı mod yönetim arayüzü (`Aktif`, `Deaktif` ve `Hatalı` mod kategorileri)
- Modları duruma göre filtrele: Tümü, Etkin, Devre Dışı, Çakışmalı
- Hatalara dayanıklı `manifest.json` okuyucu (BOM, yorum satırları ve fazladan virgülleri otomatik onarır)

#### 👤 Profiller
- Farklı modpack kurguları için birden fazla profil oluşturun (ör. *Co-op*, *Genişleme Paketi*, *Estetik*)
- **Aktif Yap**: Seçilen profilin modlarını otomatik olarak `Mods/` klasörüne taşır, diğer modları `DeactivatedMods/` klasörüne kaldırır
- **Düzenle, Kopyala & Sil**: Profil adını, açıklamasını ve profile dahil olan modları düzenleyin veya mevcut bir profili çoğaltın
- Kalıcı profil kaydı ve **Modlar** sekmesindeki değişikliklerle otomatik senkronizasyon

#### ⚠️ Çakışmalar
- Çakışma genel görünümü *(otomatik çakışma tespiti geliştirme aşamasındadır)*

#### ⚙️ Ayarlar
- Dili anında değiştir (Türkçe/İngilizce)
- 4 farklı pixel-art teması arasında geçiş yap
- Özel oyun kurulum dizinini seç ve kaydet (**Gözat**)

#### ℹ️ Hakkında
- Proje özeti, teknoloji yığını, geliştirici bilgileri ve lisans detayları

### Oyun Başlatma

- **Oyunu Başlat**: Aktif profilinizdeki modlarla oyunu SMAPI üzerinden başlatır
- **Vanilla Başlat**: Modlar ve SMAPI olmadan doğrudan temel oyunu başlatır
- **Mod Klasörünü Aç**: `Mods` dizinine hızlı erişim sağlar

## 🎨 Temalar

4 güzel pixel-art teması arasından seçin:

- **🌿 Varsayılan**: Klasik Stardew Valley yeşil teması
- **💖 Barbie**: Pembe ve mor renk şeması
- **🌙 Karanlık**: Gece oyunları için modern karanlık tema
- **🟫 Minecraft**: Minecraft'tan esinlenen toprak tonları

## 🌍 Dil Desteği

- **İngilizce** (EN)
- **Türkçe** (TR)

Dil Ayarlar'dan değiştirilebilir. Arayüz yeniden başlatma olmadan anında güncellenir.

## 🛠️ Geliştiriciler İçin

### Kaynak Koddan Derleme

```bash
# Gereksinimler
# - Node.js 18+
# - Rust (stable araç zinciri)
# - Platform C++ derleme araçları (ör. Windows için MSVC Build Tools)

# Depoyu klonla
git clone https://github.com/merchizm/stardew-valley-mod-manager
cd stardew-valley-mod-manager

# Bağımlılıkları yükle
npm install

# Geliştirme modu
npm run tauri:dev

# Üretim için derle
npm run tauri:build
```

### Teknoloji Yığını

- **Frontend**: TypeScript, Vite, HTML5, CSS3
- **Backend**: Rust, Tauri v2
- **UI**: Özel pixel-art CSS tema sistemi
- **İkonlar**: Özel pixel-art ikon seti

## 🚧 Bilinen Sorunlar ve Yol Haritası

### Geliştirme Aşamasında
- **⚠️ Çakışma Tespiti**: Otomatik mod uyumluluk ve dosya çakışması analizi

### Gelecek Planları
- **📤 Profil İçe / Dışa Aktarma**: Arkadaşlarla modpack profil listesi (`.json`) paylaşımı
- **🔄 Otomatik Güncellemeler**: Nexus Mods üzerinden otomatik mod güncelleme kontrolü
- **🔗 Mod Mağazası Entegrasyonu**: Uygulamadan doğrudan modlara göz at ve yükle

## 📋 Sistem Gereksinimleri

- **İS**: Windows 10+, macOS 10.15+, veya Linux (Ubuntu 18.04+)
- **Bellek**: Minimum 4GB RAM, 8GB önerilen
- **Depolama**: Uygulama için 100MB + mod depolama alanı
- **Stardew Valley**: Steam sürümü önerilen

## 🆘 Destek

### Yardım Alma

1. **Belgeleri Kontrol Et**: Bu README'yi ve uygulama içi yardımı inceleyin
2. **Sorunları Ara**: [Mevcut sorunlara](../../issues) göz atın
3. **Sorun Oluştur**: Hataları bildir veya özellik talep et
4. **Topluluk**: [Tartışmalarda](../../discussions) konuşmalara katılın

### Hata Bildirme

Sorunları bildirirken lütfen şunları dahil edin:
- İşletim sisteminiz
- Uygulama sürümü
- Sorunu yeniden üretme adımları
- Varsa ekran görüntüleri
- Hata mesajları (konsol loglarını kontrol edin)

## 📜 Lisans

Bu proje MIT Lisansı altında lisanslanmıştır - ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.

## 🙏 Teşekkürler

- **Stardew Valley**: ConcernedApe
- **SMAPI**: Pathoschild ve katkıda bulunanlar
- **İkonlar**: Özel pixel-art tasarımları
- **Topluluk**: Mod yazarları ve test ediciler

## 🔗 Bağlantılar

- **Stardew Valley**: [Resmi Website](https://stardewvalley.net/)
- **SMAPI**: [Resmi Website](https://smapi.io/)
- **Nexus Mods**: [Stardew Valley Modları](https://www.nexusmods.com/stardewvalley)
- **Discord**: [Stardew Valley Topluluğu](https://discord.gg/stardewvalley)

---

Stardew Valley topluluğu için ❤️ ile yapıldı