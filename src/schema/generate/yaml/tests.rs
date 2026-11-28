//! Differential check against `yaml.v3` dumps captured with the real Go library.

use serde_json::Value;

use super::dump;

#[test]
fn corpus_matches_go() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/schema-gen/yaml");
    let mut checked = 0;

    for entry in std::fs::read_dir(&dir).expect("corpus dir") {
        let path = entry.expect("entry").path();

        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }

        let input = std::fs::read(&path).expect("input");

        if path.file_name().is_some_and(|name| name == "crlf.yaml") {
            assert!(
                input.windows(2).any(|pair| pair == b"\r\n"),
                "crlf.yaml lost its CRLF"
            );
        }

        let expected =
            std::fs::read_to_string(format!("{}.go.json", path.display())).expect("go dump");
        let expected: Value = serde_json::from_str(&expected).expect("json");
        let actual = dump(&String::from_utf8_lossy(&input));

        assert_eq!(actual, expected, "{}", path.display());
        checked += 1;
    }

    assert!(checked >= 25, "the corpus is missing");
}
