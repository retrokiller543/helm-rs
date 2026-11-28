# schema-gen fixtures

Golden output of [dadav/helm-schema](https://github.com/dadav/helm-schema) for the native
generator in `src/schema/generate/`.

- Tag `0.24.0`, commit `52bc2fd182c393c0453f5fc08b7cac68c8971a68`.
- Built with Go 1.27.4 (installed with mise): `go build -o helm-schema ./cmd/helm-schema` in a
  checkout of that tag.

## Layout

- `<chart>/`: input charts (`annotations`, `inference`, `helmdocs`, `uncomment`, `refs`, `deps`).
- `expected/<chart>.<variant>.args`: the helm-schema flags of a variant; `.json` its output for the
  root chart, byte for byte.
- `errors/cases/<name>.yaml`: a malformed `values.yaml`; `.err` the first error helm-schema logs.
- `yaml/`: inputs and `yaml.v3` node dumps (`*.yaml.go.json`) that pin the YAML port.
- `yamldump.go.txt`: the Go program that writes the dumps (built as `cmd/yamldump`).

## Re-recording

```sh
git clone --branch 0.24.0 https://github.com/dadav/helm-schema /tmp/helm-schema
(cd /tmp/helm-schema && go build -o /tmp/helm-schema-bin ./cmd/helm-schema)
HELM_SCHEMA=/tmp/helm-schema-bin HELM_SCHEMA_SRC=/tmp/helm-schema tests/fixtures/schema-gen/regen.sh
```

`cargo nextest run schema::generate` compares the native output with these files. The ignored test
`recorded_output_is_current` runs `regen.sh` first (needs `helm-schema` on `PATH`).

## Known differences from helm-schema

- Key order matches: both sort keys alphabetically (Go marshals through a map).
- `FixRequiredProperties` iterates a Go map, so the order of the names it appends to `required` is
  random in Go; here it is sorted.
- Patterns use the Rust `regex` dialect, not Go RE2; error texts for invalid patterns differ.
- Dependencies are the subcharts a loaded `Chart` carries in `charts/` (binding tier 0 of
  `graph.go`), not a file-system search; tiers 1 to 3 (`file://` repositories and
  repository-wide search) are not implemented. There is no cycle detection (a
  tree has no cycles).
  Version constraints use a reimplementation of the Masterminds syntax (`||`, `,`/space `AND`,
  `~ ^ x * -` ranges); prerelease rules and partial-version corner cases may differ.
- `--annotate`, `--check`, `--add-schema-reference`, `--value-files` merging and archive discovery
  are not implemented.
- A `null` entry in `properties` (Go: nil pointer, then a panic or `null`) decodes as an empty schema.
- Mappings with non-string keys inside annotation values fail while decoding, where Go fails when
  serialising.
- Type-error texts for exotic annotation shapes follow `yaml.v3` but are best effort.

## Deliberate differences

The rule is to mirror helm-schema exactly, except that a library never crashes its caller and
never emits a schema that rejects the chart's own values.

- An alias that contains itself (`a: &a {b: *a}`) makes helm-schema overflow its stack. Here it is
  an error, `yaml: anchor 'a' value contains itself`, in the schema decoder, the annotation walk
  and the inference.
- Annotation blocks that expand aliases past `yaml.v3`'s ratio limit fail with `yaml: document
  contains excessive aliasing`, as in helm-schema. The limit is also applied to the walks over the
  values file (annotations and inference), which helm-schema leaves unchecked: a billion-laughs
  `values.yaml` makes it run out of time and memory (a chain of 30 anchored lists, each with two
  aliases to the previous one, did not finish in 30 seconds), here it is an error.
- A `<<` merge key is merged, not treated as a property. helm-schema infers `<<` as a property of
  its own (`base: &base {a: 1}` and `derived: {<<: *base, c: 3}` give `derived` the required
  properties `<<` and `c`, and `additionalProperties: false`), so the schema rejects the values
  Helm loads, `{a: 1, c: 3}`. Here the mapping gets the merged keys with `yaml.v3`'s rules (own
  keys win, earlier sources win, a merge of anything but mappings is the `yaml.v3` error).
- An array item that is a sequence gets an array schema, and an alias to a scalar or a sequence
  the schema of its value. helm-schema types both as `object`, so the schema rejects the values it
  came from.
- With `--uncomment`, the line that ends a block of commented YAML stays in place. helm-schema
  writes the lines after it first, which moves a list in front of its key.
- Errors for JSON texts: empty input reads `unexpected end of JSON input` as in Go, other syntax
  errors name the offending character without Go's description of the context, and type errors
  inside JSON are worded like the YAML ones (`json: cannot unmarshal bool into Go value of type
  schema.schemaAlias` in Go).

