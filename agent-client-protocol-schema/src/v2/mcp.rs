//! MCP-over-ACP transport types.

use std::sync::Arc;

use derive_more::{Display, From};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use serde_with::{DefaultOnError, serde_as, skip_serializing_none};

use crate::{IntoOption, MaybeUndefined};

use super::{McpServerAcpId, Meta, SessionId, ToolCallId};

/// **UNSTABLE**
///
/// An inner MCP error, distinct from an outer ACP binding or runtime error.
///
/// `code` and `message` are required and non-null. `data` is optional.
/// Explicit `null` is preserved separately from an omitted key.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[non_exhaustive]
pub struct McpError {
    /// Inner MCP error code. Never an ACP error code.
    pub code: i32,
    /// Inner MCP error message.
    pub message: String,
    /// Optional error data. Explicit null is retained.
    #[serde(default, skip_serializing_if = "MaybeUndefined::is_undefined")]
    pub data: MaybeUndefined<Value>,
    /// Additional fields on the inner MCP error object.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl McpError {
    /// Construct an inner MCP error without data.
    #[must_use]
    pub fn new(code: i32, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: MaybeUndefined::Undefined,
            extra: Map::new(),
        }
    }

    /// Set data, preserving explicit JSON null.
    #[must_use]
    pub fn data(mut self, data: Value) -> Self {
        self.data = if data.is_null() {
            MaybeUndefined::Null
        } else {
            MaybeUndefined::Value(data)
        };
        self
    }
}

/// **UNSTABLE**
///
/// The successful outer ACP `mcp/message` response carries exactly one
/// inner MCP outcome: an opaque result (including JSON null), or an MCP error.
/// Outer ACP errors are reserved for binding and runtime failures.
///
/// Both branches require their carrier key. An error MUST be a non-null object.
/// Unknown outer fields are ignored. Inner result and error fields are preserved.
/// Carrier `_meta` is optional. Omitted and `null` are equivalent.
/// Senders MUST include exactly one outcome.
#[serde_as]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
#[cfg_attr(feature = "schemars", schemars(extend("x-side" = "client", "x-method" = "mcp/message")))]
#[non_exhaustive]
pub enum MessageMcpResponse {
    /// An opaque inner MCP result.
    Result {
        /// Required, even if JSON null.
        #[serde(deserialize_with = "Deserialize::deserialize")]
        result: Value,
        /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
        /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
        /// Implementations MUST NOT assign meaning to keys they do not recognize.
        /// This is ACP metadata, not the inner MCP message's `_meta`.
        ///
        /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
        #[serde_as(deserialize_as = "DefaultOnError")]
        #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
        #[serde(rename = "_meta", default, skip_serializing_if = "Option::is_none")]
        meta: Option<Map<String, Value>>,
    },
    /// A structured inner MCP error.
    Error {
        /// Required, non-null MCP error object.
        error: McpError,
        /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
        /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
        /// Implementations MUST NOT assign meaning to keys they do not recognize.
        /// This is ACP metadata, not the inner MCP message's `_meta`.
        ///
        /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
        #[serde_as(deserialize_as = "DefaultOnError")]
        #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
        #[serde(rename = "_meta", default, skip_serializing_if = "Option::is_none")]
        meta: Option<Map<String, Value>>,
    },
}

impl MessageMcpResponse {
    /// Wrap any JSON result without interpreting its MCP result type.
    #[must_use]
    pub fn success(result: Value) -> Self {
        Self::Result { result, meta: None }
    }

    /// Wrap an inner MCP error in a successful outer ACP response.
    #[must_use]
    pub fn error(error: McpError) -> Self {
        Self::Error { error, meta: None }
    }

    /// Attach optional carrier-level ACP metadata.
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Map<String, Value>>) -> Self {
        match &mut self {
            Self::Result { meta: field, .. } | Self::Error { meta: field, .. } => {
                *field = meta.into_option();
            }
        }
        self
    }
}

/// **UNSTABLE**
///
/// Identifies an inner MCP request active against a server on this ACP connection.
/// Generated by the caller and preserved unchanged by proxies, independently of
/// the outer ACP JSON-RPC request ID.
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Display, From)]
#[serde(transparent)]
#[from(Arc<str>, String, &'static str)]
#[non_exhaustive]
pub struct McpRequestId(pub Arc<str>);

impl McpRequestId {
    /// Wraps a protocol string as a typed [`McpRequestId`].
    #[must_use]
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        Self(id.into())
    }
}

/// **UNSTABLE**
///
/// Request parameters for `mcp/message`, sent from consumer to provider.
///
/// `sessionId` and `toolCallId` name the session and tool call the request was
/// sent for. Both are optional. The provider can use `sessionId` to choose
/// which session the request runs for, and `toolCallId` to show the request
/// with the tool call that the Agent reports. Neither field grants
/// permission to run the request.
///
/// See protocol docs: [Sessions and tool calls](https://agentclientprotocol.com/protocol/v2/draft/mcp-over-acp#sessions-and-tool-calls)
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", schemars(extend("x-side" = "client", "x-method" = MCP_MESSAGE_METHOD_NAME)))]
#[cfg_attr(feature = "schemars", schemars(extend("x-scope" = {"mcpServer": ["serverId"], "session": ["sessionId"], "toolCall": ["toolCallId"]})))]
#[cfg_attr(feature = "schemars", schemars(extend(
    "if" = {"required": ["toolCallId"], "properties": {"toolCallId": {"type": "string"}}},
    "then" = {"required": ["sessionId"], "properties": {"sessionId": {"type": "string"}}}
)))]
#[non_exhaustive]
pub struct MessageMcpRequest {
    /// The declared ACP MCP server receiving this request.
    pub server_id: McpServerAcpId,
    /// The caller-generated identifier for the inner MCP request.
    pub request_id: McpRequestId,
    /// The inner MCP method name.
    pub method: String,
    /// Optional inner MCP params. Null is equivalent to omission.
    #[serde(default)]
    pub params: Option<serde_json::Map<String, serde_json::Value>>,
    /// The session whose work caused this request. It is the `sessionId` the
    /// Agent uses on `session/update` for that work. For a child session's work,
    /// that is the child's ID.
    ///
    /// Optional. Omitted and `null` are equivalent and mean the Agent supplied
    /// no session. The Agent SHOULD include it when it knows the session, and
    /// MUST NOT send another session's ID when it does not. A provider that
    /// needs the session to run the request MAY reject a request without it.
    #[serde(default)]
    pub session_id: Option<SessionId>,
    /// The tool call in that session that this request is part of. It is the
    /// `toolCallId` the Agent uses to report the call in `session/update`. The
    /// Agent SHOULD report the tool call before it sends the request.
    ///
    /// Optional. Omitted and `null` are equivalent and mean the Agent supplied
    /// no tool call. The Agent MUST NOT send it without `sessionId`. More than
    /// one request can name the same tool call.
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    pub tool_call_id: Option<ToolCallId>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    /// This is ACP metadata, not the inner MCP message's `_meta`.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl MessageMcpRequest {
    /// Builds [`MessageMcpRequest`] with required fields set.
    #[must_use]
    pub fn new(
        server_id: impl Into<McpServerAcpId>,
        request_id: impl Into<McpRequestId>,
        method: impl Into<String>,
    ) -> Self {
        Self {
            server_id: server_id.into(),
            request_id: request_id.into(),
            method: method.into(),
            params: None,
            session_id: None,
            tool_call_id: None,
            meta: None,
        }
    }

    /// Sets optional inner MCP params.
    #[must_use]
    pub fn params(
        mut self,
        params: impl IntoOption<serde_json::Map<String, serde_json::Value>>,
    ) -> Self {
        self.params = params.into_option();
        self
    }

    /// Sets or clears the session whose work caused this request.
    #[must_use]
    pub fn session_id(mut self, session_id: impl IntoOption<SessionId>) -> Self {
        self.session_id = session_id.into_option();
        self
    }

    /// Sets or clears the tool call this request is part of. The Agent MUST
    /// NOT send it without `sessionId`.
    #[must_use]
    pub fn tool_call_id(mut self, tool_call_id: impl IntoOption<ToolCallId>) -> Self {
        self.tool_call_id = tool_call_id.into_option();
        self
    }

    /// Sets optional ACP extension metadata.
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// **UNSTABLE**
///
/// Notification for an active request, sent from provider to consumer.
/// Includes subscription acknowledgements and updates.
#[serde_as]
#[skip_serializing_none]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schemars", schemars(extend("x-side" = "agent", "x-method" = MCP_MESSAGE_METHOD_NAME)))]
#[non_exhaustive]
pub struct MessageMcpNotification {
    /// The declared ACP MCP server handling the associated request.
    pub server_id: McpServerAcpId,
    /// The identifier of the active inner MCP request.
    pub request_id: McpRequestId,
    /// The inner MCP method name.
    pub method: String,
    /// Optional inner MCP params. Null is equivalent to omission.
    #[serde(default)]
    pub params: Option<serde_json::Map<String, serde_json::Value>>,
    /// The _meta property is reserved by ACP to allow Clients and Agents to attach additional
    /// metadata to their interactions. Omitted and `null` are equivalent and mean no metadata.
    /// Implementations MUST NOT assign meaning to keys they do not recognize.
    /// This is ACP metadata, not the inner MCP message's `_meta`.
    ///
    /// See protocol docs: [Extensibility](https://agentclientprotocol.com/protocol/v2/extensibility)
    #[serde_as(deserialize_as = "DefaultOnError")]
    #[cfg_attr(feature = "schemars", schemars(extend("x-deserialize-default-on-error" = true)))]
    #[serde(default)]
    #[serde(rename = "_meta")]
    pub meta: Option<Meta>,
}

impl MessageMcpNotification {
    /// Builds [`MessageMcpNotification`] with required fields set.
    #[must_use]
    pub fn new(
        server_id: impl Into<McpServerAcpId>,
        request_id: impl Into<McpRequestId>,
        method: impl Into<String>,
    ) -> Self {
        Self {
            server_id: server_id.into(),
            request_id: request_id.into(),
            method: method.into(),
            params: None,
            meta: None,
        }
    }

    /// Sets optional inner MCP params.
    #[must_use]
    pub fn params(
        mut self,
        params: impl IntoOption<serde_json::Map<String, serde_json::Value>>,
    ) -> Self {
        self.params = params.into_option();
        self
    }

    /// Sets optional ACP extension metadata.
    #[must_use]
    pub fn meta(mut self, meta: impl IntoOption<Meta>) -> Self {
        self.meta = meta.into_option();
        self
    }
}

/// Method name for exchanging MCP-over-ACP messages.
pub(crate) const MCP_MESSAGE_METHOD_NAME: &str = "mcp/message";

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::{McpError, MessageMcpRequest, MessageMcpResponse, SessionId, ToolCallId};
    use crate::MaybeUndefined;

    #[test]
    fn result_is_opaque_and_present_even_when_null() {
        for result in [
            Value::Null,
            json!(false),
            json!(42),
            json!("opaque"),
            json!([null, 1]),
            json!({"resultType": "future", "unknown": {"value": true}}),
        ] {
            let response = MessageMcpResponse::success(result.clone());
            let wire = json!({"result": result});
            assert_eq!(serde_json::to_value(&response).unwrap(), wire);
            assert_eq!(
                serde_json::from_value::<MessageMcpResponse>(wire).unwrap(),
                response
            );
        }
    }

    #[test]
    fn error_round_trips_data_and_extensions_without_acp_translation() {
        for data in [
            MaybeUndefined::Undefined,
            MaybeUndefined::Null,
            MaybeUndefined::Value(json!({"arbitrary": [1, null]})),
        ] {
            let mut error = McpError::new(-32000, "inner error");
            error.data = data.clone();
            error.extra.insert("future".into(), json!({"key": 1}));
            let response = MessageMcpResponse::error(error);
            let wire = serde_json::to_value(&response).unwrap();
            assert_eq!(wire["error"]["code"], -32000);
            assert_eq!(wire["error"].get("data").is_some(), !data.is_undefined());
            assert_eq!(wire["error"]["future"], json!({"key": 1}));
            assert_eq!(
                serde_json::from_value::<MessageMcpResponse>(wire).unwrap(),
                response
            );
        }
        assert_eq!(
            McpError::new(1, "x").data(Value::Null).data,
            MaybeUndefined::Null
        );
    }

    #[test]
    fn a_carrier_key_is_required_and_errors_must_be_valid() {
        for wire in [
            Value::Null,
            json!([]),
            json!({}),
            json!({"_meta": null}),
            json!({"unexpected": 1}),
            json!({"error": null}),
            json!({"error": 1}),
            json!({"error": []}),
            json!({"error": {}}),
            json!({"error": {"code": 1}}),
            json!({"error": {"message": "x"}}),
            json!({"error": {"code": null, "message": "x"}}),
            json!({"error": {"code": 1, "message": null}}),
            json!({"error": {"code": 1.5, "message": "x"}}),
            json!({"error": {"code": "1", "message": "x"}}),
        ] {
            assert!(
                serde_json::from_value::<MessageMcpResponse>(wire.clone()).is_err(),
                "accepted {wire}"
            );
        }
    }

    #[test]
    fn result_takes_precedence_when_both_outcome_keys_are_present() {
        for result in [Value::Null, json!(42), json!({"opaque": [null, true]})] {
            for error in [
                Value::Null,
                json!({"code": 1, "message": "x"}),
                json!({}),
                json!({"code": 1, "message": null}),
            ] {
                let wire = json!({"result": result, "error": error});
                assert_eq!(
                    serde_json::from_value::<MessageMcpResponse>(wire).unwrap(),
                    MessageMcpResponse::success(result.clone())
                );
            }
        }
    }

    #[test]
    fn unknown_outer_fields_are_ignored_and_inner_extensions_are_preserved() {
        for wire in [
            json!({"result": null, "unexpected": {"nested": true}}),
            json!({"result": {"future": [null, {"error": "opaque"}]}, "unexpected": 1}),
            json!({"error": {"code": 1, "message": "x", "future": [null, true]}, "unexpected": null}),
        ] {
            let parsed: MessageMcpResponse = serde_json::from_value(wire.clone()).unwrap();
            let mut expected = wire;
            expected.as_object_mut().unwrap().remove("unexpected");
            assert_eq!(serde_json::to_value(parsed).unwrap(), expected);
        }
    }

    #[test]
    fn carrier_metadata_is_optional_and_invalid_values_are_salvaged() {
        for outcome in [
            json!({"result": null}),
            json!({"error": {"code": 1, "message": "x"}}),
        ] {
            let parsed: MessageMcpResponse = serde_json::from_value(outcome.clone()).unwrap();
            assert_eq!(serde_json::to_value(parsed).unwrap(), outcome);
            for meta in [
                Value::Null,
                json!(true),
                json!(1),
                json!("invalid"),
                json!([]),
            ] {
                let mut wire = outcome.clone();
                wire["_meta"] = meta;
                let parsed: MessageMcpResponse = serde_json::from_value(wire).unwrap();
                assert_eq!(serde_json::to_value(parsed).unwrap(), outcome);
            }
            let mut wire = outcome;
            wire["_meta"] = json!({"extension": [null, true]});
            let parsed: MessageMcpResponse = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(serde_json::to_value(parsed).unwrap(), wire);
        }
        let meta = json!({"extension": [null, true]})
            .as_object()
            .unwrap()
            .clone();
        let response =
            MessageMcpResponse::success(json!({"_meta": {"inner": true}})).meta(meta.clone());
        assert_eq!(
            serde_json::to_value(response).unwrap(),
            json!({"result": {"_meta": {"inner": true}}, "_meta": meta})
        );
    }

    #[test]
    fn request_attribution_is_optional_and_null_means_omitted() {
        let plain = MessageMcpRequest::new("s", "r", "tools/call");
        let session = plain.clone().session_id(SessionId::new("child"));
        for (attribution, expected) in [
            (json!({}), plain.clone()),
            (json!({"sessionId": null, "toolCallId": null}), plain),
            (json!({"sessionId": "child"}), session.clone()),
            (
                json!({"sessionId": "child", "toolCallId": "call"}),
                session.tool_call_id(ToolCallId::new("call")),
            ),
        ] {
            let mut wire = json!({"serverId": "s", "requestId": "r", "method": "tools/call"});
            wire.as_object_mut()
                .unwrap()
                .extend(attribution.as_object().unwrap().clone());
            let parsed: MessageMcpRequest = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(parsed, expected, "{wire}");
            // Unset fields are left out, so a request without them is unchanged.
            wire.as_object_mut().unwrap().retain(|_, v| !v.is_null());
            assert_eq!(serde_json::to_value(&parsed).unwrap(), wire);
        }
    }

    #[test]
    fn request_rejects_a_malformed_session_id() {
        for session_id in [json!(42), json!({}), json!(["child"])] {
            let wire = json!({
                "serverId": "s",
                "requestId": "r",
                "method": "tools/call",
                "sessionId": session_id,
                "toolCallId": "call",
            });
            assert!(
                serde_json::from_value::<MessageMcpRequest>(wire.clone()).is_err(),
                "accepted {wire}"
            );
        }
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn request_schema_requires_a_session_for_a_tool_call() {
        let schema = serde_json::to_value(schemars::schema_for!(MessageMcpRequest)).unwrap();
        assert_eq!(
            schema["required"],
            json!(["serverId", "requestId", "method"])
        );
        assert_eq!(schema["if"]["required"], json!(["toolCallId"]));
        assert_eq!(schema["then"]["required"], json!(["sessionId"]));
    }

    #[cfg(feature = "schemars")]
    #[test]
    fn response_schema_requires_a_key_without_closing_outer_fields() {
        let schema = serde_json::to_value(schemars::schema_for!(MessageMcpResponse)).unwrap();
        assert!(schema.get("not").is_none());
        let branches = schema["anyOf"].as_array().unwrap();
        assert_eq!(branches.len(), 2);
        assert_eq!(branches[0]["required"], json!(["result"]));
        assert_eq!(branches[1]["required"], json!(["error"]));
        for branch in branches {
            assert_ne!(branch.get("additionalProperties"), Some(&json!(false)));
            assert_eq!(
                branch["properties"]["_meta"]["x-deserialize-default-on-error"],
                true
            );
        }
        assert_ne!(schema.get("additionalProperties"), Some(&json!(false)));
    }
}
