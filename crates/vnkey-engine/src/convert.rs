use std::borrow::Cow;

use crate::chars::VOWELS;

/// Character encodings supported by the Vietnamese text converter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charset {
    /// Unicode with precomposed Vietnamese letters.
    Unicode,
    /// Windows composite Unicode with a combining tone after the shaped vowel.
    UnicodeComposite,
    /// TCVN3 (ABC), with the same byte for both cases of toned vowels.
    Tcvn3,
    /// VNI-Windows, with one or two bytes per Vietnamese letter.
    VniWindows,
    /// Vietnamese Quoted-Readable (VIQR).
    Viqr,
}

/// An error converting text to or from a legacy byte encoding.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConvertError {
    /// An out-of-range byte error retained for API compatibility.
    #[error("{character:?} is outside the byte range for {charset:?}")]
    InvalidByte {
        /// The source encoding.
        charset: Charset,
        /// The scalar found in the input.
        character: char,
    },
    /// A Latin-1 character conflicts with a byte used for Vietnamese letters.
    #[error("{character:?} cannot be represented in {charset:?}")]
    Unrepresentable {
        /// The destination encoding.
        charset: Charset,
        /// The conflicting scalar.
        character: char,
    },
}

/// Convert between encodings. Legacy bytes are represented directly as U+0000–U+00FF.
///
/// Other Unicode characters pass through when they sit outside the byte range or
/// have no byte conflict with Vietnamese letters. Converting to the same charset
/// copies the input verbatim.
pub fn convert(text: &str, from: Charset, to: Charset) -> Result<String, ConvertError> {
    if from == to {
        return Ok(text.to_owned());
    }
    let unicode = match from {
        Charset::Unicode => Cow::Borrowed(text),
        Charset::UnicodeComposite => compose(text).into(),
        Charset::Tcvn3 => decode_tcvn(text).into(),
        Charset::VniWindows => decode_vni(text).into(),
        Charset::Viqr => decode_viqr(text).into(),
    };
    match to {
        Charset::Unicode => Ok(unicode.into_owned()),
        Charset::UnicodeComposite => Ok(encode_composite(&unicode)),
        Charset::Tcvn3 | Charset::VniWindows => encode_legacy(&unicode, to),
        Charset::Viqr => Ok(encode_viqr(&unicode)),
    }
}

const COMBINING_TONES: [char; 6] = ['\0', '\u{301}', '\u{300}', '\u{309}', '\u{303}', '\u{323}'];
const VIQR_TONES: [char; 6] = ['\0', '\'', '\x60', '?', '~', '.'];
const VIQR_MARKS: &str = "'\x60?~.^(+";
// ASCII base and optional VIQR shape, in the order of chars::VOWELS.
const BASES: [(char, Option<char>); 12] = [
    ('a', None),
    ('a', Some('(')),
    ('a', Some('^')),
    ('e', None),
    ('e', Some('^')),
    ('i', None),
    ('o', None),
    ('o', Some('^')),
    ('o', Some('+')),
    ('u', None),
    ('u', Some('+')),
    ('y', None),
];

#[derive(Clone, Copy)]
struct Vowel {
    row: usize,
    tone: usize,
    upper: bool,
}

impl Vowel {
    fn find(ch: char) -> Option<Self> {
        let upper = ch.is_uppercase();
        VOWELS
            .iter()
            .enumerate()
            .find_map(|(row, (lowercase, uppercase))| {
                let letters = if upper { uppercase } else { lowercase };
                letters
                    .iter()
                    .position(|&letter| letter == ch)
                    .map(|tone| Self { row, tone, upper })
            })
    }

    fn unicode(self) -> char {
        let (lower, upper) = &VOWELS[self.row];
        if self.upper {
            upper[self.tone]
        } else {
            lower[self.tone]
        }
    }

    fn base(self) -> char {
        let ch = BASES[self.row].0;
        if self.upper {
            ch.to_ascii_uppercase()
        } else {
            ch
        }
    }

    fn add_shape(&mut self, shape: char) -> bool {
        let (base, current) = BASES[self.row];
        if current.is_none() {
            if let Some(row) = BASES.iter().position(|&entry| entry == (base, Some(shape))) {
                self.row = row;
                return true;
            }
        }
        false
    }

    fn add_tone(&mut self, ch: char, tones: &[char; 6]) -> bool {
        if self.tone == 0 {
            if let Some(index) = tones.iter().position(|&tone| tone == ch && tone != '\0') {
                self.tone = index;
                return true;
            }
        }
        false
    }
}

fn encode_composite(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        if let Some(vowel) = Vowel::find(ch).filter(|vowel| vowel.tone != 0) {
            result.push(Vowel { tone: 0, ..vowel }.unicode());
            result.push(COMBINING_TONES[vowel.tone]);
        } else {
            result.push(ch);
        }
    }
    result
}

fn compose(text: &str) -> String {
    let mut input = text.chars().peekable();
    let mut result = String::with_capacity(text.len());
    while let Some(ch) = input.next() {
        let Some(mut vowel) = Vowel::find(ch) else {
            result.push(ch);
            continue;
        };
        while input
            .next_if(|&mark| match mark {
                '\u{302}' => vowel.add_shape('^'),
                '\u{306}' => vowel.add_shape('('),
                '\u{31b}' => vowel.add_shape('+'),
                tone => vowel.add_tone(tone, &COMBINING_TONES),
            })
            .is_some()
        {}
        result.push(vowel.unicode());
    }
    result
}

fn encode_viqr(text: &str) -> String {
    let mut input = text.chars().peekable();
    let mut result = String::with_capacity(text.len());
    let mut after_letter = false;
    while let Some(ch) = input.next() {
        match ch {
            'đ' => result.push_str("dd"),
            'Đ' => result.push_str("DD"),
            'd' | 'D' if matches!(input.peek(), Some('d' | 'D' | 'đ' | 'Đ')) => {
                result.push('\\');
                result.push(ch);
            }
            '\\' => result.push_str("\\\\"),
            _ if after_letter && VIQR_MARKS.contains(ch) => {
                result.push('\\');
                result.push(ch);
            }
            _ => {
                if let Some(vowel) = Vowel::find(ch) {
                    result.push(vowel.base());
                    result.extend(BASES[vowel.row].1);
                    if vowel.tone != 0 {
                        result.push(VIQR_TONES[vowel.tone]);
                    }
                } else {
                    result.push(ch);
                }
            }
        }
        after_letter = ch.is_alphabetic();
    }
    result
}

fn decode_viqr(text: &str) -> String {
    let mut input = text.chars().peekable();
    let mut result = String::with_capacity(text.len());
    while let Some(ch) = input.next() {
        let letter = match ch {
            '\\' => input.next().unwrap_or('\\'),
            'd' | 'D'
                if input
                    .next_if(|next| next.eq_ignore_ascii_case(&ch))
                    .is_some() =>
            {
                if ch == 'd' {
                    'đ'
                } else {
                    'Đ'
                }
            }
            _ => {
                let Some(mut vowel) = Vowel::find(ch).filter(|_| ch.is_ascii()) else {
                    result.push(ch);
                    continue;
                };
                input.next_if(|&shape| vowel.add_shape(shape));
                input.next_if(|&tone| vowel.add_tone(tone, &VIQR_TONES));
                vowel.unicode()
            }
        };
        result.push(letter);
    }
    result
}

fn encode_legacy(text: &str, charset: Charset) -> Result<String, ConvertError> {
    let mut result = String::with_capacity(text.len());
    for ch in text.chars() {
        let bytes = match (charset, ch, Vowel::find(ch)) {
            (Charset::Tcvn3, 'đ', _) => 0xae,
            (Charset::Tcvn3, 'Đ', _) => 0xa7,
            (Charset::VniWindows, 'đ', _) => 0xf1,
            (Charset::VniWindows, 'Đ', _) => 0xd1,
            (Charset::Tcvn3, _, Some(vowel)) => u16::from(tcvn_byte(vowel)),
            (Charset::VniWindows, _, Some(vowel)) => {
                VNI[vowel.row][usize::from(vowel.upper)][vowel.tone]
            }
            _ if !conflicts_with_legacy_byte(ch, charset) => {
                result.push(ch);
                continue;
            }
            _ => {
                return Err(ConvertError::Unrepresentable {
                    charset,
                    character: ch,
                })
            }
        };
        let [first, second] = bytes.to_le_bytes();
        result.push(char::from(first));
        if second != 0 {
            result.push(char::from(second));
        }
    }
    Ok(result)
}

fn conflicts_with_legacy_byte(ch: char, charset: Charset) -> bool {
    if !('\u{80}'..='\u{ff}').contains(&ch) {
        return false;
    }
    let byte = ch as u8;
    match charset {
        Charset::Tcvn3 => decode_tcvn_char(ch) != ch,
        Charset::VniWindows => {
            matches!(byte, 0xf1 | 0xd1)
                || VNI
                    .iter()
                    .flatten()
                    .flatten()
                    .any(|code| code.to_le_bytes().contains(&byte))
        }
        _ => false,
    }
}

fn tcvn_byte(vowel: Vowel) -> u8 {
    if vowel.upper && vowel.tone == 0 {
        TCVN_UPPER_BASE[vowel.row]
    } else {
        TCVN_LOWER[vowel.row][vowel.tone]
    }
}

fn decode_tcvn(text: &str) -> String {
    text.chars().map(decode_tcvn_char).collect()
}

fn decode_tcvn_char(ch: char) -> char {
    match ch {
        '\u{ae}' => 'đ',
        '\u{a7}' => 'Đ',
        '\u{80}'..='\u{ff}' => {
            let byte = ch as u8;
            if let Some(row) = TCVN_UPPER_BASE.iter().position(|&code| code == byte) {
                return Vowel {
                    row,
                    tone: 0,
                    upper: true,
                }
                .unicode();
            }
            TCVN_LOWER
                .iter()
                .enumerate()
                .find_map(|(row, codes)| {
                    codes.iter().position(|&code| code == byte).map(|tone| {
                        Vowel {
                            row,
                            tone,
                            upper: false,
                        }
                        .unicode()
                    })
                })
                .unwrap_or(ch)
        }
        _ => ch,
    }
}

fn decode_vni(text: &str) -> String {
    let mut input = text.chars().peekable();
    let mut result = String::with_capacity(text.len());
    while let Some(ch) = input.next() {
        let letter = match ch {
            '\u{f1}' => 'đ',
            '\u{d1}' => 'Đ',
            _ if ch > '\u{ff}' => ch,
            _ => {
                let prefix = ch as u16;
                let pair = input
                    .peek()
                    .filter(|&&second| ('\u{80}'..='\u{ff}').contains(&second))
                    .and_then(|&second| vni_letter(prefix | ((second as u16) << 8)));
                if let Some(letter) = pair {
                    input.next();
                    letter
                } else if ch.is_ascii() {
                    ch
                } else {
                    vni_letter(prefix).unwrap_or(ch)
                }
            }
        };
        result.push(letter);
    }
    result
}

fn vni_letter(code: u16) -> Option<char> {
    for (row, cases) in VNI.iter().enumerate() {
        for (case, codes) in cases.iter().enumerate() {
            if let Some(tone) = codes.iter().position(|&entry| entry == code) {
                return Some(
                    Vowel {
                        row,
                        tone,
                        upper: case == 1,
                    }
                    .unicode(),
                );
            }
        }
    }
    None
}

/// Remove Vietnamese vowel marks and the stroke on đ/Đ, including composite input.
pub fn remove_diacritics(text: &str) -> String {
    compose(text)
        .chars()
        .map(|ch| match ch {
            'đ' => 'd',
            'Đ' => 'D',
            _ => Vowel::find(ch).map_or(ch, Vowel::base),
        })
        .collect()
}

/// Case transformations for Unicode text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMode {
    /// Uppercase all letters.
    Upper,
    /// Lowercase all letters.
    Lower,
    /// Uppercase the first letter of each word and lowercase the rest.
    Title,
    /// Uppercase the first letter and the first letter after a sentence-ending mark.
    Sentence,
    /// Swap uppercase and lowercase letters.
    Toggle,
}

/// Transform the case of text, including Vietnamese letters.
pub fn change_case(text: &str, mode: CaseMode) -> String {
    match mode {
        CaseMode::Upper => return text.to_uppercase(),
        CaseMode::Lower => return text.to_lowercase(),
        _ => {}
    }
    let mut result = String::with_capacity(text.len());
    let mut capitalize = true;
    for ch in text.chars() {
        if ch.is_alphabetic() {
            match mode {
                CaseMode::Toggle if ch.is_lowercase() => result.extend(ch.to_uppercase()),
                CaseMode::Toggle if ch.is_uppercase() => result.extend(ch.to_lowercase()),
                CaseMode::Sentence | CaseMode::Title if capitalize => {
                    result.extend(ch.to_uppercase())
                }
                CaseMode::Title => result.extend(ch.to_lowercase()),
                _ => result.push(ch),
            }
            capitalize = false;
        } else {
            result.push(ch);
            if (mode == CaseMode::Sentence && matches!(ch, '.' | '!' | '?'))
                || (mode == CaseMode::Title && crate::keymap::is_boundary(ch))
            {
                capitalize = true;
            }
        }
    }
    result
}

// TCVN3 and VNI-WIN mappings from UniKey, in the order of chars::VOWELS.
// https://github.com/vn-input/ibus-unikey/blob/master/ukengine/data.cpp
const TCVN_UPPER_BASE: [u8; 12] = [
    0x41, 0xa1, 0xa2, 0x45, 0xa3, 0x49, 0x4f, 0xa4, 0xa5, 0x55, 0xa6, 0x59,
];
const TCVN_LOWER: [[u8; 6]; 12] = [
    [0x61, 0xb8, 0xb5, 0xb6, 0xb7, 0xb9],
    [0xa8, 0xbe, 0xbb, 0xbc, 0xbd, 0xc6],
    [0xa9, 0xca, 0xc7, 0xc8, 0xc9, 0xcb],
    [0x65, 0xd0, 0xcc, 0xce, 0xcf, 0xd1],
    [0xaa, 0xd5, 0xd2, 0xd3, 0xd4, 0xd6],
    [0x69, 0xdd, 0xd7, 0xd8, 0xdc, 0xde],
    [0x6f, 0xe3, 0xdf, 0xe1, 0xe2, 0xe4],
    [0xab, 0xe8, 0xe5, 0xe6, 0xe7, 0xe9],
    [0xac, 0xed, 0xea, 0xeb, 0xec, 0xee],
    [0x75, 0xf3, 0xef, 0xf1, 0xf2, 0xf4],
    [0xad, 0xf8, 0xf5, 0xf6, 0xf7, 0xf9],
    [0x79, 0xfd, 0xfa, 0xfb, 0xfc, 0xfe],
];

// Lowercase then uppercase. Two-byte codes store the first byte in the low octet.
const VNI: [[[u16; 6]; 2]; 12] = [
    [
        [0x0061, 0xf961, 0xf861, 0xfb61, 0xf561, 0xef61],
        [0x0041, 0xd941, 0xd841, 0xdb41, 0xd541, 0xcf41],
    ],
    [
        [0xea61, 0xe961, 0xe861, 0xfa61, 0xfc61, 0xeb61],
        [0xca41, 0xc941, 0xc841, 0xda41, 0xdc41, 0xcb41],
    ],
    [
        [0xe261, 0xe161, 0xe061, 0xe561, 0xe361, 0xe461],
        [0xc241, 0xc141, 0xc041, 0xc541, 0xc341, 0xc441],
    ],
    [
        [0x0065, 0xf965, 0xf865, 0xfb65, 0xf565, 0xef65],
        [0x0045, 0xd945, 0xd845, 0xdb45, 0xd545, 0xcf45],
    ],
    [
        [0xe265, 0xe165, 0xe065, 0xe565, 0xe365, 0xe465],
        [0xc245, 0xc145, 0xc045, 0xc545, 0xc345, 0xc445],
    ],
    [
        [0x0069, 0x00ed, 0x00ec, 0x00e6, 0x00f3, 0x00f2],
        [0x0049, 0x00cd, 0x00cc, 0x00c6, 0x00d3, 0x00d2],
    ],
    [
        [0x006f, 0xf96f, 0xf86f, 0xfb6f, 0xf56f, 0xef6f],
        [0x004f, 0xd94f, 0xd84f, 0xdb4f, 0xd54f, 0xcf4f],
    ],
    [
        [0xe26f, 0xe16f, 0xe06f, 0xe56f, 0xe36f, 0xe46f],
        [0xc24f, 0xc14f, 0xc04f, 0xc54f, 0xc34f, 0xc44f],
    ],
    [
        [0x00f4, 0xf9f4, 0xf8f4, 0xfbf4, 0xf5f4, 0xeff4],
        [0x00d4, 0xd9d4, 0xd8d4, 0xdbd4, 0xd5d4, 0xcfd4],
    ],
    [
        [0x0075, 0xf975, 0xf875, 0xfb75, 0xf575, 0xef75],
        [0x0055, 0xd955, 0xd855, 0xdb55, 0xd555, 0xcf55],
    ],
    [
        [0x00f6, 0xf9f6, 0xf8f6, 0xfbf6, 0xf5f6, 0xeff6],
        [0x00d6, 0xd9d6, 0xd8d6, 0xdbd6, 0xd5d6, 0xcfd6],
    ],
    [
        [0x0079, 0xf979, 0xf879, 0xfb79, 0xf579, 0x00ee],
        [0x0059, 0xd959, 0xd859, 0xdb59, 0xd559, 0x00ce],
    ],
];
