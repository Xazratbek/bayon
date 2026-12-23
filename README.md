# UzSTT

Mac uchun oflayn o‘zbekcha nutqni matnga aylantirgich. **Option** tugmasini bosib turing, gapiring, qo‘yib yuboring: matn kursor turgan joyga yoziladi. Eski lotin, yangi lotin yoki kirill alifbosida, xohlasangiz gapirayotganingizda jonli. Internet, hisob va API kalit kerak emas, ovoz Mac’dan chiqmaydi.

Ikki qismi bor, ikkalasi bitta Rust dvigatelida ishlaydi:

- **UzSTT.app** — menyu qatoridagi ilova, istalgan ilovada diktovka qiladi.
- **uzstt** — terminal dasturi: mikrofon, WAV fayl yoki lokal server.

O‘zbekchadan tashqari ingliz, rus va ukrain tillarini ham taniydi.

## Aniqlik va tezlik

So‘z xatosi (WER), Google FLEURS to‘plamining o‘zbekcha `test` qismi. Sozlashda bu yozuvlar ishlatilmagan.

| Nutq | Yozuvlar | 0.1 | 0.2 |
|---|---|---|---|
| Fayl, odatdagi balandlik | 172 | 10.6% | 10.5% |
| Fayl, 35 dB past ovoz | 172 | 17.7% | 10.8% |
| Fayl, 45 dB past ovoz | 172 | 47.5% | 10.8% |
| Jonli diktovka | 61 | 10.0% | 9.9% |

Harflar bo‘yicha xato (CER) odatdagi balandlikda 2.9%.

Tezlik, M2 Pro’da, `dev` qismidagi yozuvlarda:

| | 0.1 | 0.2 |
|---|---|---|
| Yakuniy matn, qisqa jimlikdan keyin qo‘yib yuborilsa | 238 ms | 15 ms |
| Yakuniy matn, gap tugashi bilan qo‘yib yuborilsa | 220 ms | 130 ms |
| 12 daqiqalik yozuv | 12 s | 3.5 s |

Bu diktor o‘qigan toza nutq. Erkin suhbat va sheva o‘lchanmagan, ularda xato ko‘proq bo‘ladi. Shovqin ham xatoni oshiradi: shovqin nutqdan 10 dB past bo‘lsa, 17%. O‘zingiz tekshirish uchun: [Aniqlikni o‘lchash](#aniqlikni-olchash).

## O‘rnatish

### Tayyor ilova

1. [Releases](https://github.com/Xazratbek/uzbek-stt/releases/latest) sahifasidan `UzSTT.dmg` ni yuklang, oching va UzSTT’ni Applications papkasiga torting.
2. Ilovada Apple Developer ID imzosi yo‘q, shuning uchun macOS birinchi ochishda to‘xtatadi. **Tizim sozlamalari → Maxfiylik va xavfsizlik → Baribir ochish** ni bosing.
3. Ilova so‘ragan ruxsatlarni bering (pastda).

Apple Silicon Mac va macOS 14 yoki yangirog‘i kerak. Yangi versiya chiqsa, ilova o‘zi taklif qiladi. Yangilangandan keyin macOS ruxsatlarni qayta so‘rashi mumkin.

### Manbadan yig‘ish

Kerak bo‘ladi:

- Apple Silicon Mac, macOS 14 yoki yangiroq
- Xcode 26 yoki yangiroq
- [Rust](https://rustup.rs) 1.88 yoki yangiroq

```sh
git clone https://github.com/Xazratbek/uzbek-stt.git
cd uzbek-stt
app/build.sh --install
```

Birinchi yig‘ishda `scripts/setup.sh` o‘zi ishga tushadi: kutubxonalar (`vendor/`) va modellarni (`models/`) GitHub’dan yuklaydi, taxminan 110 MB. Keyin ilova yig‘iladi, `/Applications/UzSTT.app` ga qo‘yiladi va ochiladi. `--install` siz ilova faqat `dist/` da paydo bo‘ladi.

### Ruxsatlar

Ilova birinchi ochilganda **Sozlamalar → Ruxsatlar** oynasi chiqadi:

| Ruxsat | Nima uchun |
|---|---|
| Mikrofon | gapingizni eshitish |
| Kiritishni kuzatish (Input Monitoring) | Option bosilganini bilish |
| Accessibility | matnni kursor turgan joyga kiritish |

Ruxsat berganingizdan keyin ham Option ishlamasa, ilovani yopib qayta oching.

O‘zingiz yig‘gan ilova vaqtinchalik (ad hoc) imzo oladi, shuning uchun har qayta yig‘ishda macOS ruxsatlarni yana so‘raydi. Buning oldini olish uchun o‘z imzo sertifikatingizni bering: `UZSTT_SIGN="Sertifikat nomi" app/build.sh --install`.

## Ilovadan foydalanish

Option bilan ishlaydigan odatiy qisqartmalar buzilmaydi: Option boshqa tugma bilan bosilsa, ilova aralashmaydi. Quyidagilar sozlamalarda ham, menyu qatoridagi belgida ham tanlanadi.

**Gapirish usuli**

| Usul | Qanday |
|---|---|
| Bosib turib | Option’ni bosib turib gapirasiz, qo‘yib yuborsangiz tugaydi |
| Bosib qo‘yib | Option’ni bir marta bosib qo‘yasiz va gapirasiz, yana bossangiz tugaydi, Esc bekor qiladi |

**Matn qayerga chiqadi**

| Rejim | Nima bo‘ladi |
|---|---|
| Gapirib bo‘lgach | matn kursor turgan joyga birdaniga kiritiladi |
| Jonli | so‘zlar gapirayotganingizda kursor turgan joyga yoziladi va gap davomida to‘g‘rilanib boradi |
| Avval ko‘rsatib | matn ekrandagi katakda chiqadi, uni tuzatishingiz mumkin; ✓ yoki Enter kiritadi, Esc bekor qiladi, yana gapirsangiz davomiga qo‘shiladi |
| Faqat bufer | matn nusxalanadi, ⌘V bilan o‘zingiz qo‘yasiz |

Jonli rejimda tugma yoki sichqoncha bosilsa yoki boshqa ilovaga o‘tilsa, yozish o‘sha joyda to‘xtaydi va to‘liq matn buferga nusxalanadi.

**Alifbo** (faqat o‘zbekcha matn uchun)

| | Misol |
|---|---|
| Eski lotin | O'zbekiston, shahar, choy, tog' |
| Yangi lotin | Özbekiston, şahar, çoy, toğ |
| Kirill | Ўзбекистон, шаҳар, чой, тоғ |

Kirillda `ц`, `ь` kabi harflar o‘zlashma so‘zlar ro‘yxatidan olinadi: konsert → концерт, oktabr → октябрь, oktabrda → октябрда. Facebook, Windows kabi nomlar va XX kabi rim raqamlari lotinda qoladi.

**Lug‘at**

Sozlamalar → Lug‘at bo‘limiga ism, joy va mahsulot nomlarini har qatorda bittadan yozing. Shunga o‘xshab eshitilgan so‘z siz yozgandek chiqadi, qo‘shimchalari saqlanadi: “Manela shahrida” → “Manila shahrida”. Nomni qo‘shimchasiz yozing. Oddiy so‘zlarni qo‘shmang, ularga o‘xshash so‘zlar almashib ketadi.

Boshqa sozlamalar: gapirish tili (tanlansa matn darrov chiqadi, avto rejimda birinchi 1.6 soniyada til aniqlanadi), jonli matnni ko‘rsatish, boshlanish tovushi, Mac yonganda ochish, boshqa ilovalar uchun lokal server.

## Terminal

```sh
scripts/setup.sh                      # modellar hali yuklanmagan bo‘lsa
cargo build --release

target/release/uzstt uz               # mikrofon, o‘zbekcha
target/release/uzstt                  # til har gapda avtomatik aniqlanadi
target/release/uzstt uz -f yozuv.wav  # WAV fayl
target/release/uzstt uz -f yozuv.wav -t -o matn.txt   # vaqtlari bilan, faylga ham
target/release/uzstt uz | tee matn.txt                # stdout’da faqat yakuniy matn
target/release/uzstt uz -a kirill                     # alifbo: eski, yangi yoki kirill
target/release/uzstt uz -f yozuv.wav -l ismlar.txt    # o‘z ism va atamalaringiz
```

Barcha sozlamalar: `uzstt --help`. WAV bo‘lmagan faylni avval aylantiring:

```sh
afconvert -f WAVE -d LEI16@16000 -c 1 kirish.m4a chiqish.wav
```

## Boshqa dasturlardan ishlatish

`uzstt uz --serve 8178` (yoki ilovadagi “lokal server”) OpenAI’ning transkripsiya API’siga mos server ochadi. U faqat `127.0.0.1` da tinglaydi, tarmoqdan ko‘rinmaydi.

```sh
curl -F file=@yozuv.wav http://127.0.0.1:8178/v1/audio/transcriptions
# {"text":"Bir kunda bor-yo'g'i 18 ta medal bo'lgani sababli …"}
```

Fayl WAV bo‘lishi kerak, 50 MB gacha. Parol yo‘q: shu Mac’dagi istalgan dastur so‘rov yubora oladi.

## Maxfiylik

- Ovoz va matn hech qayerga yuborilmaydi va diskka saqlanmaydi (`-o` bilan o‘zingiz so‘ramasangiz).
- Jurnal: `~/Library/Logs/UzSTT.log`. Unda faqat ishga tushish, ruxsatlar va xatolar bor, aytgan gaplaringiz yo‘q.
- Internet faqat `scripts/setup.sh` uchun kerak. Tayyor relizda yangilanish tekshiruvi yoqilgan bo‘lsa, u GitHub’dan versiyani so‘raydi.

## Qanday ishlaydi

```
mikrofon → Silero VAD (gap qayerda) → TinyLID (qaysi til) → TinyASR (matn) → kursor
```

Tezlik va aniqlik uchun kutubxona ustiga qo‘shilganlar:

- Gapirayotganda butun gap emas, oxirgi 6 soniyasi qayta aniqlanadi. Yakuniy matn baribir butun gapdan olinadi.
- Gapdan keyingi qisqa jimlikdayoq yakuniy matn tayyorlab qo‘yiladi, tugma qo‘yib yuborilganda qayta hisoblanmaydi.
- Uzun yozuv jim joylaridan bir daqiqalik bo‘laklarga bo‘linib, bir vaqtda aniqlanadi.
- Past ovoz avtomatik ko‘tariladi (`src/level.rs`).

Birinchi ikkitasi tinyasr’ga o‘zgartirish: `patches/tinyasr-live.patch`, uni `scripts/setup.sh` qo‘yadi.

Til tanlangan bo‘lsa, TinyLID bosqichi tashlab ketiladi. Gapirayotganda matn qayta-qayta aniqlashtiriladi, shuning uchun oxirgi so‘zlar o‘zgarib turishi mumkin.

| Papka | Ichida |
|---|---|
| `src/` | Rust dvigateli, terminal dasturi, ilova uchun C API (`capi.rs`) |
| `app/` | macOS ilovasi (Swift, SwiftPM) |
| `patches/` | tinyasr’ga o‘zgartirish |
| `scripts/` | yuklash va reliz skriptlari |
| `examples/bench.rs` | aniqlikni o‘lchash |

## Dasturchilar uchun

```sh
cargo test --release
cargo clippy --release --all-targets
(cd app && swift test -c release)     # avval cargo build --release
app/build.sh                          # dist/UzSTT.app
```

### Aniqlikni o‘lchash

```sh
scripts/fleurs.sh                     # 0.2 GB nutq to‘plami, bench/data ga
cargo run --release --example bench -- bench/data/dev.tsv bench/data/dev
```

`--live` diktovkadagi kabi jonli rejimni, `--gain -35` past ovozni, `--noise 20` shovqinni, `--cut` tugma darhol qo‘yib yuborilishini, `--show` har bir xatoni ko‘rsatadi.

### Reliz chiqarish

1. O‘z nusxangiz uchun bir marta: `app/build.sh` dan keyin `app/.build/artifacts/sparkle/Sparkle/bin/generate_keys` ni ishga tushiring. Ochiq kalit va GitHub’dagi repo nomini `app/release.conf` ga yozing. Maxfiy kalit Keychain’da qoladi, uni repoga qo‘ymang.
2. `app/Info.plist` da `CFBundleShortVersionString` va `CFBundleVersion` ni oshiring, commit qiling.
3. `scripts/release.sh` faqat DMG yasaydi (`brew install create-dmg` kerak). `scripts/release.sh --publish yangiliklar.md` uni GitHub Releases’ga qo‘yadi va `appcast.xml` ni yangilaydi: o‘rnatilgan ilovalar yangi versiyani shundan biladi.

Boshqa Mac’larda ogohlantirishsiz ochilishi uchun Apple Developer ID imzosi va notarizatsiya kerak (`UZSTT_SIGN`, `UZSTT_NOTARY`, skript boshida yozilgan). Ularsiz foydalanuvchi ilovani birinchi marta **Tizim sozlamalari → Maxfiylik va xavfsizlik → Baribir ochish** orqali ochadi.

## Cheklovlar

- Faqat Apple Silicon’da sinalgan.
- Bir gap ichida til almashsa, bitta til tanlanadi.
- Sonlar ba’zan raqam, ba’zan so‘z bilan yoziladi.
- Atoqli otlar va kam uchraydigan so‘zlarda xato ko‘proq.

## Litsenziya va minnatdorchilik

GPL-3.0-or-later, matni [LICENSE](LICENSE) faylida.

- [tinyasr](https://github.com/dkaraush/tinyasr) — nutqni va tilni (TinyLID) aniqlash kutubxonasi va modellari, GPL-3.0-or-later. Bu Telegram’ning ochiq loyihasi ([Hugging Face’da](https://huggingface.co/TelegramMessenger/TinyASR)); modellar shu ochiq repodan yuklanadi, Telegram ilovasining ichidan olingan fayl yo‘q. O‘zbekcha model [kotib.ai](https://kotib.ai) bilan birga o‘qitilgan. Modellar asosan [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (CC BY 3.0) da o‘qitilgan.
- [lotin-kirill](https://github.com/diyorbek/lotin-kirill) — kirillda alohida yoziladigan so‘zlar ro‘yxatining asosi, MIT.
- [Silero VAD](https://github.com/snakers4/silero-vad) — nutqni jimlikdan ajratish, MIT.
- [Sparkle](https://github.com/sparkle-project/Sparkle) — ilovani yangilash, MIT.
- [FLEURS](https://huggingface.co/datasets/google/fleurs) — sinov nutqi, CC BY 4.0.
