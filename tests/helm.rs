//! Integration tests that need the real `helm` binary (Helm 4); run with `--run-ignored only`.

mod helm {
    mod cli;
    mod manifest;
    mod release;
}
