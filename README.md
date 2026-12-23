# UzSTT

Mac uchun oflayn o‘zbekcha nutqni matnga aylantirgich. **Option** tugmasini bosib turing, gapiring, qo‘yib yuboring: matn kursor turgan joyga yoziladi. Internet, hisob va API kalit kerak emas, ovoz Mac’dan chiqmaydi.

Ikki qismi bor, ikkalasi bitta Rust dvigatelida ishlaydi:

- **UzSTT.app** — menyu qatoridagi ilova, istalgan ilovada diktovka qiladi.
- **uzstt** — terminal dasturi: mikrofon, WAV fayl yoki lokal server.

O‘zbekchadan tashqari ingliz, rus va ukrain tillarini ham taniydi.

## Aniqlik

Google FLEURS to‘plamining o‘zbekcha `dev` qismi, 363 yozuv, 70 daqiqa (fayl rejimi):

| | Xato |
|---|---|
| So‘zlar (WER) | 9.8% |
| Harflar (CER) | 2.6% |

Jonli diktovka rejimi shu to‘plamning 90 yozuvida o‘lchandi: 9.1% (fayl rejimi o‘sha 90 tasida 9.6%).

Bu diktor o‘qigan toza nutq. Erkin suhbat, shovqin va shevada xato ko‘proq bo‘ladi, u o‘lchanmagan. O‘zingiz tekshirish uchun: [Aniqlikni o‘lchash](#aniqlikni-olchash).

## O‘rnatish

Hozircha manbadan yig‘iladi. Kerak bo‘ladi:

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

- **Option**’ni bosib turib gapiring, qo‘yib yuborsangiz matn yoziladi. Ekran tepasida jonli matn ko‘rinadi.
- Gapirayotganda boshqa tugma bosilsa, yozish bekor bo‘ladi. Option bilan ishlaydigan odatiy qisqartmalar buzilmaydi.
- Matn bufer orqali kiritiladi, keyin buferdagi eski narsangiz qaytariladi.

Sozlamalarda:

- **Gapirish tili:** o‘zbekcha, inglizcha, ruscha, ukraincha yoki avto. Til tanlansa matn darrov chiqadi, avto rejimda birinchi 1.6 soniyada til aniqlanadi.
- **Alifbo:** eski lotin (sh, ch, o', g') yoki yangi lotin (ş, ç, ö, ğ).
- Matnni kiritish yoki faqat buferga nusxalash, jonli matn, boshlanish tovushi, Mac yonganda ochish.
- **Lokal server:** boshqa ilovalar uchun, pastda yozilgan. Odatda o‘chiq.

## Terminal

```sh
scripts/setup.sh                      # modellar hali yuklanmagan bo‘lsa
cargo build --release

target/release/uzstt uz               # mikrofon, o‘zbekcha
target/release/uzstt                  # til har gapda avtomatik aniqlanadi
target/release/uzstt uz -f yozuv.wav  # WAV fayl
target/release/uzstt uz -f yozuv.wav -t -o matn.txt   # vaqtlari bilan, faylga ham
target/release/uzstt uz | tee matn.txt                # stdout’da faqat yakuniy matn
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

Til tanlangan bo‘lsa, TinyLID bosqichi tashlab ketiladi. Gapirayotganda matn qayta-qayta aniqlashtiriladi, shuning uchun oxirgi so‘zlar o‘zgarib turishi mumkin.

| Papka | Ichida |
|---|---|
| `src/` | Rust dvigateli, terminal dasturi, ilova uchun C API (`capi.rs`) |
| `app/` | macOS ilovasi (Swift, SwiftPM) |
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

`--live` diktovkadagi kabi jonli rejimni, `--show` har bir xatoni ko‘rsatadi.

### Reliz chiqarish

1. Bir marta: `app/build.sh` dan keyin `app/.build/artifacts/sparkle/Sparkle/bin/generate_keys` ni ishga tushiring. Ochiq kalit va GitHub’dagi repo nomini `app/release.conf` ga yozing. Maxfiy kalit Keychain’da qoladi, uni repoga qo‘ymang.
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

- [tinyasr](https://github.com/dkaraush/tinyasr) — tanib olish kutubxonasi va modellar, GPL-3.0-or-later. O‘zbekcha model [kotib.ai](https://kotib.ai) bilan birga o‘qitilgan. Modellar asosan [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (CC BY 3.0) da o‘qitilgan.
- [tinylid](https://github.com/dkaraush/tinylid) — tilni aniqlash.
- [Silero VAD](https://github.com/snakers4/silero-vad) — nutqni jimlikdan ajratish, MIT.
- [Sparkle](https://github.com/sparkle-project/Sparkle) — ilovani yangilash, MIT.
- [FLEURS](https://huggingface.co/datasets/google/fleurs) — sinov nutqi, CC BY 4.0.
