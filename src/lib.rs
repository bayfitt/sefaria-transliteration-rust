mod cleanup;
mod engine;
mod output;
mod schema;
mod syllable;
mod unicode;

pub use output::Output;
pub use schema::Schema;

fn default_schema() -> &'static Schema {
    static SCHEMA: std::sync::OnceLock<Schema> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(Schema::default)
}

pub const READER_METADATA: &str = "{\"engine\":\"hebrew-transliteration@2.11.0\",\"schema\":\"bca35bddc3e4c8046698f9b85da9529a048f5be098a5c94ffcfd55c5104856cf\",\"wrapper\":\"84a97d25de62d1ab060a26a10a2ea68cfaffdfa40f79375c0b9912c619cbdee9\",\"library\":\"adb01866a26bd964b86d941c98368edc7568a23da67da6ddbfa2c4b9d920a0eb\"}";

pub fn transliterate(input: &str) -> Result<Output, String> {
    default_schema().transliterate(input)
}

pub fn transliterate_raw(input: &str) -> Result<Output, String> {
    default_schema().transliterate_raw(input)
}

impl Schema {
    pub fn transliterate(&self, input: &str) -> Result<Output, String> {
        self.transliterate_raw(input)
            .map(|output| output.cleanup(&self.cleanup))
    }

    pub fn transliterate_raw(&self, input: &str) -> Result<Output, String> {
        engine::transliterate_raw(input, self)
    }
}
