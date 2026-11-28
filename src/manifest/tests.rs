use super::*;
use crate::release::{DeletePolicy, HookEvent, OutputLogPolicy, Release};

const TEMPLATE: &str = include_str!("../../tests/fixtures/manifest/template.yaml");
const TEMPLATE_CRDS: &str = include_str!("../../tests/fixtures/manifest/template-crds.yaml");
const SHOW_ONLY: &str = include_str!("../../tests/fixtures/manifest/template-show-only.yaml");
const SKIP_TESTS: &str = include_str!("../../tests/fixtures/manifest/template-skip-tests.yaml");
const INSTALL_JSON: &str = include_str!("../../tests/fixtures/release/install.json");

fn kinds(objects: &[ManifestObject]) -> Vec<&str> {
    objects
        .iter()
        .map(|object| object.kind().expect("kind"))
        .collect()
}

#[test]
fn parses_helm_template_output_with_sources() {
    let manifest = Manifest::parse(TEMPLATE).expect("parses");
    let first = &manifest.objects[0];

    assert_eq!(manifest.objects.len(), 9);
    assert_eq!(
        first.source.as_deref(),
        Some("demo/charts/sub/templates/serviceaccount.yaml")
    );
    assert_eq!(first.api_version(), Some("v1"));
    assert_eq!(first.kind(), Some("ServiceAccount"));
    assert_eq!(first.name(), Some("myrel-sub"));
    assert_eq!(first.namespace(), None);
    assert!(first.raw.starts_with("apiVersion: v1"));
}

#[test]
fn parses_the_stored_release_manifest() {
    let release: Release = serde_json::from_str(INSTALL_JSON).expect("release");
    let manifest = Manifest::parse(&release.manifest).expect("parses");

    assert_eq!(
        kinds(&manifest.objects),
        [
            "ServiceAccount",
            "ServiceAccount",
            "Service",
            "Service",
            "Deployment",
            "Deployment"
        ]
    );
    assert_eq!(manifest.objects[2].namespace(), None);
}

#[test]
fn splits_like_helm_does() {
    let table = [
        ("", 0),
        ("---\n", 0),
        ("# only a comment\n", 0),
        ("---\n# Source: c/t.yaml\n# HIDDEN: hidden\n", 0),
        ("kind: A\n", 1),
        ("---\nkind: A\n---\nkind: B\n", 2),
        ("kind: A\n---   \nkind: B\n---\n\n---\n", 2),
        ("kind: A\n---kind: B\n", 2),
        ("kind: A\n  ---\n", 1),
    ];

    for (text, count) in table {
        assert_eq!(
            Manifest::parse(text).expect("parses").objects.len(),
            count,
            "{text:?}"
        );
    }
}

#[test]
fn rejects_documents_that_are_not_objects() {
    assert!(matches!(
        Manifest::parse("- a\n- b\n"),
        Err(Error::NotAnObject(_))
    ));
    assert!(matches!(
        Manifest::parse("---\n# Source: c/t.yaml\nkind: [\n"),
        Err(Error::Yaml { source_name, .. }) if source_name == "c/t.yaml"
    ));
}

#[test]
fn template_output_splits_into_crds_resources_and_hooks() {
    let rendered = Rendered::parse(TEMPLATE_CRDS).expect("parses");
    let job = rendered
        .hooks
        .iter()
        .find(|hook| hook.kind == "Job")
        .expect("job hook");
    let test = rendered
        .hooks
        .iter()
        .find(|hook| hook.kind == "Pod")
        .expect("test hook");

    assert_eq!(kinds(&rendered.crds), ["CustomResourceDefinition"]);
    assert_eq!(
        rendered.crds[0].source.as_deref(),
        Some("demo/crds/widget.yaml")
    );
    assert_eq!(
        kinds(&rendered.resources),
        [
            "ServiceAccount",
            "ServiceAccount",
            "Service",
            "Service",
            "Deployment",
            "Deployment"
        ]
    );
    assert_eq!(rendered.hooks.len(), 3);
    assert_eq!(job.events, [HookEvent::PreInstall, HookEvent::PreUpgrade]);
    assert_eq!(job.weight, -5);
    assert_eq!(
        job.delete_policies,
        [
            DeletePolicy::BeforeHookCreation,
            DeletePolicy::HookSucceeded
        ]
    );
    assert_eq!(job.output_log_policies, [OutputLogPolicy::HookFailed]);
    assert_eq!(job.name, "myrel-demo-migrate");
    assert_eq!(job.path, "demo/templates/hooks.yaml");
    assert!(job.manifest.starts_with("apiVersion: batch/v1"));
    assert_eq!(test.events, [HookEvent::Test]);
}

#[test]
fn template_output_variants() {
    let table = [
        (TEMPLATE, 0, 6, 3),
        (TEMPLATE_CRDS, 1, 6, 3),
        (SHOW_ONLY, 0, 0, 2),
        (SKIP_TESTS, 0, 6, 2),
    ];

    for (output, crds, resources, hooks) in table {
        let rendered = Rendered::parse(output).expect("parses");

        assert_eq!(
            (
                rendered.crds.len(),
                rendered.resources.len(),
                rendered.hooks.len()
            ),
            (crds, resources, hooks)
        );
    }
}

#[test]
fn hooks_match_the_ones_helm_recorded() {
    let release: Release = serde_json::from_str(INSTALL_JSON).expect("release");
    let rendered = Rendered::parse(TEMPLATE).expect("parses");

    for hook in &release.hooks {
        let parsed = rendered
            .hooks
            .iter()
            .find(|parsed| parsed.name == hook.name)
            .expect("hook rendered");

        assert_eq!(
            (
                &parsed.kind,
                &parsed.path,
                &parsed.events,
                parsed.weight,
                &parsed.delete_policies,
                &parsed.output_log_policies
            ),
            (
                &hook.kind,
                &hook.path,
                &hook.events,
                hook.weight,
                &hook.delete_policies,
                &hook.output_log_policies
            ),
        );
    }
}

#[test]
fn hook_annotations_follow_helm_rules() {
    let text = "kind: Pod\nmetadata:\n  name: a\n  annotations:\n    helm.sh/hook: \" Pre-Install , test-success \"\n    helm.sh/hook-weight: abc\n    helm.sh/hook-delete-policy: Hook-Failed, custom\nkind2: x\n";
    let unknown =
        "kind: Pod\nmetadata:\n  name: b\n  annotations:\n    helm.sh/hook: pre-install,bogus\n";
    let rendered = Rendered::parse(&format!("{text}---\n{unknown}")).expect("parses");

    assert_eq!(
        rendered.hooks[0].events,
        [HookEvent::PreInstall, HookEvent::Test]
    );
    assert_eq!(rendered.hooks[0].weight, 0);
    assert_eq!(
        rendered.hooks[0].delete_policies,
        [
            DeletePolicy::HookFailed,
            DeletePolicy::Other("custom".into())
        ]
    );
    assert_eq!(rendered.resources.len(), 1);
}

#[test]
fn crd_paths_are_chart_or_subchart_crds_directories() {
    let table = [
        ("demo/crds/a.yaml", true),
        ("demo/charts/sub/crds/a.yaml", true),
        ("demo/charts/sub/charts/deep/crds/a.yaml", true),
        ("demo/templates/crds/a.yaml", false),
        ("demo/crds", false),
        ("demo/charts/crds/a.yaml", false),
    ];

    for (path, expected) in table {
        assert_eq!(rendered::is_crd_path(path), expected, "{path}");
    }
}

#[test]
fn install_order_matches_helm() {
    let text = "kind: Zeta\n---\nkind: Deployment\n---\nkind: Alpha\n---\nkind: Namespace\n---\nkind: ConfigMap\n---\nkind: Deployment\nmetadata:\n  name: second\n---\nkind: PriorityClass\n";
    let manifest = Manifest::parse(text).expect("parses");
    let install: Vec<_> = manifest
        .sorted_for_install()
        .iter()
        .map(|object| object.kind().expect("kind"))
        .collect();
    let uninstall: Vec<_> = manifest
        .sorted_for_uninstall()
        .iter()
        .map(|object| object.kind().expect("kind"))
        .collect();

    assert_eq!(
        install,
        [
            "PriorityClass",
            "Namespace",
            "ConfigMap",
            "Deployment",
            "Deployment",
            "Alpha",
            "Zeta"
        ]
    );
    assert_eq!(
        uninstall,
        [
            "Deployment",
            "Deployment",
            "ConfigMap",
            "Namespace",
            "PriorityClass",
            "Alpha",
            "Zeta"
        ]
    );
    assert_eq!(manifest.sorted_for_install()[4].name(), Some("second"));
}

#[test]
fn order_lists_have_the_expected_length_and_ends() {
    assert_eq!(
        (INSTALL_ORDER[0], INSTALL_ORDER[37]),
        ("PriorityClass", "ValidatingWebhookConfiguration")
    );
    assert_eq!(
        (UNINSTALL_ORDER[0], UNINSTALL_ORDER[37]),
        ("ValidatingWebhookConfiguration", "PriorityClass")
    );
}

#[test]
fn digest_is_the_sha256_of_the_text() {
    let manifest = Manifest::parse("kind: A\n").expect("parses");

    assert_eq!(
        manifest.digest(),
        "7484dcdfb548dc36cb6cd1f2e55c294ae93e8806da968f3a3fe0397340cd200a"
    );
    assert_eq!(
        manifest.digest(),
        Manifest::parse("kind: A\n").expect("parses").digest()
    );
    assert_ne!(
        manifest.digest(),
        Manifest::parse("kind: A\n\n").expect("parses").digest()
    );
}

#[cfg(feature = "kube")]
#[test]
fn objects_convert_to_dynamic_and_typed() {
    use k8s_openapi::api::{apps::v1::Deployment, core::v1::Service};

    let manifest = Manifest::parse(TEMPLATE).expect("parses");
    let services: Vec<Service> = manifest.typed().collect::<Result<_, _>>().expect("typed");
    let deployments = manifest.typed::<Deployment>().count();
    let dynamic = manifest.objects[0].to_dynamic().expect("dynamic");

    assert_eq!(services.len(), 2);
    assert_eq!(deployments, 2);
    assert_eq!(dynamic.types.expect("types").kind, "ServiceAccount");
    assert_eq!(dynamic.metadata.name.as_deref(), Some("myrel-sub"));
}

#[test]
fn rendered_output_converts_back_to_one_manifest() {
    let rendered = Rendered::parse(TEMPLATE).expect("rendered");
    let manifest = rendered.manifest().expect("manifest");
    let original = Manifest::parse(TEMPLATE).expect("parses");
    let key = |objects: &[ManifestObject]| -> Vec<(Option<String>, serde_json::Value)> {
        objects
            .iter()
            .map(|object| (object.source.clone(), object.value.clone()))
            .collect()
    };

    assert_eq!(key(&manifest.objects), key(&original.objects));
}
