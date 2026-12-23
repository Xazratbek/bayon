//! The Uzbek Latin letters the recognizer writes (ş ç ö ğ) or the ones in everyday use (sh ch o' g').
//! The app has the same table in `DictationCore/Alphabet.swift`.

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Alphabet {
    /// sh ch o' g': what most people type.
    #[default]
    Old,
    /// ş ç ö ğ: the recognizer's text as it is.
    New,
}

impl Alphabet {
    pub fn write(self, text: &str) -> String {
        if self == Alphabet::New {
            return text.to_string();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_letters() {
        let w = |s| Alphabet::Old.write(s);
        assert_eq!(w("Şahar çiroyli, öz öğli"), "Shahar chiroyli, o'z o'g'li");
        assert_eq!(w("ŞAHAR"), "SHAHAR");
        assert_eq!(w("Ö"), "O'");
        assert_eq!(w(""), "");
    }

    #[test]
    fn new_letters_are_left_alone() {
        assert_eq!(Alphabet::New.write("Şahar çiroyli"), "Şahar çiroyli");
    }
}
