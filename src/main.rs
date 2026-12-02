use std::io::{self, BufRead, Write};

use sefaria_transliteration::{Output, Schema, READER_METADATA};

fn run() -> Result<(), String> {
    let mut raw = false;
    let mut diagnostic = false;
    let mut reader_stream = false;
    let mut schema_path = None;
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--raw" => raw = true,
            "--diagnostic" => diagnostic = true,
            "--reader-stream" => reader_stream = true,
            "--schema" => {
                if schema_path.is_some() {
                    return Err("--schema may only be specified once".into());
                }
                let path = arguments
                    .next()
                    .filter(|path| !path.starts_with('-'))
                    .ok_or("--schema requires a JSON file path")?;
                schema_path = Some(path);
            }
            "--help" | "-h" => {
                eprintln!("Usage: sefaria-transliteration [--schema PATH] [--raw] [--diagnostic] | --reader-stream\nReads one JSON array of strings/null per stdin line; writes one result array per line.\n--schema loads and validates a JSON mapping/options/cleanup configuration once at startup.\nSupports compact mapping objects, typed mapping rows, and the documented production export.\nUnknown/duplicate keys, hooks, invalid types and unsupported options are rejected.\n--raw omits house cleanup. --diagnostic returns output/error objects per string.\n--reader-stream preserves the default pinned metadata and latin/hold response objects;\nit cannot be combined with --schema, --raw or --diagnostic. See README.md for schema limits.");
                return Ok(());
            }
            "--version" | "-V" => {
                eprintln!(
                    "sefaria-transliteration {} (reference: hebrew-transliteration 2.11.0)",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {argument}")),
        }
    }
    if reader_stream && (raw || diagnostic || schema_path.is_some()) {
        return Err(
            "--reader-stream cannot be combined with --schema, --raw or --diagnostic".to_owned(),
        );
    }
    let schema = schema_path.map_or_else(|| Ok(Schema::default()), Schema::load)?;
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut output = io::BufWriter::new(stdout.lock());
    if reader_stream {
        writeln!(output, "{READER_METADATA}").map_err(|error| error.to_string())?;
        output.flush().map_err(|error| error.to_string())?;
    }
    for (index, row) in stdin.lock().lines().enumerate() {
        let row = row.map_err(|error| error.to_string())?;
        let input: Vec<Option<String>> =
            serde_json::from_str(&row).map_err(|error| format!("Line {}: {error}", index + 1))?;
        let mut results = Vec::with_capacity(input.len());
        for (column, value) in input.iter().enumerate() {
            if reader_stream {
                let result = value.as_deref().map_or_else(
                    || Ok(Output::default()),
                    |value| schema.transliterate(value),
                );
                results.push(match result {
                    Ok(value) if !value.reader_unresolved() => {
                        format!("{{\"latin\":{}}}", value.to_json())
                    }
                    Ok(_) => "{\"hold\":\"engine output unresolved\"}".to_owned(),
                    Err(_) => "{\"hold\":\"engine rejected input\"}".to_owned(),
                });
                continue;
            }
            let Some(value) = value else {
                results.push("null".to_owned());
                continue;
            };
            let result = if raw {
                schema.transliterate_raw(value)
            } else {
                schema.transliterate(value)
            };
            results.push(if diagnostic {
                match result {
                    Ok(value) => format!("{{\"output\":{}}}", value.to_json()),
                    Err(error) => {
                        format!("{{\"error\":{}}}", serde_json::to_string(&error).unwrap())
                    }
                }
            } else {
                result
                    .map_err(|error| {
                        format!("Line {}, element {}: {error}", index + 1, column + 1)
                    })?
                    .to_json()
            });
        }
        writeln!(output, "[{}]", results.join(",")).map_err(|error| error.to_string())?;
        output.flush().map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
