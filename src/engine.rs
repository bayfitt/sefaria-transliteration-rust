use crate::schema::{Key, Schema};
use crate::syllable::{self, Cluster, Node, Syllable};
use crate::unicode::{hebrew, holem, normalized_sequence, strip_marks, whitespace, words};
use crate::Output;

fn mapping(character: char) -> Option<Key> {
    use Key::*;
    Some(match character {
        '\u{05b0}' => VocalSheva,
        '\u{05b1}' => HatafSegol,
        '\u{05b2}' => HatafPatah,
        '\u{05b3}' => HatafQamats,
        '\u{05b4}' => Hiriq,
        '\u{05b5}' => Tsere,
        '\u{05b6}' => Segol,
        '\u{05b7}' => Patah,
        '\u{05b8}' => Qamats,
        '\u{05b9}' | '\u{05ba}' => Holam,
        '\u{05bb}' => Qubuts,
        '\u{05bc}' => Dagesh,
        '\u{05c7}' => QamatsQatan,
        '־' => Maqaf,
        '׀' => Paseq,
        '׃' => SofPasuq,
        'א' => Alef,
        'ב' => Bet,
        'ג' => Gimel,
        'ד' => Dalet,
        'ה' => He,
        'ו' => Vav,
        'ז' => Zayin,
        'ח' => Het,
        'ט' => Tet,
        'י' => Yod,
        'ך' => FinalKaf,
        'כ' => Kaf,
        'ל' => Lamed,
        'ם' => FinalMem,
        'מ' => Mem,
        'ן' => FinalNun,
        'נ' => Nun,
        'ס' => Samekh,
        'ע' => Ayin,
        'ף' => FinalPe,
        'פ' => Pe,
        'ץ' => FinalTsadi,
        'צ' => Tsadi,
        'ק' => Qof,
        'ר' => Resh,
        'ש' => Shin,
        'ת' => Tav,
        _ => return None,
    })
}

fn map_characters(input: &str, schema: &Schema) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        if let Some(replacement) = mapping(character) {
            output.push_str(schema.get(replacement));
        } else {
            output.push(character);
        }
    }
    output
}

fn replace_first(input: &str, needle: &str, replacement: &str) -> String {
    if !replacement.contains('$') {
        return input.replacen(needle, replacement, 1);
    }
    let Some(position) = input.find(needle) else {
        return input.to_owned();
    };
    let prefix = &input[..position];
    let suffix = &input[position + needle.len()..];
    let mut output = prefix.to_owned();
    let mut characters = replacement.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '$' {
            match characters.peek() {
                Some('$') => output.push('$'),
                Some('&') => output.push_str(needle),
                Some('`') => output.push_str(prefix),
                Some('\'') => output.push_str(suffix),
                _ => {
                    output.push('$');
                    continue;
                }
            }
            characters.next();
        } else {
            output.push(character);
        }
    }
    output.push_str(suffix);
    output
}

fn render_cluster(
    node: &Node,
    syllable: &Syllable,
    clusters: &[Cluster],
    schema: &Schema,
) -> String {
    let mut text = strip_marks(&node.text(clusters));
    if node.has_sheva(clusters) && syllable.closed {
        text = text.replacen('\u{05b0}', "", 1);
    }
    if text.ends_with("ה\u{05bc}") {
        return replace_first(&text, "ה\u{05bc}", schema.get(Key::He));
    }
    if syllable.final_syllable && !syllable.closed {
        for (find, replacement) in [("חַ", "ַח"), ("עַ", "ַע"), ("ה\u{05bc}ַ", "ַה\u{05bc}")]
        {
            if text.ends_with(find) {
                return text.replacen(find, replacement, 1);
            }
        }
    }
    for (find, key) in [
        ("ב\u{05bc}", Key::BetDagesh),
        ("ג\u{05bc}", Key::GimelDagesh),
        ("ד\u{05bc}", Key::DaletDagesh),
        ("כ\u{05bc}", Key::KafDagesh),
        ("ך\u{05bc}", Key::KafDagesh),
        ("פ\u{05bc}", Key::PeDagesh),
        ("ת\u{05bc}", Key::TavDagesh),
        ("ש\u{05c1}", Key::Shin),
        ("ש\u{05c2}", Key::Sin),
    ] {
        let replacement = schema.get(key);
        if (!replacement.is_empty() || matches!(key, Key::Shin | Key::Sin)) && text.contains(find) {
            return replace_first(&text, find, replacement);
        }
    }
    if node.is_shureq(clusters) {
        text = replace_first(&text, "ו\u{05bc}", schema.get(Key::Shureq));
    }
    text
}

fn render_mater(syllable: &Syllable, clusters: &[Cluster], schema: &Schema) -> String {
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
        .map(|node| render_cluster(node, syllable, clusters, schema))
        .collect();
    if text.contains('־') {
        output.push('־');
    }
    if text.contains('י') {
        for (vowel, key) in [
            ('\u{05b4}', Key::HiriqYod),
            ('\u{05b5}', Key::TsereYod),
            ('\u{05b6}', Key::SegolYod),
        ] {
            if previous.contains(vowel) {
                return replace_first(&output, &vowel.to_string(), schema.get(key));
            }
        }
    }
    if text.contains('ו') && previous.contains('\u{05b9}') {
        return replace_first(&output, "\u{05b9}", schema.get(Key::HolamVav));
    }
    if text.contains('ה') && previous.contains('\u{05b8}') {
        return replace_first(&output, "\u{05b8}", schema.get(Key::QamatsHe));
    }
    text.to_owned()
}

fn render_syllable(syllable: &Syllable, clusters: &[Cluster], schema: &Schema) -> String {
    if syllable.clusters.iter().any(|node| node.is_mater(clusters)) {
        return map_characters(&render_mater(syllable, clusters, schema), schema);
    }
    let original = strip_marks(&syllable.text(clusters));
    let rendered: String = syllable
        .clusters
        .iter()
        .map(|node| map_characters(&render_cluster(node, syllable, clusters, schema), schema))
        .collect();
    let output = strip_marks(&rendered);
    if syllable.final_syllable && original.contains("\u{05b8}יו") {
        let pattern = [
            schema.get(Key::Qamats),
            schema.get(Key::Yod),
            schema.get(Key::Vav),
        ]
        .concat();
        return replace_first(&output, &pattern, schema.get(Key::MsSufx));
    }
    for (find, vowel, replacement) in [
        ("\u{05b6}ה", Key::Segol, Key::SegolHe),
        ("\u{05b5}ה", Key::Tsere, Key::TsereHe),
        ("\u{05b7}ה", Key::Patah, Key::PatahHe),
    ] {
        if !schema.get(replacement).is_empty() && original.contains(find) {
            let pattern = [schema.get(vowel), schema.get(Key::He)].concat();
            return replace_first(&output, &pattern, schema.get(replacement));
        }
    }
    strip_marks(&output)
}

fn divine_name(input: &str, schema: &Schema) -> Output {
    let mut output = Output::default();
    if let Some(first) = input.chars().next().filter(|character| !hebrew(*character)) {
        output.push_unit(first.encode_utf16(&mut [0; 2])[0]);
    }
    let elohim = schema.get(Key::DivineNameElohim);
    output.push_str(if !elohim.is_empty() && input.contains('\u{05b4}') {
        elohim
    } else {
        schema.get(Key::DivineName)
    });
    if let Some(last) = input
        .chars()
        .next_back()
        .filter(|character| !hebrew(*character))
    {
        output.push_unit(*last.encode_utf16(&mut [0; 2]).last().unwrap());
    }
    output
}

fn render_word(input: &str, schema: &Schema) -> Result<Output, String> {
    let text = input.trim_matches(whitespace);
    let name: String = text
        .chars()
        .filter(|character| matches!(character, '\u{05d0}'..='\u{05f4}'))
        .collect();
    if name == "יהוה" {
        return Ok(divine_name(text, schema));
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
        syllable::syllabify(&clusters, text.contains('־'), &schema.options)?
    };
    if name.contains("יהוה") {
        let mut output = Output::from(render_syllable(&syllables[0], &clusters, schema));
        output.push_str("-");
        output.append(divine_name(text, schema));
        return Ok(output);
    }
    let separator = schema.get(Key::SyllableSeparator);
    let mut output = String::new();
    for (index, syllable) in syllables.iter().enumerate() {
        let rendered = render_syllable(syllable, &clusters, schema);
        if index != 0 && !separator.is_empty() && !rendered.contains(separator) {
            output.push_str(separator);
        }
        output.push_str(&rendered);
    }
    Ok(output.into())
}

pub fn transliterate_raw(input: &str, schema: &Schema) -> Result<Output, String> {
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
        output.append(render_word(word, schema)?);
        output.push_str(&word[word.trim_end_matches(whitespace).len()..]);
    }
    Ok(output)
}
