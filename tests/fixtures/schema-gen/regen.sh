#!/bin/sh
# Re-records helm-schema's output for every chart and variant (helm-schema 0.24.0, see README.md).
# For each expected/<chart>.<variant>.args the chart is copied to a scratch directory and run with
# those flags (subcharts get their own files there, ignored); the root chart's schema goes to expected/<chart>.<variant>.json. Each
# errors/cases/<name>.yaml is run as the values of a scratch chart and the first error message
# goes to errors/cases/<name>.err. HELM_SCHEMA names the binary (default: helm-schema on PATH).
cd "$(dirname "$0")" || exit 1
bin="${HELM_SCHEMA:-helm-schema}"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for args in expected/*.args; do
  name=${args#expected/}
  name=${name%.args}
  chart=${name%%.*}
  rm -rf "$work/c"
  mkdir "$work/c"
  cp -r "$chart" "$work/c/$chart"
  # shellcheck disable=SC2046
  "$bin" --chart-search-root "$work/c/$chart" --log-level error $(cat "$args") >"$work/out" 2>"$work/err" || {
    cat "$work/err" >&2
    exit 1
  }
  cp "$work/c/$chart/values.schema.json" "expected/$name.json"
done
for case in errors/cases/*.yaml; do
  rm -rf "$work/e"
  mkdir -p "$work/e"
  cp errors/Chart.yaml "$work/e/Chart.yaml"
  cp "$case" "$work/e/values.yaml"
  "$bin" --chart-search-root "$work/e" --dry-run --log-level error >"$work/out" 2>"$work/err"
  sed -n -E 's/.*level=error msg="(.*)" chart_path=.*/\1/p' "$work/err" | head -1 >"${case%.yaml}.err"
done
# The yaml.v3 node dumps behind src/schema/generate/yaml tests: HELM_SCHEMA_SRC names a helm-schema
# checkout at the pinned tag; yamldump.go.txt is built there as cmd/yamldump.
if [ -n "$HELM_SCHEMA_SRC" ]; then
  mkdir -p "$HELM_SCHEMA_SRC/cmd/yamldump"
  cp yamldump.go.txt "$HELM_SCHEMA_SRC/cmd/yamldump/main.go"
  (cd "$HELM_SCHEMA_SRC" && go run ./cmd/yamldump "$OLDPWD/yaml") || exit 1
fi
