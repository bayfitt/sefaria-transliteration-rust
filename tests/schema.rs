use sefaria_transliteration::{transliterate, Schema};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn explicit_default_and_changed_example() {
    let default = Schema::from_json(include_str!("../examples/default-schema.json")).unwrap();
    assert_eq!(default, Schema::default());
    for fixture in
        serde_json::from_str::<Vec<Value>>(include_str!("fixtures/synthetic.json")).unwrap()
    {
        if let Some(text) = fixture["text"].as_str() {
            assert_eq!(default.transliterate(text), transliterate(text), "{text}");
        }
    }
    let custom = Schema::from_json(include_str!("../examples/synthetic-schema.json")).unwrap();
    assert_eq!(
        custom.transliterate("בָּבָה").unwrap().to_utf8().unwrap(),
        "Ba·vah"
    );
    assert_ne!(custom.transliterate("בָּבָה"), default.transliterate("בָּבָה"));
}

#[test]
fn rejects_unknown_duplicate_executable_and_unsupported_values() {
    for invalid in [
        r#"{}"#,
        r#"[] false"#,
        r#"{"mapping":{},"mapping":{}}"#,
        r#"{"mapping":{"BET":"b","\u0042ET":"v"}}"#,
        r#"{"mapping":{},"options":{"article":true,"article":false}}"#,
        r#"{"mapping":{},"cleanup":{"vowels":"a","vowels":"e"}}"#,
        r#"{"rows":[["STRESS_MARKER","{\"mark\":\"\",\"mark\":\"\",\"location\":\"\"}","json"]]}"#,
        r#"{"mapping":{},"unknown":true}"#,
        r#"{"mapping":{"unknown":"x"}}"#,
        r#"{"mapping":{"BET":null}}"#,
        r#"{"mapping":{"BET":7}}"#,
        r#"{"mapping":{"BET":true}}"#,
        r#"{"mapping":{"BET":[]}}"#,
        r#"{"mapping":{"BET":{}}}"#,
        r#"{"mapping":{"BET":"\ud800"}}"#,
        r#"{"mapping":{},"options":{"article":"false"}}"#,
        r#"{"mapping":{},"options":{"article":0}}"#,
        r#"{"mapping":{},"options":{"article":null}}"#,
        r#"{"mapping":{},"options":{"ON_COMPLETE":"function(){}"}}"#,
        r#"{"rows":[["ON_COMPLETE","()=>''","string"]]}"#,
        r#"{"mapping":{},"options":{"DAGESH_CHAZAQ":true}}"#,
        r#"{"mapping":{},"options":{"qametsQatan":true}}"#,
        r#"{"mapping":{},"options":{"strict":true}}"#,
        r#"{"mapping":{},"options":{"allowNoNiqqud":false}}"#,
        r#"{"mapping":{},"options":{"holemHaser":"preserve"}}"#,
        r#"{"mapping":{"HOLAM_HASER":"x"}}"#,
        r#"{"mapping":{"FURTIVE_PATAH":"x"}}"#,
        r#"{"mapping":{},"options":{"ADDITIONAL_FEATURES":[{"FEATURE":"word","TRANSLITERATION":"x"}]}}"#,
        r#"{"mapping":{},"options":{"ketivQeres":[{}]}}"#,
        r#"{"mapping":{},"options":{"STRESS_MARKER":{"location":"after-vowel","mark":"!"}}}"#,
        r#"{"mapping":{},"options":{"STRESS_MARKER":{"location":"","mark":"","extra":""}}}"#,
        r#"{"rows":[["BET","b","number"]]}"#,
        r#"{"rows":[["BET","b","string"],["BET","v","string"]]}"#,
        r#"{"rows":[["article","not false","boolean"]]}"#,
        r#"{"rows":[["article",1,"boolean"]]}"#,
        r#"{"rows":[["BET","b","string",{}]]}"#,
        r#"{"rows":[["ADDITIONAL_FEATURES",[],"json"]]}"#,
        r#"{"mapping":{},"rows":[]}"#,
        r#"{"mapping":{},"cleanup":{"unknown":[]}}"#,
        r#"{"mapping":{},"cleanup":{"rules":[["","x"]]}}"#,
        r#"{"mapping":{},"cleanup":{"rules":[["x","a"],["x","b"]]}}"#,
        r#"{"mapping":{},"cleanup":{"rules":[["x",false]]}}"#,
        r#"{"mapping":{},"cleanup":{"removeApostropheBeforeConsonants":"false"}}"#,
        r#"{"mapping":{},"cleanup":{"vowels":[]}}"#,
    ] {
        assert!(Schema::from_json(invalid).is_err(), "Accepted {invalid}");
    }
}

fn production_rows() -> Vec<Value> {
    let mut rows = vec![json!([]); 91];
    rows[0] = json!(["Synthetic export; invented settings only"]);
    rows[1] = json!(["Schema key", "Value", "Type", "Notes"]);
    rows[2] = json!(["BET_DAGESH", "B", "string", "Synthetic change"]);
    rows[3] = json!(["article", "FALSE", "boolean"]);
    rows[4] = json!(["ADDITIONAL_FEATURES", "[]", "json"]);
    rows[76] = json!(["%%%a", "a"]);
    rows[89] = json!(["Remove apostrophe", true]);
    rows[90] = json!(["Vowels", "a"]);
    rows
}

#[test]
fn production_export_and_typed_mapping_rows() {
    let rows = production_rows();
    let expected = Schema::from_json(r#"{"mapping":{"BET_DAGESH":"B"},"options":{"article":false},"cleanup":{"rules":[["%%%a","a"]],"vowels":"a"}}"#).unwrap();
    for value in [
        json!(rows),
        json!({"rows":rows,"source":"synthetic","range":"A1:D91"}),
        json!({"values":rows}),
    ] {
        assert_eq!(Schema::from_json(&value.to_string()).unwrap(), expected);
    }
    let typed = Schema::from_json(r#"{"rows":[["BET_DAGESH","B","string"],["article","FALSE","boolean"],["ADDITIONAL_FEATURES","[]","json"]]}"#).unwrap();
    assert_eq!(
        typed,
        Schema::from_json(r#"{"mapping":{"BET_DAGESH":"B"},"options":{"article":false}}"#).unwrap()
    );
    let mut invalid = rows.clone();
    invalid.truncate(90);
    assert!(Schema::from_json(&json!({"rows":invalid}).to_string()).is_err());
    assert!(Schema::from_json(&json!({"rows":rows,"options":{}}).to_string()).is_err());
    let mut invalid = production_rows();
    invalid[76] = json!(["x", "y", {}]);
    assert!(Schema::from_json(&json!(invalid).to_string()).is_err());
    let mut invalid = production_rows();
    invalid.push(json!(["unknown", "x", "string"]));
    assert!(Schema::from_json(&json!(invalid).to_string()).is_err());
    let mut invalid = production_rows();
    invalid.push(json!([{"ON_COMPLETE":"unsupported"}]));
    assert!(Schema::from_json(&json!(invalid).to_string()).is_err());
}

#[test]
fn literal_cleanup_order_and_js_replacement_tokens() {
    let schema = Schema::from_json(r#"{"mapping":{"BET_DAGESH":"$$-$&-$`-$'"},"cleanup":{"rules":[],"removeApostropheBeforeConsonants":false}}"#).unwrap();
    assert_eq!(
        schema.transliterate("בַּ").unwrap().to_utf8().unwrap(),
        "$-v--%%%a%%%a"
    );
    let schema = Schema::from_json(r#"{"mapping":{},"cleanup":{"rules":[["x","$&"],["😀x","z"],["z","$$"]],"removeApostropheBeforeConsonants":false}}"#).unwrap();
    assert_eq!(
        schema.transliterate("😀x").unwrap().to_utf8().unwrap(),
        "$$"
    );
    let schema =
        Schema::from_json(r#"{"mapping":{"BET_DAGESH":"İ","PATAH":""},"cleanup":{"vowels":"İ"}}"#)
            .unwrap();
    assert_eq!(
        schema.transliterate("'בַּ 'i 'I").unwrap().to_utf8().unwrap(),
        "İ 'i 'I"
    );
}

#[test]
fn schema_is_loaded_once_before_input_and_reader_never_mislabels_it() {
    let path = std::env::temp_dir().join(format!(
        "transliteration-schema-once-{}.json",
        std::process::id()
    ));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap()
        .write_all(br#"{"mapping":{"BET_DAGESH":"B"}}"#)
        .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
        .args(["--schema", path.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    stdin.write_all("[\"בַּ\"]\n".as_bytes()).unwrap();
    stdin.flush().unwrap();
    let mut response = String::new();
    stdout.read_line(&mut response).unwrap();
    assert_eq!(response, "[\"Ba\"]\n");
    std::fs::remove_file(&path).unwrap();
    stdin.write_all("[\"בָּ\"]\n".as_bytes()).unwrap();
    stdin.flush().unwrap();
    response.clear();
    stdout.read_line(&mut response).unwrap();
    assert_eq!(response, "[\"Bo\"]\n");
    drop(stdin);
    assert!(child.wait().unwrap().success());
    for arguments in [
        vec!["--schema"],
        vec!["--schema", "missing-file"],
        vec!["--reader-stream", "--schema", "missing-file"],
        vec![
            "--reader-stream",
            "--schema",
            concat!(env!("CARGO_MANIFEST_DIR"), "/examples/default-schema.json"),
        ],
        vec!["--schema", "missing-file", "--schema", "again"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
            .args(arguments)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn invalid_schema_exits_before_reading_stdin_or_emitting_output() {
    let path = std::env::temp_dir().join(format!(
        "transliteration-schema-invalid-{}.json",
        std::process::id()
    ));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    for invalid in [
        r#"{"mapping":{"BET":false}}"#,
        r#"{"mapping":{},"mapping":{}}"#,
        r#"{"mapping":{},"options":{"ON_COMPLETE":"function(){}"}}"#,
    ] {
        std::fs::write(&path, invalid).unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_sefaria-transliteration"))
            .args(["--schema", path.to_str().unwrap()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
        drop(stdin);
    }
    std::fs::remove_file(path).unwrap();
}
