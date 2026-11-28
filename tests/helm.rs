//! Integration tests that need the real `helm` binary (Helm 4); run with `--run-ignored only`.

mod helm {
    mod chart;
    mod cli;
    mod diff;
    mod fetch;
    mod home;
    mod manifest;
    mod oci;
    mod plugin;
    mod registry;
    mod release;
    mod render;
    mod repo;
    mod search;
    mod server;
    mod spy;
}
