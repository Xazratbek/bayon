//! The user's own names and terms. The recognizer writes a name it does not know the way it sounds, a little
//! differently each time ("manela", "kashiva zaki"); here what sounds almost like one of the user's words is replaced
//! by it, and the Uzbek endings after it stay.

use crate::alphabet::recognizer_spelling;

/// Allowed difference in sound, per letter of the user's word.
const TOLERANCE: f32 = 0.17;
/// Shorter words sound like too many others.
const SHORTEST: usize = 4;

/// Endings that may follow a name, in the letters of [`sounds`].
const ENDINGS: &[&str] = &[
    "ning", "ni", "ga", "ka", "qa", "da", "dan", "dagi", "cha", "lar", "larning", "larni", "larga",
    "larda", "lardan", "lari", "lik", "liklar", "mi", "man", "miz", "san", "siz", "dir", "im",
    "imiz", "ing", "ingiz", "i", "si", "imga", "imni", "imning", "iga", "ini", "ining", "ida",
    "idan", "siga", "sini", "sining", "sida", "sidan", "niki", "gacha", "dek", "day", "ku", "u",
    "yu", "ham",
];

#[derive(Clone, Default)]
pub struct Dictionary(Vec<Entry>);

#[derive(Clone)]
struct Entry {
    /// As it is written into the text.
    written: String,
    sounds: Vec<char>,
    /// Words in it.
    parts: usize,
}

impl Dictionary {
    pub fn new<S: AsRef<str>>(words: &[S]) -> Dictionary {
        let entry = |word: &S| {
            // the text around it is in the recognizer's letters
            let written = recognizer_spelling(word.as_ref().trim());
            let sounds: Vec<char> = sounds(&written).into_iter().map(|(c, _)| c).collect();
            (sounds.len() >= SHORTEST).then(|| Entry {
                parts: written.split_whitespace().count(),
                written,
                sounds,
            })
        };
        Dictionary(words.iter().filter_map(entry).collect())
    }

    /// One word or name a line, `#` starts a comment.
    pub fn from_lines(text: &str) -> Dictionary {
        let lines: Vec<&str> = text
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .collect();
        Dictionary::new(&lines)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `text` with the user's words put in.
    pub fn correct(&self, text: &str) -> String {
        if self.is_empty() {
            return text.to_string();
        }
        let words: Vec<&str> = text.split(' ').collect();
        let mut out: Vec<String> = Vec::with_capacity(words.len());
        let mut i = 0;
        while i < words.len() {
            match self.at(&words[i..]) {
                Some((n, word)) => {
                    out.push(word);
                    i += n;
                }
                None => {
                    out.push(words[i].to_string());
                    i += 1;
                }
            }
        }
        out.join(" ")
    }

    /// The user's word that `words` begins with: how many of them it takes and what to write.
    fn at(&self, words: &[&str]) -> Option<(usize, String)> {
        let mut best: Option<(f32, usize, String)> = None;
        for entry in &self.0 {
            // the recognizer splits long names and runs short ones together
            for n in entry.parts.saturating_sub(1).max(1)..=(entry.parts + 1).min(words.len()) {
                // a sentence end or a comma inside: not one name
                if words[..n - 1]
                    .iter()
                    .any(|w| w.ends_with(|c: char| c.is_ascii_punctuation() && c != '\''))
                {
                    break;
                }
                let heard = words[..n].join(" ");
                if let Some((cost, text)) = entry.fit(&heard)
                    && best.as_ref().is_none_or(|b| (cost, n) < (b.0, b.1))
                {
                    best = Some((cost, n, text));
                }
            }
        }
        best.map(|(_, n, text)| (n, text))
    }
}

impl Entry {
    /// How differently `heard` sounds per letter, and the text with this word in it; None: another word.
    fn fit(&self, heard: &str) -> Option<(f32, String)> {
        let said = sounds(heard);
        let own = self.sounds.len();
        if said.len() + 2 < own {
            return None;
        }
        let letters: Vec<char> = said.iter().map(|(c, _)| *c).collect();
        let costs = distances(&self.sounds, &letters);
        let mut best: Option<(f32, usize)> = None;
        for end in own.saturating_sub(2)..=(own + 2).min(letters.len()) {
            let rest: String = letters[end..].iter().collect();
            if !rest.is_empty() && !ENDINGS.contains(&rest.as_str()) {
                continue;
            }
            let cost = costs[end] / own as f32;
            // the same cost: the ending is the shorter
            if cost <= TOLERANCE && best.is_none_or(|b| cost <= b.0) {
                best = Some((cost, end));
            }
        }
        let (cost, end) = best?;
        let start = heard.find(|c: char| c.is_alphanumeric())?;
        let tail = said.get(end).map_or_else(
            || heard.trim_end_matches(|c: char| !c.is_alphanumeric()).len(),
            |(_, at)| *at,
        );
        Some((
            cost,
            format!("{}{}{}", &heard[..start], self.written, &heard[tail..]),
        ))
    }
}

/// The letters by sound, each with its place in `text`: one case, one letter for x and h, no doubles, no marks.
fn sounds(text: &str) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = Vec::new();
    for (at, c) in text.char_indices() {
        let Some(c) = c.to_lowercase().next().filter(|c| c.is_alphanumeric()) else {
            continue;
        };
        let c = match c {
            'x' => 'h',
            'w' => 'v',
            c => c,
        };
        if out
            .last()
            .is_none_or(|(last, _)| *last != c || c.is_numeric())
        {
            out.push((c, at));
        }
    }
    out
}

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ö')
}

/// Cost of hearing one letter as another: letters that are mixed up often cost half.
fn swap(a: char, b: char) -> f32 {
    const CLOSE: &[(char, char)] = &[
        ('b', 'p'),
        ('d', 't'),
        ('g', 'k'),
        ('k', 'q'),
        ('g', 'ğ'),
        ('ğ', 'h'),
        ('z', 's'),
        ('v', 'f'),
        ('v', 'b'),
        ('j', 'ç'),
        ('ş', 'ç'),
        ('ş', 's'),
        ('m', 'n'),
        ('i', 'y'),
        ('c', 'k'),
        ('c', 's'),
        ('q', 'h'),
    ];
    if a == b {
        0.0
    } else if is_vowel(a) && is_vowel(b) || CLOSE.contains(&(a, b)) || CLOSE.contains(&(b, a)) {
        0.5
    } else {
        1.0
    }
}

fn skip(c: char) -> f32 {
    if is_vowel(c) || c == 'h' || c == 'y' {
        0.7
    } else {
        1.0
    }
}

/// Distance from `a` to every beginning of `b`.
fn distances(a: &[char], b: &[char]) -> Vec<f32> {
    let mut row = vec![0.0; b.len() + 1];
    for (j, c) in b.iter().enumerate() {
        row[j + 1] = row[j] + skip(*c);
    }
    for x in a {
        let mut diagonal = row[0];
        row[0] += skip(*x);
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (diagonal + swap(*x, *y))
                .min(up + skip(*x))
                .min(row[j] + skip(*y));
            diagonal = up;
        }
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(words: &[&str], text: &str) -> String {
        Dictionary::new(words).correct(text)
    }

    #[test]
    fn names_that_sound_the_same_are_written_the_users_way() {
        assert_eq!(fix(&["Manila"], "u manela şahrida"), "u Manila şahrida");
        assert_eq!(
            fix(&["Kashivazaki"], "bu kaşiva zaki edi."),
            "bu Kaşivazaki edi."
        );
        assert_eq!(fix(&["Wi-Fi"], "uyda wi fi bor"), "uyda Wi-Fi bor");
    }

    #[test]
    fn one_name_a_line() {
        let d = Dictionary::from_lines("# ismlar\n Manila \n\n");
        assert_eq!(d.0.len(), 1);
        assert_eq!(d.correct("manela"), "Manila");
    }

    #[test]
    fn endings_and_punctuation_stay() {
        assert_eq!(
            fix(&["Xolokast"], "\"Holokastning, ha"),
            "\"Xolokastning, ha"
        );
        assert_eq!(fix(&["Asrorbek"], "Asrorbeqga ayt."), "Asrorbekga ayt.");
        assert_eq!(fix(&["Dilnoza"], "dilnozani çaqir"), "Dilnozani çaqir");
    }

    #[test]
    fn other_words_are_left_alone() {
        assert_eq!(fix(&["Komor"], "kömir qazib"), "kömir qazib");
        assert_eq!(fix(&["Manila"], "manzil va manba"), "manzil va manba");
        assert_eq!(fix(&["Ali"], "ali olma"), "ali olma"); // too short to be sure
        assert_eq!(fix(&["Manila"], "ma, nila"), "ma, nila");
        assert_eq!(fix(&[], "matn"), "matn");
        assert_eq!(fix(&["Manila"], ""), "");
    }
}
