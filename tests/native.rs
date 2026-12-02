use sefaria_transliteration::{transliterate, transliterate_raw, READER_METADATA};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn native_syllable_regressions() {
    for (input, expected) in [
        ("בַּ", "ba"),
        ("גָּיו", "gov"),
        ("בּוֹ", "bō"),
        ("וּבְבָה", "uvvo"),
        ("הַיְבָה", "hayvo"),
        ("בָּלִַ֑ם", "bolaim"),
    ] {
        assert_eq!(
            transliterate(input).unwrap().to_utf8().unwrap(),
            expected,
            "{input}"
        );
    }
    assert_eq!(transliterate_raw("בַּ").unwrap().to_utf8().unwrap(), "b%%%a");
}

#[test]
fn divine_name_uses_reference_utf16_edges() {
    assert_eq!(
        transliterate_raw("😀יהוה😀").unwrap().to_json(),
        "\"\\ud83dX\\ude00\""
    );
    assert_eq!(
        transliterate("😀יהוה😀").unwrap().to_json(),
        "\"\\ud83dadōnoi\\ude00\""
    );
}

#[test]
fn default_stream_flushes_before_eof_and_preserves_nulls() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    stdin.write_all("[\"בַּ\",null,\"\"]\n".as_bytes()).unwrap();
    stdin.flush().unwrap();
    let mut response = String::new();
    stdout.read_line(&mut response).unwrap();
    assert_eq!(response, "[\"ba\",null,\"\"]\n");
    stdin.write_all(b"[]\n").unwrap();
    stdin.flush().unwrap();
    response.clear();
    stdout.read_line(&mut response).unwrap();
    assert_eq!(response, "[]\n");
    drop(stdin);
    assert!(child.wait().unwrap().success());
}

#[test]
fn reader_stream_preserves_handshake_and_hold_labels() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
        .arg("--reader-stream")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut response = String::new();
    stdout.read_line(&mut response).unwrap();
    assert_eq!(response.trim_end(), READER_METADATA);
    stdin
        .write_all(
            "[\"בַּ\",null,\" \t\",\"^^^\"]\n"
                .replace('\t', "\\t")
                .as_bytes(),
        )
        .unwrap();
    stdin.flush().unwrap();
    response.clear();
    stdout.read_line(&mut response).unwrap();
    let values: serde_json::Value = serde_json::from_str(&response).unwrap();
    assert_eq!(
        values,
        serde_json::json!([
            {"latin":"ba"}, {"hold":"engine output unresolved"},
            {"hold":"engine rejected input"}, {"hold":"engine output unresolved"},
        ])
    );
    drop(stdin);
    assert!(child.wait().unwrap().success());
}

#[test]
fn invalid_row_never_emits_partial_results() {
    for input in [
        "[\"בַּ\",\" \t\"]\n".replace('\t', "\\t"),
        "[123]\n".to_owned(),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}
