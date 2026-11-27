# Release fixtures

- `install.json`: written by Helm 4.3.0 (`helm install myrel ../manifest/demo-chart -n prod
  -f ../manifest/demo-chart-values.yaml --dry-run=client -o json`). Real Helm output.
- `secret-v1.json`, `secret-v2.json`, `configmap-v1.json`: storage records **written by Helm
  4.3.0** on a kind cluster (`kubectl get secret|configmap -o json`): `helm install demo
  ../manifest/demo-chart`, then `helm upgrade demo … --set replicaCount=2` (Secret driver; v1 is
  superseded), and `HELM_DRIVER=configmap helm install demo-cm …`.
- `record-python-gzip.b64` and `record-python-plain.b64`: **not written by Helm.** They are
  `install.json` re-encoded as Helm's storage encoding (base64 of gzip of compact JSON, and
  base64 of the JSON without gzip) by a Python script; they pin decoding to the exact
  `install.json` content, which the Helm-written records cannot (different release).
- Object fixtures (`<name>.json`): a `kubectl get secret|configmap -o json` object; the decode
  tests extract `data.release` (Secret: base64-decoded once, ConfigMap: as is).
