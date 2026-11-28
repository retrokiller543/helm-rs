use std::path::PathBuf;

use crate::command::{
    Passphrase, PluginInstall, PluginList, PluginPackage, PluginUninstall, PluginUpdate,
    PluginVerify,
};
use crate::options::Secret;

#[test]
fn plugin_commands_build_what_the_literals_build() {
    assert_builds! {
        "install": PluginInstall::builder("https://plugins.example/p.tgz")
            .version("^1")
            .verify(false)
            .keyring("/ring.gpg")
            .plain_http(true)
            .build()
            => PluginInstall {
                version: Some("^1".to_owned()),
                verify: false,
                keyring: Some(PathBuf::from("/ring.gpg")),
                plain_http: true,
                ..PluginInstall::new("https://plugins.example/p.tgz")
            };
        "list": PluginList::builder().kind("cli/v1").build()
            => PluginList { kind: Some("cli/v1".to_owned()) };
        "package": PluginPackage::builder("./plugin")
            .sign(false)
            .key("ci")
            .passphrase(Passphrase::Stdin(Secret::from("hunter2")))
            .destination("/out")
            .build()
            => PluginPackage {
                sign: false,
                key: Some("ci".to_owned()),
                passphrase: Some(Passphrase::Stdin(Secret::from("hunter2"))),
                destination: Some(PathBuf::from("/out")),
                ..PluginPackage::new("./plugin")
            };
        "verify": PluginVerify::builder("p.tgz").keyring("/ring.gpg").build()
            => PluginVerify { keyring: Some(PathBuf::from("/ring.gpg")), ..PluginVerify::new("p.tgz") };
        "uninstall": PluginUninstall::builder(["a"]).name("b").build()
            => PluginUninstall::new(["a", "b"]);
        "update": PluginUpdate::builder(["a"]).name("b").build() => PluginUpdate::new(["a", "b"]);
    }
}

#[test]
fn plugin_defaults_match_helm() {
    assert!(PluginInstall::builder("src").build().verify);
    assert!(PluginPackage::builder("dir").build().sign);
    assert_eq!(
        PluginInstall::new("src"),
        PluginInstall::builder("src").build()
    );
}

#[test]
fn plugin_collections_add_and_replace() {
    assert_vec_setters!(
        PluginUninstall::builder(["first"]),
        names,
        name,
        names,
        String,
        ["first"],
        ["a", "b", "c"]
    );
    assert_vec_setters!(
        PluginUpdate::builder(["first"]),
        names,
        name,
        names,
        String,
        ["first"],
        ["a", "b", "c"]
    );
}
