#!/bin/sh
# Re-records Helm's verdict for every case: `helm template <chart> -f <case>.yaml` (Helm 4.3.0).
# Each <case>.helm holds `ok`, or `error` followed by Helm's stderr.
cd "$(dirname "$0")" || exit 1
for chart in strict withsub modern urn remote; do
  for case in "$chart"/cases/*.yaml; do
    out="${case%.yaml}.helm"
    if err=$(helm template "$chart" -f "$case" 2>&1 >/dev/null); then
      printf 'ok\n' >"$out"
    else
      printf 'error\n%s\n' "$err" >"$out"
    fi
  done
done
