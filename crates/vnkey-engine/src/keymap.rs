use crate::{tone::Tone, InputMethod};

#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Tone(Option<Tone>),
    Circumflex(Option<char>),
    HornOrBreve,
    Horn,
    Breve,
    Stroke,
    Insert(char),
}

pub(crate) fn mark(method: InputMethod, key: char) -> Option<Mark> {
    use InputMethod::{SimpleTelex, Telex, Viqr, Vni};
    use Mark::{Breve, Circumflex, Horn, HornOrBreve, Insert, Stroke};
    use Tone::{Acute, Dot, Grave, Hook, Tilde};

    Some(match (method, key) {
        (Telex | SimpleTelex, 's') | (Vni, '1') | (Viqr, '\'') => Mark::Tone(Some(Acute)),
        (Telex | SimpleTelex, 'f') | (Vni, '2') | (Viqr, '`') => Mark::Tone(Some(Grave)),
        (Telex | SimpleTelex, 'r') | (Vni, '3') | (Viqr, '?') => Mark::Tone(Some(Hook)),
        (Telex | SimpleTelex, 'x') | (Vni, '4') | (Viqr, '~') => Mark::Tone(Some(Tilde)),
        (Telex | SimpleTelex, 'j') | (Vni, '5') | (Viqr, '.') => Mark::Tone(Some(Dot)),
        (Telex | SimpleTelex, 'z') | (Vni, '0') | (Viqr, '-') => Mark::Tone(None),
        (Telex | SimpleTelex, 'a' | 'e' | 'o') => Circumflex(Some(key)),
        (Vni, '6') | (Viqr, '^') => Circumflex(None),
        (Telex | SimpleTelex, 'w') => HornOrBreve,
        (Vni, '7') | (Viqr, '+') => Horn,
        (Vni, '8') | (Viqr, '(') => Breve,
        (Telex | SimpleTelex | Viqr, 'd') | (Vni, '9') => Stroke,
        (Telex, '[') => Insert('ơ'),
        (Telex, ']') => Insert('ư'),
        _ => return None,
    })
}

pub(crate) fn quick_tail(key: char) -> Option<char> {
    Some(match key {
        'c' | 'k' | 'p' | 't' => 'h',
        'g' => 'i',
        'n' => 'g',
        'q' => 'u',
        _ => return None,
    })
}

pub(crate) fn is_boundary(ch: char) -> bool {
    const PUNCTUATION: &str = r#".,;:!?"'()[]{}<>/\|-_=+*&^%$#@~`"#;
    ch.is_whitespace() || ch.is_ascii_digit() || PUNCTUATION.contains(ch)
}
