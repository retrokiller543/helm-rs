use serde::Serialize;
use serde_json::json;

use super::Values;

#[derive(Serialize)]
struct Creds {
    password: &'static str,
}

#[test]
fn in_memory_sources_are_redacted_and_serialize_matches_json() {
    let values = Values::new()
        .serialize(&Creds {
            password: "hunter2",
        })
        .expect("serialize");

    assert_eq!(values, Values::new().json(json!({"password": "hunter2"})));
    assert!(!format!("{values:?}").contains("hunter2"));
    assert!(!values.is_empty());
    assert!(Values::new().is_empty());
}
