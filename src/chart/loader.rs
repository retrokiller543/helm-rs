//! Reading charts from directories and archives: Helm's `pkg/chart/loader` (`load.go`,
//! `archive/archive.go`, `archive/budget.go`) and `pkg/chart/v2/loader`.

use std::io::Read;
use std::path::Path;

use flate2::read::GzDecoder;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tar::EntryType;

use super::ignore::{HELM_IGNORE, Rules};
use super::yaml;
use super::{Chart, Error, File, metadata::Dependency, parse_values};

/// Helm's `archive.MaxDecompressedChartSize`: 100 MiB of decompressed content per chart (shared
/// by a chart's whole tree for directories, per archive for archives).
pub const MAX_DECOMPRESSED_SIZE: i64 = 100 * 1024 * 1024;

/// The chart loader flavour, chosen by `apiVersion`: v1/v2 or the internal v3.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flavor {
    V2,
    V3,
}

/// Picks the flavour from a `Chart.yaml`'s `apiVersion`, like `loader.LoadDir`/`LoadFile`.
fn flavor_of(chart_yaml: &[u8]) -> Result<Flavor, Error> {
    let document = yaml::parse_first(chart_yaml).map_err(|e| load_error("Chart.yaml", &e))?;

    match document.get("apiVersion").and_then(Value::as_str) {
        Some("v1" | "v2" | "") | None => Ok(Flavor::V2),
        Some("v3") => Ok(Flavor::V3),
        Some(_) => Err(Error::UnsupportedApiVersion),
    }
}

/// Wraps a YAML or typed-decode failure.
fn load_error(file: &str, detail: &dyn std::fmt::Display) -> Error {
    Error::Load {
        file: file.to_owned(),
        detail: detail.to_string(),
    }
}

/// Loads a directory or an archive file.
pub(super) fn load(path: &Path, budget: i64) -> Result<Chart, Error> {
    let io = |source| Error::Io {
        path: path.to_owned(),
        source,
    };

    if std::fs::metadata(path).map_err(io)?.is_dir() {
        return load_dir(path, budget);
    }

    let bytes = std::fs::read(path).map_err(io)?;

    ensure_archive(path, &bytes)?;
    load_archive_bytes(&bytes, budget)
}

/// Loads a chart from archive bytes, dispatching on the `Chart.yaml` inside.
pub(super) fn load_archive_bytes(bytes: &[u8], budget: i64) -> Result<Chart, Error> {
    let files = read_archive(bytes, budget)?;
    let chart_yaml = files
        .iter()
        .find(|f| f.name == "Chart.yaml")
        .ok_or_else(|| {
            Error::Archive("unable to detect chart version, no Chart.yaml found".into())
        })?;
    let flavor = flavor_of(&chart_yaml.data)?;

    load_files(files, flavor)
}

/// Helm's `EnsureArchive`: an early, readable error for files that are not gzip.
fn ensure_archive(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if bytes.starts_with(&[0x1f, 0x8b, 0x08]) {
        return Ok(());
    }

    let name = path.display();
    let ext = path.extension().and_then(|e| e.to_str());

    if matches!(ext, Some("yml" | "yaml")) {
        return Err(Error::NotAnArchive(format!(
            "file '{name}' seems to be a YAML file, but expected a gzipped archive"
        )));
    }

    let head = &bytes[..bytes.len().min(512)];
    let text = head
        .iter()
        .all(|b| matches!(b, b'\t' | b'\n' | b'\r' | 0x0c | 0x20..=0x7e | 0x80..=0xff));
    let kind = if text {
        "text/plain; charset=utf-8"
    } else {
        "application/octet-stream"
    };

    Err(Error::NotAnArchive(format!(
        "file '{name}' does not appear to be a gzipped archive; got '{kind}'"
    )))
}

/// Strips a leading UTF-8 byte order mark.
fn trim_bom(mut data: Vec<u8>) -> Vec<u8> {
    if data.starts_with(&[0xef, 0xbb, 0xbf]) {
        data.drain(..3);
    }

    data
}

/// Helm's `path.Clean`.
fn clean_path(path: &str) -> String {
    let rooted = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();

    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else if !rooted {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }

    let joined = parts.join("/");

    match (rooted, joined.is_empty()) {
        (true, _) => format!("/{joined}"),
        (false, true) => ".".into(),
        (false, false) => joined,
    }
}

/// Reads an archive into memory with Helm's `LoadArchiveFiles` checks.
fn read_archive(bytes: &[u8], budget: i64) -> Result<Vec<File>, Error> {
    let corrupt = |e: std::io::Error| Error::Archive(format!("unable to load chart archive: {e}"));

    if !bytes.starts_with(&[0x1f, 0x8b]) {
        return Err(Error::NotAnArchive(
            "stream does not appear to be a valid chart file (details: gzip: invalid header)"
                .into(),
        ));
    }

    let mut archive = tar::Archive::new(GzDecoder::new(bytes));
    let mut remaining = budget;
    let mut files = Vec::new();

    for entry in archive.entries().map_err(corrupt)? {
        let mut entry = entry.map_err(corrupt)?;
        let kind = entry.header().entry_type();
        let raw_name = String::from_utf8_lossy(&entry.path_bytes()).into_owned();

        if kind.is_dir()
            || (kind == EntryType::Regular && raw_name.ends_with('/'))
            || matches!(kind, EntryType::XGlobalHeader | EntryType::XHeader)
        {
            continue;
        }

        let delimiter = if raw_name.contains('\\') { '\\' } else { '/' };
        let parts: Vec<&str> = raw_name.split(delimiter).collect();
        let joined = parts[1..].join(&delimiter.to_string());
        let unslashed = joined.replace(delimiter, "/");

        if unslashed.starts_with('/') {
            return Err(Error::Archive(
                "chart illegally contains absolute paths".into(),
            ));
        }

        let name = clean_path(&unslashed);

        if name == "." {
            return Err(Error::Archive(format!(
                "chart illegally contains content outside the base directory: {raw_name:?}"
            )));
        }
        if name.starts_with("..") {
            return Err(Error::Archive(
                "chart illegally references parent directory".into(),
            ));
        }
        if is_drive_path(&name) {
            return Err(Error::Archive(
                "chart contains illegally named files".into(),
            ));
        }
        if parts[0] == "Chart.yaml" {
            return Err(Error::Archive("chart yaml not in base directory".into()));
        }

        let size = i64::try_from(entry.size()).unwrap_or(i64::MAX);

        if size > remaining {
            return Err(Error::TooLarge { limit: budget });
        }

        let mut data = Vec::new();
        let written = entry
            .by_ref()
            .take(u64::try_from(remaining).unwrap_or(0))
            .read_to_end(&mut data)
            .map_err(corrupt)?;
        let written = i64::try_from(written).unwrap_or(i64::MAX);

        remaining -= written;
        if written < size || remaining <= 0 {
            return Err(Error::TooLarge { limit: budget });
        }

        files.push(File {
            name,
            data: trim_bom(data),
        });
    }

    if files.is_empty() {
        return Err(Error::EmptyArchive);
    }

    Ok(files)
}

/// Matches Helm's `^[a-zA-Z]:/`.
fn is_drive_path(name: &str) -> bool {
    let bytes = name.as_bytes();

    bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/'
}

/// Loads a chart directory: `.helmignore` aware, symlinks followed, sorted like Go's walk.
fn load_dir(dir: &Path, budget: i64) -> Result<Chart, Error> {
    let chart_yaml = dir.join("Chart.yaml");
    let data = std::fs::read(&chart_yaml).map_err(|source| Error::NoChart {
        path: chart_yaml,
        source,
    })?;
    let flavor = flavor_of(&data)?;
    let ignore_file = dir.join(HELM_IGNORE);
    let mut rules = if ignore_file.exists() {
        let text = std::fs::read(&ignore_file).map_err(|source| Error::Io {
            path: ignore_file,
            source,
        })?;

        Rules::parse(&String::from_utf8_lossy(&text))?
    } else {
        Rules::empty()
    };
    let mut files = Vec::new();
    let mut remaining = budget;

    rules.add_defaults();
    walk(dir, "", &rules, budget, &mut remaining, &mut files)?;

    load_files(files, flavor)
}

/// Walks `dir` (relative name `prefix`) in lexical order, collecting non-ignored files.
fn walk(
    dir: &Path,
    prefix: &str,
    rules: &Rules,
    budget: i64,
    remaining: &mut i64,
    files: &mut Vec<File>,
) -> Result<(), Error> {
    let io = |path: &Path| {
        let path = path.to_owned();

        move |source| Error::Io { path, source }
    };
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .map_err(io(dir))?
        .map(|e| e.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()
        .map_err(io(dir))?;

    names.sort();

    for name in names {
        let path = dir.join(&name);
        let relative = format!("{prefix}{name}");
        let meta = std::fs::metadata(&path).map_err(io(&path))?;

        if meta.is_dir() {
            if !rules.ignore(&relative, true) {
                walk(
                    &path,
                    &format!("{relative}/"),
                    rules,
                    budget,
                    remaining,
                    files,
                )?;
            }

            continue;
        }
        if rules.ignore(&relative, false) {
            continue;
        }
        if !meta.is_file() {
            return Err(Error::Archive(format!(
                "cannot load irregular file {} as it has file mode type bits set",
                path.display()
            )));
        }

        let size = i64::try_from(meta.len()).unwrap_or(i64::MAX);
        let too_large = || {
            Error::Archive(format!(
                "error reading {relative}: chart exceeds maximum decompressed size of {budget} bytes"
            ))
        };

        if size > *remaining {
            return Err(too_large());
        }

        let mut data = Vec::new();

        std::fs::File::open(&path)
            .map_err(io(&path))?
            .take(u64::try_from(*remaining).unwrap_or(0) + 1)
            .read_to_end(&mut data)
            .map_err(io(&path))?;

        let read = i64::try_from(data.len()).unwrap_or(i64::MAX);

        if read > *remaining {
            return Err(too_large());
        }
        *remaining -= read;
        files.push(File {
            name: relative,
            data: trim_bom(data),
        });
    }

    Ok(())
}

/// Decodes a YAML file into a typed model through JSON, like `sigs.k8s.io/yaml`.
fn decode<T: DeserializeOwned>(file: &str, data: &[u8]) -> Result<T, Error> {
    let value = yaml::parse_first(data).map_err(|e| load_error(file, &e))?;
    let value = strip_nulls(value);

    serde_json::from_value(value)
        .map_err(|e| load_error(file, &format!("error unmarshaling JSON: {e}")))
}

/// Drops `null` object members, which Go's JSON decoder leaves at their zero value.
fn strip_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_nulls(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(strip_nulls).collect()),
        other => other,
    }
}

/// Helm's `LoadFiles`: classifies the files of one chart and loads its subcharts recursively.
fn load_files(files: Vec<File>, flavor: Flavor) -> Result<Chart, Error> {
    let mut chart = Chart::default();
    let mut subcharts: Vec<(String, Vec<File>)> = Vec::new();
    let mut have_metadata = false;

    for file in &files {
        if file.name == "Chart.yaml" {
            chart.metadata = decode("Chart.yaml", &file.data)?;
            have_metadata = true;
            if chart.metadata.api_version.is_empty() {
                chart.metadata.api_version = if flavor == Flavor::V3 { "v3" } else { "v1" }.into();
            }
        }
    }

    chart.values = Value::Object(serde_json::Map::new());

    for file in files {
        let v1 = chart.metadata.api_version == "v1";

        match file.name.as_str() {
            "Chart.yaml" => {}
            "Chart.lock" => chart.lock = Some(decode("Chart.lock", &file.data)?),
            "values.yaml" => {
                chart.values =
                    parse_values(&file.data).map_err(|e| load_error("values.yaml", &e))?;
                chart.values_raw = Some(file.data);
            }
            "values.schema.json" => chart.schema_raw = Some(file.data),
            "requirements.yaml" if flavor == Flavor::V2 => {
                let requirements: Requirements = decode("requirements.yaml", &file.data)?;

                if let Some(dependencies) = requirements.dependencies {
                    chart.metadata.dependencies = dependencies;
                }
                if v1 {
                    chart.files.push(file);
                }
            }
            "requirements.lock" if flavor == Flavor::V2 => {
                chart.lock = Some(decode("requirements.lock", &file.data)?);
                if v1 {
                    chart.files.push(file);
                }
            }
            name if name.starts_with("templates/") => chart.templates.push(file),
            name if name.starts_with("charts/") => {
                let rest = &name["charts/".len()..];

                if Path::new(name).extension().is_some_and(|e| e == "prov") {
                    chart.files.push(file);

                    continue;
                }

                let key = rest.split('/').next().unwrap_or(rest).to_owned();
                let entry = File {
                    name: rest.to_owned(),
                    data: file.data,
                };

                match subcharts.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, group)) => group.push(entry),
                    None => subcharts.push((key, vec![entry])),
                }
            }
            _ => chart.files.push(file),
        }
    }

    if !have_metadata {
        return Err(Error::MissingChartYaml);
    }

    chart.metadata.validate()?;

    for (name, group) in subcharts {
        let loaded = load_subchart(&name, group, flavor).map_err(|source| Error::Subchart {
            name: name.clone(),
            parent: chart.metadata.name.clone(),
            source: Box::new(source),
        })?;

        if let Some(subchart) = loaded {
            chart.dependencies.push(subchart);
        }
    }

    Ok(chart)
}

/// Loads one entry of `charts/`; entries starting with `_` or `.` are skipped.
fn load_subchart(name: &str, mut files: Vec<File>, flavor: Flavor) -> Result<Option<Chart>, Error> {
    if name.starts_with(['_', '.']) {
        return Ok(None);
    }

    if Path::new(name).extension().is_some_and(|e| e == "tgz") {
        let first = files.swap_remove(0);

        if first.name != name {
            return Err(Error::Archive(format!(
                "error unpacking subchart tar: expected {name}, got {}",
                first.name
            )));
        }

        let files = read_archive(&first.data, MAX_DECOMPRESSED_SIZE)?;

        return load_files(files, flavor).map(Some);
    }

    let inner: Vec<File> = files
        .into_iter()
        .filter_map(|f| {
            f.name.split_once('/').map(|(_, rest)| File {
                name: rest.to_owned(),
                data: f.data,
            })
        })
        .collect();

    load_files(inner, flavor).map(Some)
}

/// The part of `requirements.yaml` Helm's v2 loader uses: `dependencies`.
#[derive(serde::Deserialize)]
struct Requirements {
    dependencies: Option<Vec<Option<Dependency>>>,
}

#[cfg(test)]
mod tests;
