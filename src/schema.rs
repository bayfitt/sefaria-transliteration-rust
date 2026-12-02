use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::path::Path;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Key {
    VocalSheva,
    HatafSegol,
    HatafPatah,
    HatafQamats,
    Hiriq,
    Tsere,
    Segol,
    Patah,
    Qamats,
    Holam,
    HolamHaser,
    Qubuts,
    Dagesh,
    Maqaf,
    Paseq,
    SofPasuq,
    QamatsQatan,
    FurtivePatah,
    HiriqYod,
    TsereYod,
    SegolYod,
    Shureq,
    HolamVav,
    QamatsHe,
    PatahHe,
    SegolHe,
    TsereHe,
    MsSufx,
    Alef,
    BetDagesh,
    Bet,
    Gimel,
    GimelDagesh,
    Dalet,
    DaletDagesh,
    He,
    Vav,
    Zayin,
    Het,
    Tet,
    Yod,
    FinalKaf,
    Kaf,
    KafDagesh,
    Lamed,
    FinalMem,
    Mem,
    FinalNun,
    Nun,
    Samekh,
    Ayin,
    FinalPe,
    Pe,
    PeDagesh,
    FinalTsadi,
    Tsadi,
    Qof,
    Resh,
    Shin,
    Sin,
    Tav,
    TavDagesh,
    DivineName,
    DivineNameElohim,
    SyllableSeparator,
    Count,
}

const MAPPINGS: [(&str, &str); Key::Count as usize] = [
    ("VOCAL_SHEVA", "'"),
    ("HATAF_SEGOL", "%%%e"),
    ("HATAF_PATAH", "%%%a"),
    ("HATAF_QAMATS", "%%%o"),
    ("HIRIQ", "%%%i"),
    ("TSERE", "%%%L"),
    ("SEGOL", "%%%e"),
    ("PATAH", "%%%a"),
    ("QAMATS", "%%%o"),
    ("HOLAM", "%%%ō"),
    ("HOLAM_HASER", "ō"),
    ("QUBUTS", "%%%u"),
    ("DAGESH", ""),
    ("MAQAF", " "),
    ("PASEQ", "|"),
    ("SOF_PASUQ", "."),
    ("QAMATS_QATAN", "%%%o"),
    ("FURTIVE_PATAH", "%%%a"),
    ("HIRIQ_YOD", "%%%i"),
    ("TSERE_YOD", "%%%L"),
    ("SEGOL_YOD", "%%%e"),
    ("SHUREQ", "%%%u"),
    ("HOLAM_VAV", "%%%ō"),
    ("QAMATS_HE", "%%%o"),
    ("PATAH_HE", ""),
    ("SEGOL_HE", "%%%e"),
    ("TSERE_HE", "%%%L"),
    ("MS_SUFX", "ov"),
    ("ALEF", ""),
    ("BET_DAGESH", "b"),
    ("BET", "v"),
    ("GIMEL", "g"),
    ("GIMEL_DAGESH", ""),
    ("DALET", "d"),
    ("DALET_DAGESH", "d"),
    ("HE", "h"),
    ("VAV", "ṿ"),
    ("ZAYIN", "z"),
    ("HET", "cḥ"),
    ("TET", "ṭ"),
    ("YOD", "y"),
    ("FINAL_KAF", "ch"),
    ("KAF", "ch"),
    ("KAF_DAGESH", "k"),
    ("LAMED", "l"),
    ("FINAL_MEM", "m"),
    ("MEM", "m"),
    ("FINAL_NUN", "n"),
    ("NUN", "n"),
    ("SAMEKH", "s"),
    ("AYIN", ""),
    ("FINAL_PE", "f"),
    ("PE", "f"),
    ("PE_DAGESH", "p"),
    ("FINAL_TSADI", "$$$"),
    ("TSADI", "$$$"),
    ("QOF", "ḳ"),
    ("RESH", "r"),
    ("SHIN", "Q"),
    ("SIN", "ṡ"),
    ("TAV", "ṣ"),
    ("TAV_DAGESH", "t"),
    ("DIVINE_NAME", "X"),
    ("DIVINE_NAME_ELOHIM", ""),
    ("SYLLABLE_SEPARATOR", ""),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Options {
    pub long_vowels: bool,
    pub waw_shureq: bool,
    pub article: bool,
    pub sqnmlvy: bool,
    pub sheva_after_meteg: bool,
    pub sheva_with_meteg: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            long_vowels: true,
            waw_shureq: false,
            article: true,
            sqnmlvy: true,
            sheva_after_meteg: true,
            sheva_with_meteg: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Cleanup {
    pub rules: Vec<(String, String)>,
    pub remove_apostrophe: bool,
    pub vowels: HashSet<String>,
}

impl Cleanup {
    fn set_rules(&mut self, value: &Value) -> Result<(), String> {
        let rows = array(value, "cleanup rules")?;
        let mut seen = HashSet::new();
        let mut rules = Vec::new();
        for row in rows {
            let pair = array(row, "cleanup rule")?;
            if pair.len() != 2 {
                return Err("Each cleanup rule must be [find, replacement]".into());
            }
            let find = string(&pair[0], "cleanup find")?;
            let replacement = string(&pair[1], "cleanup replacement")?;
            if find.is_empty() || !seen.insert(find.to_owned()) {
                return Err("Cleanup finds must be nonempty and unique".into());
            }
            rules.push((find.to_owned(), replacement.to_owned()));
        }
        rules.sort_by_key(|(find, _)| std::cmp::Reverse(find.encode_utf16().count()));
        self.rules = rules;
        Ok(())
    }

    fn set_vowels(&mut self, value: &Value) -> Result<(), String> {
        let text = string(value, "cleanup vowels")?;
        let text = if text.is_empty() {
            "aeiouāēīōū"
        } else {
            text
        };
        self.vowels = text
            .to_lowercase()
            .chars()
            .map(|character| character.to_string())
            .collect();
        Ok(())
    }

    fn configure(&mut self, value: &Value) -> Result<(), String> {
        for (key, value) in object(value, "cleanup")? {
            match key.as_str() {
                "rules" => self.set_rules(value)?,
                "removeApostropheBeforeConsonants" => self.remove_apostrophe = boolean(value, key)?,
                "vowels" => self.set_vowels(value)?,
                _ => return Err(format!("Unknown cleanup key: {key}")),
            }
        }
        Ok(())
    }
}

impl Default for Cleanup {
    fn default() -> Self {
        Self {
            rules: [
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
            ]
            .into_iter()
            .map(|(find, replacement)| (find.to_owned(), replacement.to_owned()))
            .collect(),
            remove_apostrophe: true,
            vowels: "aeiouāēīōū"
                .chars()
                .map(|character| character.to_string())
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schema {
    values: [Cow<'static, str>; Key::Count as usize],
    pub(crate) options: Options,
    pub(crate) cleanup: Cleanup,
}

impl Default for Schema {
    fn default() -> Self {
        Self {
            values: MAPPINGS.map(|(_, value)| Cow::Borrowed(value)),
            options: Options::default(),
            cleanup: Cleanup::default(),
        }
    }
}

impl Schema {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("Cannot read schema: {error}"))?;
        Self::from_json(&text)
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        let value = unique_json(text)?;
        let mut schema = Self::default();
        let mut seen = HashSet::new();
        if value.is_array() {
            schema.rows(&value, &mut seen)?;
            return Ok(schema);
        }
        let root = object(&value, "schema")?;
        let formats = ["mapping", "rows", "values"]
            .iter()
            .filter(|key| root.contains_key(**key))
            .count();
        if formats != 1 {
            return Err("Schema must contain exactly one of mapping, rows, or values".into());
        }
        let rows = root.get("rows").or_else(|| root.get("values"));
        let sheet = rows.is_some_and(is_sheet);
        for (key, value) in root {
            match key.as_str() {
                "mapping" => {
                    for (name, value) in object(value, "mapping")? {
                        if mapping_index(name).is_none() {
                            return Err(format!("Unknown mapping key: {name}"));
                        }
                        schema.set(name, value, &mut seen)?;
                    }
                }
                "options" if !sheet => {
                    for (name, value) in object(value, "options")? {
                        if option_type(name).is_none() {
                            return Err(format!("Unknown or unsupported option: {name}"));
                        }
                        schema.set(name, value, &mut seen)?;
                    }
                }
                "rows" | "values" => schema.rows(value, &mut seen)?,
                "cleanup" if !sheet => schema.cleanup.configure(value)?,
                "source" | "range" if rows.is_some() => {
                    string(value, key)?;
                }
                _ => return Err(format!("Unknown or conflicting schema key: {key}")),
            }
        }
        Ok(schema)
    }

    pub(crate) fn get(&self, key: Key) -> &str {
        &self.values[key as usize]
    }

    fn set(&mut self, key: &str, value: &Value, seen: &mut HashSet<String>) -> Result<(), String> {
        if !seen.insert(key.to_owned()) {
            return Err(format!("Duplicate schema key: {key}"));
        }
        if let Some(index) = mapping_index(key) {
            let text = string(value, key)?;
            if (index == Key::HolamHaser as usize || index == Key::FurtivePatah as usize)
                && text != MAPPINGS[index].1
            {
                return Err(format!(
                    "{key} overrides are unsupported; use HOLAM or PATAH respectively"
                ));
            }
            self.values[index] = Cow::Owned(text.to_owned());
            return Ok(());
        }
        match key {
            "longVowels" => self.options.long_vowels = boolean(value, key)?,
            "wawShureq" => self.options.waw_shureq = boolean(value, key)?,
            "article" => self.options.article = boolean(value, key)?,
            "sqnmlvy" => self.options.sqnmlvy = boolean(value, key)?,
            "shevaAfterMeteg" => self.options.sheva_after_meteg = boolean(value, key)?,
            "shevaWithMeteg" => self.options.sheva_with_meteg = boolean(value, key)?,
            "DAGESH_CHAZAQ" | "qametsQatan" | "strict" => {
                if boolean(value, key)? {
                    return Err(format!("{key}=true is unsupported"));
                }
            }
            "allowNoNiqqud" => {
                if !boolean(value, key)? {
                    return Err("allowNoNiqqud=false is unsupported".into());
                }
            }
            "holemHaser" => {
                if string(value, key)? != "remove" {
                    return Err("Only holemHaser=remove is supported".into());
                }
            }
            "ADDITIONAL_FEATURES" | "ketivQeres" => {
                if !array(value, key)?.is_empty() {
                    return Err(format!("Nonempty {key} is unsupported"));
                }
            }
            "STRESS_MARKER" => {
                let marker = object(value, key)?;
                if marker.len() != 2
                    || marker.get("location") != Some(&Value::String(String::new()))
                    || marker.get("mark") != Some(&Value::String(String::new()))
                {
                    return Err("Only the empty location/mark STRESS_MARKER is supported".into());
                }
            }
            _ => return Err(format!("Unknown or unsupported schema key: {key}")),
        }
        Ok(())
    }

    fn rows(&mut self, value: &Value, seen: &mut HashSet<String>) -> Result<(), String> {
        let rows = array(value, "rows")?;
        let sheet = is_sheet(value);
        let active = if sheet {
            if rows.len() < 91 {
                return Err("Production export must include rows A1:D91 or more".into());
            }
            for (index, row) in rows.iter().enumerate() {
                let cells = array(row, "export row")?;
                if cells.len() > 4 {
                    return Err("Export rows may have at most four columns".into());
                }
                if !(2..72).contains(&index) && !(76..86).contains(&index) {
                    for (column, value) in cells.iter().enumerate() {
                        if (column != 1 || (index != 89 && index != 90)) && !value.is_null() {
                            string(value, "export metadata")?;
                        }
                    }
                    if cells.get(2).and_then(Value::as_str).is_some_and(|kind| {
                        matches!(
                            kind.to_ascii_lowercase().as_str(),
                            "string" | "boolean" | "json" | "number"
                        )
                    }) {
                        return Err(
                            "Typed schema rows outside export rows 3-72 are unsupported".into()
                        );
                    }
                }
            }
            &rows[2..72]
        } else {
            rows.as_slice()
        };
        for row in active {
            let cells = array(row, "schema row")?;
            if blank(cells) {
                continue;
            }
            if !(3..=4).contains(&cells.len()) {
                return Err("Schema rows must be [key, value, type, optional notes]".into());
            }
            let key = string(&cells[0], "schema row key")?;
            let kind = string(&cells[2], "schema row type")?.to_ascii_lowercase();
            let expected = if mapping_index(key).is_some() {
                Some("string")
            } else {
                option_type(key)
            };
            if expected != Some(kind.as_str()) {
                return Err(format!("Unknown key or incorrect row type for {key}"));
            }
            if let Some(notes) = cells.get(3) {
                if !notes.is_null() {
                    string(notes, "schema row notes")?;
                }
            }
            let decoded;
            let value = match kind.as_str() {
                "boolean" => {
                    decoded = Value::Bool(cell_boolean(&cells[1], key)?);
                    &decoded
                }
                "json" => {
                    decoded = unique_json(string(&cells[1], key)?)?;
                    &decoded
                }
                _ => &cells[1],
            };
            self.set(key, value, seen)?;
        }
        if sheet {
            let mut rules = Vec::new();
            for row in &rows[76..86] {
                let cells = array(row, "cleanup row")?;
                if blank(cells) {
                    continue;
                }
                if !(2..=4).contains(&cells.len()) {
                    return Err("Cleanup rows need find and replacement".into());
                }
                string(&cells[0], "cleanup find")?;
                string(&cells[1], "cleanup replacement")?;
                for notes in &cells[2..] {
                    if !notes.is_null() {
                        string(notes, "cleanup row notes")?;
                    }
                }
                rules.push(Value::Array(cells[..2].to_vec()));
            }
            self.cleanup.set_rules(&Value::Array(rules))?;
            self.cleanup.remove_apostrophe = cell_boolean(setting(rows, 89)?, "remove apostrophe")?;
            self.cleanup.set_vowels(setting(rows, 90)?)?;
        }
        Ok(())
    }
}

fn mapping_index(key: &str) -> Option<usize> {
    MAPPINGS.iter().position(|(name, _)| *name == key)
}

fn option_type(key: &str) -> Option<&'static str> {
    match key {
        "longVowels" | "wawShureq" | "article" | "sqnmlvy" | "shevaAfterMeteg"
        | "shevaWithMeteg" | "DAGESH_CHAZAQ" | "qametsQatan" | "strict" | "allowNoNiqqud" => {
            Some("boolean")
        }
        "holemHaser" => Some("string"),
        "ADDITIONAL_FEATURES" | "STRESS_MARKER" | "ketivQeres" => Some("json"),
        _ => None,
    }
}

fn is_sheet(value: &Value) -> bool {
    value.get(1).and_then(Value::as_array).is_some_and(|row| {
        row.first().and_then(Value::as_str) == Some("Schema key")
            && row.get(1).and_then(Value::as_str) == Some("Value")
            && row.get(2).and_then(Value::as_str) == Some("Type")
    })
}

fn blank(cells: &[Value]) -> bool {
    cells
        .iter()
        .all(|cell| cell.is_null() || cell.as_str() == Some(""))
}

fn setting(rows: &[Value], index: usize) -> Result<&Value, String> {
    rows[index]
        .as_array()
        .and_then(|row| row.get(1))
        .ok_or_else(|| format!("Missing setting in export row {}", index + 1))
}

fn string<'value>(value: &'value Value, name: &str) -> Result<&'value str, String> {
    value
        .as_str()
        .ok_or_else(|| format!("{name} must be a string"))
}

fn boolean(value: &Value, name: &str) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| format!("{name} must be a boolean"))
}

fn cell_boolean(value: &Value, name: &str) -> Result<bool, String> {
    if let Some(value) = value.as_bool() {
        return Ok(value);
    }
    match value.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        _ => Err(format!("{name} must be a boolean or a TRUE/FALSE cell")),
    }
}

fn object<'value>(
    value: &'value Value,
    name: &str,
) -> Result<&'value serde_json::Map<String, Value>, String> {
    value
        .as_object()
        .ok_or_else(|| format!("{name} must be an object"))
}

fn array<'value>(value: &'value Value, name: &str) -> Result<&'value Vec<Value>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{name} must be an array"))
}

struct Unique(Value);

impl<'de> Deserialize<'de> for Unique {
    fn deserialize<DeserializerType: Deserializer<'de>>(
        deserializer: DeserializerType,
    ) -> Result<Self, DeserializerType::Error> {
        struct UniqueVisitor;
        impl<'de> Visitor<'de> for UniqueVisitor {
            type Value = Unique;
            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter.write_str("JSON data with unique object keys")
            }
            fn visit_map<Access: MapAccess<'de>>(
                self,
                mut access: Access,
            ) -> Result<Unique, Access::Error> {
                let mut values = BTreeMap::new();
                while let Some((key, Unique(value))) = access.next_entry::<String, Unique>()? {
                    if values.insert(key.clone(), value).is_some() {
                        return Err(de::Error::custom(format!("Duplicate JSON key: {key}")));
                    }
                }
                Ok(Unique(Value::Object(values.into_iter().collect())))
            }
            fn visit_seq<Access: SeqAccess<'de>>(
                self,
                mut access: Access,
            ) -> Result<Unique, Access::Error> {
                let mut values = Vec::new();
                while let Some(Unique(value)) = access.next_element()? {
                    values.push(value);
                }
                Ok(Unique(Value::Array(values)))
            }
            fn visit_bool<Error: de::Error>(self, value: bool) -> Result<Unique, Error> {
                Ok(Unique(Value::Bool(value)))
            }
            fn visit_str<Error: de::Error>(self, value: &str) -> Result<Unique, Error> {
                Ok(Unique(Value::String(value.to_owned())))
            }
            fn visit_string<Error: de::Error>(self, value: String) -> Result<Unique, Error> {
                Ok(Unique(Value::String(value)))
            }
            fn visit_i64<Error: de::Error>(self, value: i64) -> Result<Unique, Error> {
                Ok(Unique(Value::from(value)))
            }
            fn visit_u64<Error: de::Error>(self, value: u64) -> Result<Unique, Error> {
                Ok(Unique(Value::from(value)))
            }
            fn visit_f64<Error: de::Error>(self, value: f64) -> Result<Unique, Error> {
                Ok(Unique(Value::from(value)))
            }
            fn visit_unit<Error: de::Error>(self) -> Result<Unique, Error> {
                Ok(Unique(Value::Null))
            }
        }
        deserializer.deserialize_any(UniqueVisitor)
    }
}

fn unique_json(text: &str) -> Result<Value, String> {
    let mut deserializer = serde_json::Deserializer::from_str(text);
    let Unique(value) =
        Unique::deserialize(&mut deserializer).map_err(|error| error.to_string())?;
    deserializer.end().map_err(|error| error.to_string())?;
    Ok(value)
}
