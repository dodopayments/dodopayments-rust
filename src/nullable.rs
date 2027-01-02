use serde::{Deserialize, Deserializer};

/// Reads a field of an update. `null` gives `Some(None)`, because `None` means that the field is
/// not there.
pub(crate) fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer).map(Some)
}
