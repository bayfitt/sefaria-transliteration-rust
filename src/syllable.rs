use crate::unicode::{
    accent, cluster_boundary, hebrew, sequence, sequence_position, split_before, vowel,
};

#[derive(Clone, Debug)]
pub struct Cluster {
    pub text: String,
}

impl Cluster {
    pub fn has_sheva(&self) -> bool {
        self.text.contains('\u{05b0}')
    }

    pub fn has_short_vowel(&self) -> bool {
        self.text
            .contains(['\u{05b4}', '\u{05b6}', '\u{05b7}', '\u{05bb}', '\u{05c7}'])
    }

    pub fn has_long_vowel(&self) -> bool {
        self.text
            .contains(['\u{05b5}', '\u{05b8}', '\u{05b9}', '\u{05ba}'])
    }

    pub fn has_half_vowel(&self) -> bool {
        self.text.contains(['\u{05b1}', '\u{05b2}', '\u{05b3}'])
    }

    pub fn has_vowel(&self) -> bool {
        self.has_short_vowel() || self.has_long_vowel() || self.has_half_vowel()
    }

    pub fn is_not_hebrew(&self) -> bool {
        !self.text.chars().any(hebrew)
    }

    pub fn is_punctuation(&self) -> bool {
        !self.text.is_empty()
            && self
                .text
                .chars()
                .all(|character| matches!(character, '־' | '׀' | '׃' | '׆'))
    }
}

#[derive(Clone, Debug)]
pub enum Node {
    Cluster(usize),
    Syllable(Syllable),
}

#[derive(Clone, Debug, Default)]
pub struct Syllable {
    pub clusters: Vec<Node>,
    pub closed: bool,
    pub final_syllable: bool,
    pub accented: bool,
}

impl Node {
    pub fn text(&self, clusters: &[Cluster]) -> String {
        match self {
            Self::Cluster(index) => clusters[*index].text.clone(),
            Self::Syllable(syllable) => syllable.text(clusters),
        }
    }

    pub fn cluster<'context>(&self, clusters: &'context [Cluster]) -> Option<&'context Cluster> {
        match self {
            Self::Cluster(index) => Some(&clusters[*index]),
            Self::Syllable(_) => None,
        }
    }

    pub fn has_vowel(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::has_vowel)
    }

    pub fn has_sheva(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::has_sheva)
    }

    pub fn has_short_vowel(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::has_short_vowel)
    }

    pub fn has_long_vowel(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::has_long_vowel)
    }

    pub fn has_half_vowel(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::has_half_vowel)
    }

    pub fn is_not_hebrew(&self, clusters: &[Cluster]) -> bool {
        self.cluster(clusters).is_some_and(Cluster::is_not_hebrew)
    }

    pub fn is_shureq(&self, clusters: &[Cluster]) -> bool {
        match self {
            Self::Cluster(index) => {
                let cluster = &clusters[*index];
                !cluster.has_vowel()
                    && !cluster.has_sheva()
                    && (*index == 0 || !clusters[index - 1].has_vowel())
                    && cluster.text.contains("ו\u{05bc}")
            }
            Self::Syllable(_) => false,
        }
    }

    pub fn is_mater(&self, clusters: &[Cluster]) -> bool {
        let Self::Cluster(index) = self else {
            return false;
        };
        let cluster = &clusters[*index];
        if cluster.has_vowel()
            || cluster.has_sheva()
            || self.is_shureq(clusters)
            || (index + 1 < clusters.len() && Self::Cluster(index + 1).is_shureq(clusters))
        {
            return false;
        }
        let chars: Vec<char> = cluster.text.chars().collect();
        if !chars.iter().enumerate().any(|(position, character)| {
            matches!(character, 'ה' | 'י' | 'ו') && chars.get(position + 1) != Some(&'\u{05bc}')
        }) {
            return false;
        }
        let previous = if *index > 0 {
            clusters[index - 1].text.as_str()
        } else {
            ""
        };
        (cluster.text.contains('ה') && previous.contains('\u{05b8}'))
            || (cluster.text.contains('ו') && previous.contains('\u{05b9}'))
            || (cluster.text.contains('י')
                && previous.contains(['\u{05b4}', '\u{05b5}', '\u{05b6}']))
    }

    pub fn has_meteg(&self, clusters: &[Cluster]) -> bool {
        let Self::Cluster(index) = self else {
            return false;
        };
        if !clusters[*index].text.contains('\u{05bd}') {
            return false;
        }
        for cluster in &clusters[index + 1..] {
            if cluster.text.contains('\u{05bd}') {
                return true;
            }
            if cluster.text.contains('׃') {
                return false;
            }
        }
        true
    }
}

impl Syllable {
    pub fn text(&self, clusters: &[Cluster]) -> String {
        self.clusters
            .iter()
            .map(|node| node.text(clusters))
            .collect()
    }
}

pub fn clusters(input: &str) -> Vec<Cluster> {
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let special = chars.windows(4).find(|window| {
        matches!(window[0].1, '\u{05b8}' | '\u{05b7}')
            && window[1].1 == '\u{05b4}'
            && (accent(window[2].1) || window[2].1 == '\u{05bd}')
            && window[3].1 == 'ם'
    });
    let (body, ending) = if let Some(window) = special {
        let mut body = input[..window[0].0].to_owned();
        body.push(window[0].1);
        body.push(window[2].1);
        (body, Some(format!("\u{05b4}{}", &input[window[3].0..])))
    } else {
        (input.to_owned(), None)
    };
    let mut result: Vec<Cluster> = split_before(&body, cluster_boundary)
        .into_iter()
        .map(|part| Cluster {
            text: sequence(part),
        })
        .collect();
    if let Some(text) = ending {
        result.push(Cluster { text });
    }
    result
}

fn finish(buffer: &mut Vec<Node>, result: &mut Vec<Node>, closed: bool) {
    result.push(Node::Syllable(Syllable {
        clusters: std::mem::take(buffer),
        closed,
        ..Syllable::default()
    }));
}

fn final_group(reversed: Vec<Node>, clusters: &[Cluster]) -> Vec<Node> {
    let mut position = 0;
    let mut candidate = &reversed[position];
    let mut buffer = vec![candidate.clone()];
    if candidate
        .cluster(clusters)
        .is_some_and(Cluster::is_punctuation)
        && reversed.len() > 1
    {
        position += 1;
        candidate = &reversed[position];
        buffer.insert(0, candidate.clone());
    }
    let mut found_vowel = candidate.has_vowel(clusters);
    if !found_vowel && candidate.is_shureq(clusters) {
        position += 1;
        if let Some(previous) = reversed.get(position) {
            buffer.insert(0, previous.clone());
        }
        found_vowel = true;
    }
    position += 1;
    while !found_vowel {
        let Some(previous) = reversed.get(position) else {
            break;
        };
        buffer.insert(0, previous.clone());
        if previous.is_shureq(clusters) {
            position += 1;
            if let Some(before_shureq) = reversed.get(position) {
                buffer.insert(0, before_shureq.clone());
            }
            found_vowel = true;
        } else {
            found_vowel = previous.has_vowel(clusters);
        }
        position += 1;
        if position > reversed.len() {
            break;
        }
    }
    let text = candidate.text(clusters);
    let last_is_vowel = text
        .chars()
        .rfind(|character| sequence_position(*character) != 4)
        .is_some_and(vowel);
    let previous_has_sheva = match candidate {
        Node::Cluster(index) => *index > 0 && clusters[index - 1].has_sheva(),
        Node::Syllable(_) => false,
    };
    let chars: Vec<char> = text.chars().collect();
    let plain_he = chars
        .iter()
        .enumerate()
        .any(|(index, character)| *character == 'ה' && chars.get(index + 1) != Some(&'\u{05bc}'));
    let closed = !candidate.is_shureq(clusters)
        && !candidate.is_mater(clusters)
        && (!text.contains('א') || previous_has_sheva)
        && !plain_he
        && !last_is_vowel;
    let mut result = vec![Node::Syllable(Syllable {
        clusters: buffer,
        closed,
        ..Syllable::default()
    })];
    result.extend_from_slice(&reversed[position.min(reversed.len())..]);
    result
}

fn sheva_groups(
    nodes: Vec<Node>,
    clusters: &[Cluster],
    options: &crate::schema::Options,
) -> Vec<Node> {
    let mut result = Vec::new();
    let mut buffer: Vec<Node> = Vec::new();
    let mut sheva = false;
    for (position, node) in nodes.iter().enumerate() {
        if matches!(node, Node::Syllable(_)) {
            result.push(node.clone());
            continue;
        }
        let has_sheva = node.has_sheva(clusters);
        if sheva && has_sheva {
            finish(&mut buffer, &mut result, false);
            buffer.insert(0, node.clone());
            continue;
        }
        if has_sheva && node.has_meteg(clusters) && options.sheva_with_meteg {
            buffer.insert(0, node.clone());
            finish(&mut buffer, &mut result, false);
            continue;
        }
        let first = node.text(clusters).chars().next();
        let preceding = position
            .checked_sub(1)
            .map(|index| nodes[index].text(clusters));
        let preceding_first = preceding.as_deref().and_then(|text| text.chars().next());
        if !sheva
            && has_sheva
            && (first != preceding_first
                || nodes
                    .get(position + 1)
                    .is_some_and(|next| next.has_short_vowel(clusters)))
        {
            sheva = true;
            buffer.insert(0, node.clone());
            continue;
        }
        if sheva && (node.has_short_vowel(clusters) || node.has_half_vowel(clusters)) {
            if options.sheva_after_meteg && node.has_meteg(clusters) {
                finish(&mut buffer, &mut result, false);
                buffer.insert(0, node.clone());
                continue;
            }
            let start = buffer[0].text(clusters);
            let text = node.text(clusters);
            if start.contains('\u{05bc}') {
                finish(&mut buffer, &mut result, false);
            } else if ((options.sqnmlvy || (options.sheva_after_meteg && node.has_meteg(clusters)))
                && start.contains(['ש', 'ס', 'צ', 'ק', 'נ', 'מ', 'ל', 'ו', 'י'])
                && text.contains("וַ"))
                || (options.article && start.contains(['י', 'ל', 'מ']) && text.contains("הַ"))
            {
                finish(&mut buffer, &mut result, false);
                result.push(Node::Syllable(Syllable {
                    clusters: vec![node.clone()],
                    ..Syllable::default()
                }));
                sheva = false;
                continue;
            }
            buffer.insert(0, node.clone());
            finish(&mut buffer, &mut result, true);
            sheva = false;
            continue;
        }
        if sheva && node.has_long_vowel(clusters) {
            if options.long_vowels || (node.has_meteg(clusters) && options.sheva_after_meteg) {
                finish(&mut buffer, &mut result, false);
                result.push(node.clone());
            } else {
                buffer.insert(0, node.clone());
                finish(&mut buffer, &mut result, true);
            }
            sheva = false;
            continue;
        }
        if sheva && node.is_shureq(clusters) {
            if !options.waw_shureq
                && (!options.sheva_after_meteg || !node.has_meteg(clusters))
                && position == nodes.len() - 1
            {
                buffer.insert(0, node.clone());
                finish(&mut buffer, &mut result, true);
            } else {
                finish(&mut buffer, &mut result, false);
                result.push(node.clone());
                sheva = false;
            }
            continue;
        }
        if sheva && node.is_mater(clusters) && options.long_vowels {
            finish(&mut buffer, &mut result, false);
            result.push(node.clone());
            sheva = false;
            continue;
        }
        if sheva && !node.has_vowel(clusters) {
            buffer.insert(0, node.clone());
            continue;
        }
        result.push(node.clone());
    }
    if !buffer.is_empty() {
        finish(&mut buffer, &mut result, false);
    }
    result
}

fn shureq_groups(nodes: Vec<Node>, clusters: &[Cluster]) -> Vec<Node> {
    let mut result = Vec::new();
    let mut position = 0;
    while position < nodes.len() {
        let node = &nodes[position];
        if node.is_shureq(clusters) {
            let mut buffer = vec![node.clone()];
            if let Some(previous) = nodes.get(position + 1) {
                buffer.insert(0, previous.clone());
            }
            finish(&mut buffer, &mut result, false);
            position += 2;
        } else {
            result.push(node.clone());
            position += 1;
        }
    }
    result
}

fn mater_groups(nodes: Vec<Node>, clusters: &[Cluster]) -> Result<Vec<Node>, String> {
    let mut result = Vec::new();
    let mut buffer = Vec::new();
    let mut position = 0;
    while position < nodes.len() {
        let node = &nodes[position];
        if matches!(node, Node::Syllable(_)) {
            result.push(node.clone());
            position += 1;
            continue;
        }
        if node.is_mater(clusters) {
            buffer.insert(0, node.clone());
            let Some(previous) = nodes.get(position + 1) else {
                return Err(
                    "Cannot read properties of undefined (reading 'hasShortVowel')".to_owned(),
                );
            };
            if let Node::Syllable(syllable) = previous {
                buffer.splice(0..0, syllable.clusters.clone());
            } else {
                buffer.insert(0, previous.clone());
            }
            finish(&mut buffer, &mut result, false);
            position += 2;
        } else if !node.has_vowel(clusters) && node.text(clusters).contains('א') {
            buffer.insert(0, node.clone());
            if let Some(previous) = nodes.get(position + 1) {
                if matches!(previous, Node::Syllable(_)) {
                    result.push(node.clone());
                    position += 1;
                    continue;
                }
                buffer.insert(0, previous.clone());
            }
            finish(&mut buffer, &mut result, false);
            position += 2;
        } else {
            result.push(node.clone());
            position += 1;
        }
    }
    result.reverse();
    Ok(result)
}

fn accents(syllables: &mut [Syllable], clusters: &[Cluster], construct: bool) {
    let texts: Vec<String> = syllables
        .iter()
        .map(|syllable| syllable.text(clusters))
        .collect();
    for position in 0..syllables.len() {
        if syllables[position].accented {
            continue;
        }
        let text = &texts[position];
        if position > 0
            && text.contains("\u{05b4}ם")
            && (texts[position - 1].contains("לָ") || texts[position - 1].contains("לַ"))
        {
            syllables[position - 1].accented = true;
            continue;
        }
        let final_syllable = syllables[position].final_syllable;
        let previous = |character| {
            (0..position)
                .rev()
                .find(|index| texts[*index].contains(character))
        };
        let next =
            |character| (position + 1..texts.len()).find(|index| texts[*index].contains(character));
        if text.contains('\u{0592}') {
            if let Some(index) = final_syllable.then(|| previous('\u{0592}')).flatten() {
                syllables[index].accented = true;
            } else {
                syllables[position].accented = true;
            }
            continue;
        }
        if text.contains('\u{05ae}') && final_syllable {
            if let Some(index) = previous('\u{0598}') {
                syllables[index].accented = true;
                continue;
            }
        }
        if text.contains('\u{0598}') {
            syllables[position].accented = false;
            continue;
        }
        if final_syllable
            && text.contains('\u{0599}')
            && (previous('\u{0599}').is_some() || previous('\u{05a8}').is_some())
        {
            continue;
        }
        if text.contains('\u{05a9}') {
            let index = previous('\u{05a9}').unwrap_or(position);
            syllables[index].accented = true;
            continue;
        }
        if text.contains('\u{05a0}') {
            let index = next('\u{05a0}').unwrap_or(position);
            syllables[index].accented = true;
            continue;
        }
        if text.contains('\u{05ab}') {
            let index = next('\u{05a5}').unwrap_or(position);
            syllables[index].accented = true;
            continue;
        }
        if text.contains('\u{05ad}') && position + 1 < syllables.len() {
            syllables.last_mut().unwrap().accented = true;
            continue;
        }
        if text.contains('\u{059d}') {
            syllables[position].accented = false;
            continue;
        }
        syllables[position].accented = syllables[position].clusters.iter().any(|node| {
            node.cluster(clusters).is_some_and(|cluster| {
                cluster.text.chars().any(accent)
                    || (cluster.text.contains('\u{05bd}') && !node.has_meteg(clusters))
            })
        });
    }
    if !construct && !syllables.iter().any(|syllable| syllable.accented) {
        syllables.last_mut().unwrap().accented = true;
    }
}

pub fn syllabify(
    clusters: &[Cluster],
    construct: bool,
    options: &crate::schema::Options,
) -> Result<Vec<Syllable>, String> {
    let mut hebrew: Vec<Node> = (0..clusters.len())
        .map(Node::Cluster)
        .filter(|node| !node.is_not_hebrew(clusters))
        .collect();
    hebrew.reverse();
    let grouped = final_group(hebrew, clusters);
    let grouped = sheva_groups(grouped, clusters, options);
    let grouped = shureq_groups(grouped, clusters);
    let grouped = mater_groups(grouped, clusters)?;
    let mut syllables: Vec<Syllable> = grouped
        .into_iter()
        .map(|node| match node {
            Node::Syllable(syllable) => syllable,
            cluster => Syllable {
                clusters: vec![cluster],
                ..Syllable::default()
            },
        })
        .collect();
    syllables.last_mut().unwrap().final_syllable = true;
    for position in 0..syllables.len() - 1 {
        if !syllables[position].closed {
            let short_vowel = syllables[position]
                .clusters
                .iter()
                .any(|node| node.has_short_vowel(clusters));
            let no_vowels = syllables[position]
                .clusters
                .iter()
                .filter(|node| !node.has_vowel(clusters))
                .count();
            let closed = (short_vowel || no_vowels != 1)
                && syllables[position + 1]
                    .clusters
                    .first()
                    .is_some_and(|node| node.text(clusters).contains('\u{05bc}'));
            syllables[position].closed = closed;
        }
    }
    accents(&mut syllables, clusters, construct);
    let non_hebrew: Vec<usize> = (0..clusters.len())
        .filter(|index| clusters[*index].is_not_hebrew())
        .collect();
    if !non_hebrew.is_empty() {
        let mut position = 0;
        if non_hebrew[0] == 0 {
            let mut leading = vec![Node::Cluster(0)];
            while position + 1 < non_hebrew.len() && non_hebrew[position + 1] == 1 {
                position += 1;
                leading.push(Node::Cluster(non_hebrew[position]));
            }
            syllables[0].clusters.splice(0..0, leading);
            position += 1;
        }
        let last = syllables.last_mut().unwrap();
        last.clusters.extend(
            non_hebrew[position..]
                .iter()
                .map(|index| Node::Cluster(*index)),
        );
    }
    Ok(syllables)
}
