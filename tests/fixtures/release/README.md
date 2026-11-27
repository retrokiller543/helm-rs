# Release fixtures

- `install.json`: written by Helm 4.3.0 (`helm install myrel ../manifest/demo-chart -n prod
  -f ../manifest/demo-chart-values.yaml --dry-run=client -o json`). Real Helm output.
- `record-python-gzip.b64` and `record-python-plain.b64`: **not written by Helm.** They are
  `install.json` re-encoded as Helm's storage encoding (base64 of gzip of compact JSON, and
  base64 of the JSON without gzip) by a Python script, because dry-run writes no storage record.
  Replace them with Helm-written records when available.
- Object fixtures (`<name>.json`): a `kubectl get secret|configmap -o json` object; the decode
  test extracts `data.release` (Secret: base64-decoded once, ConfigMap: as is).
