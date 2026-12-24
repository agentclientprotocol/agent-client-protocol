//! JSON-RPC requests, responses and request IDs.

use std::sync::Arc;

use derive_more::{Display, From};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use super::Error;

// RFC 8259 §6 gives the integer range that JSON parsers can agree on exactly.
const MAX_SAFE_INTEGER: i64 = (1 << 53) - 1;

/// The ID of a JSON-RPC request.
///
/// A sender MUST use a string or an integer from `-9007199254740991` to
/// `9007199254740991` inclusive. Use a string for values outside this range.
///
/// Each side chooses IDs independently. A sender MUST NOT reuse an ID
/// while waiting for the response. The receiver MUST preserve the value
/// and type of a valid ID in its response. The number `1` and the string
/// `"1"` identify different requests.
///
/// Notifications omit `id`. If a message has a `method` and an invalid `id`,
/// including `null`, the receiver MUST return `-32600` (Invalid request)
/// with `id: null`.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(
    Debug, PartialEq, Clone, Hash, Eq, Deserialize, Serialize, PartialOrd, Ord, Display, From,
)]
#[serde(untagged)]
#[expect(
    clippy::exhaustive_enums,
    reason = "Request IDs are either integers or strings"
)]
#[from(String, i64)]
pub enum RequestId {
    /// A numeric request ID.
    Number(
        #[serde(with = "numeric_request_id")]
        #[cfg_attr(
            feature = "schemars",
            schemars(with = "i64", range(min = -MAX_SAFE_INTEGER, max = MAX_SAFE_INTEGER))
        )]
        i64,
    ),
    /// A string request ID.
    Str(String),
}

mod numeric_request_id {
    use super::MAX_SAFE_INTEGER;
    use serde::{Deserialize, Deserializer, Serializer};

    fn validate(id: i64) -> Result<i64, &'static str> {
        (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER)
            .contains(&id)
            .then_some(id)
            .ok_or("request ID outside the safe integer range")
    }

    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "Serde passes fields by reference"
    )]
    pub(super) fn serialize<S: Serializer>(id: &i64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(validate(*id).map_err(serde::ser::Error::custom)?)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
        validate(i64::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// A JSON-RPC request object.
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_structs,
    reason = "callers construct requests with the fields defined by JSON-RPC"
)]
#[cfg_attr(feature = "schemars", schemars(rename = "{Params}", extend("x-docs-ignore" = true)))]
pub struct Request<Params> {
    /// The ID the receiver returns in its response.
    pub id: RequestId,
    /// The method name to invoke.
    pub method: Arc<str>,
    /// Method-specific request parameters.
    pub params: Option<Params>,
}

/// A JSON-RPC response object.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[expect(
    clippy::exhaustive_enums,
    reason = "a JSON-RPC response contains either a result or an error"
)]
#[serde(untagged)]
#[cfg_attr(feature = "schemars", schemars(rename = "{Result}", extend("x-docs-ignore" = true)))]
pub enum Response<Result> {
    /// A successful JSON-RPC response.
    Result {
        /// The ID of the request this response answers.
        id: RequestId,
        /// Method-specific response data.
        // Require the key even when the payload's deserializer accepts null.
        #[serde(
            deserialize_with = "Deserialize::deserialize",
            bound(deserialize = "Result: Deserialize<'de>")
        )]
        result: Result,
    },
    /// A failed JSON-RPC response.
    Error {
        /// The ID of the request this response answers.
        ///
        /// Required. Use `null` only when the receiver cannot determine a valid
        /// request ID, for example after a parse error.
        // Require the key even when its value is null.
        #[serde(deserialize_with = "Option::deserialize")]
        #[cfg_attr(feature = "schemars", schemars(required, transform = nullable_request_id))]
        id: Option<RequestId>,
        /// Method-specific error data.
        error: Error,
    },
}

/// Adds `null` to the error response `id` schema. Schemars emits a required `Option` field as
/// its inner type only.
#[cfg(feature = "schemars")]
fn nullable_request_id(schema: &mut schemars::Schema) {
    let null = serde_json::json!({ "type": "null" });
    if let Some(variants) = schema
        .get_mut("anyOf")
        .and_then(serde_json::Value::as_array_mut)
        && !variants.contains(&null)
    {
        variants.push(null);
    }
}

impl<R> Response<R> {
    /// Creates a JSON-RPC response from a Rust [`Result`].
    #[must_use]
    pub fn new(id: impl Into<RequestId>, result: std::result::Result<R, Error>) -> Self {
        match result {
            Ok(result) => Self::Result {
                id: id.into(),
                result,
            },
            Err(error) => Self::Error {
                id: Some(id.into()),
                error,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use serde_json::{Value, json};

    #[test]
    fn request_without_params_omits_the_key() {
        let request = Request::<Value> {
            id: RequestId::Number(1),
            method: "session/list".into(),
            params: None,
        };
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            json!({ "id": 1, "method": "session/list" })
        );

        // An omitted key and `null` both read as no params.
        for wire in [
            json!({ "id": 1, "method": "session/list" }),
            json!({ "id": 1, "method": "session/list", "params": null }),
        ] {
            assert_eq!(
                serde_json::from_value::<Request<Value>>(wire).unwrap(),
                request
            );
        }
    }

    #[test]
    fn request_id_rejects_null() {
        assert!(serde_json::from_value::<RequestId>(Value::Null).is_err());
        assert!(
            serde_json::from_value::<Request<Value>>(json!({ "id": null, "method": "m" })).is_err()
        );
    }

    #[test]
    fn numeric_request_ids_must_be_safe_integers() {
        for id in [-MAX_SAFE_INTEGER, MAX_SAFE_INTEGER] {
            let number = RequestId::Number(id);
            assert_eq!(
                serde_json::from_value::<RequestId>(json!(id)).unwrap(),
                number
            );
            assert_eq!(serde_json::to_value(number).unwrap(), json!(id));
        }
        for id in [
            -MAX_SAFE_INTEGER - 1,
            MAX_SAFE_INTEGER + 1,
            i64::MIN,
            i64::MAX,
        ] {
            assert!(serde_json::from_value::<RequestId>(json!(id)).is_err());
            assert!(serde_json::to_value(RequestId::Number(id)).is_err());
        }
        assert_eq!(
            serde_json::from_value::<RequestId>(json!("9007199254740993")).unwrap(),
            RequestId::Str("9007199254740993".into())
        );
    }

    #[test]
    fn error_response_id_is_required_and_nullable() {
        let error = json!({ "code": -32700, "message": "Parse error" });

        let response =
            serde_json::from_value::<Response<Value>>(json!({ "id": null, "error": error }))
                .unwrap();
        assert!(matches!(response, Response::Error { id: None, .. }));
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            json!({ "id": null, "error": error })
        );

        assert!(serde_json::from_value::<Response<Value>>(json!({ "error": error })).is_err());
        assert!(
            serde_json::from_value::<Response<Value>>(json!({ "id": null, "result": {} })).is_err()
        );
    }
}
