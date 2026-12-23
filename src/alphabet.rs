//! The alphabet Uzbek text is written in. The recognizer writes the new Latin letters (ş ç ö ğ).

use crate::cyrillic::cyrillic;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Alphabet {
    /// sh ch o' g': what most people type.
    #[default]
    Old,
    /// ş ç ö ğ: the recognizer's text as it is.
    New,
    /// ш ч ў ғ
    Cyrillic,
}

impl Alphabet {
    /// The names used on the command line and in the app's settings.
    pub fn named(name: &str) -> Option<Alphabet> {
        match name {
            "eski" => Some(Alphabet::Old),
            "yangi" => Some(Alphabet::New),
            "kirill" => Some(Alphabet::Cyrillic),
            _ => None,
        }
    }

    /// `text` the recognizer heard in `lang`: only Uzbek has more than one alphabet.
    pub fn write_in(self, lang: Option<&str>, text: &str) -> String {
        if lang == Some("uz") {
            self.write(text)
        } else {
            text.to_string()
        }
    }

    /// Uzbek `text` of the recognizer in this alphabet.
    pub fn write(self, text: &str) -> String {
        match self {
            Alphabet::Old => {}
            Alphabet::New => return text.to_string(),
            Alphabet::Cyrillic => return cyrillic(text),
        }
        let chars: Vec<char> = text.chars().collect();
        let mut out = String::with_capacity(text.len() + 8);
        for (i, &c) in chars.iter().enumerate() {
            let (first, second) = match c {
                'ş' => ('s', 'h'),
                'Ş' => ('S', 'h'),
                'ç' => ('c', 'h'),
                'Ç' => ('C', 'h'),
                'ö' => ('o', '\''),
                'Ö' => ('O', '\''),
                'ğ' => ('g', '\''),
                'Ğ' => ('G', '\''),
                // "Ishoq" is s and h, not sh
                'h' | 'H' if i > 0 && matches!(chars[i - 1], 's' | 'S') => {
                    out.push('\'');
                    out.push(c);
                    continue;
                }
                _ => {
                    out.push(c);
                    continue;
                }
            };
            out.push(first);
            // all capitals ("ŞAHAR") keep the second letter capital too; "Şahar" does not
            let next = chars.get(i + 1).copied().unwrap_or(' ');
            let previous = if i > 0 { chars[i - 1] } else { ' ' };
            let shout = c.is_uppercase()
                && (next.is_uppercase() || (!next.is_alphabetic() && previous.is_uppercase()));
            out.push(if shout {
                second.to_ascii_uppercase()
            } else {
                second
            });
        }
        out
    }
}

/// The everyday spelling in the recognizer's own letters: "Shahrisabz" is "Şahrisabz" to it.
pub fn recognizer_spelling(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let next = chars.peek().copied().unwrap_or(' ');
        let h = matches!(next, 'h' | 'H');
        let mark = matches!(next, '\'' | '‘' | '’' | 'ʻ' | 'ʼ' | '`' | '´');
        let one = match c {
            's' if h => 'ş',
            'S' if h => 'Ş',
            'c' if h => 'ç',
            'C' if h => 'Ç',
            'o' if mark => 'ö',
            'O' if mark => 'Ö',
            'g' if mark => 'ğ',
            'G' if mark => 'Ğ',
            _ => {
                out.push(c);
                continue;
            }
        };
        chars.next();
        out.push(one);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_letters() {
        let w = |s| Alphabet::Old.write(s);
        assert_eq!(w("Şahar çiroyli, öz öğli"), "Shahar chiroyli, o'z o'g'li");
        assert_eq!(w("ŞAHAR"), "SHAHAR");
        assert_eq!(w("Ö"), "O'");
        assert_eq!(w("Ishoq"), "Is'hoq");
        assert_eq!(w(""), "");
    }

    #[test]
    fn everyday_spelling_becomes_the_recognizers() {
        assert_eq!(recognizer_spelling("Shahrisabz"), "Şahrisabz");
        assert_eq!(
            recognizer_spelling("G‘ijduvon, O'sh CHUST"),
            "Ğijduvon, Öş ÇUST"
        );
        assert_eq!(recognizer_spelling("Samarqand"), "Samarqand");
    }

    #[test]
    fn new_letters_are_left_alone() {
        assert_eq!(Alphabet::New.write("Şahar çiroyli"), "Şahar çiroyli");
    }
}
