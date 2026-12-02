fn cleanup(input: &str) -> String {
    let mut chars = input.chars().peekable();
    let mut out = String::with_capacity(input.len());
    while let Some(character) = chars.next() {
        if character == '\'' {
            let skip = chars.peek().is_some_and(|next| match *next {
                'A'..='Z' | 'a'..='z' | '\u{00c0}'..='\u{024f}' | '\u{1e00}'..='\u{1eff}' => {
                    !matches!(
                        *next,
                        'a' | 'A'
                            | 'e'
                            | 'E'
                            | 'i'
                            | 'I'
                            | 'o'
                            | 'O'
                            | 'u'
                            | 'U'
                            | 'ā'
                            | 'Ā'
                            | 'ē'
                            | 'Ē'
                            | 'ī'
                            | 'Ī'
                            | 'ō'
                            | 'Ō'
                            | 'ū'
                            | 'Ū'
                    )
                }
                _ => false,
            });
            if !skip {
                out.push(character);
            }
            continue;
        }
        out.push(character);
    }
    out
}

pub fn apply(input: &str) -> String {
    let rules = [
        ("%%%e", "e"),
        ("%%%a", "a"),
        ("%%%o", "o"),
        ("%%%i", "i"),
        ("%%%L", "ē"),
        ("%%%ō", "ō"),
        ("%%%u", "u"),
        ("$$$", "tz"),
        ("Q", "sh"),
        ("X", "adōnoi"),
    ];
    let mut output = input.to_owned();
    for (find, replacement) in rules {
        if output.contains(find) {
            output = output.replace(find, replacement);
        }
    }
    cleanup(&output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handoff_order_and_markers() {
        assert_eq!(
            apply("%%%e%%%a%%%o%%%i%%%L%%%ō%%%u$$$QX"),
            "eaoiēōutzshadōnoi"
        );
        assert_eq!(
            apply("p'r X'ḳ n'ē n'A 'ṿ ''ḳ '9"),
            "pr adōnoiḳ n'ē n'A ṿ 'ḳ '9"
        );
    }

    #[test]
    fn handoff_punctuation_and_non_applicable_chars() {
        assert_eq!(apply("שלום Ω \t \n 😀"), "שלום Ω \t \n 😀");
        assert_eq!(apply("'א '😀 'ı 'É 'İ"), "'א '😀 ı É İ");
    }
}
