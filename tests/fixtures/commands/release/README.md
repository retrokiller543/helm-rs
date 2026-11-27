# Release command fixtures

All outputs were captured from the local Helm 4.3.0 without a cluster, using
`HELM_DRIVER=memory` (the memory driver swaps in a fake kube client).

- `chart/`: a one-ConfigMap chart for the real-helm and cluster tests (hand-written).
- `seed.yaml`: the `HELM_MEMORY_DRIVER_DATA` input. **Derived, not written by Helm in this form**:
  `install-dry-run.json` re-encoded with `jq` into three records of the demo chart (`myrel`
  revision 1 `superseded`, `myrel` revision 2 `deployed` with `apply_method` `ssa`, `broken`
  revision 1 `failed`), because a dry run stores nothing and a real install needs a cluster.
- `install-dry-run.json`: `helm install myrel ../../manifest/demo-chart -n prod
  -f ../../manifest/demo-chart-values.yaml --dry-run=client -o json` (empty memory store).
- `upgrade-dry-run.json`: `helm upgrade myrel ../../manifest/demo-chart -n prod --dry-run=client
  --reuse-values -o json` against `seed.yaml`.
- `status.json`, `history.json`, `list.json`, `get-metadata.json`, `get-values.json`,
  `get-values-all.json`, `get-notes.txt`, `get-hooks.yaml`, `get-manifest.yaml`, `get-all.txt`,
  `test.txt`: `helm status|history|list|get ...|test myrel -n prod` (with `-o json` where the
  command has it) against `seed.yaml`. Times carry the capture machine's offset (CET).
- `uninstall-dry-run.txt`, `rollback-dry-run.txt`: `helm uninstall myrel --dry-run` and
  `helm rollback myrel 1 --dry-run=client` against `seed.yaml`.
