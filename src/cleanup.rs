use crate::schema::Cleanup;

fn cleanup(input: &str, settings: &Cleanup) -> String {
    let mut chars = input.chars().peekable();
    let mut out = String::with_capacity(input.len());
    while let Some(character) = chars.next() {
        if character == '\'' {
            let skip = chars.peek().is_some_and(|next| match *next {
                'A'..='Z' | 'a'..='z' | '\u{00c0}'..='\u{024f}' | '\u{1e00}'..='\u{1eff}' => {
                    !settings
                        .vowels
                        .contains(&next.to_lowercase().collect::<String>())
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

pub(crate) fn apply(input: &str, settings: &Cleanup) -> String {
    let mut output = input.to_owned();
    for (find, replacement) in &settings.rules {
        if output.contains(find) {
            output = output.replace(find, replacement);
        }
    }
    if settings.remove_apostrophe {
        cleanup(&output, settings)
    } else {
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply(input: &str) -> String {
        super::apply(input, &Cleanup::default())
    }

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
