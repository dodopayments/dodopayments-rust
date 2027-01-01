use serde_json::Value;

use crate::error::Result;

/// The query parameters to send. A list gives one parameter for each value, and `null` gives none.
/// A query that is not an object must be a list of name and value pairs.
pub(crate) fn params(query: Option<Value>) -> Result<Vec<(String, Value)>> {
    let entries: Vec<(String, Value)> = match query {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(map)) => map.into_iter().collect(),
        Some(pairs) => serde_json::from_value(pairs)?,
    };
    let mut params = Vec::with_capacity(entries.len());
    for (name, value) in entries {
        match value {
            Value::Array(values) if crate::REPEAT_QUERY_ARRAYS => {
                params.extend(values.into_iter().map(|value| (name.clone(), value)));
            }
            value => params.push((name, value)),
        }
    }
    params.retain(|(_, value)| !value.is_null());
    Ok(params)
}
