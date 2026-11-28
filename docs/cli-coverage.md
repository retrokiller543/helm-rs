# Helm CLI coverage (helm v4.3.0)

Generated from `helm <cmd> --help` of the local helm v4.3.0. It is the checklist for helm-rs's first goal: every command and flag the CLI backend can drive. `completion` and `help` are left out (interactive/meta). Status column: `todo` / `done` / `n/a` (with a reason).

46 leaf commands, 440 command flags, 20 global flags.

## Global flags

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--burst-limit` | int | client-side default throttling limit (default 100) | done |
| `--color` | string | use colored output (never, auto, always) (default "auto") | done |
| `--colour` | string | use colored output (never, auto, always) (default "auto") | done (alias of `--color`) |
| `--content-cache` | string | path to the directory containing cached content (e.g. charts) (default "~/.cache/helm/content") | done |
| `--debug` |  | enable verbose output | done |
| `-h, --help` |  | help for helm | n/a (interactive help) |
| `--kube-apiserver` | string | the address and the port for the Kubernetes API server | done |
| `--kube-as-group` | stringArray | group to impersonate for the operation, this flag can be repeated to specify multiple groups. | done |
| `--kube-as-user` | string | username to impersonate for the operation | done |
| `--kube-ca-file` | string | the certificate authority file for the Kubernetes API server connection | done |
| `--kube-context` | string | name of the kubeconfig context to use | done |
| `--kube-insecure-skip-tls-verify` |  | if true, the Kubernetes API server's certificate will not be checked for validity. This will make your HTTPS connections insecure | done |
| `--kube-tls-server-name` | string | server name to use for Kubernetes API server certificate validation. If it is not provided, the hostname used to contact the server is used | done |
| `--kube-token` | string | bearer token used for authentication | via env `HELM_KUBETOKEN`, never argv |
| `--kubeconfig` | string | path to the kubeconfig file | done |
| `-n, --namespace` | string | namespace scope for this request | done |
| `--qps` | float32 | queries per second used when communicating with the Kubernetes API, not including bursting | done |
| `--registry-config` | string | path to the registry config file (default "~/.config/helm/registry/config.json") | done |
| `--repository-cache` | string | path to the directory containing cached repository indexes (default "~/.cache/helm/repository") | done |
| `--repository-config` | string | path to the file containing repository names and URLs (default "~/.config/helm/repositories.yaml") | done |

## `helm create`

Usage: `helm create NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-p, --starter` | string | the name or absolute path to Helm starter scaffold | done |

## `helm dependency build`

Usage: `helm dependency build CHART [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | keyring containing public keys (default "~/.gnupg/pubring.gpg") | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`DependencyOptions::password`; written to a `0600` temporary registry config for each `oci://` host of the chart's dependencies, never argv) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--skip-refresh` |  | do not refresh the local repository cache | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the packages against signatures | done |

## `helm dependency list`

Usage: `helm dependency list CHART [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--max-col-width` | uint | maximum column width for output table (default 80) | n/a (table only: the backend always passes the largest width so no cell is cut) |

## `helm dependency update`

Usage: `helm dependency update CHART [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | keyring containing public keys (default "~/.gnupg/pubring.gpg") | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`DependencyOptions::password`; written to a `0600` temporary registry config for each `oci://` host of the chart's dependencies, never argv) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--skip-refresh` |  | do not refresh the local repository cache | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the packages against signatures | done |

## `helm env`

Usage: `helm env [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|

## `helm get all`

Usage: `helm get all RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--revision` | int | get the named release with revision | done |
| `--template` | string | go template for formatting the output, eg: {{.Release.Name}} | done (output stays text; see `GetAll`) |

## `helm get hooks`

Usage: `helm get hooks RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--revision` | int | get the named release with revision | done |

## `helm get manifest`

Usage: `helm get manifest RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--revision` | int | get the named release with revision | done |

## `helm get metadata`

Usage: `helm get metadata RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--revision` | int | specify release revision | done |

## `helm get notes`

Usage: `helm get notes RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--revision` | int | get the named release with revision | done |

## `helm get values`

Usage: `helm get values RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-a, --all` |  | dump all (computed) values | done |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--revision` | int | get the named release with revision | done |

## `helm history`

Usage: `helm history RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--max` | int | maximum number of revision to include in history (default 256) | done |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--show-rollback-revision` |  | show the rollback revision column in table output | done (table only; the JSON always has `rollback_revision`) |

## `helm install`

Usage: `helm install [NAME] [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--create-namespace` |  | create the release namespace if not present | done |
| `--dependency-update` |  | update dependencies if they are missing before installing the chart | done |
| `--description` | string | add a custom description | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--disable-openapi-validation` |  | if set, the installation process will not validate rendered templates against the Kubernetes OpenAPI Schema | done |
| `--dry-run` |  | string[="unset"]                   simulates the operation without persisting changes. Must be one of: "none" (default), "client", or "server". '--dry-run=none' executes the operation normally and persists changes (no simulation). '--dry-run=client' simulates the operation client-side only and avoids cluster connections. '--dry-run=server' simulates the operation on the server, requiring cluster connectivity. (default "none") | done (`DryRun`, written as `--dry-run=<mode>`) |
| `--enable-dns` |  | enable DNS lookups when rendering templates | done |
| `--force-conflicts` |  | if set server-side apply will force changes against conflicts | done (`Force::Conflicts`) |
| `--force-replace` |  | force resource updates by replacement | done (`Force::Replace`; Helm rejects it with `--force-conflicts`) |
| `-g, --generate-name` |  | generate the name (and omit the NAME parameter) | done (`ReleaseName::Generated`) |
| `--hide-notes` |  | if set, do not show notes in install output. Does not affect presence in chart metadata | done |
| `--hide-secret` |  | hide Kubernetes Secrets when also using the --dry-run flag | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `-l, --labels` | stringToString | Labels that would be added to release metadata. Should be divided by comma. (default []) | done |
| `--name-template` | string | specify template used to name the release | done (`ReleaseName::Template`) |
| `--no-hooks` |  | prevent hooks from running during install | done |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (never argv: `oci://` charts get a temporary 0600 copy of the registry config with their entry added, other charts are refused; see `ChartPathOptions`) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--post-renderer` | postRendererString | the name of a postrenderer type plugin to be used for post rendering. If it exists, the plugin will be used | done |
| `--post-renderer-args` | postRendererArgsSlice | an argument to the post-renderer (can specify multiple) (default []) | done |
| `--render-subchart-notes` |  | if set, render subchart notes along with the parent | done |
| `--replace` |  | reuse the given name, only if that name is a deleted release which remains in the history. This is unsafe in production | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--rollback-on-failure` |  | if set, Helm will rollback (uninstall) the installation upon failure. The --wait flag will be default to "watcher" if --rollback-on-failure is set | done |
| `--server-side` |  | object updates run in the server instead of the client (default true) | done (`Option<bool>`, written as `--server-side=<bool>`) |
| `--set` | stringArray | set values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--set-file` | stringArray | set values from respective files specified via the command line (can specify multiple or separate values with commas: key1=path1,key2=path2) | done |
| `--set-json` | stringArray | set JSON values on the command line (can specify multiple or separate values with commas: key1=jsonval1,key2=jsonval2 or using json format: {"key1": jsonval1, "key2": "jsonval2"}) | done |
| `--set-literal` | stringArray | set a literal STRING value on the command line | done |
| `--set-string` | stringArray | set STRING values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--skip-crds` |  | if set, no CRDs will be installed. By default, CRDs are installed if not already present | done |
| `--skip-schema-validation` |  | if set, disables JSON schema validation | done |
| `--take-ownership` |  | if set, install will ignore the check for helm annotations and take ownership of the existing resources | done |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |
| `--username` | string | chart repository username where to locate the requested chart | done (for `oci://` with a password it travels in the temporary registry config) |
| `-f, --values` | strings | specify values in a YAML file or a URL (can specify multiple) | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |
| `--wait` |  | WaitStrategy[=watcher]                wait until resources are ready (up to --timeout). Use '--wait' alone for 'watcher' strategy, or specify one of: 'watcher', 'hookOnly', 'legacy'. Default when flag is omitted: 'hookOnly'. (default hookOnly) | done (`WaitStrategy`, always written as `--wait=<strategy>`) |
| `--wait-for-jobs` |  | if set and --wait enabled, will wait until all Jobs have been completed before marking the release as successful. It will wait for as long as --timeout | done |

## `helm lint`

Usage: `helm lint PATH [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--kube-version` | string | Kubernetes version used for capabilities and deprecation checks | done |
| `--quiet` |  | print only warnings and errors | done |
| `--set` | stringArray | set values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--set-file` | stringArray | set values from respective files specified via the command line (can specify multiple or separate values with commas: key1=path1,key2=path2) | done |
| `--set-json` | stringArray | set JSON values on the command line (can specify multiple or separate values with commas: key1=jsonval1,key2=jsonval2 or using json format: {"key1": jsonval1, "key2": "jsonval2"}) | done |
| `--set-literal` | stringArray | set a literal STRING value on the command line | done |
| `--set-string` | stringArray | set STRING values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--skip-schema-validation` |  | if set, disables JSON schema validation | done |
| `--strict` |  | fail on lint warnings | done (a failing lint is a `LintReport` with `passed() == false`) |
| `-f, --values` | strings | specify values in a YAML file or a URL (can specify multiple) | done |
| `--with-subcharts` |  | lint dependent charts | done |

## `helm list`

Usage: `helm list [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-A, --all-namespaces` |  | list releases across all namespaces | done |
| `-d, --date` |  | sort by release date | done |
| `--deployed` |  | show deployed releases | done |
| `--failed` |  | show failed releases | done |
| `-f, --filter` | string | a regular expression (Perl compatible). Any releases that match the expression will be included in the results | done |
| `-m, --max` | int | maximum number of releases to fetch (default 256) | done |
| `--no-headers` |  | don't print headers when using the default output format | n/a (table output only; the backend reads JSON) |
| `--offset` | int | next release index in the list, used to offset from start value | done |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--pending` |  | show pending releases | done |
| `-r, --reverse` |  | reverse the sort order | done |
| `-l, --selector` | string | Selector (label query) to filter on, supports '=', '==', and '!='.(e.g. -l key1=value1,key2=value2). Works only for secret(default) and configmap storage backends. | done |
| `-q, --short` |  | output short (quiet) listing format | n/a (changes the output shape; the typed output is the full list, the names are in it) |
| `--superseded` |  | show superseded releases | done |
| `--time-format` | string | format time using golang time formatter. Example: --time-format "2006-01-02 15:04:05Z0700" | n/a (the typed output parses Helm's default time format) |
| `--uninstalled` |  | show uninstalled releases (if 'helm uninstall --keep-history' was used) | done |
| `--uninstalling` |  | show releases that are currently being uninstalled | done |

## `helm package`

Usage: `helm package [CHART_PATH] [...] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--app-version` | string | set the appVersion on the chart to this version | done |
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `-u, --dependency-update` |  | update dependencies from "Chart.yaml" to dir "charts/" before packaging | done |
| `-d, --destination` | string | location to write the chart. (default ".") | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key` | string | name of the key to use when signing. Used if --sign is true | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of a public keyring (default "~/.gnupg/pubring.gpg") | done |
| `--passphrase-file` | string | location of a file which contains the passphrase for the signing key. Use "-" in order to read from stdin. | done (`Passphrase`: a file, or a secret through stdin `-`) |
| `--password` | string | chart repository password where to locate the requested chart | done (`Package::password`; written to a `0600` temporary registry config for every `oci://` dependency host of the charts, never argv) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--sign` |  | use a PGP private key to sign this package | done (needs `--key`; see `Package`) |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--version` | string | set the version on the chart to this semver version | done |

## `helm plugin install`

Usage: `helm plugin install [options] <path|url> [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify registry client using this SSL certificate file | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the plugin download | done |
| `--key-file` | string | identify registry client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--password` | string | registry password | n/a (Helm 4.3.0 ignores it for OCI plugins, `pkg/getter/ocigetter.go`; authenticate with `registry login`) |
| `--plain-http` |  | use insecure HTTP connections for the plugin download | done |
| `--username` | string | registry username | done |
| `--verify` |  | verify the plugin signature before installing (default true) | done |
| `--version` | string | specify a version constraint. If this is not specified, the latest version is installed | done |

## `helm plugin list`

Usage: `helm plugin list [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--type` | string | Plugin type | done |

## `helm plugin package`

Usage: `helm plugin package [PATH] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-d, --destination` | string | location to write the plugin tarball. (default ".") | done |
| `--key` | string | name of the key to use when signing. Used if --sign is true | done |
| `--keyring` | string | location of a public keyring (default "~/.gnupg/pubring.gpg") | done |
| `--passphrase-file` | string | location of a file which contains the passphrase for the signing key. Use "-" to read from stdin. | done |
| `--sign` |  | use a PGP private key to sign this plugin (default true) | done |

## `helm plugin uninstall`

Usage: `helm plugin uninstall <plugin>... [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|

## `helm plugin update`

Usage: `helm plugin update <plugin>... [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|

## `helm plugin verify`

Usage: `helm plugin verify [PATH] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--keyring` | string | keyring containing public keys (default "~/.gnupg/pubring.gpg") | done |

## `helm pull`

Usage: `helm pull [chart URL | repo/chartname] [...] [flags]`

The repeated `[...]` form is a loop over the charts with the same flags, so `Pull` takes one chart and the caller repeats it (each pull is independent; Helm itself stops at the first failure).

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `-d, --destination` | string | location to write the chart. If this and untardir are specified, untardir is appended to this (default ".") | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored. | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--prov` |  | fetch the provenance file, but don't perform verification | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--untar` |  | if set to true, will untar the chart after downloading it | done |
| `--untardir` | string | if untar is specified, this flag specifies the name of the directory into which the chart is expanded (default ".") | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm push`

Usage: `helm push [chart] [remote] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify registry client using this SSL certificate file | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart upload | done |
| `--key-file` | string | identify registry client using this SSL key file | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`Push::password`; written to a `0600` temporary registry config for the host of `remote`, never argv) |
| `--plain-http` |  | use insecure HTTP connections for the chart upload | done |
| `--username` | string | chart repository username where to locate the requested chart | done |

## `helm registry login`

Usage: `helm registry login [host] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify registry client using this SSL certificate file | done |
| `--insecure` |  | allow connections to TLS registry without certs | done |
| `--key-file` | string | identify registry client using this SSL key file | done |
| `-p, --password` | string | registry password or identity token | done (via `--password-stdin`, never argv) |
| `--password-stdin` |  | read password or identity token from stdin | done |
| `--plain-http` |  | use insecure HTTP connections for the chart upload | done |
| `-u, --username` | string | registry username | done |

## `helm registry logout`

Usage: `helm registry logout [host] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|

## `helm repo add`

Usage: `helm repo add [NAME] [URL] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--allow-deprecated-repos` |  | by default, this command will not allow adding official repos that have been permanently deleted. This disables that behavior | done |
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--force-update` |  | replace (overwrite) the repo if it already exists | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the repository | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password | done (via `--password-stdin`, never argv) |
| `--password-stdin` |  | read chart repository password from stdin | done |
| `--timeout` | duration | time to wait for the index file download to complete (default 2m0s) | done |
| `--username` | string | chart repository username | done |

## `helm repo index`

Usage: `helm repo index [DIR] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--json` |  | output in JSON format | done |
| `--merge` | string | merge the generated index into the given index | done |
| `--url` | string | url of chart repository | done |

## `helm repo list`

Usage: `helm repo list [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--no-headers` |  | suppress headers in the output | n/a (table only; the typed output is JSON) |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |

## `helm repo remove`

Usage: `helm repo remove [REPO1 [REPO2 ...]] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|

## `helm repo update`

Usage: `helm repo update [REPO1 [REPO2 ...]] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--timeout` | duration | time to wait for the index file download to complete (default 2m0s) | done |

## `helm rollback`

Usage: `helm rollback <RELEASE> [REVISION] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--cleanup-on-fail` |  | allow deletion of new resources created in this rollback when rollback fails | done |
| `--description` | string | add a custom description for the rollback (max 256 characters) | done |
| `--dry-run` |  | string[="unset"]      simulates the operation without persisting changes. Must be one of: "none" (default), "client", or "server". '--dry-run=none' executes the operation normally and persists changes (no simulation). '--dry-run=client' simulates the operation client-side only and avoids cluster connections. '--dry-run=server' simulates the operation on the server, requiring cluster connectivity. (default "none") | done (`DryRun`, written as `--dry-run=<mode>`) |
| `--force-conflicts` |  | if set server-side apply will force changes against conflicts | done (`Force::Conflicts`) |
| `--force-replace` |  | force resource updates by replacement | done (`Force::Replace`; Helm rejects it with `--force-conflicts`) |
| `--history-max` | int | limit the maximum number of revisions saved per release. Use 0 for no limit (default 10) | done |
| `--no-hooks` |  | prevent hooks from running during rollback | done |
| `--server-side` | string | must be "true", "false" or "auto". Object updates run in the server instead of the client ("auto" defaults the value from the previous chart release's method) (default "auto") | done (`ServerSide`, written as `--server-side=<auto|true|false>`) |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |
| `--wait` |  | WaitStrategy[=watcher]   wait until resources are ready (up to --timeout). Use '--wait' alone for 'watcher' strategy, or specify one of: 'watcher', 'hookOnly', 'legacy'. Default when flag is omitted: 'hookOnly'. (default hookOnly) | done (`WaitStrategy`, always written as `--wait=<strategy>`) |
| `--wait-for-jobs` |  | if set and --wait enabled, will wait until all Jobs have been completed before marking the release as successful. It will wait for as long as --timeout | done |

## `helm search hub`

Usage: `helm search hub [KEYWORD] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--endpoint` | string | Hub instance to query for charts (default "https://hub.helm.sh") | done |
| `--fail-on-no-result` |  | search fails if no results are found | done |
| `--list-repo-url` |  | print charts repository URL | n/a (table only; the JSON always carries the repository) |
| `--max-col-width` | uint | maximum column width for output table (default 50) | n/a (table only) |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |

## `helm search repo`

Usage: `helm search repo [keyword] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--devel` |  | use development versions (alpha, beta, and release candidate releases), too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--fail-on-no-result` |  | search fails if no results are found | done |
| `--max-col-width` | uint | maximum column width for output table (default 50) | n/a (table only) |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `-r, --regexp` |  | use regular expressions for searching repositories you have added | done |
| `--version` | string | search using semantic versioning constraints on repositories you have added | done |
| `-l, --versions` |  | show the long listing, with each version of each chart on its own line, for repositories you have added | done |

## `helm show all`

Usage: `helm show all [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm show chart`

Usage: `helm show chart [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm show crds`

Usage: `helm show crds [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm show readme`

Usage: `helm show readme [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm show values`

Usage: `helm show values [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--jsonpath` | string | supply a JSONPath expression to filter the output | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (`ChartPathOptions::password`; for `oci://` charts written to a `0600` temporary registry config, never argv; refused for other charts) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |

## `helm status`

Usage: `helm status RELEASE_NAME [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--revision` | int | if set, display the status of the named release with revision | done |

## `helm template`

Usage: `helm template [NAME] [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `-a, --api-versions` | strings | Kubernetes api versions used for Capabilities.APIVersions (multiple can be specified) | done |
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--create-namespace` |  | create the release namespace if not present | done |
| `--dependency-update` |  | update dependencies if they are missing before installing the chart | done |
| `--description` | string | add a custom description | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--disable-openapi-validation` |  | if set, the installation process will not validate rendered templates against the Kubernetes OpenAPI Schema | done |
| `--dry-run` |  | string[="unset"]                   simulates the operation either client-side or server-side. Must be either: "client", or "server". '--dry-run=client simulates the operation client-side only and avoids cluster connections. '--dry-run=server' simulates/validates the operation on the server, requiring cluster connectivity. (default "client") | done (`DryRun`; `None` is refused, `helm template` is always a dry run) |
| `--enable-dns` |  | enable DNS lookups when rendering templates | done |
| `--force-conflicts` |  | if set server-side apply will force changes against conflicts | done |
| `--force-replace` |  | force resource updates by replacement | done |
| `-g, --generate-name` |  | generate the name (and omit the NAME parameter) | done (`ReleaseName::Generated`; Helm 4.3 ignores it for `template`, the name stays `release-name`) |
| `--include-crds` |  | include CRDs in the templated output | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `--is-upgrade` |  | set .Release.IsUpgrade instead of .Release.IsInstall | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `--kube-version` | string | Kubernetes version used for Capabilities.KubeVersion | done |
| `-l, --labels` | stringToString | Labels that would be added to release metadata. Should be divided by comma. (default []) | done |
| `--name-template` | string | specify template used to name the release | done (`ReleaseName::Template`) |
| `--no-hooks` |  | prevent hooks from running during install | done |
| `--output-dir` | string | writes the executed templates to files in output-dir instead of stdout | done (`Templated::Written`, the files Helm reports) |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | via stdin or a temp file, never argv |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--post-renderer` | postRendererString | the name of a postrenderer type plugin to be used for post rendering. If it exists, the plugin will be used | done |
| `--post-renderer-args` | postRendererArgsSlice | an argument to the post-renderer (can specify multiple) (default []) | done |
| `--release-name` |  | use release name in the output-dir path. | done (`use_release_name`) |
| `--replace` |  | reuse the given name, only if that name is a deleted release which remains in the history. This is unsafe in production | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--rollback-on-failure` |  | if set, Helm will rollback (uninstall) the installation upon failure. The --wait flag will be default to "watcher" if --rollback-on-failure is set | done |
| `--server-side` |  | object updates run in the server instead of the client (default true) | done (`Option<bool>`, written as `--server-side=<bool>`) |
| `--set` | stringArray | set values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--set-file` | stringArray | set values from respective files specified via the command line (can specify multiple or separate values with commas: key1=path1,key2=path2) | done |
| `--set-json` | stringArray | set JSON values on the command line (can specify multiple or separate values with commas: key1=jsonval1,key2=jsonval2 or using json format: {"key1": jsonval1, "key2": "jsonval2"}) | done |
| `--set-literal` | stringArray | set a literal STRING value on the command line | done |
| `--set-string` | stringArray | set STRING values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `-s, --show-only` | stringArray | only show manifests rendered from the given templates | done |
| `--skip-crds` |  | if set, no CRDs will be installed. By default, CRDs are installed if not already present | done |
| `--skip-schema-validation` |  | if set, disables JSON schema validation | done |
| `--skip-tests` |  | skip tests from templated output | done |
| `--take-ownership` |  | if set, install will ignore the check for helm annotations and take ownership of the existing resources | done |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |
| `--username` | string | chart repository username where to locate the requested chart | done |
| `-f, --values` | strings | specify values in a YAML file or a URL (can specify multiple) | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |
| `--wait` |  | WaitStrategy[=watcher]                wait until resources are ready (up to --timeout). Use '--wait' alone for 'watcher' strategy, or specify one of: 'watcher', 'hookOnly', 'legacy'. Default when flag is omitted: 'hookOnly'. (default hookOnly) | done (`WaitStrategy`, always written as `--wait=<strategy>`) |
| `--wait-for-jobs` |  | if set and --wait enabled, will wait until all Jobs have been completed before marking the release as successful. It will wait for as long as --timeout | done |

## `helm test`

Usage: `helm test [RELEASE] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--filter` | strings | specify tests by attribute (currently "name") using attribute=value syntax or '!attribute=value' to exclude a test (can specify multiple or separate values with commas: name=test1,name=test2) | done |
| `--logs` |  | dump the logs from test pods (this runs after all tests are complete, but before any cleanup) | done |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |

## `helm uninstall`

Usage: `helm uninstall RELEASE_NAME [...] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--cascade` | string | Must be "background", "orphan", or "foreground". Selects the deletion cascading strategy for the dependents. Defaults to background. Use "foreground" with --wait to ensure resources with finalizers are fully deleted before returning. (default "background") | done |
| `--description` | string | add a custom description | done |
| `--dry-run` |  | simulate a uninstall | done |
| `--ignore-not-found` |  | Treat "release not found" as a successful uninstall | done |
| `--keep-history` |  | remove all associated resources and mark the release as deleted, but retain the release history | done |
| `--no-hooks` |  | prevent hooks from running during uninstallation | done |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |
| `--wait` |  | WaitStrategy[=watcher]   wait until resources are ready (up to --timeout). Use '--wait' alone for 'watcher' strategy, or specify one of: 'watcher', 'hookOnly', 'legacy'. Default when flag is omitted: 'hookOnly'. (default hookOnly) | done (`WaitStrategy`, always written as `--wait=<strategy>`) |

## `helm upgrade`

Usage: `helm upgrade [RELEASE] [CHART] [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--ca-file` | string | verify certificates of HTTPS-enabled servers using this CA bundle | done |
| `--cert-file` | string | identify HTTPS client using this SSL certificate file | done |
| `--cleanup-on-fail` |  | allow deletion of new resources created in this upgrade when upgrade fails | done |
| `--create-namespace` |  | if --install is set, create the release namespace if not present | done |
| `--dependency-update` |  | update dependencies if they are missing before installing the chart | done |
| `--description` | string | add a custom description | done |
| `--devel` |  | use development versions, too. Equivalent to version '>0.0.0-0'. If --version is set, this is ignored | done |
| `--disable-openapi-validation` |  | if set, the upgrade process will not validate rendered templates against the Kubernetes OpenAPI Schema | done |
| `--dry-run` |  | string[="unset"]                   simulates the operation without persisting changes. Must be one of: "none" (default), "client", or "server". '--dry-run=none' executes the operation normally and persists changes (no simulation). '--dry-run=client' simulates the operation client-side only and avoids cluster connections. '--dry-run=server' simulates the operation on the server, requiring cluster connectivity. (default "none") | done (`DryRun`, written as `--dry-run=<mode>`) |
| `--enable-dns` |  | enable DNS lookups when rendering templates | done |
| `--force-conflicts` |  | if set server-side apply will force changes against conflicts | done (`Force::Conflicts`) |
| `--force-replace` |  | force resource updates by replacement | done (`Force::Replace`; Helm rejects it with `--force-conflicts`) |
| `--hide-notes` |  | if set, do not show notes in upgrade output. Does not affect presence in chart metadata | done |
| `--hide-secret` |  | hide Kubernetes Secrets when also using the --dry-run flag | done |
| `--history-max` | int | limit the maximum number of revisions saved per release. Use 0 for no limit (default 10) | done |
| `--insecure-skip-tls-verify` |  | skip tls certificate checks for the chart download | done |
| `-i, --install` |  | if a release by this name doesn't already exist, run an install | done |
| `--key-file` | string | identify HTTPS client using this SSL key file | done |
| `--keyring` | string | location of public keys used for verification (default "~/.gnupg/pubring.gpg") | done |
| `-l, --labels` | stringToString | Labels that would be added to release metadata. Should be separated by comma. Original release labels will be merged with upgrade labels. You can unset label using null. (default []) | done |
| `--no-hooks` |  | disable pre/post upgrade hooks | done |
| `-o, --output` | format | prints the output in the specified format. Allowed values: table, json, yaml (default table) | n/a (typed output) |
| `--pass-credentials` |  | pass credentials to all domains | done |
| `--password` | string | chart repository password where to locate the requested chart | done (never argv: `oci://` charts get a temporary 0600 copy of the registry config with their entry added, other charts are refused; see `ChartPathOptions`) |
| `--plain-http` |  | use insecure HTTP connections for the chart download | done |
| `--post-renderer` | postRendererString | the name of a postrenderer type plugin to be used for post rendering. If it exists, the plugin will be used | done |
| `--post-renderer-args` | postRendererArgsSlice | an argument to the post-renderer (can specify multiple) (default []) | done |
| `--render-subchart-notes` |  | if set, render subchart notes along with the parent | done |
| `--repo` | string | chart repository url where to locate the requested chart | done |
| `--reset-then-reuse-values` |  | when upgrading, reset the values to the ones built into the chart, apply the last release's values and merge in any overrides from the command line via --set and -f. If '--reset-values' or '--reuse-values' is specified, this is ignored | done (`ValuesMode::ResetThenReuse`) |
| `--reset-values` |  | when upgrading, reset the values to the ones built into the chart | done (`ValuesMode::Reset`) |
| `--reuse-values` |  | when upgrading, reuse the last release's values and merge in any overrides from the command line via --set and -f. If '--reset-values' is specified, this is ignored | done (`ValuesMode::Reuse`) |
| `--rollback-on-failure` |  | if set, Helm will rollback the upgrade to previous success release upon failure. The --wait flag will be defaulted to "watcher" if --rollback-on-failure is set | done |
| `--server-side` | string | must be "true", "false" or "auto". Object updates run in the server instead of the client ("auto" defaults the value from the previous chart release's method) (default "auto") | done (`ServerSide`, written as `--server-side=<auto|true|false>`) |
| `--set` | stringArray | set values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--set-file` | stringArray | set values from respective files specified via the command line (can specify multiple or separate values with commas: key1=path1,key2=path2) | done |
| `--set-json` | stringArray | set JSON values on the command line (can specify multiple or separate values with commas: key1=jsonval1,key2=jsonval2 or using json format: {"key1": jsonval1, "key2": "jsonval2"}) | done |
| `--set-literal` | stringArray | set a literal STRING value on the command line | done |
| `--set-string` | stringArray | set STRING values on the command line (can specify multiple or separate values with commas: key1=val1,key2=val2) | done |
| `--skip-crds` |  | if set, no CRDs will be installed when an upgrade is performed with install flag enabled. By default, CRDs are installed if not already present, when an upgrade is performed with install flag enabled | done |
| `--skip-schema-validation` |  | if set, disables JSON schema validation | done |
| `--take-ownership` |  | if set, upgrade will ignore the check for helm annotations and take ownership of the existing resources | done |
| `--timeout` | duration | time to wait for any individual Kubernetes operation (like Jobs for hooks) (default 5m0s) | done |
| `--username` | string | chart repository username where to locate the requested chart | done (for `oci://` with a password it travels in the temporary registry config) |
| `-f, --values` | strings | specify values in a YAML file or a URL (can specify multiple) | done |
| `--verify` |  | verify the package before using it | done |
| `--version` | string | specify a version constraint for the chart version to use. This constraint can be a specific tag (e.g. 1.1.1) or it may reference a valid range (e.g. ^2.0.0). If this is not specified, the latest version is used | done |
| `--wait` |  | WaitStrategy[=watcher]                wait until resources are ready (up to --timeout). Use '--wait' alone for 'watcher' strategy, or specify one of: 'watcher', 'hookOnly', 'legacy'. Default when flag is omitted: 'hookOnly'. (default hookOnly) | done (`WaitStrategy`, always written as `--wait=<strategy>`) |
| `--wait-for-jobs` |  | if set and --wait enabled, will wait until all Jobs have been completed before marking the release as successful. It will wait for as long as --timeout | done |

## `helm verify`

Usage: `helm verify PATH [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--keyring` | string | keyring containing public keys (default "~/.gnupg/pubring.gpg") | done |

## `helm version`

Usage: `helm version [flags]`

| Flag | Arg | Description | Status |
|---|---|---|---|
| `--short` |  | print the version number | n/a (typed output: the backend always reads every field through `--template`) |
| `--template` | string | template for version string format | done (used internally to read the typed fields) |
