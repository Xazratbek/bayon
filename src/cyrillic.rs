//! The recognizer's Latin text (ş ç ö ğ) in Uzbek Cyrillic. The letters decide most words; loanwords with ц, ь or щ
//! are in `cyrillic.tsv`.

use std::collections::HashMap;
use std::sync::LazyLock;

/// Shorter words of the list are taken only as a whole or with Uzbek endings: "rol" is not the start of "rolik".
const SURE: usize = 6;

/// What may follow a word, one after another: "lar" + "i" + "ni".
const ENDINGS: &[&str] = &[
    "lar", "ning", "ni", "ga", "ka", "qa", "da", "dan", "dagi", "gi", "ça", "gaça", "lik", "li",
    "siz", "çi", "i", "si", "im", "ing", "m", "ng", "imiz", "ingiz", "miz", "ngiz", "mi", "man",
    "san", "dir", "dek", "day", "ku", "u", "yu", "ham", "la", "lan", "laş", "gan", "ş", "niki",
    "ini", "iga", "ida", "idan", "lab", "langan", "laştir", "il", "ilgan", "uv",
];

/// The beginnings of words in the recognizer's letters and what is written for them.
static WORDS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    include_str!("cyrillic.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .collect()
});

pub fn cyrillic(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphabetic() {
            // "25-mart", "1991-yil" are written apart in Cyrillic
            let apart = chars[i] == '-'
                && i > 0
                && chars[i - 1].is_ascii_digit()
                && is_date(&chars[..i], &chars[i + 1..]);
            out.push(if apart { ' ' } else { chars[i] });
            i += 1;
            continue;
        }
        let mut end = i;
        while end < chars.len() && (chars[end].is_alphabetic() || is_mark(chars[end])) {
            end += 1;
        }
        // a closing quote is not a part of the word, but "man'" has its mark
        if end - i > 1 && is_mark(chars[end - 1]) && i > 0 && is_mark(chars[i - 1]) {
            end -= 1;
        }
        // an address stays as it is
        let from = chars[..i]
            .iter()
            .rposition(|c| c.is_whitespace())
            .map_or(0, |p| p + 1);
        let to = chars[i..]
            .iter()
            .position(|c| c.is_whitespace())
            .map_or(chars.len(), |p| p + i);
        if is_address(&chars[from..to]) {
            out.extend(&chars[i..to]);
            i = to;
            continue;
        }
        word(&chars[i..end], &mut out);
        i = end;
    }
    out
}

fn is_mark(c: char) -> bool {
    matches!(c, '\'' | '‘' | '’' | 'ʻ' | 'ʼ' | '`' | '´')
}

/// `number` "-" `rest` is a day or a year: "1-yanvar", "2026-yilda", "1990-yillar"; "2-sinf" is not.
fn is_date(number: &[char], rest: &[char]) -> bool {
    const MONTHS: &[&str] = &[
        "yanvar", "fevral", "mart", "aprel", "may", "iyun", "iyul", "avgust", "sentabr",
        "sentyabr", "oktabr", "oktyabr", "noyabr", "dekabr",
    ];
    let digits = number
        .iter()
        .rev()
        .take_while(|c| c.is_ascii_digit())
        .count();
    let word: String = rest
        .iter()
        .take_while(|c| c.is_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    let named = |name: &str| word.strip_prefix(name).is_some_and(are_endings);
    digits <= 2 && MONTHS.iter().any(|m| named(m)) || digits == 4 && named("yil")
}

fn is_address(token: &[char]) -> bool {
    token.contains(&'@')
        || token.windows(3).any(|w| {
            w[0].is_ascii_lowercase() && w[1] == '.' && w[2].is_ascii_lowercase()
                || w == [':', '/', '/']
        })
}

fn is_roman(word: &[char]) -> bool {
    // a single C, D, L or M is a letter of its own
    word.iter()
        .all(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C' | 'D' | 'M'))
        && (word.len() > 1 || matches!(word, ['I' | 'V' | 'X']))
}

fn are_endings(rest: &str) -> bool {
    rest.is_empty()
        || ENDINGS
            .iter()
            .any(|e| rest.strip_prefix(e).is_some_and(are_endings))
}

fn word(chars: &[char], out: &mut String) {
    // c and w are not Uzbek letters: "Facebook", "Windows" are written in Latin in Cyrillic text too
    let foreign = chars.iter().any(|c| matches!(c, 'c' | 'w' | 'C' | 'W'));
    if foreign || is_roman(chars) || !chars.iter().all(|c| is_mark(*c) || is_latin(*c)) {
        out.extend(chars);
        return;
    }
    let lower: Vec<char> = chars
        .iter()
        .map(|&c| {
            if is_mark(c) {
                '\''
            } else {
                c.to_lowercase().next().unwrap_or(c)
            }
        })
        .collect();
    let shout = chars.len() > 1 && chars.iter().all(|c| is_mark(*c) || c.is_uppercase());
    let mut i = 0;
    if let Some((n, known)) = listed(&lower) {
        let mut letters = known.chars();
        if shout {
            out.extend(letters.flat_map(char::to_uppercase));
        } else if chars[0].is_uppercase() {
            out.extend(letters.next().into_iter().flat_map(char::to_uppercase));
            out.extend(letters);
        } else {
            out.push_str(known);
        }
        i = n;
    }
    while i < lower.len() {
        let (n, letter) = letter(&lower, i);
        if chars[i].is_uppercase() {
            out.extend(letter.to_uppercase());
        } else {
            out.push(letter);
        }
        i += n;
    }
}

fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic() || matches!(c, 'ş' | 'ç' | 'ö' | 'ğ' | 'Ş' | 'Ç' | 'Ö' | 'Ğ')
}

/// The longest word of the list `word` begins with: its length and its Cyrillic spelling.
fn listed(word: &[char]) -> Option<(usize, &'static str)> {
    (3..=word.len()).rev().find_map(|n| {
        let stem: String = word[..n].iter().collect();
        let known = *WORDS.get(stem.as_str())?;
        let rest: String = word[n..].iter().collect();
        if rest.is_empty() {
            return Some((n, known));
        }
        // "октябрь", but "октябрда"
        (n >= SURE || are_endings(&rest)).then(|| (n, known.strip_suffix('ь').unwrap_or(known)))
    })
}

/// The letter at `i` and how many Latin ones it takes.
fn letter(word: &[char], i: usize) -> (usize, char) {
    let next = word.get(i + 1).copied().unwrap_or(' ');
    let before = if i > 0 { word[i - 1] } else { ' ' };
    let one = match word[i] {
        'y' => match next {
            'o' => return (2, 'ё'),
            'u' => return (2, 'ю'),
            'a' => return (2, 'я'),
            'e' => return (2, 'е'),
            _ => 'й',
        },
        // "-tsiya", "-tsion" and surnames: "Kuznetsov", "Navrotskiy"
        't' if next == 's'
            && matches!(
                word[i + 2..],
                ['i', 'y', 'a', ..]
                    | ['i', 'o', 'n', ..]
                    | ['o' | 'e', 'v', ..]
                    | ['k', 'i', 'y', ..]
            ) =>
        {
            return (2, 'ц');
        }
        // "aksiya", "opsiya": after k and p the ц is written s
        's' if matches!(before, 'k' | 'p')
            && matches!(word[i + 1..], ['i', 'y', 'a', ..] | ['i', 'o', 'n', ..]) =>
        {
            'ц'
        }
        'e' if i == 0 || matches!(before, 'a' | 'e' | 'i' | 'o' | 'u' | 'ö' | '\'') => 'э',
        'a' => 'а',
        'b' => 'б',
        'd' => 'д',
        'e' => 'е',
        'f' => 'ф',
        'g' => 'г',
        'h' => 'ҳ',
        'i' => 'и',
        'j' => 'ж',
        'k' => 'к',
        'l' => 'л',
        'm' => 'м',
        'n' => 'н',
        'o' => 'о',
        'p' => 'п',
        'q' => 'қ',
        'r' => 'р',
        's' => 'с',
        't' => 'т',
        'u' => 'у',
        'v' => 'в',
        'x' => 'х',
        'z' => 'з',
        'ş' => 'ш',
        'ç' => 'ч',
        'ö' => 'ў',
        'ğ' => 'ғ',
        '\'' => 'ъ',
        c => c,
    };
    (1, one)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters() {
        let same = [
            ("Assalomu alaykum, dunyo!", "Ассалому алайкум, дунё!"),
            ("Şahar çiroyli, öz öğli", "Шаҳар чиройли, ўз ўғли"),
            ("yer yuzi, yöl, yaxşi, Yevropa", "ер юзи, йўл, яхши, Европа"),
            (
                "ekran, poeziya, aeroport, keldi",
                "экран, поэзия, аэропорт, келди",
            ),
            ("ma'no, san'at, e'lon, Ishoq", "маъно, санъат, эълон, Исҳоқ"),
            ("TOŞKENT YANGI", "ТОШКЕНТ ЯНГИ"),
            ("", ""),
        ];
        for (latin, expected) in same {
            assert_eq!(cyrillic(latin), expected);
        }
    }

    #[test]
    fn loanwords() {
        assert_eq!(cyrillic("Konsert, sirk va seх"), "Концерт, цирк ва seх"); // a Cyrillic letter in it
        assert_eq!(
            cyrillic("konstitutsiya, aksiyalar"),
            "конституция, акциялар"
        );
        assert_eq!(cyrillic("Kuznetsov, Fransiya"), "Кузнецов, Франция");
        assert_eq!(cyrillic("ketsa, aytsin"), "кетса, айтсин");
        assert_eq!(
            cyrillic("oktabr, oktabrda, rolini"),
            "октябрь, октябрда, ролини"
        );
        assert_eq!(cyrillic("rolik"), "ролик");
        assert_eq!(cyrillic("FILM Filmlar"), "ФИЛЬМ Фильмлар");
    }

    #[test]
    fn what_stays_latin() {
        assert_eq!(cyrillic("Facebook va kun.uz"), "Facebook ва kun.uz");
        assert_eq!(cyrillic("XX asr, I bob"), "XX аср, I боб");
    }

    #[test]
    fn dates_are_written_apart() {
        assert_eq!(cyrillic("1991-yil 1-sentabrda"), "1991 йил 1 сентябрда");
        assert_eq!(cyrillic("2-sinf, 5-may"), "2-синф, 5 май");
    }
}
