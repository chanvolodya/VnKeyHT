use std::ops::Range;

use crate::{chars, tone::Tone};

const ONSETS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];
const CODAS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

// ASCII encoding for the shaped vowels: ă â ê ô ơ ư -> A B E O P U.
const NUCLEI: &[&str] = &[
    "a", "A", "B", "e", "E", "i", "o", "O", "P", "u", "U", "y", "ai", "ao", "au", "ay", "Bu", "By",
    "eo", "Eu", "ia", "iE", "iu", "oa", "oA", "oe", "oi", "Oi", "Pi", "oo", "ua", "uB", "uE", "ui",
    "uO", "uP", "uy", "Ua", "Ui", "UP", "Uu", "yE", "iEu", "oai", "oay", "oeo", "uBy", "uOi",
    "uya", "uyE", "uyu", "UPi", "UPu", "yEu",
];
// Rimes ending in an offglide, or written with ia/ua/ưa, take no final consonant.
const OPEN_ONLY: &[&str] = &[
    "ai", "ao", "au", "ay", "Bu", "By", "eo", "Eu", "ia", "iu", "oi", "Oi", "Pi", "ua", "ui", "Ua",
    "Ui", "Uu", "iEu", "oai", "oay", "oeo", "uBy", "uOi", "uya", "uyu", "UPi", "UPu", "yEu",
];

pub(crate) fn vowels(word: &[char]) -> Range<usize> {
    let skip = match word {
        [first, second, ..] if chars::lower(*first) == 'q' && chars::lower(*second) == 'u' => 2,
        [first, second, third, ..]
            if chars::lower(*first) == 'g'
                && chars::lower(*second) == 'i'
                && chars::is_vowel(*third) =>
        {
            2
        }
        _ => 0,
    };
    let start = word[skip..]
        .iter()
        .position(|&ch| chars::is_vowel(ch))
        .map_or(word.len(), |index| skip + index);
    let end = start
        + word[start..]
            .iter()
            .take_while(|&&ch| chars::is_vowel(ch))
            .count();
    start..end
}

pub(crate) fn onset_prefix(word: &[char]) -> bool {
    ONSETS.iter().any(|onset| starts_with(onset, word))
}

pub(crate) fn valid(word: &[char], tone: Option<Tone>, prefix: bool) -> bool {
    // At most three letters in each part.
    if word.len() > 9 {
        return false;
    }

    let nucleus = vowels(word);
    if nucleus.is_empty() {
        return prefix && onset_prefix(word);
    }

    let onset = &word[..nucleus.start];
    let vowels = &word[nucleus.clone()];
    let coda = &word[nucleus.end..];
    if !ONSETS.iter().any(|candidate| equals(candidate, onset))
        || !CODAS.iter().any(|candidate| {
            if prefix {
                starts_with(candidate, coda)
            } else {
                equals(candidate, coda)
            }
        })
    {
        return false;
    }

    let front_vowel = matches!(chars::lower(vowels[0]), 'e' | 'ê' | 'i' | 'y');
    if !front_vowel
        && ["k", "gh", "ngh"]
            .iter()
            .any(|candidate| equals(candidate, onset))
    {
        return false;
    }

    if matches!(
        coda.first().copied().map(chars::lower),
        Some('c' | 'p' | 't')
    ) && !(matches!(tone, Some(Tone::Acute | Tone::Dot)) || (prefix && tone.is_none()))
    {
        return false;
    }

    NUCLEI.iter().any(|candidate| {
        if !coda.is_empty() && OPEN_ONLY.contains(candidate) {
            return false;
        }
        if (!prefix || !coda.is_empty()) && candidate.len() != vowels.len() {
            return false;
        }
        candidate.len() >= vowels.len()
            && candidate.bytes().zip(vowels).all(|(expected, &actual)| {
                let actual = vowel_code(actual);
                actual == expected || (prefix && actual == unshaped(expected))
            })
    })
}

fn starts_with(candidate: &str, letters: &[char]) -> bool {
    candidate.chars().count() >= letters.len()
        && candidate
            .chars()
            .zip(letters)
            .all(|(left, &right)| left == chars::lower(right))
}

fn equals(candidate: &str, letters: &[char]) -> bool {
    candidate.chars().count() == letters.len() && starts_with(candidate, letters)
}

fn vowel_code(ch: char) -> u8 {
    match chars::lower(ch) {
        'ă' => b'A',
        'â' => b'B',
        'ê' => b'E',
        'ô' => b'O',
        'ơ' => b'P',
        'ư' => b'U',
        plain => plain as u8,
    }
}

fn unshaped(code: u8) -> u8 {
    match code {
        b'A' | b'B' => b'a',
        b'E' => b'e',
        b'O' | b'P' => b'o',
        b'U' => b'u',
        plain => plain,
    }
}
