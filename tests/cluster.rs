//! Integration tests that need a Kubernetes cluster (run with `--run-ignored only`).
#![cfg(feature = "kube")]

mod cluster {
    mod store;
}
