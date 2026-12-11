use crate::{chars, syllable::vowels, ToneStyle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tone {
    Acute = 1,
    Grave,
    Hook,
    Tilde,
    Dot,
}

pub(crate) fn position(letters: &[char], style: ToneStyle) -> Option<usize> {
    let vowels = vowels(letters);
    let nucleus = &letters[vowels.clone()];
    if let Some(marked) = nucleus
        .iter()
        .rposition(|&ch| matches!(chars::lower(ch), 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư'))
    {
        return Some(vowels.start + marked);
    }

    let position = match nucleus {
        [] => return None,
        [first, second] if style == ToneStyle::Modern => {
            if vowels.end < letters.len()
                || matches!(
                    (chars::lower(*first), chars::lower(*second)),
                    ('o', 'a' | 'e') | ('u', 'y')
                )
            {
                1
            } else {
                0
            }
        }
        [_, _, _] if vowels.end == letters.len() => 1,
        _ if vowels.end < letters.len() => nucleus.len() - 1,
        _ => 0,
    };
    Some(vowels.start + position)
}
