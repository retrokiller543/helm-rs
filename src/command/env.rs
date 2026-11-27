use std::collections::BTreeMap;

use crate::backend::Command;

/// `helm env`: the environment settings Helm resolved, as `HELM_*` keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Env;

impl Command for Env {
    type Output = BTreeMap<String, String>;
}
