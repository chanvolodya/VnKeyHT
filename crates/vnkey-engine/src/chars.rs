use crate::tone::Tone;

// Columns are unmarked, acute, grave, hook, tilde and dot below.
pub(crate) const VOWELS: [([char; 6], [char; 6]); 12] = [
    (
        ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
        ['A', 'Á', 'À', 'Ả', 'Ã', 'Ạ'],
    ),
    (
        ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
        ['Ă', 'Ắ', 'Ằ', 'Ẳ', 'Ẵ', 'Ặ'],
    ),
    (
        ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
        ['Â', 'Ấ', 'Ầ', 'Ẩ', 'Ẫ', 'Ậ'],
    ),
    (
        ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
        ['E', 'É', 'È', 'Ẻ', 'Ẽ', 'Ẹ'],
    ),
    (
        ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
        ['Ê', 'Ế', 'Ề', 'Ể', 'Ễ', 'Ệ'],
    ),
    (
        ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
        ['I', 'Í', 'Ì', 'Ỉ', 'Ĩ', 'Ị'],
    ),
    (
        ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
        ['O', 'Ó', 'Ò', 'Ỏ', 'Õ', 'Ọ'],
    ),
    (
        ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
        ['Ô', 'Ố', 'Ồ', 'Ổ', 'Ỗ', 'Ộ'],
    ),
    (
        ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
        ['Ơ', 'Ớ', 'Ờ', 'Ở', 'Ỡ', 'Ợ'],
    ),
    (
        ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
        ['U', 'Ú', 'Ù', 'Ủ', 'Ũ', 'Ụ'],
    ),
    (
        ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
        ['Ư', 'Ứ', 'Ừ', 'Ử', 'Ữ', 'Ự'],
    ),
    (
        ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
        ['Y', 'Ý', 'Ỳ', 'Ỷ', 'Ỹ', 'Ỵ'],
    ),
];

pub(crate) fn is_vowel(ch: char) -> bool {
    matches!(
        ch,
        'a' | 'ă'
            | 'â'
            | 'e'
            | 'ê'
            | 'i'
            | 'o'
            | 'ô'
            | 'ơ'
            | 'u'
            | 'ư'
            | 'y'
            | 'A'
            | 'Ă'
            | 'Â'
            | 'E'
            | 'Ê'
            | 'I'
            | 'O'
            | 'Ô'
            | 'Ơ'
            | 'U'
            | 'Ư'
            | 'Y'
    )
}

pub(crate) fn lower(ch: char) -> char {
    match ch {
        'Ă' => 'ă',
        'Â' => 'â',
        'Ê' => 'ê',
        'Ô' => 'ô',
        'Ơ' => 'ơ',
        'Ư' => 'ư',
        'Đ' => 'đ',
        other => other.to_ascii_lowercase(),
    }
}

pub(crate) fn match_case(ch: char, source: char) -> char {
    if !source.is_uppercase() {
        return ch;
    }
    match ch {
        'ă' => 'Ă',
        'â' => 'Â',
        'ê' => 'Ê',
        'ô' => 'Ô',
        'ơ' => 'Ơ',
        'ư' => 'Ư',
        'đ' => 'Đ',
        other => other.to_ascii_uppercase(),
    }
}

pub(crate) fn with_tone(ch: char, tone: Tone) -> char {
    for (lowercase, uppercase) in VOWELS {
        if ch == lowercase[0] {
            return lowercase[tone as usize];
        }
        if ch == uppercase[0] {
            return uppercase[tone as usize];
        }
    }
    ch
}
