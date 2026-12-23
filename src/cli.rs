//! Command line arguments.

use std::path::PathBuf;

use uzstt::alphabet::Alphabet;

use crate::engine::{LANGS, known};

pub const HELP: &str = "uzstt — oflayn nutqni matnga aylantirish (uz, en, ru, uk)

Ishlatish: uzstt [TIL] [sozlamalar]

  TIL                 uz | en | ru | uk (berilmasa avtomatik aniqlanadi)
  -f, --file WAV      mikrofon o‘rniga WAV fayl
  -o, --output FAYL   yakuniy matnni faylga ham qo‘shib yozish
  -t, --timestamps    har qator oldida vaqt
  -a, --alifbo NOM    eski (sh ch o' g', odatda) | yangi (ş ç ö ğ) | kirill (ш ч ў ғ)
  -l, --lugat FAYL    o‘z ism va atamalaringiz, har qatorda bittadan
  -d, --device NOM    mikrofon (nomining bir qismi)
      --list-devices  mikrofonlar ro‘yxati
  -m, --models PAPKA  model fayllari (yoki UZSTT_MODELS)
      --serve PORT    127.0.0.1:PORT da OpenAI-mos server (POST /v1/audio/transcriptions)
  -h, --help          yordam

Yakuniy matn stdout’ga, qolgan xabarlar stderr’ga chiqadi.";

#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub lang: Option<&'static str>,
    pub file: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub device: Option<String>,
    pub models: Option<PathBuf>,
    pub timestamps: bool,
    pub alphabet: Alphabet,
    pub dictionary: Option<PathBuf>,
    pub serve: Option<u16>,
    pub list_devices: bool,
    pub help: bool,
}

pub fn parse(argv: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut args = Args::default();
    let mut argv = argv.into_iter();
    while let Some(a) = argv.next() {
        let mut value = || argv.next().ok_or_else(|| format!("{a} uchun qiymat kerak"));
        match a.as_str() {
            "-f" | "--file" => args.file = Some(value()?.into()),
            "-o" | "--output" => args.output = Some(value()?.into()),
            "-d" | "--device" => args.device = Some(value()?),
            "-m" | "--models" => args.models = Some(value()?.into()),
            "-t" | "--timestamps" => args.timestamps = true,
            "-a" | "--alifbo" => {
                args.alphabet = Alphabet::named(&value()?.to_lowercase())
                    .ok_or("--alifbo: eski | yangi | kirill")?
            }
            // the switch of version 0.1
            "-y" | "--yangi" => args.alphabet = Alphabet::New,
            "-l" | "--lugat" => args.dictionary = Some(value()?.into()),
            "--serve" => {
                args.serve = Some(
                    value()?
                        .parse()
                        .map_err(|_| "--serve: port raqami kerak".to_string())?,
                )
            }
            "--list-devices" => args.list_devices = true,
            "-h" | "--help" => args.help = true,
            "--" => {}
            other => match known(other) {
                Some(lang) => args.lang = Some(lang),
                None => {
                    return Err(format!(
                        "noma’lum argument: {other}. Tillar: {}. Yordam: --help",
                        LANGS.join(" | ")
                    ));
                }
            },
        }
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Result<Args, String> {
        parse(s.split_whitespace().map(String::from))
    }

    #[test]
    fn language_and_flags() {
        let a = p("UZ -f a.wav -t -o out.txt").unwrap();
        assert_eq!(a.lang, Some("uz"));
        assert_eq!(a.file, Some("a.wav".into()));
        assert_eq!(a.output, Some("out.txt".into()));
        assert!(a.timestamps);
        assert_eq!(a.alphabet, Alphabet::Old);
        assert_eq!(p("-l a.txt").unwrap().dictionary, Some("a.txt".into()));
        assert_eq!(p("-a kirill").unwrap().alphabet, Alphabet::Cyrillic);
        assert!(p("-a lotin").is_err());
        assert_eq!(p("uz -y").unwrap().alphabet, Alphabet::New);
    }

    #[test]
    fn errors() {
        assert!(p("de").is_err());
        assert!(p("--file").is_err());
    }
}
