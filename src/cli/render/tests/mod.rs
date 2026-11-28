use std::fs;

mod create;
mod lint;
mod package;
mod template;

/// A capture of the real helm 4.3.0 (see `tests/fixtures/commands/chart/README.md`).
fn capture(name: &str) -> String {
    let path = format!(
        "{}/tests/fixtures/commands/chart/captures/{name}",
        env!("CARGO_MANIFEST_DIR")
    );

    fs::read_to_string(path).expect("capture")
}
