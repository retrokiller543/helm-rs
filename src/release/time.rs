//! Serde helpers for the JSON shapes Go emits: `time.Time` with `omitzero`, `[]byte` as base64 and
//! `null` standing in for empty collections.

use base64::{Engine, engine::general_purpose::STANDARD};
use jiff::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

/// Seconds from the Unix epoch to Go's zero `time.Time` (`0001-01-01T00:00:00Z`).
const GO_ZERO_SECONDS: i64 = -62_135_596_800;

/// A Go timestamp: `None` is Go's zero time, which `omitzero` fields leave out.
///
/// Go may also write the empty string for a zero time, which reads as `None`.
pub(crate) mod omit_zero {
    use super::{Deserialize, Deserializer, Serialize, Serializer, Timestamp};

    /// Reads a timestamp, mapping `null`, `""` and the zero time to `None`.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Timestamp>, D::Error> {
        let text = Option::<String>::deserialize(deserializer)?;

        super::parse(text.as_deref())
    }

    /// Writes the timestamp, or `null` for `None` (callers skip `None` fields).
    #[allow(clippy::ref_option)]
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<Timestamp>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        value.serialize(serializer)
    }
}

/// A Go timestamp that Go always writes: `None` is written as Go's zero time.
pub(crate) mod always {
    use super::{Deserializer, GO_ZERO_SECONDS, Serialize, Serializer, Timestamp};

    /// Reads a timestamp like [`super::omit_zero::deserialize`].
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Timestamp>, D::Error> {
        super::omit_zero::deserialize(deserializer)
    }

    /// Writes the timestamp, or Go's zero time for `None`.
    #[allow(clippy::ref_option)]
    pub(crate) fn serialize<S: Serializer>(
        value: &Option<Timestamp>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let zero = Timestamp::from_second(GO_ZERO_SECONDS).ok();

        value.or(zero).serialize(serializer)
    }
}

/// Parses an optional RFC 3339 string, mapping empty and zero times to `None`.
fn parse<E: Error>(text: Option<&str>) -> Result<Option<Timestamp>, E> {
    let Some(text) = text.filter(|text| !text.is_empty()) else {
        return Ok(None);
    };
    let timestamp: Timestamp = text.parse().map_err(E::custom)?;

    Ok((timestamp.as_second() != GO_ZERO_SECONDS).then_some(timestamp))
}

/// Go `[]byte`: a base64 string, `null` when nil.
pub(crate) mod bytes {
    use super::{Deserializer, Serializer};

    /// Reads base64 (or `null`) into bytes.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<u8>, D::Error> {
        super::read_bytes(deserializer)
    }

    /// Writes bytes as a base64 string, also when empty.
    pub(crate) fn serialize<S: Serializer>(value: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        super::write_bytes(value, serializer, false)
    }
}

/// Go `[]byte` that is `null` when nil or empty (the chart schema).
pub(crate) mod bytes_or_null {
    use super::{Deserializer, Serializer};

    /// Reads base64 (or `null`) into bytes.
    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<u8>, D::Error> {
        super::read_bytes(deserializer)
    }

    /// Writes bytes as a base64 string, or `null` when empty.
    pub(crate) fn serialize<S: Serializer>(value: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        super::write_bytes(value, serializer, true)
    }
}

/// Reads an optional base64 string into bytes.
fn read_bytes<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
    match Option::<String>::deserialize(deserializer)? {
        Some(text) => STANDARD.decode(text).map_err(D::Error::custom),
        None => Ok(Vec::new()),
    }
}

/// Writes bytes as base64, with `null` for empty input when `null_if_empty` is set.
fn write_bytes<S: Serializer>(
    value: &[u8],
    serializer: S,
    null_if_empty: bool,
) -> Result<S::Ok, S::Error> {
    if null_if_empty && value.is_empty() {
        return serializer.serialize_none();
    }

    serializer.serialize_str(&STANDARD.encode(value))
}

/// Reads `null` as the type's default (Go encodes nil slices as `null`).
pub(crate) fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}
