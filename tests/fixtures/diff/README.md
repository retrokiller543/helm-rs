# Manifest diff fixtures

Everything here was produced by Helm 4.3.0 and the helm-diff plugin v3.15.15
(databus23/helm-diff). No cluster was used: the plugin ran against Helm's memory driver.

- `chart/`: the `diffdemo` chart. Its renderings differ in a scalar (`replicas`), a list
  (`args`), a map (`podLabels`), a Secret (`data` changes, `stringData` does not), a renamed
  ConfigMap in another namespace, an added Service, a removed PVC with
  `helm.sh/resource-policy: keep`, a changed hook and a changed `test` hook. The ClusterRole is
  cluster scoped and the Secret has a null `labels:`.
- `values-a.yaml` (the chart defaults) and `values-b.yaml`.
- `template-a.yaml`, `template-b.yaml`: `helm template web ./chart -n shop -f values-a.yaml|values-b.yaml`.
- `release-template.yaml`: `helm template myrel ../commands/release/chart -n helm-rs-seed --set
  message=hello`, diffed against revision 2 of `myrel` in `../commands/release/seed.yaml`.
- `seed.yaml`: the `HELM_MEMORY_DRIVER_DATA` input holding the `web` release at `values-a.yaml`:
  `helm install web ./chart -n shop -f values-a.yaml --dry-run=client -o json`, with
  `info.status` set to `deployed`, wrapped in a JSON list.
- `helm-diff/*.txt`, `helm-diff/structured.json`: what the plugin prints for `chart/` at
  `values-b.yaml` against `seed.yaml`, one file per option set, written by
  `capture-helm-diff.sh`. The plugin is installed into a private plugin directory, never your own:

```sh
export HELM_PLUGINS=$(mktemp -d) HELM_CONFIG_HOME=$(mktemp -d) HELM_CACHE_HOME=$(mktemp -d) \
  HELM_DATA_HOME=$(mktemp -d)
helm plugin install https://github.com/databus23/helm-diff --version v3.15.15 --verify=false
./capture-helm-diff.sh "$HELM_PLUGINS"
```

Inside the script every `helm diff upgrade web ./chart -f values-b.yaml --disable-validation`
runs with `HELM_DRIVER=memory`, `HELM_MEMORY_DRIVER_DATA=seed.yaml`, `HELM_NAMESPACE=shop` and
`KUBECONFIG=/nonexistent`. `--disable-validation` is needed because without it the plugin's
`helm template --validate` asks the API server for its version.

The unit tests (`src/manifest/diff/tests/fixtures.rs`) require the text the diff prints to equal
each `helm-diff/*.txt` exactly, and the change set and field changes to equal `structured.json`.
