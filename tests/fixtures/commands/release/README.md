# Release command fixtures

Everything here was produced by Helm 4.3.0. Cluster steps ran against the kind cluster only
(`kind-infra-kube`), in a temporary `helm-rs-seed` namespace that was deleted afterwards.

- `chart/`: the `probe` chart: a ConfigMap, a pre-install/pre-upgrade hook, a `test` hook pod and,
  with `failHook=true`, a post-install Job that fails. Its pods use the coredns image a kind node
  already has.

## `seed.yaml`

The `HELM_MEMORY_DRIVER_DATA` input: the release records Helm wrote to Secrets on kind, decoded
with `Release::decode` and re-encoded as a JSON list (valid YAML). Commands (each shell started
with `export KUBECONFIG=<kind kubeconfig>` and a check that the context is `kind-infra-kube`):

```sh
helm install myrel ./chart -n helm-rs-seed --create-namespace
helm upgrade myrel ./chart -n helm-rs-seed --server-side=true --set message=updated
helm install broken ./chart -n helm-rs-seed --set failHook=true --timeout 40s   # fails: hook Job fails
kubectl get secret sh.helm.release.v1.<myrel.v1|myrel.v2|broken.v1> -n helm-rs-seed \
  -o jsonpath='{.data.release}' | base64 -d     # one line per record; Release::decode input
helm uninstall myrel broken -n helm-rs-seed --wait && kubectl delete ns helm-rs-seed
```

The result is `myrel` revision 1 `superseded`, `myrel` revision 2 `deployed` with `apply_method`
`ssa`, and `broken` revision 1 `failed`, all in namespace `helm-rs-seed`.

## Memory-driver captures

Run from this directory with `HELM_DRIVER=memory HELM_MEMORY_DRIVER_DATA=$PWD/seed.yaml
HELM_NAMESPACE=helm-rs-seed` (the memory driver swaps in a fake kube client, so no cluster is
used). `-o json` where the command has it:

- `upgrade-dry-run.json`: `helm upgrade myrel ./chart --dry-run=client --reuse-values -o json`
- `status.json`, `history.json`, `list.json`: `helm status myrel`, `helm history myrel`, `helm list`
- `get-metadata.json`, `get-values.json`, `get-values-all.json`: `helm get metadata|values
  [--all] myrel`
- `get-notes.txt`, `get-hooks.yaml`, `get-manifest.yaml`, `get-all.txt`: `helm get
  notes|hooks|manifest|all myrel`
- `test.txt`: `helm test myrel`
- `uninstall-dry-run.txt`: `helm uninstall myrel --dry-run`
- `rollback-dry-run.txt`: `helm rollback myrel 1 --dry-run=client`
- `install-dry-run.json`: `helm install myrel ../../manifest/demo-chart -n prod -f
  ../../manifest/demo-chart-values.yaml --dry-run=client -o json` (empty memory store; the demo
  chart, unchanged from before)

## `get-metadata-deps.json`

`helm get metadata deps -o json` on kind, in a temporary `helm-rs-deps-*` namespace deleted
afterwards, for a `parent` chart (version `0.2.0`, appVersion `2.0.0`, empty values) whose
`Chart.yaml` depends on a copy of `chart/` at `../probe`:

```yaml
dependencies:
  - name: probe
    version: 0.1.0
    repository: file://../probe
    alias: inner
    condition: inner.enabled
    tags: [backend]
    import-values:
      - child: message
        parent: imported
```

Run after `helm dependency build`, then `helm install deps . -n <ns> --create-namespace --wait`.
Helm reports the dependency under its alias as `name`.

Times carry the capture machine's clock; `test.txt` records the moment it was captured.
