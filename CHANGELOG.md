# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2](https://github.com/retrokiller543/helm-rs/compare/v0.1.1...v0.1.2) - 2026-11-28

### Fixed

- *(cli)* parse install and upgrade JSON after the registry lines Helm prints for OCI charts ([#26](https://github.com/retrokiller543/helm-rs/pull/26))

### Other

- enable the Rust Claude Code plugins ([#24](https://github.com/retrokiller543/helm-rs/pull/24))

## [0.1.1](https://github.com/retrokiller543/helm-rs/compare/v0.1.0...v0.1.1) - 2026-11-28

### Added

- *(chart)* add Chart::digest, a content digest stable across direct… ([#20](https://github.com/retrokiller543/helm-rs/pull/20))

### Other

- release through release-plz release PRs with semver checks; pre-releases by hand ([#21](https://github.com/retrokiller543/helm-rs/pull/21))
- fold the pre-release changelog sections into the stable version's section; release helper in Go ([#18](https://github.com/retrokiller543/helm-rs/pull/18))

## [0.1.0] - 2026-11-28

The first stable release. It is 0.1.0-rc.1 unchanged; this section summarises it.

### Added

- Typed Rust API over the Helm 4 CLI: the release, repo, registry, search, plugin, pull, push, show, verify, dependency, template, lint, package and create commands, each with a derived `bon` builder (whole and per-item setters for collections).
- Native readers: charts (with values validated against their schemas), release records, rendered manifests and the repository index; Masterminds-compatible versions and constraints.
- `Chart::fetch` from any chart location, and a `GlobalOptions` builder ([#1](https://github.com/retrokiller543/helm-rs/pull/1)).
- *(manifest)* Native manifest diff mirroring helm-diff v3.15.15, with pluggable secret masking ([#2](https://github.com/retrokiller543/helm-rs/pull/2)).
- *(schema)* Native `values.schema.json` generation compatible with helm-schema 0.24.0: a yaml.v3 port, helm-schema annotations, annotation value checks, helm-docs comments, `--uncomment`, `$ref`s and subchart dependencies ([#4](https://github.com/retrokiller543/helm-rs/pull/4)–[#13](https://github.com/retrokiller543/helm-rs/pull/13)).

### Fixed

- *(schema)* Excessive aliasing is refused, and `<<` merge keys are merged in inference ([#17](https://github.com/retrokiller543/helm-rs/pull/17)).
- *(cli)* helm inherits `KUBECONFIG`, so it targets the same cluster as kube clients.

## [0.1.0-rc.1](https://github.com/retrokiller543/helm-rs/releases/tag/v0.1.0-rc.1) - 2026-11-28

### Added

- *(schema)* merge subchart schemas as dependencies (10/10) ([#13](https://github.com/retrokiller543/helm-rs/pull/13))
- *(schema)* helm-docs comments, uncomment and refs (9/10) ([#12](https://github.com/retrokiller543/helm-rs/pull/12))
- *(schema)* validate annotations and values while generating ([#11](https://github.com/retrokiller543/helm-rs/pull/11))
- *(schema)* generate values.schema.json from values.yaml (7/10) ([#10](https://github.com/retrokiller543/helm-rs/pull/10))
- *(schema)* read helm-schema annotations from values.yaml comments (6/10) ([#9](https://github.com/retrokiller543/helm-rs/pull/9))
- *(schema)* decode values.schema.json files (5/10) ([#8](https://github.com/retrokiller543/helm-rs/pull/8))
- *(schema)* build the yaml.v3 node tree (4/10) ([#7](https://github.com/retrokiller543/helm-rs/pull/7))
- *(schema)* parse yaml.v3 events ([#6](https://github.com/retrokiller543/helm-rs/pull/6))
- *(schema)* scan scalars, anchors, tags and directives ([#5](https://github.com/retrokiller543/helm-rs/pull/5))
- *(schema)* port the yaml.v3 token scanner ([#4](https://github.com/retrokiller543/helm-rs/pull/4))
- *(manifest)* native manifest diff mirroring helm-diff ([#2](https://github.com/retrokiller543/helm-rs/pull/2))
- *(chart)* Chart::fetch from any chart location; GlobalOptions builder ([#1](https://github.com/retrokiller543/helm-rs/pull/1))
- *(command)* derived bon builders for every command, with whole and per-item setters for collections
- pull, push, show, verify and dependency commands; exact show all; one registry-auth helper; package --password; typed plugin install output
- template, lint, package and create commands; install, upgrade and template share one flag definition
- Masterminds-compatible versions and constraints; signed plugins and private repos tested
- release commands
- repo, registry, search and plugin commands; native repository index
- load charts natively and validate values against their schemas
- release records and rendered manifests, read natively
- core API and the helm CLI backend

### Fixed

- *(schema)* excessive aliasing and merge keys in inference ([#17](https://github.com/retrokiller543/helm-rs/pull/17))
- *(cli)* inherit KUBECONFIG so helm targets the same cluster as kube clients

### Other

- publish stable releases on merge to master, pre-releases from release branches ([#16](https://github.com/retrokiller543/helm-rs/pull/16))
- release flow with manual pre-releases ([#3](https://github.com/retrokiller543/helm-rs/pull/3))
- README and license files; ci: OCI registries for the real-helm job, KUBECONFIG for the cluster job
- *(cli)* one home for chart_path, parse_json and the --flag=value, timeout and JSON-output helpers
- share the argv-test scaffolding; cover get metadata dependencies with a kind capture
- Merge branch 'wip/repos'
- *(release)* kind-only cluster guard, Helm-written seed, wider cluster coverage
- Merge branch 'master' into wip/releases
- Merge branch 'master' into wip/releases
- Merge branch 'master' into wip/repos
- one chart model for Chart.yaml and release records
- *(chart)* run the chart helm tests from the helm test root
- Merge branch 'master' into wip/chart
- *(release)* decode records Helm wrote to a cluster; enable kube's ring provider
- the Helm 4.3 CLI coverage checklist
- fmt, clippy, tests, docs, and real-helm and kind jobs
- Merge branch 'wip/release'
- scaffold the helm-rs crate
