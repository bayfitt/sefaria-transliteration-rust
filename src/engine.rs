use crate::syllable::{self, Cluster, Node, Syllable};
use crate::unicode::{hebrew, holem, normalized_sequence, strip_marks, whitespace, words};
use crate::Output;

fn mapping(character: char) -> Option<&'static str> {
    Some(match character {
        '\u{05b0}' => "'",
        '\u{05b1}' | '\u{05b6}' => "%%%e",
        '\u{05b2}' | '\u{05b7}' => "%%%a",
        '\u{05b3}' | '\u{05b8}' | '\u{05c7}' => "%%%o",
        '\u{05b4}' => "%%%i",
        '\u{05b5}' => "%%%L",
        '\u{05b9}' | '\u{05ba}' => "%%%ō",
        '\u{05bb}' => "%%%u",
        '\u{05bc}' => "",
        '־' => " ",
        '׀' => "|",
        '׃' => ".",
        'א' | 'ע' => "",
        'ב' => "v",
        'ג' => "g",
        'ד' => "d",
        'ה' => "h",
        'ו' => "ṿ",
        'ז' => "z",
        'ח' => "cḥ",
        'ט' => "ṭ",
        'י' => "y",
        'ך' | 'כ' => "ch",
        'ל' => "l",
        'ם' | 'מ' => "m",
        'ן' | 'נ' => "n",
        'ס' => "s",
        'ף' | 'פ' => "f",
        'ץ' | 'צ' => "$$$",
        'ק' => "ḳ",
        'ר' => "r",
        'ש' => "Q",
        'ת' => "ṣ",
        _ => return None,
    })
}

fn map_characters(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        if let Some(replacement) = mapping(character) {
            output.push_str(replacement);
        } else {
            output.push(character);
        }
    }
    output
}

fn render_cluster(node: &Node, syllable: &Syllable, clusters: &[Cluster]) -> String {
    let mut text = strip_marks(&node.text(clusters));
    if node.has_sheva(clusters) && syllable.closed {
        text = text.replacen('\u{05b0}', "", 1);
    }
    if text.ends_with("ה\u{05bc}") {
        return text.replacen("ה\u{05bc}", "h", 1);
    }
    if syllable.final_syllable && !syllable.closed {
        for (find, replacement) in [("חַ", "ַח"), ("עַ", "ַע"), ("ה\u{05bc}ַ", "ַה\u{05bc}")]
        {
            if text.ends_with(find) {
                return text.replacen(find, replacement, 1);
            }
        }
    }
    for (find, replacement) in [
        ("ב\u{05bc}", "b"),
        ("ד\u{05bc}", "d"),
        ("כ\u{05bc}", "k"),
        ("ך\u{05bc}", "k"),
        ("פ\u{05bc}", "p"),
        ("ת\u{05bc}", "t"),
        ("ש\u{05c1}", "Q"),
        ("ש\u{05c2}", "ṡ"),
    ] {
        if text.contains(find) {
            return text.replacen(find, replacement, 1);
        }
    }
    if node.is_shureq(clusters) {
        text = text.replacen("ו\u{05bc}", "%%%u", 1);
    }
    text
}

fn render_mater(syllable: &Syllable, clusters: &[Cluster]) -> String {
    let mater = syllable
        .clusters
        .iter()
        .find(|node| node.is_mater(clusters))
        .unwrap();
    let Node::Cluster(index) = mater else {
        unreachable!()
    };
    let text = &clusters[*index].text;
    let previous = if *index > 0 {
        strip_marks(&clusters[index - 1].text)
    } else {
        String::new()
    };
    let mut output: String = syllable
        .clusters
        .iter()
        .filter(|node| !node.is_mater(clusters))
        .map(|node| render_cluster(node, syllable, clusters))
        .collect();
    if text.contains('־') {
        output.push('־');
    }
    if text.contains('י') {
        for (vowel, replacement) in [
            ('\u{05b4}', "%%%i"),
            ('\u{05b5}', "%%%L"),
            ('\u{05b6}', "%%%e"),
        ] {
            if previous.contains(vowel) {
                return output.replacen(vowel, replacement, 1);
            }
        }
    }
    if text.contains('ו') && previous.contains('\u{05b9}') {
        return output.replacen('\u{05b9}', "%%%ō", 1);
    }
    if text.contains('ה') && previous.contains('\u{05b8}') {
        return output.replacen('\u{05b8}', "%%%o", 1);
    }
    text.to_owned()
}

fn render_syllable(syllable: &Syllable, clusters: &[Cluster]) -> String {
    if syllable.clusters.iter().any(|node| node.is_mater(clusters)) {
        return map_characters(&render_mater(syllable, clusters));
    }
    let original = strip_marks(&syllable.text(clusters));
    let rendered: String = syllable
        .clusters
        .iter()
        .map(|node| map_characters(&render_cluster(node, syllable, clusters)))
        .collect();
    let output = strip_marks(&rendered);
    if syllable.final_syllable && original.contains("\u{05b8}יו") {
        return output.replacen("%%%oyṿ", "ov", 1);
    }
    if original.contains("\u{05b6}ה") {
        return output.replacen("%%%eh", "%%%e", 1);
    }
    if original.contains("\u{05b5}ה") {
        return output.replacen("%%%Lh", "%%%L", 1);
    }
    strip_marks(&output)
}

fn divine_name(input: &str) -> Output {
    let mut output = Output::default();
    if let Some(first) = input.chars().next().filter(|character| !hebrew(*character)) {
        output.push_unit(first.encode_utf16(&mut [0; 2])[0]);
    }
    output.push_str("X");
    if let Some(last) = input
        .chars()
        .next_back()
        .filter(|character| !hebrew(*character))
    {
        output.push_unit(*last.encode_utf16(&mut [0; 2]).last().unwrap());
    }
    output
}

fn render_word(input: &str) -> Result<Output, String> {
    let text = input.trim_matches(whitespace);
    let name: String = text
        .chars()
        .filter(|character| matches!(character, '\u{05d0}'..='\u{05f4}'))
        .collect();
    if name == "יהוה" {
        return Ok(divine_name(text));
    }
    let clusters = syllable::clusters(text);
    if clusters.iter().all(Cluster::is_not_hebrew) {
        return Ok(text.into());
    }
    let syllables = if text
        .chars()
        .any(|character| character.is_ascii_alphanumeric() || character == '_')
    {
        vec![Syllable {
            clusters: (0..clusters.len()).map(Node::Cluster).collect(),
            ..Syllable::default()
        }]
    } else {
        syllable::syllabify(&clusters, text.contains('־'))?
    };
    if name.contains("יהוה") {
        let mut output = Output::from(render_syllable(&syllables[0], &clusters));
        output.push_str("-");
        output.append(divine_name(text));
        return Ok(output);
    }
    Ok(syllables
        .iter()
        .map(|syllable| render_syllable(syllable, &clusters))
        .collect::<String>()
        .into())
}

pub fn transliterate_raw(input: &str) -> Result<Output, String> {
    if input.is_empty() {
        return Ok(Output::default());
    }
    let sequenced = normalized_sequence(input);
    let processed: String = words(&sequenced).into_iter().map(holem).collect();
    let words = words(&processed);
    if words.is_empty() {
        return Err("Cannot set properties of undefined (setting 'siblings')".to_owned());
    }
    let mut output = Output::default();
    for word in words {
        output.append(render_word(word)?);
        output.push_str(&word[word.trim_end_matches(whitespace).len()..]);
    }
    Ok(output)
}
