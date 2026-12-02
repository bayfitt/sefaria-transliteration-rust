use unicode_normalization::UnicodeNormalization;

pub fn whitespace(character: char) -> bool {
    matches!(character, '\u{0009}'..='\u{000d}' | ' ' | '\u{00a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}'
        | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub fn hebrew(character: char) -> bool {
    matches!(character, '\u{0590}'..='\u{05ff}' | '\u{fb1d}'..='\u{fb4f}')
}

pub fn accent(character: char) -> bool {
    matches!(character, '\u{0591}'..='\u{05ae}')
}

pub fn vowel(character: char) -> bool {
    matches!(character, '\u{05b1}'..='\u{05bb}' | '\u{05c7}')
}

pub fn sequence_position(character: char) -> u8 {
    match character {
        '\u{05d0}'..='\u{05f2}' => 0,
        '\u{05c1}' | '\u{05c2}' => 1,
        '\u{05bc}' | '\u{05bf}' => 2,
        '\u{05b0}'..='\u{05bb}' | '\u{05c7}' => 3,
        '\u{0591}'..='\u{05ae}' | '\u{05bd}' => 4,
        _ => 10,
    }
}

pub fn cluster_boundary(character: char) -> bool {
    matches!(character, '\u{05be}' | '\u{05c3}' | '\u{05c6}' | '\u{05d0}'..='\u{05f2}'
        | '\u{2000}'..='\u{206f}' | '\u{2e00}'..='\u{2e7f}'
        | '\'' | '!'..='/' | ':'..='@' | '['..='`' | '{'..='~')
}

pub fn split_before(input: &str, boundary: impl Fn(char) -> bool) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut start = 0;
    for (position, character) in input.char_indices() {
        if position != 0 && boundary(character) {
            pieces.push(&input[start..position]);
            start = position;
        }
    }
    pieces.push(&input[start..]);
    pieces
}

pub fn sequence(input: &str) -> String {
    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|character| sequence_position(*character));
    chars.into_iter().collect()
}

pub fn normalized_sequence(input: &str) -> String {
    let normalized: String = input.nfkd().collect();
    let mut normalized = normalized.trim_matches(whitespace).to_owned();
    if normalized.contains("\u{05b4}\u{05b7}") {
        normalized = normalized.replacen("\u{05b4}\u{05b7}", "\u{05b7}\u{05b4}", 1);
    } else if normalized.contains("\u{05b4}\u{05b8}") {
        normalized = normalized.replacen("\u{05b4}\u{05b8}", "\u{05b8}\u{05b4}", 1);
    }
    split_before(&normalized, |character| {
        matches!(character, '\u{05c0}' | '\u{05d0}'..='\u{05f2}')
    })
    .into_iter()
    .map(sequence)
    .collect()
}

pub fn words(input: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut start = 0;
    while start < input.len() {
        let remaining = &input[start..];
        let run_end = remaining
            .char_indices()
            .find(|(_, character)| whitespace(*character))
            .map_or(remaining.len(), |(position, _)| position);
        let run = &remaining[..run_end];
        let maqafs: Vec<usize> = run
            .match_indices('־')
            .map(|(position, _)| position)
            .collect();
        let end = if maqafs.len() >= 2 {
            maqafs[maqafs.len() - 2] + '־'.len_utf8()
        } else if let Some(position) = maqafs.last() {
            position + '־'.len_utf8()
        } else if let Some(position) = run.rfind('-') {
            position + 1
        } else {
            remaining[run_end..]
                .char_indices()
                .find(|(_, character)| !whitespace(*character))
                .map_or(remaining.len(), |(position, _)| run_end + position)
        };
        result.push(&remaining[..end]);
        start += end;
    }
    result
}

pub fn strip_marks(input: &str) -> String {
    input
        .chars()
        .filter(|character| !matches!(character, '\u{0591}'..='\u{05af}' | '\u{05bd}' | '\u{05bf}'))
        .collect()
}

pub fn holem(input: &str) -> String {
    let removed = input.replacen('\u{05ba}', "\u{05b9}", 1);
    let chars: Vec<char> = removed.chars().collect();
    let qualifies = |chars: &[char]| {
        chars.iter().enumerate().any(|(position, character)| {
            *character == 'ו'
                && chars.get(position + 1) == Some(&'\u{05b9}')
                && (position == 0
                    || !matches!(chars[position - 1], '\u{05b0}'..='\u{05bb}' | '\u{05c7}'))
        })
    };
    if !qualifies(&chars) {
        return removed;
    }
    let mut last_match = false;
    let stripped: Vec<char> = chars
        .iter()
        .copied()
        .filter(|character| {
            let matched = !last_match && accent(*character);
            last_match = matched;
            !matched
        })
        .collect();
    if !qualifies(&stripped) {
        return removed;
    }
    let mut output = String::with_capacity(removed.len());
    let mut position = 0;
    while position < chars.len() {
        if chars[position] == 'ו'
            && chars.get(position + 1) == Some(&'\u{05b9}')
            && (position == 0
                || !matches!(chars[position - 1], '\u{05b0}'..='\u{05bb}' | '\u{05c7}'))
        {
            output.push('\u{05b9}');
            output.push('ו');
            position += 2;
        } else {
            output.push(chars[position]);
            position += 1;
        }
    }
    output
}
