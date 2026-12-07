# Ferron

**Rust ile sıfırdan yazılmış, bellek açısından güvenli, Windows uyumlu sistem yığını.**

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Русский](README.ru.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Polski](README.pl.md) · **Türkçe** · [Tiếng Việt](README.vi.md) · [العربية](README.ar.md)

> Durum: **pre-alpha / RFC aşaması.** Henüz açılmıyor. RFC aşaması tam olarak bunun için var.

**Önce [MANIFESTO.md](MANIFESTO.md) okuyun** — argüman orada. Bu dosya el kitabı.

## Bu nedir

Sıfırdan kurulan bir işletim sistemi yığını:

1. **İlk satırdan itibaren Rust.** `unsafe` kıt bir kaynak olarak ele alınır: sayılabilir, denetlenebilir, CI'da ölçülebilir.
2. **NT ABI konuşur.** PE ikili dosyalarını yükler ve NT sistem çağrılarının bir alt kümesini gerçekler.
3. **Önce çekirdek.** Bellek yönetimi, zamanlayıcı ve nesne modeli, ekranda penceresi olan her şeyden önce gelir.

## Bu ne değildir

| Değildir | Neden |
| --- | --- |
| Windows 11 çatalı veya modu | Windows kapalı kaynak: değiştirilemez, yeniden dağıtılamaz, decompile edilemez. |
| Wine benzeri çeviri katmanı | Linux üstünde bir kabuk değil, çekirdeğin kendisini kuruyoruz. |
| Rust masaüstü taşıyan bir Linux dağıtımı | Sistem çağrısı sınırı, zamanlayıcı ve nesne modeli bize ait. |
| Hafta sonu projesi | On yıl ölçeğinde bir iş. Bunu baştan söylüyoruz. |

## Üç şey, bir değil

| | Ne | Neden var |
| --- | --- | --- |
| 1 | **Çekirdek** — NT ABI, Rust, önce çekirdek | işin kendisi |
| 2 | **Uyumluluk paketi** — NT davranışının çalıştırılabilir şartnameleri | "işletim sistemi yazıyoruz"u bir sayıya çevirir |
| 3 | **Güvenlik defteri** — açık `unsafe` sayımı, CI'da zorunlu | temel iddiayı yanlışlanabilir kılar |

Katılmayı mümkün kılan şey skor tabelası. Aynı paket Ferron, ReactOS, Wine veya gerçek bir Windows sanal makinesi üzerinde koşar ve tek satır yazar:

```
ferron: 47/50 passing (94%), 3 failed, 162 unsupported
```

Yol haritası bir sözdür. O satır kanıttır. Ayrıntı: [docs/conformance.md](docs/conformance.md).

## Yol haritası

| M0 başlangıç | M1 açılış ve bellek | M2 yürütme | M3 nesne modeli | M4 G/Ç ve disk | M5 ABI | M6 kullanıcı alanı | M7 ekosistem |
| --- | --- | --- | --- | --- | --- | --- | --- |
| RFC, CI, şartname | UEFI, sayfalama, heap | zamanlayıcı, eşitleme, IRQL | tutamaçlar, referans sayımı, IPC | IRP, sürücüler, NVMe | PE yükleyici, sistem çağrıları | kernel32, pencereler | GPU, ağ, sürücüler |

Her kilometre taşı **kaydedilebilir bir demo** ile kapanır. Demo yoksa kilometre taşı da yok. Ayrıntı: [ROADMAP.md](ROADMAP.md).

## Nasıl katılınır

- **Bir şartname yazın.** En kolay giriş: belgelenmiş bir NT davranışı seçin, otuz satır yazın. Çekirdek deneyimi gerekmez.
- **Bir RFC yazın.** Bugün en değerli katkı kod değil, argüman.
- **Bir bileşen sahiplenin.** Sahiplik tablosu neredeyse boş, ve boş satırlar darboğaz.
- **Çevirin.** Her dil ana dili konuşan birinin düzeltmesine ihtiyaç duyar.
- **Gerçek donanımda test edin.** M1'den sonra açılış raporları, bizim kendi başımıza üretemeyeceğimiz verilerdir.

İlk PR'dan önce [CONTRIBUTING.md](CONTRIBUTING.md) okuyun. **Clean-room kuralları** bir öneri değildir.

## Hukuk ve clean room

Bu bir clean-room yeniden gerçeklemesidir. Decompile edilmiş ikili dosya, sızmış kaynak kodu veya WRK kodu yok. Açık dokümantasyon serbest, ama PR'da kaynağı belirtin. Commit'ler imzalı olmalı (`git commit -s`).

## Adı nereden geliyor

*ferron* demirci demek; Latince *ferrum*, demir. Ad, demiri değil demiri döveni gösterir.

## Lisans

MIT, bkz. [LICENSE](LICENSE).

---

*Bu çeviri İngilizce aslından geride olabilir. Hata bulursanız PR gönderin.*
