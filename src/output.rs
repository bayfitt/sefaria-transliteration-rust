#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Output {
    units: Vec<u16>,
}

impl Output {
    pub fn push_str(&mut self, text: &str) {
        self.units.extend(text.encode_utf16());
    }

    pub(crate) fn push_unit(&mut self, unit: u16) {
        self.units.push(unit);
    }

    pub(crate) fn append(&mut self, other: Self) {
        self.units.extend(other.units);
    }

    pub fn to_utf8(&self) -> Result<String, std::string::FromUtf16Error> {
        String::from_utf16(&self.units)
    }

    pub fn to_json(&self) -> String {
        if let Ok(text) = self.to_utf8() {
            return serde_json::to_string(&text).unwrap();
        }
        let mut output = String::from("\"");
        for decoded in char::decode_utf16(self.units.iter().copied()) {
            match decoded {
                Ok(character) => {
                    let quoted = serde_json::to_string(&character.to_string()).unwrap();
                    output.push_str(&quoted[1..quoted.len() - 1]);
                }
                Err(error) => output.push_str(&format!("\\u{:04x}", error.unpaired_surrogate())),
            }
        }
        output.push('"');
        output
    }

    pub fn reader_unresolved(&self) -> bool {
        self.units
            .iter()
            .all(|unit| char::from_u32(u32::from(*unit)).is_some_and(crate::unicode::whitespace))
            || self
                .units
                .iter()
                .any(|unit| (0x05d0..=0x05ea).contains(unit))
            || self
                .units
                .windows(3)
                .any(|units| units == [0x25; 3] || units == [0x24; 3] || units == [0x5e; 3])
    }

    pub(crate) fn cleanup(self, settings: &crate::schema::Cleanup) -> Self {
        if let Ok(text) = self.to_utf8() {
            return Self::from(crate::cleanup::apply(&text, settings));
        }
        let mut output = Self::default();
        let mut buffer = String::new();
        for decoded in char::decode_utf16(self.units) {
            match decoded {
                Ok(character) => buffer.push(character),
                Err(error) => {
                    output.push_str(&crate::cleanup::apply(&buffer, settings));
                    buffer.clear();
                    output.push_unit(error.unpaired_surrogate());
                }
            }
        }
        output.push_str(&crate::cleanup::apply(&buffer, settings));
        output
    }
}

impl From<String> for Output {
    fn from(text: String) -> Self {
        Self {
            units: text.encode_utf16().collect(),
        }
    }
}

impl From<&str> for Output {
    fn from(text: &str) -> Self {
        Self {
            units: text.encode_utf16().collect(),
        }
    }
}
