# Chart fetch fixtures

Everything here was produced by Helm 4.3.0 in an isolated `HELM_CONFIG_HOME`, `HELM_CACHE_HOME`
and `HELM_DATA_HOME`. Nothing contacted a cluster. Registry captures ran against a throwaway
`registry:2` container on `127.0.0.1:24616` (`--plain-http`), stopped afterwards.

## Charts

- `demo/`: every part `helm show` prints: metadata, `values.yaml`, a README with a markdown `---`
  rule, and two CRDs (`crds/gadget.yaml` starts with `---`, `crds/widget.yaml` does not).
- `bare/`: only `Chart.yaml` and a template.
- `deps/`: dependencies in the states `ok` (`charts/demo-0.1.0.tgz`), `unpacked`
  (`charts/bare/`), `missing` and `wrong version` (`charts/wrong/`), plus the stray
  `charts/extra/`.
- `odd/`: the rarer statuses `misnamed`, `invalid version`, `too many matches` and `bad pattern`.
  `corrupt` cannot be captured: Helm refuses to load a chart that has a corrupt archive in
  `charts/` before it lists anything.
- `parent/`: `file://` dependencies on `demo` and `bare`, for `dependency update` and `build`.
- `signed/`: `demo` packaged and signed with the test key `helm-rs test plain` of
  `../plugin/keys` (`helm package demo -d signed --sign --key 'helm-rs test plain' --keyring
  ../plugin/keys/plain-secring.gpg`), and `index.yaml` from `helm repo index signed`.
- `registry-htpasswd`: `robot` / `hunter2`, made with `htpasswd -Bbn robot hunter2`; for the
  authenticated registry of `tests/README.md`.

## captures/

Run from this directory, with `R=127.0.0.1:24616` and `K=../plugin/keys`:

| File | Command |
| --- | --- |
| `show-chart.yaml`, `show-values.yaml`, `show-readme.md`, `show-crds.yaml` | `helm show chart|values|readme|crds demo` |
| `show-values-jsonpath.txt` | `helm show values demo --jsonpath '{.image.tag}'` |
| `dependency-list.txt`, `dependency-list-odd.txt`, `dependency-list-none.txt` | `helm dependency list deps|odd|bare --max-col-width 4294967295` |
| `verify.txt` | `helm verify signed/demo-0.1.0.tgz --keyring $K/pubring.gpg` |
| `push.txt` | `helm push signed/demo-0.1.0.tgz oci://$R/fixture --plain-http` |
| `pull-oci.txt` | `helm pull oci://$R/fixture/demo --version 0.1.0 --plain-http -d <dir>` |
| `pull-oci-verify.txt` | the same with `--verify --keyring $K/pubring.gpg` |

The plugin install captures live in `../plugin/` (`install-dir.txt`, `install-signed.txt`,
`install-unverified.txt`): `helm plugin install plugin/hello`, `helm plugin install
hello-0.1.0.tgz --keyring plugin/keys/pubring.gpg` (a tarball made with `helm plugin package
--key 'helm-rs test plain' --keyring plugin/keys/plain-secring.gpg`) and the same with
`--verify=false`.
