# Chart render command fixtures

Everything here was produced by Helm 4.3.0 with a private `HELM_CONFIG_HOME`, `HELM_CACHE_HOME`
and `HELM_DATA_HOME`. No cluster was involved.

- `lint/`: charts for `helm lint`: `clean` (no findings), `info` (no icon), `warning` (a template
  without a name), `error` (no version), `broken` (a template that fails to render), `parent`
  (a subchart with a warning below `charts/`).
- `caps/`: a ConfigMap that prints `.Capabilities`, `.Release.IsUpgrade` and a value.
- `starter/`: a scaffold for `helm create --starter`.
- `captures/`: stdout (and stderr, where Helm failed) of the commands below.

## `captures/lint-*`

Run from `lint/` with `helm lint <args> > ../captures/lint-<name>.stdout 2> ../captures/lint-<name>.stderr`.
Helm exits 1 when a chart failed (and then prints the totals on stderr, not stdout):

| Name | Arguments | Exit |
| --- | --- | --- |
| `clean`, `info`, `warning` | the chart of that name | 0 |
| `error`, `broken` | the chart of that name | 1 |
| `missing` | `nonexistent` | 1 |
| `strict-warning` | `warning --strict` | 1 |
| `strict-info` | `info --strict` | 0 |
| `quiet-clean` | `clean --quiet` | 0 |
| `quiet-warning` | `warning --quiet` | 0 |
| `quiet-mixed` | `clean warning --quiet` | 0 |
| `subcharts` | `parent --with-subcharts` | 0 |
| `strict-subcharts` | `parent --with-subcharts --strict` | 1 |
| `multi` | `info error warning` | 1 |

## Others

- `captures/template-output-dir.stdout`: from `tests/fixtures/manifest`,
  `helm template myrel demo-chart --include-crds --output-dir out --release-name` (then `out/` was
  deleted). Helm prints one `wrote <path>` line per write, so a file with two hooks appears twice.
- `captures/package.stdout`: from this directory, `helm package lint/clean lint/info -d pkout`
  (then `pkout/` was deleted).
- `captures/create.stdout`: from this directory, `helm create demo` (then `demo/` was deleted).
  `helm create sub/dir/demo` fails when `sub/dir` does not exist, although `helm create --help`
  says otherwise.

The signing keys for the `package --sign` tests are the ones in `../plugin/keys/`.
