<p align="center"><img src="docs/logo.png" width="112" alt="Bayon belgisi"></p>

<h1 align="center">Bayon</h1>

<p align="center">Gapiring, matn kursor turgan joyga yoziladi. O‘zbekcha, internetsiz, bepul.</p>

<p align="center">
  <a href="https://github.com/Xazratbek/bayon/releases/latest"><img src="https://img.shields.io/github/v/release/Xazratbek/bayon?label=reliz&color=0f7d78" alt="So‘nggi reliz"></a>
  <a href="https://github.com/Xazratbek/bayon/actions/workflows/ci.yml"><img src="https://github.com/Xazratbek/bayon/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/litsenziya-GPL--3.0-0f7d78" alt="GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://github.com/Xazratbek/bayon/releases/latest/download/Bayon.dmg"><b>Mac uchun yuklash</b></a> ·
  <a href="https://github.com/Xazratbek/bayon/releases/latest/download/Bayon-Setup.exe"><b>Windows uchun yuklash</b></a>
</p>

Tugmani bosib turing (Mac’da **Option**, Windows’da **o‘ng Ctrl**), gapiring, qo‘yib yuboring. Matn istalgan dasturda kursor turgan joyga yoziladi. Hisob va API kalit kerak emas, ovozingiz kompyuterdan chiqmaydi.

- Eski lotin, yangi lotin yoki kirill alifbosi.
- Matn gapirib bo‘lgach, gapirayotganda jonli yoki siz tasdiqlagandan keyin kiritiladi.
- Gap ichidagi inglizcha va ruscha iboralar ham taniladi. To‘liq ingliz, rus va ukrain tillarida ham ishlaydi.
- Ism va atamalar uchun lug‘at.
- Terminal dasturi va boshqa dasturlar uchun lokal server.

| Mac | Windows |
|---|---|
| <img src="docs/mac-sozlamalar.png" width="400" alt="Bayon sozlamalari, Mac"> | <img src="docs/windows-sozlamalar.png" width="320" alt="Bayon sozlamalari, Windows"> |
| <img src="docs/mac-gapirish.png" width="400" alt="Gapirayotganda, Mac"> | <img src="docs/windows-tekshirish.png" width="320" alt="Matnni kiritishdan oldin tekshirish, Windows"> |

## O‘rnatish

### Mac

Apple Silicon (M1 va yangiroq) va macOS 14 yoki yangirog‘i kerak. Terminalga qo‘ying:

```sh
curl -fsSL https://raw.githubusercontent.com/Xazratbek/bayon/main/scripts/install.sh | bash
```

Skript so‘nggi relizni yuklaydi, imzosini tekshiradi va `/Applications` ga qo‘yadi. macOS birinchi ochishda to‘xtatmaydi.

`Bayon.dmg` ni brauzerdan yuklasangiz, macOS birinchi ochishda to‘xtatadi, chunki ilovada Apple Developer ID imzosi yo‘q. Bir marta **Tizim sozlamalari → Maxfiylik va xavfsizlik → Baribir ochish** ni bosing.

Ilova birinchi ochilganda uchta ruxsat so‘raydi:

| Ruxsat | Nima uchun |
|---|---|
| Mikrofon | gapingizni eshitish |
| Kiritishni kuzatish (Input Monitoring) | Option bosilganini bilish |
| Accessibility | matnni kursor turgan joyga kiritish |

Ruxsat berganingizdan keyin ham Option ishlamasa, ilovani yopib qayta oching. Yangi versiyani ilova o‘zi taklif qiladi, ruxsatlar yangilanishdan keyin ham saqlanadi. Faqat 0.2.0 dan yangilanganda macOS ularni yana bir marta so‘raydi.

### Windows

Windows 10 (1809) yoki yangirog‘i, 64 bit. [`Bayon-Setup.exe`](https://github.com/Xazratbek/bayon/releases/latest/download/Bayon-Setup.exe) ni oching. Administrator huquqi kerak emas.

O‘rnatuvchida pullik imzo sertifikati yo‘q, shuning uchun SmartScreen “Windows protected your PC” deb ogohlantirishi mumkin: **More info → Run anyway** ni bosing. Yangi versiya chiqsa, dastur xabar beradi va yuklash sahifasini ochadi.

## Aniqlik

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/aniqlik-dark.svg">
  <img src="docs/aniqlik-light.svg" alt="Ikki modelning xatolari olti xil yozuvda" width="760">
</picture>

Bu yozuvlar sozlashda ishlatilmagan. Raqam past bo‘lsa yaxshi.

| Nutq | Yozuvlar | O‘rnatilgan model | Aniqroq model |
|---|---|---|---|
| Ovoz chiqarib o‘qish | 80 | 10.7% | 7.6% |
| Viloyat shevalari, 14 hududdan qisqa gaplar | 120 | 10.1% | 6.5% |
| Erkin suhbat | 60 | 12.3% | 20.5% |
| Ovozli xabarlar | 120 | 19.6% | 20.4% |
| Kafe shovqini, nutqdan 5 dB past | 60 | 21.3% | 13.6% |
| Gavjum maydon, nutq bilan teng shovqin | 60 | 16.7% | 11.1% |
| O‘zbekcha gap ichida inglizcha yoki ruscha | 40 | 14.9% (0.2 da 39.1%) | ishlatilmaydi |

**Aniqroq model** faqat Mac’da va ixtiyoriy: Sozlamalar → Umumiy bo‘limidan yuklab olinadi, 842 MB. U gap tugagach matnni qaytadan yozadi, bunga taxminan 0.6 soniya ketadi. Jonli matn baribir o‘rnatilgan modeldan chiqadi. Erkin suhbatda u so‘zlarni tashlab ketadi, shuning uchun odatda faqat shovqinli yozuvda ishlaydi. Shevada yoki adabiy tilda diktovka qilsangiz, **Har doim** ni tanlang.

Past ovoz aniqlikni deyarli o‘zgartirmaydi: 45 dB past yozuvda ham xato 10.8% (172 yozuv; odatdagi balandlikda 10.5%).

## Tezlik

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/kutish-dark.svg">
  <img src="docs/kutish-light.svg" alt="Tugma qo‘yib yuborilgandan matngacha o‘tgan vaqt" width="760">
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/tezlik-dark.svg">
  <img src="docs/tezlik-light.svg" alt="Fayl ovozdan necha marta tez o‘giriladi" width="760">
</picture>

| M2 Pro | 0.1 | Hozir |
|---|---|---|
| Yakuniy matn, qisqa jimlikdan keyin qo‘yib yuborilsa | 178 ms | 26 ms |
| Yakuniy matn, gap tugashi bilan qo‘yib yuborilsa | 224 ms | 113 ms |
| Birinchi so‘zlar ekranda | 0.43 s | 0.43 s |
| 12 daqiqalik yozuv | 12 s | 4.5 s |

O‘zingiz tekshirish uchun: [Aniqlikni o‘lchash](#aniqlikni-olchash).

## Foydalanish

Pastdagilar sozlamalarda tanlanadi. Mac’da tugma — Option, Windows’da o‘ng Ctrl (o‘ng Alt yoki F9 ga almashtirsa bo‘ladi). Tugma boshqa tugma bilan birga bosilsa, Bayon aralashmaydi, odatiy qisqartmalar buzilmaydi.

**Gapirish usuli**

| Usul | Qanday |
|---|---|
| Bosib turib | tugmani bosib turib gapirasiz, qo‘yib yuborsangiz tugaydi |
| Bosib qo‘yib | tugmani bir marta bosib qo‘yasiz va gapirasiz, yana bossangiz tugaydi, Esc bekor qiladi |

**Matn qayerga chiqadi**

| Rejim | Nima bo‘ladi |
|---|---|
| Gapirib bo‘lgach | matn kursor turgan joyga birdaniga kiritiladi |
| Jonli | so‘zlar gapirayotganingizda kursor turgan joyga yoziladi va gap davomida to‘g‘rilanib boradi |
| Avval ko‘rsatib | matn ekrandagi katakda chiqadi, uni tuzatishingiz mumkin; ✓ yoki Enter kiritadi, Esc bekor qiladi, yana gapirsangiz davomiga qo‘shiladi |
| Faqat bufer | matn nusxalanadi, ⌘V yoki Ctrl+V bilan o‘zingiz qo‘yasiz |

Jonli rejimda tugma yoki sichqoncha bosilsa yoki boshqa ilovaga o‘tilsa, yozish o‘sha joyda to‘xtaydi va to‘liq matn buferga nusxalanadi.

**Alifbo** (faqat o‘zbekcha matn uchun)

| | Misol |
|---|---|
| Eski lotin | O'zbekiston, shahar, choy, tog' |
| Yangi lotin | Özbekiston, şahar, çoy, toğ |
| Kirill | Ўзбекистон, шаҳар, чой, тоғ |

Kirillda `ц`, `ь` kabi harflar o‘zlashma so‘zlar ro‘yxatidan olinadi: konsert → концерт, oktabr → октябрь, oktabrda → октябрда. Facebook, Windows kabi nomlar va XX kabi rim raqamlari lotinda qoladi.

**Lug‘at**

Sozlamalar → Lug‘at bo‘limiga ism, joy va mahsulot nomlarini har qatorda bittadan yozing. Shunga o‘xshab eshitilgan so‘z siz yozgandek chiqadi, qo‘shimchalari saqlanadi: “Manela shahrida” → “Manila shahrida”. Nomni qo‘shimchasiz yozing. Oddiy so‘zlarni qo‘shmang, ularga o‘xshash so‘zlar almashib ketadi. Atoqli otlar va kam uchraydigan so‘zlarda xato ko‘proq bo‘ladi, shuning uchun tez-tez aytadigan nomlaringizni shu yerga yozib qo‘ying.

**Til**

Gapirish tili o‘zbekcha bo‘lsa ham, gap ichida inglizcha yoki ruscha ibora aytishingiz mumkin, u o‘z tilida yoziladi. Gapirayotganda ko‘rinadigan matnda bunday ibora avval noto‘g‘ri turishi mumkin, yakuniy matnda to‘g‘rilanadi. Bitta-ikkita chet so‘z o‘zbekcha gap ichida o‘zbekcha talaffuzda yozilishi mumkin.

Avto rejimda har gapning tili birinchi 1.6 soniyada aniqlanadi, tanlangan tilda matn darrov chiqadi.

Boshqa sozlamalar: jonli matnni ko‘rsatish, boshlanish tovushi, kompyuter yonganda ochish, boshqa ilovalar uchun lokal server (Mac).

## Terminal

Windows’da dastur `%LOCALAPPDATA%\Programs\Bayon\cli\bayon.exe` da, Mac’da uni manbadan yig‘asiz:

```sh
scripts/setup.sh                      # modellar hali yuklanmagan bo‘lsa
cargo build --release

target/release/bayon uz               # mikrofon, o‘zbekcha
target/release/bayon                  # til har gapda avtomatik aniqlanadi, aralash gaplar ham
target/release/bayon uz -f yozuv.wav  # WAV fayl
target/release/bayon uz -f yozuv.wav -t -o matn.txt   # vaqtlari bilan, faylga ham
target/release/bayon uz | tee matn.txt                # stdout’da faqat yakuniy matn
target/release/bayon uz -a kirill                     # alifbo: eski, yangi yoki kirill
target/release/bayon uz -f yozuv.wav -l ismlar.txt    # o‘z ism va atamalaringiz
```

Barcha sozlamalar: `bayon --help`. WAV bo‘lmagan faylni avval aylantiring:

```sh
afconvert -f WAVE -d LEI16@16000 -c 1 kirish.m4a chiqish.wav
```

## Boshqa dasturlardan ishlatish

`bayon uz --serve 8178` (yoki ilovadagi “lokal server”) OpenAI’ning transkripsiya API’siga mos server ochadi. U faqat `127.0.0.1` da tinglaydi, tarmoqdan ko‘rinmaydi.

```sh
curl -F file=@yozuv.wav http://127.0.0.1:8178/v1/audio/transcriptions
# {"text":"Bir kunda bor-yo'g'i 18 ta medal bo'lgani sababli …"}
```

Fayl WAV bo‘lishi kerak, 50 MB gacha. Parol yo‘q: shu Mac’dagi istalgan dastur so‘rov yubora oladi.

## Maxfiylik

- Ovoz va matn hech qayerga yuborilmaydi va diskka saqlanmaydi (`-o` bilan o‘zingiz so‘ramasangiz).
- Jurnal: Mac’da `~/Library/Logs/Bayon.log`, Windows’da `%APPDATA%\Bayon\bayon.log`. Unda faqat ishga tushish, ruxsatlar va xatolar bor, aytgan gaplaringiz yo‘q.
- Internet uch holatda ishlatiladi: ilova yangi versiyani GitHub’dan so‘raganda, siz aniqroq modelni Hugging Face’dan yuklaganda va manbadan yig‘ganda. Bu so‘rovlarda siz haqingizda ma’lumot yo‘q.

## Qanday ishlaydi

```
mikrofon → Silero VAD (gap qayerda) → TinyLID (qaysi til) → TinyASR (matn) → kursor
```

Tezlik va aniqlik uchun kutubxona ustiga qo‘shilganlar:

- Gapirayotganda butun gap emas, oxirgi 6 soniyasi qayta aniqlanadi. Yakuniy matn baribir butun gapdan olinadi.
- Gapdan keyingi qisqa jimlikdayoq yakuniy matn tayyorlab qo‘yiladi, tugma qo‘yib yuborilganda qayta hisoblanmaydi.
- Uzun yozuv jim joylaridan bir daqiqalik bo‘laklarga bo‘linib, bir vaqtda aniqlanadi.
- Past ovoz avtomatik ko‘tariladi (`src/level.rs`).
- Gap davomida til tekshirib boriladi. Boshqa tildagi qism o‘sha tilni biladigan modelga qayta beriladi (`src/mixed.rs`).

Birinchi ikkitasi tinyasr’ga o‘zgartirish: `patches/tinyasr-live.patch`, uni `scripts/setup.sh` qo‘yadi.

Til tanlangan bo‘lsa, TinyLID bosqichi tashlab ketiladi. Gapirayotganda matn qayta-qayta aniqlashtiriladi, shuning uchun oxirgi so‘zlar o‘zgarib turishi mumkin.

| Papka | Ichida |
|---|---|
| `src/` | Rust dvigateli, terminal dasturi, ilova uchun C API (`capi.rs`) |
| `app/` | macOS ilovasi (Swift, SwiftPM) |
| `windows/` | Windows ilovasi (Rust, Slint) va o‘rnatuvchisi |
| `patches/` | tinyasr’ga o‘zgartirish |
| `scripts/` | yuklash va reliz skriptlari |
| `examples/bench.rs` | aniqlikni o‘lchash |

## Dasturchilar uchun

### Manbadan yig‘ish

Mac’da Xcode 26 va [Rust](https://rustup.rs) 1.88 yoki yangirog‘i kerak:

```sh
git clone https://github.com/Xazratbek/bayon.git
cd bayon
app/build.sh --install                # Mac: /Applications/Bayon.app
scripts/windows.sh                    # Windows (Git Bash, Inno Setup 6): dist/Bayon-Setup.exe
```

Birinchi yig‘ishda `scripts/setup.sh` kutubxonalar (`vendor/`) va modellarni (`models/`) yuklaydi, taxminan 110 MB. O‘zingiz yig‘gan Mac ilovasi vaqtinchalik (ad hoc) imzo oladi va macOS har qayta yig‘ishda ruxsatlarni yana so‘raydi. Buning oldini olish uchun bir marta `scripts/signing.sh create` ni ishga tushiring.

### Tekshirish

```sh
cargo test --release
cargo clippy --release --all-targets
(cd app && swift test -c release)     # avval cargo build --release
app/build.sh                          # dist/Bayon.app
```

### Aniqlikni o‘lchash

```sh
scripts/fleurs.sh                     # 0.2 GB nutq to‘plami, bench/data ga
cargo run --release --example bench -- bench/data/dev.tsv bench/data/dev
```

`--live` diktovkadagi kabi jonli rejimni, `--gain -35` past ovozni, `--noise 20` shovqinni, `--cut` tugma darhol qo‘yib yuborilishini, `--mix` ilovadagi kabi hamma tilni, `--show` har bir xatoni ko‘rsatadi.

### Reliz chiqarish

Relizlar ikkita kalit bilan imzolanadi: sertifikat (macOS ruxsatlarni shunga bog‘laydi) va Sparkle kaliti (o‘rnatilgan ilovalar faqat shu bilan imzolangan yangilanishni qabul qiladi). Ikkalasi repoda emas, sizning Mac’ingizda turadi.

```sh
scripts/signing.sh create             # bir marta: sertifikat yaratish
scripts/signing.sh backup kalit.bak   # ikkala kalit bitta faylda, parol bilan yopilgan
scripts/signing.sh restore kalit.bak  # boshqa Mac’da tiklash
scripts/signing.sh github             # ixtiyoriy: GitHub’ning o‘zida reliz chiqarish uchun
```

Zaxira faylini boshqa joyda (bulut, fleshka), parolini parol menejerida saqlang.

1. `app/Info.plist`, `Cargo.toml` va `windows/Cargo.toml` da versiyani oshiring, `CHANGELOG.md` ga bo‘lim qo‘shing, commit qiling.
2. Push qiling va Actions → Windows tugashini kuting: u `Bayon-Setup.exe` ni yig‘adi va haqiqiy Windows’da sinaydi.
3. `scripts/release.sh --publish` DMG yasaydi, uni `Bayon-Setup.exe` bilan birga GitHub Releases’ga qo‘yadi va `appcast.xml` ni yangilaydi (`brew install create-dmg` kerak). `--publish` siz faqat DMG yasaladi.

Mac’da ogohlantirishsiz ochilishi uchun Apple Developer ID (yiliga $99) kerak: `BAYON_SIGN`, `BAYON_NOTARY`, `scripts/release.sh` boshida yozilgan.

## Cheklovlar

- Mac ilovasi faqat Apple Silicon uchun. Dvigatelning o‘zi Intel Mac’da ham testlardan o‘tgan, terminal dasturini manbadan yig‘ish mumkin.
- Windows ilovasi GitHub’ning Windows Server 2025 kompyuterida sinalgan: o‘rnatish, Notepad’ga yozish, hamma rejim. Haqiqiy mikrofonda va boshqa dasturlarda hali sinalmagan. Administrator huquqi bilan ochilgan oynalarga yoza olmaydi.
- Kuchli shovqinda xato ko‘p, aniqroq model hozircha faqat Mac’da.
- Sonlar ba’zan raqam, ba’zan so‘z bilan yoziladi.

## Litsenziya va minnatdorchilik

GPL-3.0-or-later, matni [LICENSE](LICENSE) faylida.

- [tinyasr](https://github.com/dkaraush/tinyasr) — nutqni va tilni (TinyLID) aniqlash kutubxonasi va modellari, GPL-3.0-or-later. Bu Telegram’ning ochiq loyihasi ([Hugging Face’da](https://huggingface.co/TelegramMessenger/TinyASR)); modellar shu ochiq repodan yuklanadi, Telegram ilovasining ichidan olingan fayl yo‘q. O‘zbekcha model [kotib.ai](https://kotib.ai) bilan birga o‘qitilgan. Modellar asosan [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (CC BY 3.0) da o‘qitilgan.
- [GigaAM-Multilingual-v2](https://huggingface.co/ai-sage/GigaAM-Multilingual-v2) — ixtiyoriy aniqroq model, MIT; Core ML varianti: [smkrv](https://huggingface.co/smkrv/gigaam-multilingual-v2-e2e-rnnt-int8-coreml).
- [lotin-kirill](https://github.com/diyorbek/lotin-kirill) — kirillda alohida yoziladigan so‘zlar ro‘yxatining asosi, MIT.
- [Silero VAD](https://github.com/snakers4/silero-vad) — nutqni jimlikdan ajratish, MIT.
- [Sparkle](https://github.com/sparkle-project/Sparkle) — ilovani yangilash, MIT.
- [Slint](https://slint.dev) — Windows ilovasining oynalari, GPL-3.0.
- Sinov nutqi, dasturga kirmaydi: [FLEURS](https://huggingface.co/datasets/google/fleurs) (CC BY 4.0), [erkin suhbat](https://huggingface.co/datasets/rustam1221/uzbek-asr-benchmark-spontaneous), [ovozli xabarlar](https://huggingface.co/datasets/OvozifyLabs/asr_evaluate_set) (Apache 2.0), [shevalar](https://huggingface.co/datasets/IbratDO/uzbekvoice-500-each-accent), shovqin: [DEMAND](https://zenodo.org/records/1227121).
