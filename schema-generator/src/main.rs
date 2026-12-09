//! Generates ACP JSON Schema and schema documentation artifacts.

use agent_client_protocol_schema::ProtocolVersion;
#[cfg(not(feature = "unstable_protocol_v2"))]
use agent_client_protocol_schema::v1::{
    AGENT_METHOD_NAMES, AgentNotification, AgentRequest, AgentResponse, CLIENT_METHOD_NAMES,
    ClientNotification, ClientRequest, ClientResponse, JsonRpcMessage, Notification,
    PROTOCOL_LEVEL_METHOD_NAMES, ProtocolLevelNotification, Request, Response,
};
#[cfg(all(feature = "unstable", not(feature = "unstable_protocol_v2")))]
use agent_client_protocol_schema::v1::{
    PROXY_METHOD_NAMES, ProxyNotification, ProxyRequest, ProxyResponse,
};
#[cfg(feature = "unstable_protocol_v2")]
use agent_client_protocol_schema::v2::{
    AGENT_METHOD_NAMES, AgentNotification, AgentRequest, AgentResponse, CLIENT_METHOD_NAMES,
    ClientNotification, ClientRequest, ClientResponse, JsonRpcMessage, Notification,
    PROTOCOL_LEVEL_METHOD_NAMES, ProtocolLevelNotification, Request, Response,
};
#[cfg(all(feature = "unstable", feature = "unstable_protocol_v2"))]
use agent_client_protocol_schema::v2::{
    PROXY_METHOD_NAMES, ProxyNotification, ProxyRequest, ProxyResponse,
};
use schemars::{
    JsonSchema,
    generate::SchemaSettings,
    transform::{RemoveRefSiblings, ReplaceBoolSchemas},
};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

use markdown_generator::MarkdownGenerator;

#[cfg(feature = "unstable_protocol_v2")]
mod wire;

const PROTOCOL_DOC_BASE: &str = "https://agentclientprotocol.com/protocol";

/// Protocol version directory the schema's doc links point into.
const PROTOCOL_VERSION_DIR: &str = if cfg!(feature = "unstable_protocol_v2") {
    "v2"
} else {
    "v1"
};

/// Rewrites stable doc links to the draft pages when generating the unstable schema.
///
/// Source doc comments link to the stable versioned pages
/// (`https://agentclientprotocol.com/protocol/v2/...`). The unstable schema documents draft
/// features, so its links point at the matching `draft/` pages instead.
fn publication_doc_links(text: &str) -> String {
    if cfg!(feature = "unstable") {
        text.replace(
            &format!("{PROTOCOL_DOC_BASE}/{PROTOCOL_VERSION_DIR}/"),
            &format!("{PROTOCOL_DOC_BASE}/{PROTOCOL_VERSION_DIR}/draft/"),
        )
    } else {
        text.to_string()
    }
}

/// All messages that an agent can send to a client.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
enum AgentOutgoingMessage {
    Request(Box<Request<AgentRequest>>),
    Response(Box<Response<AgentResponse>>),
    Notification(Box<Notification<AgentNotification>>),
}

/// All messages that a client can send to an agent.
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
enum ClientOutgoingMessage {
    Request(Box<Request<ClientRequest>>),
    Response(Box<Response<ClientResponse>>),
    Notification(Box<Notification<ClientNotification>>),
}

/// All messages that a conductor and its proxies send each other.
#[cfg(feature = "unstable")]
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
#[schemars(inline)]
enum ProxyMessage {
    Request(Box<Request<ProxyRequest>>),
    Response(Box<Response<ProxyResponse>>),
    Notification(Box<Notification<ProxyNotification>>),
}

#[expect(dead_code)]
#[derive(JsonSchema)]
#[serde(untagged)]
#[schemars(title = "Agent Client Protocol")]
enum AcpTypes {
    Agent(JsonRpcMessage<AgentOutgoingMessage>),
    Client(JsonRpcMessage<ClientOutgoingMessage>),
    ProtocolLevel(JsonRpcMessage<Notification<ProtocolLevelNotification>>),
    #[cfg(feature = "unstable")]
    Proxy(JsonRpcMessage<ProxyMessage>),
}

fn main() {
    let schema_value = root_schema_value();

    let root = repo_root();
    let schema_dir = root.join("schema");
    let docs_protocol_dir = root.join("docs").join("protocol");

    fs::create_dir_all(schema_dir.clone()).unwrap();
    fs::create_dir_all(docs_protocol_dir.clone()).unwrap();

    write_schema(
        &schema_value,
        schema_dir.as_path(),
        docs_protocol_dir.as_path(),
    );
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("schema-generator manifest directory should have a repository root parent")
        .to_path_buf()
}

#[cfg(test)]
fn schema_crate_dir() -> PathBuf {
    repo_root().join("agent-client-protocol-schema")
}

fn root_schema_value() -> serde_json::Value {
    let mut settings = SchemaSettings::draft2020_12();
    settings.untagged_enum_variant_titles = true;
    let mut bool_schemas = ReplaceBoolSchemas::default();
    bool_schemas.skip_additional_properties = true;
    settings = settings
        .with_transform(RemoveRefSiblings::default())
        .with_transform(bool_schemas);

    let generator = settings.into_generator();
    let schema = generator.into_root_schema_for::<AcpTypes>();

    // Convert to serde_json::Value for post-processing
    serde_json::to_value(&schema).unwrap()
}

fn write_schema(schema_value: &serde_json::Value, schema_dir: &Path, docs_protocol_dir: &Path) {
    // Each cfg combination owns exactly one filename, with disjoint write
    // sets so the generation runs that produce the published schemas
    // can run in any order without clobbering each other:
    //
    // - `v1/schema.json`           — stable v1 (no features)
    // - `v1/schema.unstable.json`  — v1 + unstable feature flags
    // - `v2/schema.json`           — v2 without unstable feature flags
    // - `v2/schema.unstable.json`  — v2 + unstable feature flags
    let schema_file: &str = match (
        cfg!(feature = "unstable_protocol_v2"),
        cfg!(feature = "unstable"),
    ) {
        (true, true) => "v2/schema.unstable.json",
        (true, false) => "v2/schema.json",
        (false, true) => "v1/schema.unstable.json",
        (false, false) => "v1/schema.json",
    };
    let published_schema_value = schema_value_for_publication(schema_value);
    let schema_json = serde_json::to_string_pretty(&published_schema_value).unwrap();
    let schema_path = schema_dir.join(schema_file);
    if let Some(parent) = schema_path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("Failed to create {}: {e}", parent.display()));
    }
    fs::write(schema_path, &schema_json)
        .unwrap_or_else(|e| panic!("Failed to write {schema_file}: {e}"));

    // The version embedded in `meta*.json` reflects the protocol version the
    // *schema itself describes*. Generating with the `unstable_protocol_v2`
    // feature emits v2-shaped types, so the metadata file must advertise
    // version 2 to stay consistent with its contents.
    #[cfg(feature = "unstable_protocol_v2")]
    let schema_protocol_version = ProtocolVersion::V2;
    #[cfg(not(feature = "unstable_protocol_v2"))]
    let schema_protocol_version = ProtocolVersion::V1;

    // Create a combined metadata object
    #[cfg_attr(not(feature = "unstable"), expect(unused_mut))]
    let mut metadata = serde_json::json!({
        "version": schema_protocol_version,
        "agentMethods": AGENT_METHOD_NAMES,
        "clientMethods": CLIENT_METHOD_NAMES,
        "protocolMethods": PROTOCOL_LEVEL_METHOD_NAMES,
    });
    #[cfg(feature = "unstable")]
    {
        metadata["proxyMethods"] = serde_json::to_value(PROXY_METHOD_NAMES).unwrap();
    }

    let meta_file: &str = match (
        cfg!(feature = "unstable_protocol_v2"),
        cfg!(feature = "unstable"),
    ) {
        (true, true) => "v2/meta.unstable.json",
        (true, false) => "v2/meta.json",
        (false, true) => "v1/meta.unstable.json",
        (false, false) => "v1/meta.json",
    };
    let metadata_json = serde_json::to_string_pretty(&metadata).unwrap();
    let meta_path = schema_dir.join(meta_file);
    if let Some(parent) = meta_path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("Failed to create {}: {e}", parent.display()));
    }
    fs::write(meta_path, &metadata_json)
        .unwrap_or_else(|e| panic!("Failed to write {meta_file}: {e}"));

    // Generate markdown documentation. Each cfg combination owns its own
    // doc file, so the `npm run generate` runs don't clobber each other:
    //
    // - `v1/schema.mdx`           — stable v1 (no features)
    // - `v1/draft/schema.mdx`     — v1 + unstable feature flags
    // - `v2/schema.mdx`           — v2 without unstable feature flags
    // - `v2/draft/schema.mdx`     — v2 + unstable feature flags
    let mut markdown_gen = MarkdownGenerator::new(schema_file);
    let mut markdown_doc = markdown_gen.generate(schema_value);

    markdown_doc = publication_doc_links(&markdown_doc);

    let doc_file: &str = match (
        cfg!(feature = "unstable_protocol_v2"),
        cfg!(feature = "unstable"),
    ) {
        (true, true) => "v2/draft/schema.mdx",
        (true, false) => "v2/schema.mdx",
        (false, true) => "v1/draft/schema.mdx",
        (false, false) => "v1/schema.mdx",
    };

    let doc_path = docs_protocol_dir.join(doc_file);
    if let Some(parent) = doc_path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("Failed to create {}: {e}", parent.display()));
    }

    fs::write(doc_path, markdown_doc).unwrap_or_else(|e| panic!("Failed to write {doc_file}: {e}"));

    println!("✓ Generated {schema_file}");
    println!("✓ Generated {meta_file}");
    println!("✓ Generated {doc_file}");
}

fn schema_value_for_publication(schema_value: &serde_json::Value) -> serde_json::Value {
    let mut schema_value = schema_value.clone();
    #[cfg(feature = "unstable_protocol_v2")]
    wire::add_contract(&mut schema_value);
    replace_string_values(&mut schema_value);
    schema_value
}

fn replace_string_values(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::String(string) => *string = publication_doc_links(string),
        serde_json::Value::Array(array) => array.iter_mut().for_each(replace_string_values),
        serde_json::Value::Object(object) => object.values_mut().for_each(replace_string_values),
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {}
    }
}

#[cfg(test)]
mod schema_annotation_tests {
    use super::{PROTOCOL_DOC_BASE, PROTOCOL_VERSION_DIR, schema_value_for_publication};
    use super::{root_schema_value, schema_crate_dir};
    use serde_json::Value;
    use std::fs;

    const DEFAULT_ON_ERROR_EXTENSION: &str = "x-deserialize-default-on-error";
    const SKIP_INVALID_ITEMS_EXTENSION: &str = "x-deserialize-skip-invalid-items";
    const DEFAULT_ON_NULL_EXTENSION: &str = "x-deserialize-default-on-null";

    #[cfg(feature = "unstable")]
    #[test]
    fn generated_proxy_successor_params_are_optional_structured_json() {
        let schema = schema_value_for_publication(&root_schema_value());
        for (name, wrapped) in [
            ("ProxySuccessorRequest", "request"),
            ("ProxySuccessorNotification", "notification"),
        ] {
            let def = def_schema(&schema, name);
            assert_eq!(def["required"], serde_json::json!(["method"]), "{name}");
            let params = &def["properties"]["params"];
            assert_eq!(
                params["anyOf"],
                serde_json::json!([{"type": "object"}, {"type": "array"}, {"type": "null"}]),
                "{name}"
            );
            let description = params["description"]
                .as_str()
                .unwrap_or_else(|| panic!("{name}.params has no description"));
            assert!(description.starts_with(&format!("Params of the wrapped {wrapped},")));
            assert!(description.contains("Omitted and `null` are equivalent"));
        }
    }

    #[test]
    fn generated_plan_schema_keeps_version_specific_negotiation() {
        let schema = root_schema_value();
        let updates = def_schema(&schema, "SessionUpdate");
        let content = def_schema(&schema, "PlanUpdateContent");
        for (union, target) in [
            (updates, "PlanUpdate"),
            (updates, "PlanRemoved"),
            (content, "PlanItems"),
            (content, "PlanMarkdown"),
        ] {
            assert!(schema_contains_ref(union, &format!("#/$defs/{target}")));
        }
        let v1 = !cfg!(feature = "unstable_protocol_v2");
        assert_eq!(schema_contains_ref(updates, "#/$defs/Plan"), v1);
        let capabilities = def_schema(&schema, "ClientCapabilities");
        assert_eq!(capabilities["properties"].get("plan").is_some(), v1);
        assert_eq!(
            def_schema(&schema, "PlanMarkdown")["required"],
            serde_json::json!(["planId", "content"])
        );
    }

    #[test]
    fn generated_subagent_schema_keeps_version_specific_negotiation() {
        let schema = root_schema_value();
        let updates = def_schema(&schema, "SessionUpdate");
        for target in ["SubagentUpdate", "SessionMessage", "SessionMessageChunk"] {
            assert!(schema_contains_ref(updates, &format!("#/$defs/{target}")));
        }
        assert!(schema_contains_ref(
            def_schema(&schema, "ToolCallContent"),
            "#/$defs/SessionReference"
        ));
        assert!(schema_contains_ref(
            def_schema(&schema, "SubagentUpdate"),
            "#/$defs/StateUpdate"
        ));
        assert_eq!(
            def_schema(&schema, "SubagentUpdate")["required"],
            serde_json::json!(["sessionId"])
        );
        for name in [
            "SubagentUpdate",
            "SubagentSessionCapabilities",
            "SessionMessage",
            "SessionMessageChunk",
            "SessionReference",
        ] {
            let description = def_schema(&schema, name)["description"]
                .as_str()
                .unwrap_or_else(|| panic!("`{name}` has no description"));
            assert!(!description.contains("UNSTABLE"), "{name}");
        }
        // v1 Clients opt in. v2 Clients handle subagents without a capability.
        let v1 = !cfg!(feature = "unstable_protocol_v2");
        let capabilities = def_schema(&schema, "ClientCapabilities");
        assert_eq!(capabilities["properties"].get("subagents").is_some(), v1);
    }

    #[test]
    fn generated_auth_status_schema_is_available_without_unstable_features() {
        let schema = root_schema_value();
        for (name, method) in [
            ("AuthStatusRequest", Some("auth/status")),
            ("AuthStatusResponse", Some("auth/status")),
            ("AuthStatusUpdateNotification", Some("auth/status_update")),
            ("AuthState", None),
            ("AuthAccount", None),
            ("AuthStatusCapabilities", None),
        ] {
            let def = def_schema(&schema, name);
            let description = def["description"]
                .as_str()
                .unwrap_or_else(|| panic!("`{name}` has no description"));
            assert!(!description.contains("UNSTABLE"), "{name}");
            assert_eq!(
                def.get("x-method").and_then(Value::as_str),
                method,
                "{name}"
            );
        }

        // Clients act on `state`, so it is required and has no fallback.
        // Everything in `accounts` is display information.
        for name in ["AuthStatusResponse", "AuthStatusUpdateNotification"] {
            assert_eq!(
                def_schema(&schema, name)["required"],
                serde_json::json!(["state"])
            );
            assert_no_extension(
                property_schema(&schema, name, "state"),
                DEFAULT_ON_ERROR_EXTENSION,
            );
            for extension in [DEFAULT_ON_ERROR_EXTENSION, SKIP_INVALID_ITEMS_EXTENSION] {
                assert_bool_extension(property_schema(&schema, name, "accounts"), extension);
            }
        }
        assert_eq!(
            def_schema(&schema, "AuthAccount")["required"],
            serde_json::json!(["label"])
        );
        let states = def_schema(&schema, "AuthState")["anyOf"]
            .as_array()
            .unwrap();
        for state in [
            "authenticated",
            "unauthenticated",
            "not_required",
            "unknown",
        ] {
            assert!(states.iter().any(|variant| variant["const"] == state));
        }

        let capability = property_schema(&schema, "AgentAuthCapabilities", "status");
        assert!(schema_contains_ref(
            capability,
            "#/$defs/AuthStatusCapabilities"
        ));
        assert!(
            !capability["description"]
                .as_str()
                .unwrap()
                .contains("UNSTABLE")
        );
    }

    #[test]
    fn generated_notice_schema_is_available_without_unstable_features() {
        let schema = root_schema_value();
        let notice = def_schema(&schema, "Notice");
        assert_eq!(notice["required"], serde_json::json!(["severity", "title"]));
        assert!(!notice["description"].as_str().unwrap().contains("UNSTABLE"));
        let title = property_schema(&schema, "Notice", "title");
        assert_eq!(title["type"], "string");
        assert_eq!(title["minLength"], 1);
        assert_no_extension(title, DEFAULT_ON_ERROR_EXTENSION);
        for (field, types) in [
            ("description", serde_json::json!(["string", "null"])),
            ("_meta", serde_json::json!(["object", "null"])),
        ] {
            let property = property_schema(&schema, "Notice", field);
            assert_eq!(property["type"], types);
            assert_bool_extension(property, DEFAULT_ON_ERROR_EXTENSION);
        }

        let severities = def_schema(&schema, "NoticeSeverity")["anyOf"]
            .as_array()
            .unwrap();
        for severity in ["info", "warning", "error"] {
            assert!(
                severities
                    .iter()
                    .any(|variant| variant["const"] == severity)
            );
        }
        let other = severities
            .iter()
            .find(|variant| variant["title"] == "other")
            .unwrap();
        assert_eq!(other["type"], "string");
        for constraint in ["const", "enum", "pattern", "not"] {
            assert!(other.get(constraint).is_none());
        }
        assert!(severities.iter().all(|variant| variant["type"] == "string"));

        let updates = def_schema(&schema, "SessionUpdate");
        let variants = updates
            .get("oneOf")
            .or_else(|| updates.get("anyOf"))
            .and_then(Value::as_array)
            .unwrap();
        let variant = variants
            .iter()
            .find(|variant| {
                variant.pointer("/properties/sessionUpdate/const") == Some(&Value::from("notice"))
            })
            .expect("notice must be a standard session update");
        assert!(schema_contains_ref(variant, "#/$defs/Notice"));
        assert!(
            !variant["description"]
                .as_str()
                .unwrap()
                .contains("UNSTABLE")
        );

        #[cfg(not(feature = "unstable_protocol_v2"))]
        {
            let capability = property_schema(&schema, "ClientSessionCapabilities", "notices");
            assert!(schema_contains_ref(
                capability,
                "#/$defs/NoticeCapabilities"
            ));
            assert!(
                capability["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|variant| variant["type"] == "null")
            );
            assert!(
                !def_schema(&schema, "ClientSessionCapabilities")["required"]
                    .as_array()
                    .is_some_and(|fields| fields.contains(&Value::from("notices")))
            );
        }
        #[cfg(feature = "unstable_protocol_v2")]
        {
            assert!(schema["$defs"].get("NoticeCapabilities").is_none());
            let fallback = variants
                .iter()
                .find(|variant| variant["title"] == "other")
                .unwrap();
            assert!(
                fallback["not"]["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|variant| {
                        variant.pointer("/properties/sessionUpdate/const")
                            == Some(&Value::from("notice"))
                    })
            );
        }
    }

    #[test]
    fn generated_system_prompt_schema_is_available_without_unstable_features() {
        let schema = root_schema_value();
        for definition in [
            "SystemPrompt",
            "SystemPromptMode",
            "SessionSystemPromptCapabilities",
            "SessionSystemPromptModeCapabilities",
            "SessionSystemPromptOverrideCapabilities",
        ] {
            assert!(
                !def_schema(&schema, definition)["description"]
                    .as_str()
                    .unwrap()
                    .contains("UNSTABLE"),
                "{definition} must be stable"
            );
        }

        let prompt = def_schema(&schema, "SystemPrompt");
        assert_eq!(prompt["required"], serde_json::json!(["mode", "content"]));
        for field in ["mode", "content"] {
            assert_no_extension(
                property_schema(&schema, "SystemPrompt", field),
                DEFAULT_ON_ERROR_EXTENSION,
            );
        }

        let modes = def_schema(&schema, "SystemPromptMode")["anyOf"]
            .as_array()
            .unwrap();
        for mode in ["append", "override"] {
            assert!(modes.iter().any(|variant| variant["const"] == mode));
        }
        assert!(modes.iter().any(|variant| variant["title"] == "other"));

        // Receivers act on the prompt, so the request field stays strict.
        #[cfg(not(feature = "unstable_protocol_v2"))]
        let requests = [
            "NewSessionRequest",
            "LoadSessionRequest",
            "ResumeSessionRequest",
        ];
        #[cfg(feature = "unstable_protocol_v2")]
        let requests = ["NewSessionRequest", "ResumeSessionRequest"];
        for request in requests {
            let property = property_schema(&schema, request, "systemPrompt");
            assert!(schema_contains_ref(property, "#/$defs/SystemPrompt"));
            assert!(
                !def_schema(&schema, request)["required"]
                    .as_array()
                    .is_some_and(|fields| fields.contains(&Value::from("systemPrompt")))
            );
            assert_no_extension(property, DEFAULT_ON_ERROR_EXTENSION);
            assert!(
                !property["description"]
                    .as_str()
                    .unwrap()
                    .contains("UNSTABLE")
            );
        }

        let capability = property_schema(&schema, "SessionCapabilities", "systemPrompt");
        assert!(schema_contains_ref(
            capability,
            "#/$defs/SessionSystemPromptCapabilities"
        ));
        assert_bool_extension(capability, DEFAULT_ON_ERROR_EXTENSION);
        let override_ = property_schema(&schema, "SessionSystemPromptModeCapabilities", "override");
        assert!(schema_contains_ref(
            override_,
            "#/$defs/SessionSystemPromptOverrideCapabilities"
        ));
    }

    type RequiredFieldsCase = (&'static str, Value, Vec<(&'static str, &'static str)>);

    // v1 requires `status` on every `compaction_update`. In v2 it is a patch field.
    #[cfg(not(feature = "unstable_protocol_v2"))]
    fn compaction_update_case() -> RequiredFieldsCase {
        (
            "CompactionUpdate",
            serde_json::json!(["compactionId", "status"]),
            vec![
                ("compactionId", "CompactionId"),
                ("status", "CompactionStatus"),
            ],
        )
    }

    #[cfg(feature = "unstable_protocol_v2")]
    fn compaction_update_case() -> RequiredFieldsCase {
        (
            "CompactionUpdate",
            serde_json::json!(["compactionId"]),
            vec![("compactionId", "CompactionId")],
        )
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_compaction_status_is_a_patch_field() {
        let schema = root_schema_value();
        let status = property_schema(&schema, "CompactionUpdate", "status");
        assert_eq!(
            status["anyOf"],
            serde_json::json!([{"$ref": "#/$defs/CompactionStatus"}, {"type": "null"}])
        );
        assert_bool_extension(status, DEFAULT_ON_ERROR_EXTENSION);
    }

    #[test]
    fn generated_compaction_schema_is_available_without_unstable_features() {
        let schema = root_schema_value();
        assert_eq!(def_schema(&schema, "CompactionId")["type"], "string");
        for (definition, required, referenced_fields) in [
            compaction_update_case(),
            (
                "CompactionSummaryChunk",
                serde_json::json!(["compactionId", "content"]),
                vec![
                    ("compactionId", "CompactionId"),
                    ("content", "ContentBlock"),
                ],
            ),
        ] {
            let def = def_schema(&schema, definition);
            assert_eq!(def["required"], required);
            assert!(!def["description"].as_str().unwrap().contains("UNSTABLE"));
            for (field, target) in referenced_fields {
                let property = property_schema(&schema, definition, field);
                // Required fields reference the non-null type directly, not a
                // nullable alternative, and have no deserialization default.
                assert_eq!(
                    property["allOf"],
                    serde_json::json!([{"$ref": format!("#/$defs/{target}")}])
                );
                assert!(property.get("anyOf").is_none());
                assert!(property.get("type").is_none());
                assert_no_extension(property, DEFAULT_ON_ERROR_EXTENSION);
            }
        }
        for (definition, field, types) in [
            (
                "CompactionUpdate",
                "summary",
                serde_json::json!(["array", "null"]),
            ),
            (
                "CompactionUpdate",
                "error",
                serde_json::json!(["string", "null"]),
            ),
            (
                "CompactionUpdate",
                "_meta",
                serde_json::json!(["object", "null"]),
            ),
            (
                "CompactionSummaryChunk",
                "_meta",
                serde_json::json!(["object", "null"]),
            ),
        ] {
            let property = property_schema(&schema, definition, field);
            assert_eq!(property["type"], types);
            assert!(
                !def_schema(&schema, definition)["required"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|required| required == field),
                "{definition}.{field} must remain optional"
            );
            assert_bool_extension(property, DEFAULT_ON_ERROR_EXTENSION);
        }
        let summary = property_schema(&schema, "CompactionUpdate", "summary");
        assert!(schema_contains_ref(summary, "#/$defs/ContentBlock"));
        assert_bool_extension(summary, SKIP_INVALID_ITEMS_EXTENSION);

        let updates = def_schema(&schema, "SessionUpdate");
        let variants = updates
            .get("oneOf")
            .or_else(|| updates.get("anyOf"))
            .and_then(Value::as_array)
            .unwrap();
        for (discriminator, definition) in [
            ("compaction_update", "CompactionUpdate"),
            ("compaction_summary_chunk", "CompactionSummaryChunk"),
        ] {
            let variant = variants
                .iter()
                .find(|variant| {
                    variant.pointer("/properties/sessionUpdate/const")
                        == Some(&Value::from(discriminator))
                })
                .unwrap_or_else(|| panic!("missing {discriminator} variant"));
            assert!(schema_contains_ref(
                variant,
                &format!("#/$defs/{definition}")
            ));
            assert_eq!(variant["required"], serde_json::json!(["sessionUpdate"]));
            assert!(
                !variant["description"]
                    .as_str()
                    .unwrap()
                    .contains("UNSTABLE")
            );
        }
    }

    #[test]
    fn generated_compaction_status_is_an_open_non_null_string() {
        let schema = root_schema_value();
        let variants = def_schema(&schema, "CompactionStatus")["anyOf"]
            .as_array()
            .unwrap();
        for status in ["in_progress", "completed", "failed", "cancelled"] {
            assert!(
                variants
                    .iter()
                    .any(|variant| { variant["type"] == "string" && variant["const"] == status }),
                "missing known compaction status {status}"
            );
        }
        let other = variants
            .iter()
            .find(|variant| variant["title"] == "other")
            .unwrap();
        assert_eq!(other["type"], "string");
        for constraint in ["const", "enum", "pattern", "not"] {
            assert!(
                other.get(constraint).is_none(),
                "status must accept future and extension strings"
            );
        }
        assert!(variants.iter().all(|variant| variant["type"] == "string"));
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_replay_complete_is_a_standard_session_update() {
        let schema = root_schema_value();
        let marker = def_schema(&schema, "ReplayComplete");
        assert!(marker.get("required").is_none());
        assert!(!marker["description"].as_str().unwrap().contains("UNSTABLE"));
        let meta = property_schema(&schema, "ReplayComplete", "_meta");
        assert_eq!(meta["type"], serde_json::json!(["object", "null"]));
        assert_bool_extension(meta, DEFAULT_ON_ERROR_EXTENSION);

        let updates = def_schema(&schema, "SessionUpdate");
        let variants = updates
            .get("oneOf")
            .or_else(|| updates.get("anyOf"))
            .and_then(Value::as_array)
            .unwrap();
        let variant = variants
            .iter()
            .find(|variant| {
                variant.pointer("/properties/sessionUpdate/const")
                    == Some(&Value::from("replay_complete"))
            })
            .expect("replay_complete must be a standard session update");
        assert!(schema_contains_ref(variant, "#/$defs/ReplayComplete"));
        assert_eq!(variant["required"], serde_json::json!(["sessionUpdate"]));
        assert!(
            !variant["description"]
                .as_str()
                .unwrap()
                .contains("UNSTABLE")
        );

        let fallback = variants
            .iter()
            .find(|variant| variant["title"] == "other")
            .unwrap();
        assert!(
            fallback["not"]["anyOf"]
                .as_array()
                .unwrap()
                .iter()
                .any(|variant| {
                    variant.pointer("/properties/sessionUpdate/const")
                        == Some(&Value::from("replay_complete"))
                })
        );
    }

    #[cfg(feature = "unstable")]
    #[test]
    fn generated_unstable_prompt_suggestions_update_is_lenient_per_suggestion_only() {
        let schema = root_schema_value();

        let update = def_schema(&schema, "PromptSuggestionsUpdate");
        assert_eq!(update["required"], serde_json::json!(["suggestions"]));
        assert!(update["description"].as_str().unwrap().contains("UNSTABLE"));
        let suggestions = property_schema(&schema, "PromptSuggestionsUpdate", "suggestions");
        assert!(schema_contains_ref(suggestions, "#/$defs/PromptSuggestion"));
        assert_bool_extension(suggestions, SKIP_INVALID_ITEMS_EXTENSION);
        // v1 and v2 share one shape. The list is required, and only its
        // entries are lenient.
        assert_no_extension(suggestions, DEFAULT_ON_ERROR_EXTENSION);

        // A malformed block fails its whole suggestion. The prompt list itself
        // must not skip or default, or a Client would offer a partial prompt.
        let suggestion = def_schema(&schema, "PromptSuggestion");
        assert_eq!(suggestion["required"], serde_json::json!(["prompt"]));
        let prompt = property_schema(&schema, "PromptSuggestion", "prompt");
        assert!(schema_contains_ref(prompt, "#/$defs/ContentBlock"));
        assert_eq!(prompt["minItems"], 1);
        assert_no_extension(prompt, SKIP_INVALID_ITEMS_EXTENSION);
        assert_no_extension(prompt, DEFAULT_ON_ERROR_EXTENSION);

        let updates = def_schema(&schema, "SessionUpdate");
        let variants = updates
            .get("oneOf")
            .or_else(|| updates.get("anyOf"))
            .and_then(Value::as_array)
            .unwrap();
        let variant = variants
            .iter()
            .find(|variant| {
                variant.pointer("/properties/sessionUpdate/const")
                    == Some(&Value::from("prompt_suggestions_update"))
            })
            .expect("missing prompt_suggestions_update variant");
        assert!(schema_contains_ref(
            variant,
            "#/$defs/PromptSuggestionsUpdate"
        ));
        assert_eq!(variant["required"], serde_json::json!(["sessionUpdate"]));
        assert!(
            variant["description"]
                .as_str()
                .unwrap()
                .contains("UNSTABLE")
        );

        let capability = property_schema(&schema, "ClientSessionCapabilities", "promptSuggestions");
        assert!(schema_contains_ref(
            capability,
            "#/$defs/PromptSuggestionsCapabilities"
        ));
        assert_bool_extension(capability, DEFAULT_ON_ERROR_EXTENSION);
        assert!(
            def_schema(&schema, "PromptSuggestionsCapabilities")
                .get("required")
                .is_none()
        );
        for field in ["image", "audio", "embeddedContext"] {
            assert_bool_extension(
                property_schema(&schema, "PromptSuggestionsCapabilities", field),
                DEFAULT_ON_ERROR_EXTENSION,
            );
        }

        #[cfg(feature = "unstable_protocol_v2")]
        {
            let session = property_schema(&schema, "ClientCapabilities", "session");
            assert!(schema_contains_ref(
                session,
                "#/$defs/ClientSessionCapabilities"
            ));
            assert_bool_extension(session, DEFAULT_ON_ERROR_EXTENSION);

            let fallback = variants
                .iter()
                .find(|variant| variant["title"] == "other")
                .unwrap();
            assert!(
                fallback["not"]["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|variant| {
                        variant.pointer("/properties/sessionUpdate/const")
                            == Some(&Value::from("prompt_suggestions_update"))
                    })
            );
        }
    }

    #[cfg(feature = "unstable")]
    #[test]
    fn generated_unstable_cursor_update_is_lenient_for_capabilities_and_strict_for_the_anchor() {
        let schema = root_schema_value();

        let update = def_schema(&schema, "CursorUpdate");
        assert_eq!(update["required"], serde_json::json!(["cursorId"]));
        assert!(update["description"].as_str().unwrap().contains("UNSTABLE"));

        // A malformed capability is dropped, so the Client never passes a cursor
        // to a method the Agent did not advertise.
        let capabilities = property_schema(&schema, "CursorUpdate", "capabilities");
        assert!(schema_contains_ref(
            capabilities,
            "#/$defs/CursorCapabilities"
        ));
        assert_bool_extension(capabilities, DEFAULT_ON_ERROR_EXTENSION);
        assert_bool_extension(
            property_schema(&schema, "CursorCapabilities", "fork"),
            DEFAULT_ON_ERROR_EXTENSION,
        );

        // A malformed anchor fails the update. A default would place the cursor
        // somewhere else.
        let anchor = property_schema(&schema, "CursorUpdate", "anchor");
        assert!(schema_contains_ref(anchor, "#/$defs/CursorAnchor"));
        assert_no_extension(anchor, DEFAULT_ON_ERROR_EXTENSION);

        // A malformed cursor ID fails `session/fork`.
        let cursor_id = property_schema(&schema, "ForkSessionRequest", "cursorId");
        assert!(schema_contains_ref(cursor_id, "#/$defs/CursorId"));
        assert_no_extension(cursor_id, DEFAULT_ON_ERROR_EXTENSION);
        assert!(
            !def_schema(&schema, "ForkSessionRequest")["required"]
                .as_array()
                .unwrap()
                .contains(&Value::from("cursorId"))
        );

        let updates = def_schema(&schema, "SessionUpdate");
        let variants = updates
            .get("oneOf")
            .or_else(|| updates.get("anyOf"))
            .and_then(Value::as_array)
            .unwrap();
        let variant = variants
            .iter()
            .find(|variant| {
                variant.pointer("/properties/sessionUpdate/const")
                    == Some(&Value::from("cursor_update"))
            })
            .expect("missing cursor_update variant");
        assert!(schema_contains_ref(variant, "#/$defs/CursorUpdate"));
        assert!(
            variant["description"]
                .as_str()
                .unwrap()
                .contains("UNSTABLE")
        );

        // Only v1 needs a Client capability. The v2 union is open.
        #[cfg(not(feature = "unstable_protocol_v2"))]
        {
            let capability = property_schema(&schema, "ClientSessionCapabilities", "cursors");
            assert!(schema_contains_ref(
                capability,
                "#/$defs/SessionCursorsCapabilities"
            ));
            assert_bool_extension(capability, DEFAULT_ON_ERROR_EXTENSION);
        }

        #[cfg(feature = "unstable_protocol_v2")]
        {
            let fallback = variants
                .iter()
                .find(|variant| variant["title"] == "other")
                .unwrap();
            assert!(
                fallback["not"]["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|variant| {
                        variant.pointer("/properties/sessionUpdate/const")
                            == Some(&Value::from("cursor_update"))
                    })
            );
        }
    }

    #[cfg(not(feature = "unstable_protocol_v2"))]
    #[test]
    fn generated_v1_compaction_capability_is_optional_nullable_and_stable() {
        let schema = root_schema_value();
        assert_eq!(
            def_schema(&schema, "CompactionCapabilities")["type"],
            "object"
        );
        for (definition, field, target) in [
            ("ClientCapabilities", "session", "ClientSessionCapabilities"),
            (
                "ClientSessionCapabilities",
                "compaction",
                "CompactionCapabilities",
            ),
        ] {
            let property = property_schema(&schema, definition, field);
            assert!(schema_contains_ref(property, &format!("#/$defs/{target}")));
            assert!(
                property["anyOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|variant| variant["type"] == "null")
            );
            assert!(
                !def_schema(&schema, definition)["required"]
                    .as_array()
                    .is_some_and(|fields| fields.iter().any(|required| required == field))
            );
            assert!(
                !property["description"]
                    .as_str()
                    .unwrap()
                    .contains("UNSTABLE")
            );
        }
    }

    #[cfg(not(feature = "unstable_protocol_v2"))]
    #[test]
    fn generated_v1_config_value_id_fallback_excludes_boolean() {
        let schema = root_schema_value();
        for name in [
            "SetSessionConfigOptionRequest",
            #[cfg(feature = "unstable")]
            "InitialSessionConfigOption",
        ] {
            let fallback = def_schema(&schema, name)["anyOf"]
                .as_array()
                .unwrap()
                .iter()
                .find(|variant| variant["title"] == "value_id")
                .unwrap();
            assert_eq!(
                fallback["not"],
                serde_json::json!({
                    "properties": {"type": {"const": "boolean"}},
                    "required": ["type"]
                }),
                "{name}: exclude the boolean tag, not an omitted type"
            );
        }
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_fallback_schema_rejects_compaction_discriminators() {
        let schema = root_schema_value();
        let fallback = def_schema(&schema, "SessionUpdate")["anyOf"]
            .as_array()
            .unwrap()
            .iter()
            .find(|variant| variant["title"] == "other")
            .unwrap();
        let exclusions = fallback["not"]["anyOf"].as_array().unwrap();
        for discriminator in ["compaction_update", "compaction_summary_chunk"] {
            assert!(
                exclusions.contains(&serde_json::json!({
                    "type": "object",
                    "properties": {"sessionUpdate": {"type": "string", "const": discriminator}},
                    "required": ["sessionUpdate"]
                })),
                "the fallback must reject {discriminator} regardless of payload fields"
            );
        }
    }

    #[test]
    fn generated_prompt_response_matches_protocol_version() {
        let schema = root_schema_value();
        let response = def_schema(&schema, "PromptResponse");

        #[cfg(feature = "unstable_protocol_v2")]
        {
            assert_eq!(response["required"], serde_json::json!(["messageId"]));
            let message_id = property_schema(&schema, "PromptResponse", "messageId");
            assert!(schema_contains_ref(message_id, "#/$defs/MessageId"));
            assert_eq!(def_schema(&schema, "MessageId")["type"], "string");
            assert_no_extension(message_id, DEFAULT_ON_ERROR_EXTENSION);
            assert!(response.pointer("/properties/stopReason").is_none());
        }

        #[cfg(not(feature = "unstable_protocol_v2"))]
        {
            assert_eq!(response["required"], serde_json::json!(["stopReason"]));
            assert!(response.pointer("/properties/messageId").is_none());
        }

        let request = def_schema(&schema, "PromptRequest");
        assert!(request.pointer("/properties/messageId").is_none());
        assert!(request.pointer("/properties/promptId").is_none());
    }

    #[test]
    fn generated_prompt_request_idempotency_key_matches_protocol_version() {
        let schema = root_schema_value();
        let request = def_schema(&schema, "PromptRequest");

        #[cfg(feature = "unstable_protocol_v2")]
        {
            assert_eq!(
                request["required"],
                serde_json::json!(["sessionId", "prompt"])
            );
            let idempotency_key = property_schema(&schema, "PromptRequest", "idempotencyKey");
            assert!(schema_contains_ref(
                idempotency_key,
                "#/$defs/IdempotencyKey"
            ));
            // The Agent acts on the key, so a malformed value must fail the
            // request instead of falling back to no key.
            assert_no_extension(idempotency_key, DEFAULT_ON_ERROR_EXTENSION);

            let key = def_schema(&schema, "IdempotencyKey");
            assert_eq!(key["type"], "string");
            assert_eq!(key["minLength"], 1);
            assert_eq!(key["maxLength"], 255);
        }

        #[cfg(not(feature = "unstable_protocol_v2"))]
        {
            assert!(request.pointer("/properties/idempotencyKey").is_none());
            assert!(schema.pointer("/$defs/IdempotencyKey").is_none());
        }
    }

    #[test]
    fn generated_schema_includes_optional_tool_call_names() {
        let schema = root_schema_value();
        let definitions = [
            "ToolCallUpdate",
            #[cfg(not(feature = "unstable_protocol_v2"))]
            "ToolCall",
        ];

        for definition in definitions {
            let name = property_schema(&schema, definition, "name");
            assert_eq!(name["type"], serde_json::json!(["string", "null"]));
            assert!(
                !def_schema(&schema, definition)["required"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|field| field == "name"),
                "{definition}.name must remain optional"
            );
            assert!(
                !name["description"].as_str().unwrap().contains("UNSTABLE"),
                "{definition}.name must be stable"
            );
            assert_bool_extension(name, DEFAULT_ON_ERROR_EXTENSION);
        }
    }

    #[test]
    fn generated_schema_includes_tolerant_deserialization_extensions() {
        let schema = root_schema_value();

        #[cfg(not(feature = "unstable_protocol_v2"))]
        {
            let client_info = property_schema(&schema, "InitializeRequest", "clientInfo");
            assert_bool_extension(client_info, DEFAULT_ON_ERROR_EXTENSION);
            assert_no_extension(client_info, SKIP_INVALID_ITEMS_EXTENSION);
        }

        #[cfg(feature = "unstable_protocol_v2")]
        {
            let request = def_schema(&schema, "InitializeRequest");
            assert!(
                request
                    .pointer("/required")
                    .and_then(Value::as_array)
                    .is_some_and(|required| required.iter().any(|field| field == "info"))
            );
            let info = property_schema(&schema, "InitializeRequest", "info");
            assert_no_extension(info, DEFAULT_ON_ERROR_EXTENSION);
            assert_no_extension(info, SKIP_INVALID_ITEMS_EXTENSION);

            let response = def_schema(&schema, "InitializeResponse");
            assert!(
                response
                    .pointer("/required")
                    .and_then(Value::as_array)
                    .is_some_and(|required| required.iter().any(|field| field == "info"))
            );
        }

        let auth_methods = property_schema(&schema, "InitializeResponse", "authMethods");
        assert_bool_extension(auth_methods, DEFAULT_ON_ERROR_EXTENSION);
        assert_bool_extension(auth_methods, SKIP_INVALID_ITEMS_EXTENSION);
    }

    /// v1 has the idle snapshot for subagents. It matches v2's shape.
    #[test]
    fn generated_idle_state_update_ties_error_to_error_stop_reason() {
        let schema = root_schema_value();
        let idle = def_schema(&schema, "IdleStateUpdate");

        assert!(
            idle.pointer("/properties/error").is_none(),
            "`error` must not be a shared idle property"
        );
        let stop_reason = property_schema(&schema, "IdleStateUpdate", "stopReason");
        assert_bool_extension(stop_reason, DEFAULT_ON_ERROR_EXTENSION);
        assert_eq!(stop_reason["type"], serde_json::json!(["string", "null"]));

        let variants = idle["anyOf"].as_array().unwrap();
        assert!(
            variants.iter().any(|variant| variant["title"] == "none"
                && variant.pointer("/properties/stopReason/type") == Some(&Value::from("null"))),
            "the omitted stop reason must be a described branch, not an empty schema"
        );
        assert!(!variants.contains(&serde_json::json!({})));
        let stop_reason_variant = |stop_reason: &str| {
            variants
                .iter()
                .find(|variant| {
                    variant.pointer("/properties/stopReason/const")
                        == Some(&Value::from(stop_reason))
                })
                .unwrap_or_else(|| panic!("missing `{stop_reason}` stop reason variant"))
        };
        let end_turn = stop_reason_variant("end_turn");
        assert!(!schema_contains_ref(end_turn, "#/$defs/ErrorStopReason"));
        let error_variant = stop_reason_variant("error");
        assert!(schema_contains_ref(
            error_variant,
            "#/$defs/ErrorStopReason"
        ));

        let error_stop_reason = def_schema(&schema, "ErrorStopReason");
        assert!(
            error_stop_reason.get("required").is_none(),
            "`error` must remain optional"
        );
        let error = property_schema(&schema, "ErrorStopReason", "error");
        assert!(schema_contains_ref(error, "#/$defs/Error"));
        assert!(
            error["anyOf"]
                .as_array()
                .is_some_and(|variants| variants.iter().any(|variant| variant["type"] == "null")),
            "ErrorStopReason.error must accept null"
        );
        assert_bool_extension(error, DEFAULT_ON_ERROR_EXTENSION);
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_session_responses_include_optional_available_commands() {
        let schema = root_schema_value();
        for definition in [
            "NewSessionResponse",
            "ResumeSessionResponse",
            #[cfg(feature = "unstable")]
            "ForkSessionResponse",
        ] {
            let commands = property_schema(&schema, definition, "availableCommands");
            assert_eq!(commands["type"], "array");
            assert_eq!(commands["items"]["$ref"], "#/$defs/AvailableCommand");
            assert!(
                !def_schema(&schema, definition)
                    .get("required")
                    .and_then(Value::as_array)
                    .is_some_and(|required| required
                        .iter()
                        .any(|field| field == "availableCommands")),
                "{definition}.availableCommands must remain optional"
            );
            assert_bool_extension(commands, DEFAULT_ON_ERROR_EXTENSION);
            assert_bool_extension(commands, SKIP_INVALID_ITEMS_EXTENSION);
        }
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_error_response_id_is_required_and_nullable() {
        let schema = root_schema_value();
        for definition in ["AgentResponse", "ClientResponse"] {
            let error = def_schema(&schema, definition)
                .get("anyOf")
                .and_then(Value::as_array)
                .and_then(|variants| {
                    variants
                        .iter()
                        .find(|variant| variant.pointer("/properties/error").is_some())
                })
                .unwrap_or_else(|| panic!("missing error variant in {definition}"));
            assert!(
                error
                    .pointer("/properties/id/anyOf")
                    .and_then(Value::as_array)
                    .is_some_and(|variants| variants.iter().any(|v| v["type"] == "null")),
                "{definition} error id must accept null"
            );
            assert!(
                error
                    .get("required")
                    .and_then(Value::as_array)
                    .is_some_and(|required| required.iter().any(|field| field == "id")),
                "{definition} error id must be required"
            );
        }
    }

    #[cfg(feature = "unstable")]
    #[test]
    fn generated_unstable_schema_has_separate_proxy_side() {
        let schema = root_schema_value();
        let proxy = root_variant_schema(&schema, "Proxy");
        for (union, members) in [
            (
                "ProxyRequest",
                &["InitializeProxyRequest", "ProxySuccessorRequest"][..],
            ),
            (
                "ProxyResponse",
                &["InitializeProxyResponse", "ProxySuccessorResponse"][..],
            ),
            ("ProxyNotification", &["ProxySuccessorNotification"][..]),
        ] {
            assert!(
                schema_contains_ref(proxy, &format!("#/$defs/{union}")),
                "missing {union} in Proxy"
            );
            for member in members {
                assert!(
                    schema_contains_ref(def_schema(&schema, union), &format!("#/$defs/{member}")),
                    "missing {member} in {union}"
                );
                assert_eq!(
                    def_schema(&schema, member)["x-side"].as_str(),
                    Some("proxy"),
                    "{member} must be on the proxy side"
                );
            }
        }
        for union in ["ClientRequest", "AgentRequest"] {
            assert!(
                !schema_contains_ref(def_schema(&schema, union), "#/$defs/ProxySuccessorRequest"),
                "{union} must not include proxy messages"
            );
        }
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_schema_excludes_json_rpc_batch_messages() {
        let schema = root_schema_value();
        let titles: Vec<&str> = schema
            .get("anyOf")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(|variant| variant.get("title").and_then(Value::as_str))
            .collect();
        for title in [
            "AgentBatchCall",
            "AgentBatchResponse",
            "ClientBatchCall",
            "ClientBatchResponse",
        ] {
            assert!(!titles.contains(&title), "unexpected {title}");
        }

        {
            let protocol_level = root_variant_schema(&schema, "ProtocolLevel");
            assert_eq!(
                protocol_level
                    .pointer("/properties/jsonrpc/enum/0")
                    .and_then(Value::as_str),
                Some("2.0")
            );
            assert_eq!(
                protocol_level
                    .pointer("/properties/method/type")
                    .and_then(Value::as_str),
                Some("string")
            );

            assert!(
                schema_contains_ref(protocol_level, "#/$defs/CancelRequestNotification"),
                "missing CancelRequestNotification in ProtocolLevel"
            );
        }
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_schema_uses_standard_base64_content_encoding() {
        let schema = root_schema_value();

        for (definition, property) in [
            ("ImageContent", "data"),
            ("AudioContent", "data"),
            ("BlobResourceContents", "blob"),
            ("TerminalOutput", "data"),
            ("TerminalOutputChunk", "data"),
        ] {
            let property = property_schema(&schema, definition, property);
            assert_eq!(
                property.get("contentEncoding").and_then(Value::as_str),
                Some("base64"),
                "missing base64 content encoding on {definition}"
            );
            assert!(
                property.get("format").is_none(),
                "legacy byte format remains on {definition}"
            );
        }
    }

    #[cfg(feature = "unstable_protocol_v2")]
    #[test]
    fn generated_v2_schema_references_semantic_string_types() {
        let schema = root_schema_value();

        for definition in ["AbsolutePath", "SessionListCursor", "MediaType"] {
            assert_eq!(
                def_schema(&schema, definition)
                    .get("type")
                    .and_then(Value::as_str),
                Some("string"),
                "{definition} must remain wire-compatible with a JSON string"
            );
        }

        for (definition, property, reference) in [
            ("NewSessionRequest", "cwd", "AbsolutePath"),
            ("NewSessionRequest", "additionalDirectories", "AbsolutePath"),
            ("ResumeSessionRequest", "cwd", "AbsolutePath"),
            (
                "ResumeSessionRequest",
                "additionalDirectories",
                "AbsolutePath",
            ),
            ("ListSessionsRequest", "cwd", "AbsolutePath"),
            ("SessionInfo", "cwd", "AbsolutePath"),
            ("SessionInfo", "additionalDirectories", "AbsolutePath"),
            ("McpServerStdio", "command", "AbsolutePath"),
            ("CommandPermissionSubject", "cwd", "AbsolutePath"),
            ("TerminalUpdate", "cwd", "AbsolutePath"),
            ("DiffPathChange", "path", "AbsolutePath"),
            ("DiffPathPairChange", "oldPath", "AbsolutePath"),
            ("DiffPathPairChange", "path", "AbsolutePath"),
            ("ToolCallLocation", "path", "AbsolutePath"),
            ("ListSessionsRequest", "cursor", "SessionListCursor"),
            ("ListSessionsResponse", "nextCursor", "SessionListCursor"),
            ("ImageContent", "mimeType", "MediaType"),
            ("AudioContent", "mimeType", "MediaType"),
            ("TextResourceContents", "mimeType", "MediaType"),
            ("BlobResourceContents", "mimeType", "MediaType"),
            ("ResourceLink", "mimeType", "MediaType"),
            ("Icon", "mimeType", "MediaType"),
            ("DiffChange", "mimeType", "MediaType"),
        ] {
            let property = property_schema(&schema, definition, property);
            assert!(
                schema_contains_ref(property, &format!("#/$defs/{reference}")),
                "missing {reference} reference on {definition}"
            );
        }

        #[cfg(feature = "unstable")]
        for property in ["cwd", "additionalDirectories"] {
            assert!(schema_contains_ref(
                property_schema(&schema, "ForkSessionRequest", property),
                "#/$defs/AbsolutePath"
            ));
        }
    }

    #[test]
    fn published_schema_links_to_its_own_versioned_protocol_docs() {
        let schema = schema_value_for_publication(&root_schema_value());
        let schema_json = serde_json::to_string(&schema).unwrap();

        let expected = if cfg!(feature = "unstable") {
            format!("{PROTOCOL_DOC_BASE}/{PROTOCOL_VERSION_DIR}/draft/")
        } else {
            format!("{PROTOCOL_DOC_BASE}/{PROTOCOL_VERSION_DIR}/")
        };
        let links: Vec<&str> = schema_json
            .match_indices(PROTOCOL_DOC_BASE)
            .map(|(i, _)| &schema_json[i..])
            .collect();

        assert!(!links.is_empty(), "schema should link to the protocol docs");
        for link in links {
            assert!(
                link.starts_with(&expected),
                "doc link should start with {expected}: {}",
                &link[..link.len().min(80)]
            );
            assert!(
                !link.starts_with(&format!("{expected}draft/")),
                "doc link should not be double-drafted"
            );
        }
    }

    #[test]
    fn source_default_on_error_fields_are_schema_annotated() {
        let root = schema_crate_dir();
        for module_dir in ["src/v1", "src/v2"] {
            for entry in fs::read_dir(root.join(module_dir)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }

                let source = fs::read_to_string(&path).unwrap();
                let lines: Vec<_> = source.lines().collect();
                for (line_index, line) in lines.iter().enumerate() {
                    if !line.contains(r#"#[serde_as(deserialize_as = "DefaultOnError"#) {
                        continue;
                    }

                    let annotation = lines.get(line_index + 1).copied().unwrap_or_default();
                    assert!(
                        annotation.contains(r#""x-deserialize-default-on-error" = true"#),
                        "{}:{} missing {DEFAULT_ON_ERROR_EXTENSION}",
                        path.display(),
                        line_index + 1
                    );

                    if line.contains("VecSkipError") {
                        assert!(
                            annotation.contains(r#""x-deserialize-skip-invalid-items" = true"#),
                            "{}:{} missing {SKIP_INVALID_ITEMS_EXTENSION}",
                            path.display(),
                            line_index + 1
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn source_default_on_null_fields_are_schema_annotated() {
        let root = schema_crate_dir();
        for module_dir in ["src/v1", "src/v2"] {
            for entry in fs::read_dir(root.join(module_dir)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }

                let source = fs::read_to_string(&path).unwrap();
                let lines: Vec<_> = source.lines().collect();
                for (line_index, line) in lines.iter().enumerate() {
                    if !line.contains(r#"#[serde_as(deserialize_as = "DefaultOnNull"#) {
                        continue;
                    }

                    let annotation = lines.get(line_index + 1).copied().unwrap_or_default();
                    assert!(
                        annotation.contains(r#""x-deserialize-default-on-null" = true"#),
                        "{}:{} missing {DEFAULT_ON_NULL_EXTENSION}",
                        path.display(),
                        line_index + 1
                    );
                }
            }
        }
    }

    #[test]
    fn source_meta_fields_are_default_on_error_annotated() {
        let root = schema_crate_dir();
        for module_dir in ["src/v1", "src/v2"] {
            for entry in fs::read_dir(root.join(module_dir)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
                    continue;
                }

                let source = fs::read_to_string(&path).unwrap();
                let lines: Vec<_> = source.lines().collect();
                for (line_index, line) in lines.iter().enumerate() {
                    if !line.trim_start().starts_with("pub meta:") || !line.contains("Meta") {
                        continue;
                    }

                    let annotations = lines
                        .get(line_index.saturating_sub(8)..line_index)
                        .unwrap_or_default()
                        .join("\n");

                    assert!(
                        annotations.contains(r#"#[serde_as(deserialize_as = "DefaultOnError"#),
                        "{}:{} missing DefaultOnError on meta field",
                        path.display(),
                        line_index + 1
                    );
                    assert!(
                        annotations.contains(r#""x-deserialize-default-on-error" = true"#),
                        "{}:{} missing {DEFAULT_ON_ERROR_EXTENSION} on meta field",
                        path.display(),
                        line_index + 1
                    );
                }
            }
        }
    }

    #[test]
    fn generated_schema_meta_fields_are_default_on_error_annotated() {
        let schema = root_schema_value();
        let mut checked = 0;

        assert_meta_properties_are_annotated(&schema, &mut checked);

        assert!(checked > 0, "expected at least one _meta schema property");
    }

    fn property_schema<'a>(schema: &'a Value, def_name: &str, prop_name: &str) -> &'a Value {
        def_schema(schema, def_name)
            .pointer(&format!("/properties/{prop_name}"))
            .unwrap_or_else(|| panic!("missing schema property {def_name}.{prop_name}"))
    }

    fn def_schema<'a>(schema: &'a Value, def_name: &str) -> &'a Value {
        schema
            .pointer(&format!("/$defs/{def_name}"))
            .unwrap_or_else(|| panic!("missing schema definition {def_name}"))
    }

    #[cfg(any(feature = "unstable", feature = "unstable_protocol_v2"))]
    fn root_variant_schema<'a>(schema: &'a Value, title: &str) -> &'a Value {
        schema
            .get("anyOf")
            .and_then(Value::as_array)
            .and_then(|variants| {
                variants
                    .iter()
                    .find(|variant| variant.get("title").and_then(Value::as_str) == Some(title))
            })
            .unwrap_or_else(|| panic!("missing root schema variant {title}"))
    }

    fn assert_bool_extension(schema: &Value, extension: &str) {
        assert_eq!(
            schema.get(extension).and_then(Value::as_bool),
            Some(true),
            "missing extension {extension} on {schema}"
        );
    }

    fn assert_meta_properties_are_annotated(schema: &Value, checked: &mut usize) {
        match schema {
            Value::Object(object) => {
                if let Some(properties) = object.get("properties").and_then(Value::as_object)
                    && let Some(meta) = properties.get("_meta")
                {
                    *checked += 1;
                    assert_bool_extension(meta, DEFAULT_ON_ERROR_EXTENSION);
                }

                for value in object.values() {
                    assert_meta_properties_are_annotated(value, checked);
                }
            }
            Value::Array(values) => {
                for value in values {
                    assert_meta_properties_are_annotated(value, checked);
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    fn assert_no_extension(schema: &Value, extension: &str) {
        assert!(
            schema.get(extension).is_none(),
            "unexpected extension {extension} on {schema}"
        );
    }

    fn schema_contains_ref(schema: &Value, ref_path: &str) -> bool {
        match schema {
            Value::Object(object) => object.iter().any(|(key, value)| {
                key == "$ref" && value.as_str() == Some(ref_path)
                    || schema_contains_ref(value, ref_path)
            }),
            Value::Array(array) => array
                .iter()
                .any(|value| schema_contains_ref(value, ref_path)),
            _ => false,
        }
    }

    /// Checks the `x-state` and `x-scope` hints.
    ///
    /// `x-state` lists how a message changes what a Client holds. It maps an
    /// owner to a list of rules. The `session` rules write to the session of
    /// the message. The `agent` rules write to what the Client holds about the
    /// Agent as a whole. An empty map means no change. Each rule has an
    /// `action` (`upsert`, `append`, `replace`, or `remove`) and names what it
    /// writes:
    ///
    /// - `target` is the part of the session, or of the Agent's state.
    /// - `id` is the field holding the ID of the target. A target there is only
    ///   one of has no `id`.
    /// - `field` is the field of the target to write. Without it the rule writes
    ///   the whole target.
    /// - `value` is the field of the message to write. Without it the rule
    ///   writes the whole update, params, or result.
    ///
    /// A field is a dotted path into the schema that has the hint.
    ///
    /// No `session` rule names the session, because it is always in
    /// `sessionId`. A rule on a `session/update` variant writes to the session
    /// of its notification. A rule on a request writes to the session in its
    /// `sessionId`. A rule on a response writes to the session in the
    /// `sessionId` of the result, or of the request's params when the result
    /// has none.
    ///
    /// `x-scope` is on the params of every Agent-to-Client method. It maps each
    /// kind of thing the message can belong to, such as `session` or
    /// `elicitation`, to the fields that can hold its ID. The first field the
    /// message has is used. An empty map means the Agent as a whole.
    ///
    /// The ID types cannot replace `x-scope`. `elicitationId` belongs to an
    /// existing elicitation on `elicitation/complete`, and creates one on
    /// `elicitation/create`, where no Client holds it yet.
    #[cfg(feature = "unstable_protocol_v2")]
    mod state_and_scope {
        use super::{def_schema, root_schema_value};
        use serde_json::{Map, Value};
        use std::collections::{BTreeMap, BTreeSet};

        const STATE: &str = "x-state";
        const SCOPE: &str = "x-scope";
        /// Whose state a rule can write.
        const OWNERS: [&str; 2] = ["session", "agent"];
        const RULE_KEYS: [&str; 5] = ["action", "target", "id", "field", "value"];
        /// The unions of what an Agent sends, apart from `session/update`
        /// variants. Only these can change what a Client holds.
        const AGENT_MESSAGES: [&str; 3] = ["AgentRequest", "AgentNotification", "AgentResponse"];
        /// Each kind of thing a message can belong to, with its ID type.
        const SCOPE_KINDS: [(&str, &str); 5] = [
            ("session", "SessionId"),
            ("toolCall", "ToolCallId"),
            ("request", "RequestId"),
            ("elicitation", "ElicitationId"),
            ("mcpServer", "McpServerAcpId"),
        ];

        #[test]
        fn every_session_update_has_state_rules() {
            let schema = root_schema_value();
            let targets = session_targets(&schema);
            let mut checked = 0;
            for variant in update_variants(&schema) {
                let Some(name) = variant
                    .pointer("/properties/sessionUpdate/const")
                    .and_then(Value::as_str)
                else {
                    // The custom or future variant has no known effect.
                    assert!(variant.get(STATE).is_none());
                    continue;
                };
                let state = state(name, variant).unwrap_or_else(|| panic!("{name} has no {STATE}"));
                assert!(
                    state.keys().all(|owner| owner == "session"),
                    "{name}: a session update only changes its session"
                );
                assert_state_rules(&schema, "session", &targets, name, variant);
                checked += 1;
            }
            assert!(checked > 0, "expected at least one session update variant");
        }

        #[test]
        fn request_and_response_session_rules_match_the_session_updates() {
            let schema = root_schema_value();
            let targets = session_targets(&schema);
            let has_rules = |name: &str, def: &Value| {
                assert_state_rules(&schema, "session", &targets, name, def)
            };
            let session = |name: &str, holder: &Value| {
                assert_eq!(id_type(&schema, name, holder, "sessionId"), "SessionId");
            };
            for (name, def) in method_defs(&schema, &["AgentRequest", "AgentNotification"]) {
                if has_rules(name, def) {
                    session(name, def);
                }
            }
            let requests = method_defs(&schema, &["ClientRequest"]);
            for (name, def) in method_defs(&schema, &["AgentResponse"]) {
                if !has_rules(name, def) {
                    continue;
                }
                // The session is in the result, or else in the params of the request.
                let (_, request) = requests
                    .iter()
                    .find(|(_, request)| request["x-method"] == def["x-method"])
                    .unwrap_or_else(|| panic!("{name} has no request"));
                if field_schemas(&schema, def, "sessionId").is_empty() {
                    session(name, request);
                } else {
                    session(name, def);
                }
            }
        }

        #[test]
        fn agent_state_rules_match_the_notifications() {
            let schema = root_schema_value();
            let notifications = method_defs(&schema, &["AgentNotification"]);
            let writers: Vec<&Value> = notifications.iter().map(|(_, def)| *def).collect();
            let targets = targets(&schema, "agent", &writers);
            for (name, def) in method_defs(&schema, &AGENT_MESSAGES) {
                assert_state_rules(&schema, "agent", &targets, name, def);
            }
        }

        #[test]
        fn state_is_only_on_session_updates_and_agent_messages() {
            let schema = root_schema_value();
            let mut checked = update_variants(&schema)
                .iter()
                .filter(|variant| variant.get(STATE).is_some())
                .count();
            for (name, def) in method_defs(&schema, &AGENT_MESSAGES) {
                if let Some(state) = state(name, def) {
                    // Only a session update has to say that it changes nothing.
                    assert!(!state.is_empty(), "{name}: {STATE} has no rules");
                    checked += 1;
                }
            }
            assert_eq!(
                checked,
                count_key(&schema, STATE),
                "{STATE} on a schema these tests do not check"
            );
        }

        #[test]
        fn every_agent_to_client_method_has_a_scope() {
            let schema = root_schema_value();
            let params = method_defs(&schema, &["AgentRequest", "AgentNotification"]);
            assert!(!params.is_empty(), "expected Agent-to-Client methods");
            for (name, def) in &params {
                let scope = def[SCOPE]
                    .as_object()
                    .unwrap_or_else(|| panic!("{name} has no {SCOPE}"));
                for (kind, fields) in scope {
                    let (_, expected) = SCOPE_KINDS
                        .iter()
                        .find(|(known, _)| known == kind)
                        .unwrap_or_else(|| panic!("{name}: unknown kind {kind}"));
                    let fields = fields.as_array().unwrap();
                    assert!(!fields.is_empty(), "{name}: {kind} names no field");
                    for field in fields {
                        let field = field.as_str().unwrap();
                        assert_eq!(id_type(&schema, name, def, field), *expected, "{name}");
                    }
                }
            }
            assert_eq!(
                params.len(),
                count_key(&schema, SCOPE),
                "{SCOPE} on a schema that is not an Agent-to-Client method"
            );
        }

        /// What a target looks like, from the message that writes it whole.
        struct Target<'a> {
            action: &'a str,
            id_type: Option<&'a str>,
            shape: &'a Value,
        }

        /// The session targets, from the `session/update` variants.
        fn session_targets(schema: &Value) -> BTreeMap<&str, Target<'_>> {
            let variants: Vec<&Value> = update_variants(schema).iter().collect();
            targets(schema, "session", &variants)
        }

        /// The targets that the `owner` rules on `writers` write whole.
        fn targets<'a>(
            schema: &'a Value,
            owner: &str,
            writers: &[&'a Value],
        ) -> BTreeMap<&'a str, Target<'a>> {
            let mut targets = BTreeMap::new();
            for &writer in writers {
                let rules = writer
                    .get(STATE)
                    .and_then(|state| state.get(owner))
                    .and_then(Value::as_array);
                for rule in rules.into_iter().flatten() {
                    let get = |key: &str| rule.get(key).and_then(Value::as_str);
                    let (Some(name), Some(action)) = (get("target"), get("action")) else {
                        panic!("a rule needs an action and a target: {rule}");
                    };
                    if action == "remove" || get("field").is_some() {
                        continue;
                    }
                    let target = Target {
                        action,
                        id_type: get("id").map(|id| id_type(schema, name, writer, id)),
                        shape: get("value")
                            .map_or(writer, |value| one_field(schema, name, writer, value)),
                    };
                    let known = targets.insert(name, target);
                    assert!(known.is_none(), "two messages write {name} whole");
                }
            }
            targets
        }

        /// The `x-state` rules of `message` by owner, or `None` when it has no
        /// hint.
        fn state<'a>(name: &str, message: &'a Value) -> Option<&'a Map<String, Value>> {
            let state = message
                .get(STATE)?
                .as_object()
                .unwrap_or_else(|| panic!("{name}: {STATE} must map an owner to its rules"));
            for (owner, rules) in state {
                assert!(
                    OWNERS.contains(&owner.as_str()),
                    "{name}: unknown {STATE} owner {owner}"
                );
                assert!(
                    rules.as_array().is_some_and(|rules| !rules.is_empty()),
                    "{name}: {owner} must have a list of rules"
                );
            }
            Some(state)
        }

        /// Checks the `owner` rules on `message`, the schema their fields are
        /// read from. Returns whether it has any.
        fn assert_state_rules(
            schema: &Value,
            owner: &str,
            targets: &BTreeMap<&str, Target<'_>>,
            name: &str,
            message: &Value,
        ) -> bool {
            let Some(rules) = state(name, message).and_then(|state| state.get(owner)) else {
                return false;
            };
            for rule in rules.as_array().unwrap() {
                let rule = rule.as_object().unwrap();
                let get = |key: &str| rule.get(key).map(|value| value.as_str().unwrap());
                let (Some(action), Some(written)) = (get("action"), get("target")) else {
                    panic!("{name}: a rule needs an action and a target");
                };
                let (field, value) = (get("field"), get("value"));
                assert!(
                    rule.keys().all(|key| RULE_KEYS.contains(&key.as_str())),
                    "{name}: unknown key in a {STATE} rule"
                );
                let complete = match action {
                    "upsert" | "replace" => true,
                    "append" => field.is_some() && value.is_some(),
                    "remove" => field.is_none() && value.is_none(),
                    _ => panic!("{name}: unknown {STATE} action {action}"),
                };
                assert!(complete, "{name}: {action} has the wrong keys");

                let target = targets
                    .get(written)
                    .unwrap_or_else(|| panic!("{name}: no message writes {owner} {written} whole"));
                let id = get("id").map(|field| id_type(schema, name, message, field));
                assert_eq!(id, target.id_type, "{name}: {written} id");

                let value = value.map(|value| one_field(schema, name, message, value));
                match field.map(|field| one_field(schema, name, target.shape, field)) {
                    Some(field) if action == "append" => assert!(
                        appends_to(field, value.unwrap()),
                        "{name}: the value cannot be appended to the field"
                    ),
                    None if action != "remove" => assert_eq!(
                        action, target.action,
                        "{name}: {written} is written whole with another action elsewhere"
                    ),
                    _ => {}
                }
            }
            true
        }

        /// Whether a `chunk` can be added to `target`: as one item of a list of
        /// its type, or as a string in the same encoding.
        fn appends_to(target: &Value, chunk: &Value) -> bool {
            match target.get("items") {
                Some(items) => {
                    let (items, chunk) = (type_refs(items), type_refs(chunk));
                    !chunk.is_empty() && items == chunk
                }
                None => {
                    target["type"] == "string"
                        && chunk["type"] == "string"
                        && target.get("contentEncoding") == chunk.get("contentEncoding")
                }
            }
        }

        /// The one ID type, such as `ToolCallId`, of the dotted `field` of
        /// `message`.
        fn id_type<'a>(schema: &'a Value, name: &str, message: &'a Value, field: &str) -> &'a str {
            let fields = field_schemas(schema, message, field);
            assert!(!fields.is_empty(), "{name}: no field {field}");
            let types: BTreeSet<&str> = fields.into_iter().flat_map(type_refs).collect();
            match types.into_iter().collect::<Vec<_>>()[..] {
                [id_type] if id_type.ends_with("Id") => id_type,
                ref types => panic!("{name}: {field} must have one ID type, not {types:?}"),
            }
        }

        /// The definitions `node` refers to directly, apart from `null`.
        fn type_refs(node: &Value) -> BTreeSet<&str> {
            let members = ["allOf", "anyOf", "oneOf"]
                .into_iter()
                .filter_map(|key| node.get(key).and_then(Value::as_array))
                .flatten();
            std::iter::once(node)
                .chain(members)
                .filter_map(|node| node.get("$ref").and_then(Value::as_str))
                .map(|target| target.trim_start_matches("#/$defs/"))
                .collect()
        }

        /// The schema of the dotted `field` of `message`, which must have it on
        /// exactly one branch.
        fn one_field<'a>(
            schema: &'a Value,
            name: &str,
            message: &'a Value,
            field: &str,
        ) -> &'a Value {
            match field_schemas(schema, message, field)[..] {
                [field] => field,
                ref fields => panic!("{name}: {} fields named {field}", fields.len()),
            }
        }

        /// The schemas of the dotted `field` on `message`. A field can exist on
        /// several branches of a union, such as `plan.planId` on `plan_update`.
        fn field_schemas<'a>(schema: &'a Value, message: &'a Value, field: &str) -> Vec<&'a Value> {
            field.split('.').fold(vec![message], |nodes, name| {
                nodes
                    .into_iter()
                    .flat_map(|node| property_schemas(schema, node, name))
                    .collect()
            })
        }

        fn property_schemas<'a>(schema: &'a Value, node: &'a Value, name: &str) -> Vec<&'a Value> {
            let mut found: Vec<&Value> = node
                .get("properties")
                .and_then(|properties| properties.get(name))
                .into_iter()
                .collect();
            let target = node
                .get("$ref")
                .and_then(Value::as_str)
                .map(|target| schema.pointer(target.trim_start_matches('#')).unwrap());
            let members = ["allOf", "anyOf", "oneOf"]
                .into_iter()
                .filter_map(|key| node.get(key).and_then(Value::as_array))
                .flatten();
            for branch in target.into_iter().chain(members) {
                found.extend(property_schemas(schema, branch, name));
            }
            found
        }

        fn update_variants(schema: &Value) -> &Vec<Value> {
            def_schema(schema, "SessionUpdate")["anyOf"]
                .as_array()
                .unwrap()
        }

        /// The definitions with an `x-method` that the `unions` reference, by
        /// name.
        fn method_defs<'a>(schema: &'a Value, unions: &[&str]) -> Vec<(&'a str, &'a Value)> {
            fn collect<'a>(node: &'a Value, refs: &mut BTreeSet<&'a str>) {
                match node {
                    Value::Object(object) => {
                        if let Some(target) = object.get("$ref").and_then(Value::as_str) {
                            refs.insert(target.trim_start_matches("#/$defs/"));
                        }
                        object.values().for_each(|value| collect(value, refs));
                    }
                    Value::Array(array) => array.iter().for_each(|value| collect(value, refs)),
                    _ => {}
                }
            }
            let mut refs = BTreeSet::new();
            for union in unions {
                collect(def_schema(schema, union), &mut refs);
            }
            refs.into_iter()
                .map(|name| (name, def_schema(schema, name)))
                .filter(|(_, def)| def.get("x-method").is_some())
                .collect()
        }

        /// How many times `key` appears anywhere in `node`.
        fn count_key(node: &Value, key: &str) -> usize {
            match node {
                Value::Object(object) => object
                    .iter()
                    .map(|(name, value)| usize::from(name == key) + count_key(value, key))
                    .sum(),
                Value::Array(array) => array.iter().map(|value| count_key(value, key)).sum(),
                _ => 0,
            }
        }
    }
}

mod markdown_generator {
    use serde_json::Value;
    use std::collections::{BTreeMap, BTreeSet, HashMap};
    use std::fmt::Write;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    type Methods = BTreeMap<String, Vec<(String, Value)>>;

    #[derive(Default)]
    struct Sections {
        agent: Methods,
        client: Methods,
        protocol: Methods,
        proxy: Methods,
        referenced: Vec<(String, Value)>,
    }

    impl Sections {
        fn from_definitions(definitions: &BTreeMap<String, Value>) -> Self {
            let mut sections = Self::default();
            for (name, def) in definitions {
                if def.get("x-docs-ignore").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                let entry = (name.clone(), def.clone());
                let Some(side) = def.get("x-side").and_then(Value::as_str) else {
                    sections.referenced.push(entry);
                    continue;
                };
                let method = def["x-method"].as_str().unwrap();
                let methods = match side {
                    "agent" => &mut sections.agent,
                    "client" => &mut sections.client,
                    "protocol" => &mut sections.protocol,
                    "proxy" => &mut sections.proxy,
                    "both" => {
                        sections
                            .agent
                            .entry(method.to_owned())
                            .or_default()
                            .push(entry.clone());
                        &mut sections.client
                    }
                    _ => unimplemented!("Unexpected side {side}"),
                };
                methods.entry(method.to_owned()).or_default().push(entry);
            }
            sections
        }
    }

    pub struct MarkdownGenerator {
        definitions: BTreeMap<String, Value>,
        output: String,
        schema_file: &'static str,
        uses_union_type: bool,
    }

    impl MarkdownGenerator {
        pub fn new(schema_file: &'static str) -> Self {
            Self {
                definitions: BTreeMap::new(),
                output: String::new(),
                schema_file,
                uses_union_type: false,
            }
        }

        fn write_header(&mut self) -> usize {
            writeln!(&mut self.output, "---").unwrap();
            writeln!(&mut self.output, "title: \"Schema\"").unwrap();
            writeln!(
                &mut self.output,
                r#"description: "Schema definitions for the Agent Client Protocol""#
            )
            .unwrap();
            writeln!(&mut self.output, "---").unwrap();
            writeln!(&mut self.output).unwrap();
            let binding_offset = self.output.len();
            let schema_file = self.schema_file;
            let download_file = schema_file.rsplit('/').next().unwrap_or(schema_file);
            if schema_file.starts_with("v2/") {
                // `releases/latest` resolves to the v1 schema release, so link the v2 releases.
                writeln!(
                    &mut self.output,
                    "<Note>This schema file is generated in this repository at [`schema/{schema_file}`](https://github.com/agentclientprotocol/agent-client-protocol/blob/main/schema/{schema_file}). Each [`schema-v2` release](https://github.com/agentclientprotocol/agent-client-protocol/releases?q=schema-v2) has it as the `{download_file}` download.</Note>"
                )
                .unwrap();
            } else {
                writeln!(
                    &mut self.output,
                    "<Note>The schema file can be downloaded directly from the [latest GitHub release](https://github.com/agentclientprotocol/agent-client-protocol/releases/latest/download/{download_file}).</Note>"
                )
                .unwrap();
            }
            writeln!(&mut self.output).unwrap();
            binding_offset
        }

        pub fn generate(&mut self, schema: &Value) -> String {
            if let Some(defs) = schema.get("$defs").and_then(Value::as_object) {
                self.definitions = defs.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            }
            let binding_offset = self.write_header();

            let sections = Sections::from_definitions(&self.definitions);
            let side_docs = extract_side_docs();
            let mut duplicate_methods = BTreeSet::new();
            for method in sections.agent.keys() {
                if sections.client.contains_key(method) || sections.protocol.contains_key(method) {
                    duplicate_methods.insert(method.clone());
                }
            }
            for method in sections.client.keys() {
                if sections.protocol.contains_key(method) {
                    duplicate_methods.insert(method.clone());
                }
            }

            writeln!(&mut self.output, "## Agent").unwrap();
            writeln!(&mut self.output).unwrap();
            writeln!(
                &mut self.output,
                "Defines the requests and notifications that Clients send to Agents. Some are optional.

Agents are programs that use generative AI to autonomously modify code. They handle
requests from Clients and execute tasks using language models and tools."
            )
            .unwrap();
            writeln!(&mut self.output).unwrap();

            for (method, types) in sections.agent {
                let anchor_prefix = duplicate_methods.contains(&method).then_some("agent");
                self.generate_method(
                    anchor_prefix,
                    &method,
                    side_docs.agent_method_doc(&method),
                    types,
                );
            }

            writeln!(&mut self.output, "## Client").unwrap();
            writeln!(&mut self.output).unwrap();
            writeln!(
                &mut self.output,
                "Defines the requests and notifications that Agents send to Clients. Some are optional.

Clients are typically code editors (IDEs, text editors) that provide the interface
between users and AI agents. They manage the environment, handle user interactions,
and control access to resources."
            )
            .unwrap();

            for (method, types) in sections.client {
                let anchor_prefix = duplicate_methods.contains(&method).then_some("client");
                self.generate_method(
                    anchor_prefix,
                    &method,
                    side_docs.client_method_doc(&method),
                    types,
                );
            }

            if !sections.proxy.is_empty() {
                writeln!(&mut self.output, "## Proxy").unwrap();
                writeln!(&mut self.output).unwrap();
                writeln!(
                    &mut self.output,
                    "Defines the messages that a conductor and the proxies it manages send each other.

Ordinary clients and agents never send or receive these messages. A conductor sends
`proxy/initialize` to each proxy and forwards messages between proxies with
`proxy/successor`."
                )
                .unwrap();
                writeln!(&mut self.output).unwrap();

                for (method, types) in sections.proxy {
                    self.generate_method(None, &method, side_docs.proxy_method_doc(&method), types);
                }
            }
            self.document_protocol_methods(sections.protocol, &side_docs, &duplicate_methods);

            for (name, def) in sections.referenced {
                self.document_type(2, &name, &def);
            }
            self.finish_document(binding_offset)
        }

        fn finish_document(&mut self, binding_offset: usize) -> String {
            if self.uses_union_type {
                self.output
                    .insert_str(binding_offset, "export const union = \"union\";\n\n");
            }
            self.output.clone()
        }

        fn document_protocol_methods(
            &mut self,
            methods: Methods,
            side_docs: &SideDocs,
            duplicate_methods: &BTreeSet<String>,
        ) {
            writeln!(&mut self.output, "## Protocol level").unwrap();
            writeln!(&mut self.output).unwrap();
            #[cfg(not(feature = "unstable_protocol_v2"))]
            writeln!(
                &mut self.output,
                "Defines the notifications that both agents and clients can send.

Notifications whose methods start with '$/' are messages which are protocol
implementation dependent and might not be implementable in all clients or
agents. For example if the implementation uses a single threaded synchronous
programming language then there is little it can do to react to a
`$/cancel_request` notification. If an agent or client receives notifications
starting with '$/' it is free to ignore the notification."
            )
            .unwrap();
            #[cfg(feature = "unstable_protocol_v2")]
            writeln!(
                &mut self.output,
                "Defines the notifications that both Agents and Clients can send.

Their methods start with `$/`. Acting on one is optional, because it might not be
implementable in every Client or Agent. For example, a single-threaded synchronous
implementation can do little to react to a `$/cancel_request` notification. An Agent
or Client **MAY** ignore a `$/` notification it cannot act on."
            )
            .unwrap();

            for (method, types) in methods {
                let anchor_prefix = duplicate_methods.contains(&method).then_some("protocol");
                self.generate_method(
                    anchor_prefix,
                    &method,
                    side_docs.protocol_method_doc(&method),
                    types,
                );
            }
        }

        fn generate_method(
            &mut self,
            anchor_prefix: Option<&str>,
            method: &str,
            docs: &str,
            mut method_types: Vec<(String, Value)>,
        ) {
            if method.contains('/') {
                let mut anchor = Self::anchor_text(method).replace('/', "-");
                if let Some(prefix) = anchor_prefix {
                    anchor = format!("{prefix}-{anchor}");
                }
                writeln!(&mut self.output, "<a id=\"{anchor}\"></a>").unwrap();
            }
            writeln!(
                &mut self.output,
                "### <span class=\"font-mono\">{method}</span>",
            )
            .unwrap();
            writeln!(&mut self.output).unwrap();
            writeln!(&mut self.output, "{docs}").unwrap();
            writeln!(&mut self.output).unwrap();

            method_types.sort_by_key(|(name, _)| name.clone());

            for (name, def) in method_types {
                self.document_type(4, &name, &def);
            }
        }

        fn document_type(&mut self, headline_level: usize, name: &str, definition: &Value) {
            writeln!(
                &mut self.output,
                "{} <span class=\"font-mono\">{}</span>",
                "#".repeat(headline_level),
                name,
            )
            .unwrap();
            writeln!(&mut self.output).unwrap();

            // Add main description if available
            if let Some(desc) = Self::get_def_description(definition) {
                // Escape # at the beginning of lines to prevent them from being treated as headers
                let escaped_desc = Self::escape_description(&desc);
                writeln!(&mut self.output, "{escaped_desc}").unwrap();
                writeln!(&mut self.output).unwrap();
            }
            // Determine type kind and document accordingly
            if let Some(variants) = definition
                .get("oneOf")
                .or_else(|| definition.get("anyOf"))
                .and_then(|v| v.as_array())
            {
                if variants.len() == 1 {
                    // Single-variant union: resolve the $ref and render as its
                    // underlying type instead of a "Union" wrapper.
                    let variant = &variants[0];
                    if let Some(merged_def) = self.merge_variant_definition(variant) {
                        // Preserve variant-level description if present
                        if let Some(desc) = Self::get_def_description(variant) {
                            let escaped_desc = Self::escape_description(&desc);
                            writeln!(&mut self.output, "{escaped_desc}").unwrap();
                            writeln!(&mut self.output).unwrap();
                        }
                        if merged_def.get("properties").is_some() {
                            self.document_object(&merged_def);
                        } else if let Some(type_val) =
                            merged_def.get("type").and_then(|v| v.as_str())
                        {
                            self.document_simple_type(type_val, &merged_def);
                        } else {
                            self.document_union(definition);
                        }
                    } else {
                        self.document_union(definition);
                    }
                } else {
                    self.document_union(definition);
                }
            } else if definition.get("enum").is_some() {
                self.document_enum_simple(definition);
            } else if definition.get("properties").is_some() {
                self.document_object(definition);
            } else if let Some(type_val) = definition.get("type").and_then(|v| v.as_str()) {
                self.document_simple_type(type_val, definition);
            }

            writeln!(&mut self.output).unwrap();
        }

        fn document_union(&mut self, definition: &Value) {
            writeln!(&mut self.output, "**Type:** Union").unwrap();
            writeln!(&mut self.output).unwrap();

            let discriminator_prop = definition
                .get("discriminator")
                .and_then(|d| d.get("propertyName"))
                .and_then(|p| p.as_str());

            let any_of = definition.get("anyOf").and_then(|v| v.as_array());
            let one_of = definition.get("oneOf").and_then(|v| v.as_array());

            // Union types with top-level "properties" alongside "oneOf"/"anyOf" use them
            // as shared properties that apply to all variants (e.g., _meta, message).
            // The discriminator property (if any) is excluded since it's per-variant.
            let has_shared_props = if let Some(shared_props) =
                definition.get("properties").and_then(|v| v.as_object())
            {
                let filtered_props: serde_json::Map<String, Value> = shared_props
                    .iter()
                    .filter(|(key, _)| Some(key.as_str()) != discriminator_prop)
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();

                if filtered_props.is_empty() {
                    false
                } else {
                    writeln!(&mut self.output, "**Shared properties:**").unwrap();
                    writeln!(&mut self.output).unwrap();
                    self.document_properties_as_fields(&filtered_props, definition, 0);
                    writeln!(&mut self.output).unwrap();
                    true
                }
            } else {
                false
            };

            // Print a single "Variants:" label before all variant groups when
            // there is surrounding context that benefits from a separator
            // (shared properties above, or multiple variant groups).
            if has_shared_props || (any_of.is_some() && one_of.is_some()) {
                writeln!(&mut self.output, "**Variants:**").unwrap();
                writeln!(&mut self.output).unwrap();
            }

            if let Some(variants) = any_of {
                for variant in variants {
                    self.document_variant_table_row(variant);
                }
                writeln!(&mut self.output).unwrap();
            }

            if let Some(variants) = one_of {
                for variant in variants {
                    self.document_variant_table_row(variant);
                }
                writeln!(&mut self.output).unwrap();
            }
        }

        fn document_variant_table_row(&mut self, variant: &Value) {
            self.document_variant_with_refs(variant, &mut BTreeSet::new());
        }

        fn document_variant_with_refs(
            &mut self,
            variant: &Value,
            active_references: &mut BTreeSet<String>,
        ) {
            let enum_values = variant.get("enum").and_then(Value::as_array);
            self.write_variant_header(variant, enum_values.map(Vec::as_slice));

            let description = Self::get_def_description(variant);
            if let Some(desc) = &description {
                writeln!(&mut self.output, "{desc}").unwrap();
            }
            if let Some(values) = enum_values {
                if description.is_some() {
                    writeln!(&mut self.output).unwrap();
                }
                writeln!(
                    &mut self.output,
                    "**Values:** {}",
                    Self::format_enum_values(values)
                )
                .unwrap();
            } else if description.is_none() {
                writeln!(&mut self.output, "{{\"\"}}").unwrap();
            }

            self.document_variant_properties(variant);
            // Traverse the original composition, not the merged properties: each
            // conjunctive member can introduce its own independent alternatives.
            // Keep their required fields out of the shared property list.
            self.document_nested_variants(variant, active_references);

            writeln!(&mut self.output, "</ResponseField>").unwrap();
            writeln!(&mut self.output).unwrap();
        }

        fn write_variant_header(&mut self, variant: &Value, enum_values: Option<&[Value]>) {
            write!(&mut self.output, "<ResponseField name=\"").unwrap();

            // Get variant name
            if let Some(ref_val) = variant.get("$ref").and_then(|v| v.as_str()) {
                let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                write!(&mut self.output, "{type_name}").unwrap();
            } else if let Some(enum_values) = enum_values {
                write!(&mut self.output, "{}", Self::enum_values_label(enum_values)).unwrap();
            } else if let Some(const_val) = variant.get("const") {
                if let Some(s) = const_val.as_str() {
                    write!(&mut self.output, "{s}").unwrap();
                } else {
                    write!(&mut self.output, "{const_val}").unwrap();
                }
            } else if variant.get("type").and_then(|v| v.as_str()) == Some("null") {
                write!(&mut self.output, "null").unwrap();
            } else if let Some(props) = variant.get("properties").and_then(|v| v.as_object()) {
                // Look for discriminator
                let discriminator = props
                    .iter()
                    .find(|(_, v)| v.get("const").is_some())
                    .and_then(|(_, v)| v.get("const").and_then(|c| c.as_str()));

                if let Some(const_val) = discriminator {
                    write!(&mut self.output, "{const_val}").unwrap();
                } else if let Some(title) = variant.get("title").and_then(|t| t.as_str()) {
                    write!(&mut self.output, "{title}").unwrap();
                } else {
                    write!(&mut self.output, "Object").unwrap();
                }
            } else if let Some(title) = variant.get("title") {
                if let Some(s) = title.as_str() {
                    write!(&mut self.output, "{s}").unwrap();
                } else {
                    write!(&mut self.output, "{title}").unwrap();
                }
            } else if let Some(ty) = variant.get("type") {
                if let Some(s) = ty.as_str() {
                    write!(&mut self.output, "{s}").unwrap();
                } else {
                    write!(&mut self.output, "{ty}").unwrap();
                }
            } else {
                write!(&mut self.output, "Variant").unwrap();
            }

            if enum_values.is_some() {
                write!(&mut self.output, "\" type=\"enum").unwrap();
            } else if let Some(format) = variant.get("format") {
                if let Some(s) = format.as_str() {
                    write!(&mut self.output, "\" type=\"{s}").unwrap();
                } else {
                    write!(&mut self.output, "\" type=\"{format}").unwrap();
                }
            } else if let Some(ty) = variant.get("type") {
                if let Some(s) = ty.as_str() {
                    write!(&mut self.output, "\" type=\"{s}").unwrap();
                } else {
                    write!(&mut self.output, "\" type=\"{ty}").unwrap();
                }
            }

            writeln!(&mut self.output, "\">").unwrap();
        }

        fn document_variant_properties(&mut self, variant: &Value) {
            let mut merged_props = serde_json::Map::new();
            let mut merged_required = Vec::new();

            // Helper to merge from a definition
            let mut merge_from = |def: &Value| {
                if let Some(props) = def.get("properties").and_then(|v| v.as_object()) {
                    for (k, v) in props {
                        merged_props.insert(k.clone(), v.clone());
                    }
                }
                if let Some(req) = def.get("required").and_then(|v| v.as_array()) {
                    for r in req {
                        if !merged_required.contains(r) {
                            merged_required.push(r.clone());
                        }
                    }
                }
            };

            if let Some(merged_variant) = self.merge_variant_definition(variant) {
                merge_from(&merged_variant);
            } else {
                // 1. Check for $ref (direct)
                if let Some(ref_val) = variant.get("$ref").and_then(|v| v.as_str()) {
                    let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                    if let Some(ref_def) = self.definitions.get(type_name) {
                        merge_from(ref_def);
                    }
                }

                // 2. Check for allOf (often used for inheritance/composition)
                if let Some(all_of) = variant.get("allOf").and_then(|v| v.as_array()) {
                    for item in all_of {
                        if let Some(ref_val) = item.get("$ref").and_then(|v| v.as_str()) {
                            let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                            if let Some(ref_def) = self.definitions.get(type_name) {
                                merge_from(ref_def);
                            }
                        } else {
                            merge_from(item);
                        }
                    }
                }

                // 3. Local properties
                merge_from(variant);
            }

            if !merged_props.is_empty() {
                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "<Expandable title=\"Properties\">").unwrap();
                writeln!(&mut self.output).unwrap();

                let mut synthetic_def = serde_json::Map::new();
                synthetic_def.insert("required".to_string(), Value::Array(merged_required));

                self.document_properties_as_fields(&merged_props, &Value::Object(synthetic_def), 0);
                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "</Expandable>").unwrap();
            }
        }

        fn document_nested_variants(
            &mut self,
            definition: &Value,
            active_references: &mut BTreeSet<String>,
        ) {
            if let Some(reference) = definition.get("$ref").and_then(Value::as_str) {
                let name = reference.strip_prefix("#/$defs/").unwrap_or(reference);
                if let Some(referenced) = self.definitions.get(name).cloned() {
                    if active_references.insert(name.to_string()) {
                        self.document_nested_variants(&referenced, active_references);
                        active_references.remove(name);
                    } else {
                        writeln!(
                            &mut self.output,
                            "\nSee [{name}](#{}) for recursive alternatives.\n",
                            Self::anchor_text(name)
                        )
                        .unwrap();
                    }
                }
            }

            if let Some(members) = definition.get("allOf").and_then(Value::as_array) {
                for member in members {
                    self.document_nested_variants(member, active_references);
                }
            }

            for keyword in ["anyOf", "oneOf"] {
                let Some(variants) = definition.get(keyword).and_then(Value::as_array) else {
                    continue;
                };

                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "**Alternatives (`{keyword}`):**").unwrap();
                writeln!(&mut self.output).unwrap();
                for variant in variants {
                    self.document_variant_with_refs(variant, active_references);
                }
            }
        }

        fn document_enum_simple(&mut self, definition: &Value) {
            if let Some(enum_vals) = definition.get("enum").and_then(|v| v.as_array()) {
                writeln!(&mut self.output, "**Type:** Enumeration").unwrap();
                writeln!(&mut self.output).unwrap();

                writeln!(&mut self.output, "| Value |").unwrap();
                writeln!(&mut self.output, "| ----- |").unwrap();

                for val in enum_vals {
                    write!(&mut self.output, "| ").unwrap();
                    if let Some(s) = val.as_str() {
                        write!(&mut self.output, "`\"{s}\"`").unwrap();
                    } else {
                        write!(&mut self.output, "`{val}`").unwrap();
                    }
                    writeln!(&mut self.output, " |").unwrap();
                }
                writeln!(&mut self.output).unwrap();
            }
        }

        fn enum_values_label(values: &[Value]) -> String {
            values
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map_or_else(|| value.to_string(), str::to_string)
                })
                .collect::<Vec<_>>()
                .join(" | ")
        }

        fn format_enum_values(values: &[Value]) -> String {
            values
                .iter()
                .map(|value| {
                    if let Some(value) = value.as_str() {
                        format!("`\"{}\"`", Self::escape_mdx(value))
                    } else {
                        format!("`{value}`")
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        }

        fn document_object(&mut self, definition: &Value) {
            writeln!(&mut self.output, "**Type:** Object").unwrap();

            if let Some(props) = definition.get("properties").and_then(|v| v.as_object()) {
                if props.is_empty() {
                    writeln!(&mut self.output).unwrap();
                    writeln!(&mut self.output, "*No properties defined*").unwrap();
                    return;
                }

                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "**Properties:**").unwrap();
                writeln!(&mut self.output).unwrap();
                self.document_properties_as_fields(props, definition, 0);
            }
        }

        fn document_properties_as_fields(
            &mut self,
            props: &serde_json::Map<String, Value>,
            definition: &Value,
            indent: usize,
        ) {
            let indent_str = " ".repeat(indent);

            // Get required fields
            let required = definition
                .get("required")
                .and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
                .unwrap_or_default();

            // Sort properties for consistent output
            let mut sorted_props: Vec<(&String, &Value)> = props.iter().collect();
            sorted_props.sort_by_key(|(name, _)| name.as_str());

            for (prop_name, prop_schema) in sorted_props {
                let is_required = required.contains(&prop_name.as_str());
                let type_str = Self::get_type_string(prop_schema);
                self.uses_union_type |= type_str == "union";

                // Simple field without nesting
                writeln!(
                    &mut self.output,
                    "{}<ResponseField name=\"{}\" type={{{}}} {}>",
                    indent_str,
                    prop_name,
                    type_str,
                    if is_required { "required" } else { "" }
                )
                .unwrap();

                // Add description if available
                if let Some(desc) = Self::get_def_description(prop_schema) {
                    writeln!(&mut self.output, "{indent_str}  {desc}").unwrap();
                } else if let Some(const_val) = prop_schema.get("const") {
                    let val_str = if let Some(s) = const_val.as_str() {
                        format!("\"{s}\"")
                    } else {
                        const_val.to_string()
                    };
                    writeln!(
                        &mut self.output,
                        "{indent_str}  The discriminator value. Must be `{val_str}`."
                    )
                    .unwrap();
                }

                // Add constraints if any
                self.document_field_constraints(prop_schema, indent + 2);

                writeln!(&mut self.output, "{indent_str}</ResponseField>").unwrap();
            }
        }

        fn document_field_constraints(&mut self, schema: &Value, indent: usize) {
            let indent_str = " ".repeat(indent);
            let mut constraints = Vec::new();

            if let Some(v) = schema.get("default") {
                constraints.push((
                    "Default",
                    format!("`{}`", serde_json::to_string(v).unwrap_or_default()),
                ));
            }
            if let Some(v) = schema.get("minimum") {
                constraints.push(("Minimum", format!("`{v}`")));
            }
            if let Some(v) = schema.get("maximum") {
                constraints.push(("Maximum", format!("`{v}`")));
            }
            if let Some(v) = schema.get("minLength") {
                constraints.push(("Min length", format!("`{v}`")));
            }
            if let Some(v) = schema.get("maxLength") {
                constraints.push(("Max length", format!("`{v}`")));
            }
            if let Some(v) = schema.get("pattern") {
                constraints.push(("Pattern", format!("`{v}`")));
            }
            Self::append_string_annotations(schema, &mut constraints);

            if !constraints.is_empty() {
                writeln!(&mut self.output).unwrap();
                if constraints.len() == 1 {
                    // Single constraint as text
                    let (name, value) = &constraints[0];
                    writeln!(&mut self.output, "{indent_str}  - {name}: {value}").unwrap();
                } else {
                    // Multiple constraints as table
                    writeln!(&mut self.output, "{indent_str}  | Constraint | Value |").unwrap();
                    writeln!(&mut self.output, "{indent_str}  | ---------- | ----- |").unwrap();
                    for (name, value) in constraints {
                        writeln!(&mut self.output, "{indent_str}  | {name} | {value} |").unwrap();
                    }
                }
            }

            // Document enum values if present
            if let Some(enum_vals) = schema.get("enum").and_then(|v| v.as_array()) {
                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "{indent_str}  **Allowed values:**").unwrap();
                for val in enum_vals {
                    if let Some(s) = val.as_str() {
                        writeln!(&mut self.output, "{indent_str}  - `\"{s}\"`").unwrap();
                    } else {
                        writeln!(&mut self.output, "{indent_str}  - `{val}`").unwrap();
                    }
                }
            }
        }

        fn document_simple_type(&mut self, type_name: &str, definition: &Value) {
            let formatted_type = match type_name {
                "integer" => {
                    if let Some(format) = definition.get("format").and_then(|v| v.as_str()) {
                        format!("integer ({format})")
                    } else {
                        "integer".to_string()
                    }
                }
                "number" => {
                    if let Some(format) = definition.get("format").and_then(|v| v.as_str()) {
                        format!("number ({format})")
                    } else {
                        "number".to_string()
                    }
                }
                "string" => {
                    if let Some(format) = definition.get("format").and_then(|v| v.as_str()) {
                        format!("string ({format})")
                    } else {
                        "string".to_string()
                    }
                }
                _ => type_name.to_string(),
            };

            writeln!(&mut self.output, "**Type:** `{formatted_type}`").unwrap();

            // Document constraints if any
            self.document_constraints(definition);
        }

        fn document_constraints(&mut self, schema: &Value) {
            let mut constraints = Vec::new();

            if let Some(v) = schema.get("default") {
                constraints.push((
                    "Default",
                    format!("`{}`", serde_json::to_string(v).unwrap_or_default()),
                ));
            }
            if let Some(v) = schema.get("minimum") {
                constraints.push(("Minimum", format!("`{v}`")));
            }
            if let Some(v) = schema.get("maximum") {
                constraints.push(("Maximum", format!("`{v}`")));
            }
            if let Some(v) = schema.get("minLength") {
                constraints.push(("Min length", format!("`{v}`")));
            }
            if let Some(v) = schema.get("maxLength") {
                constraints.push(("Max length", format!("`{v}`")));
            }
            if let Some(v) = schema.get("pattern") {
                constraints.push(("Pattern", format!("`{v}`")));
            }
            Self::append_string_annotations(schema, &mut constraints);

            if !constraints.is_empty() {
                writeln!(&mut self.output).unwrap();
                if constraints.len() == 1 {
                    // Single constraint as text
                    let (name, value) = &constraints[0];
                    writeln!(&mut self.output, "**{name}:** {value}").unwrap();
                } else {
                    // Multiple constraints as table
                    writeln!(&mut self.output, "| Constraint | Value |").unwrap();
                    writeln!(&mut self.output, "| ---------- | ----- |").unwrap();
                    for (name, value) in constraints {
                        writeln!(&mut self.output, "| {name} | {value} |").unwrap();
                    }
                }
            }

            // Document enum values if present
            if let Some(enum_vals) = schema.get("enum").and_then(|v| v.as_array()) {
                writeln!(&mut self.output).unwrap();
                writeln!(&mut self.output, "| Allowed Values |").unwrap();
                writeln!(&mut self.output, "| -------------- |").unwrap();
                for val in enum_vals {
                    write!(&mut self.output, "| ").unwrap();
                    if let Some(s) = val.as_str() {
                        write!(&mut self.output, "`\"{s}\"`").unwrap();
                    } else {
                        write!(&mut self.output, "`{val}`").unwrap();
                    }
                    writeln!(&mut self.output, " |").unwrap();
                }
            }
        }

        fn append_string_annotations(
            schema: &Value,
            constraints: &mut Vec<(&'static str, String)>,
        ) {
            if !Self::is_string_capable(schema) {
                return;
            }

            for (keyword, label) in [
                ("format", "Format"),
                ("contentEncoding", "Content encoding"),
                ("contentMediaType", "Content media type"),
            ] {
                if let Some(value) = schema.get(keyword).and_then(Value::as_str) {
                    constraints.push((label, format!("`{value}`")));
                }
            }
        }

        fn is_string_capable(schema: &Value) -> bool {
            match schema.get("type") {
                Some(Value::String(schema_type)) => schema_type == "string",
                Some(Value::Array(schema_types)) => schema_types
                    .iter()
                    .any(|schema_type| schema_type.as_str() == Some("string")),
                _ => false,
            }
        }

        fn get_ref_type_name(schema: &Value) -> Option<&str> {
            if let Some(ref_val) = schema.get("$ref").and_then(|v| v.as_str()) {
                return Some(ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val));
            }

            // Check for single-item allOf/anyOf/oneOf wrappers (often used for $ref with sibling properties)
            for key in ["allOf", "anyOf", "oneOf"] {
                if let Some(arr) = schema.get(key).and_then(|v| v.as_array())
                    && arr.len() == 1
                    && let Some(type_name) = Self::get_ref_type_name(&arr[0])
                {
                    return Some(type_name);
                }
            }

            None
        }

        fn get_array_type_string(schema: &Value) -> String {
            if let Some(items) = schema.get("items") {
                if let Some(type_name) = Self::get_ref_type_name(items) {
                    return format!(
                        "<a href=\"#{}\">{}[]</a>",
                        MarkdownGenerator::anchor_text(type_name),
                        type_name
                    );
                }

                let item_type = MarkdownGenerator::get_type_string(items);
                format!("<><span>{item_type}</span><span>[]</span></>")
            } else {
                "\"array\"".to_string()
            }
        }

        fn get_type_string(schema: &Value) -> String {
            // An unconstrained JSON Schema accepts every JSON value, not only
            // objects. A description and `x-` extension annotations do not
            // constrain it.
            if schema.as_object().is_some_and(|fields| {
                fields
                    .keys()
                    .all(|key| key == "description" || key.starts_with("x-"))
            }) {
                return "\"any\"".to_string();
            }

            // Check for $ref
            if let Some(ref_val) = schema.get("$ref").and_then(|v| v.as_str()) {
                let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                return format!(
                    "<a href=\"#{}\">{}</a>",
                    Self::anchor_text(type_name),
                    type_name
                );
            }

            // Check for single-item allOf/anyOf/oneOf wrappers (often used for $ref with sibling properties)
            for key in ["allOf", "anyOf", "oneOf"] {
                if let Some(arr) = schema.get(key).and_then(|v| v.as_array())
                    && arr.len() == 1
                {
                    return Self::get_type_string(&arr[0]);
                }
            }

            // Check for type
            if let Some(type_val) = schema.get("type") {
                if let Some(type_str) = type_val.as_str() {
                    return match type_str {
                        "array" => Self::get_array_type_string(schema),
                        "integer" => {
                            let type_str = if let Some(format) =
                                schema.get("format").and_then(|v| v.as_str())
                            {
                                format
                            } else {
                                type_str
                            };
                            format!("\"{type_str}\"")
                        }
                        _ => format!("\"{type_str}\""),
                    };
                }

                // Handle multiple types (nullable)
                if let Some(arr) = type_val.as_array() {
                    let types: Vec<&str> = arr.iter().filter_map(|v| v.as_str()).collect();
                    if types.is_empty() {
                        return "\"object\"".to_string();
                    }

                    // Special-case nullable arrays so we can still show the item type (and link to it).
                    if types.contains(&"array") && schema.get("items").is_some() {
                        let array_type = Self::get_array_type_string(schema);
                        let rest: Vec<&str> =
                            types.iter().copied().filter(|t| *t != "array").collect();
                        if rest.is_empty() {
                            return array_type;
                        }
                        let rest_text = rest.join(" | ");
                        return format!(
                            "<><span>{array_type}</span><span> | {rest_text}</span></>"
                        );
                    }

                    return format!("\"{}\"", types.join(" | "));
                }
            }

            // Check for oneOf/anyOf
            if schema.get("oneOf").is_some() || schema.get("anyOf").is_some() {
                // Try to get more specific union type info
                if let Some(variants) = schema.get("oneOf").or_else(|| schema.get("anyOf"))
                    && let Some(arr) = variants.as_array()
                    && arr.len() == 2
                {
                    // Check for nullable pattern (type | null)
                    let mut has_null = false;
                    let mut other_type = None;
                    for variant in arr {
                        if variant.get("type").and_then(|v| v.as_str()) == Some("null") {
                            has_null = true;
                        } else if let Some(t) = Self::get_inline_variant_type(variant) {
                            other_type = Some(t);
                        }
                    }
                    if has_null && let Some(other_type) = other_type {
                        return format!("<><span>{other_type}</span><span> | null</span></>");
                    }
                }
                return "union".to_string();
            }

            // Check for enum
            if schema.get("enum").is_some() {
                return "\"enum\"".to_string();
            }

            "\"object\"".to_string()
        }

        fn get_inline_variant_type(variant: &Value) -> Option<String> {
            if variant.get("oneOf").is_some() || variant.get("anyOf").is_some() {
                return None;
            }

            // Check for simple type
            if variant.get("type").and_then(|v| v.as_str()).is_some() {
                return Some(Self::get_type_string(variant));
            }
            // Check for $ref
            if let Some(ref_val) = variant.get("$ref").and_then(|v| v.as_str()) {
                let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                return Some(format!(
                    "<a href=\"#{}\">{}</a>",
                    Self::anchor_text(type_name),
                    type_name
                ));
            }
            None
        }

        fn escape_mdx(text: &str) -> String {
            let mut escaped = String::with_capacity(text.len());
            // Braces start an MDX expression in prose and need escaping there.
            // Inline code is literal, so an escape inside it would be shown.
            let mut in_code = false;
            for character in text.chars() {
                match character {
                    '`' => {
                        in_code = !in_code;
                        escaped.push(character);
                    }
                    '|' => escaped.push_str("\\|"),
                    '<' => escaped.push_str("&lt;"),
                    '>' => escaped.push_str("&gt;"),
                    '{' | '}' if !in_code => {
                        escaped.push('\\');
                        escaped.push(character);
                    }
                    _ => escaped.push(character),
                }
            }
            escaped
        }

        fn escape_description(text: &str) -> String {
            // Escape # at the beginning of lines to prevent them from being treated as headers
            let lines: Vec<String> = text
                .lines()
                .map(|line| {
                    if line.trim_start().starts_with('#') {
                        // Escape the # by replacing it with \#
                        let trimmed_start = line.len() - line.trim_start().len();
                        format!("{}\\{}", &line[..trimmed_start], &line[trimmed_start..])
                    } else {
                        line.to_string()
                    }
                })
                .collect();
            lines.join("\n")
        }

        fn get_def_description(def: &Value) -> Option<String> {
            let desc = def
                .get("description")?
                .as_str()?
                .replace("[`", "`")
                .replace("`]", "`");
            let desc = Self::escape_mdx(&desc);
            Some(desc)
        }

        fn merge_variant_definition(&self, variant: &Value) -> Option<Value> {
            let mut merged = if let Some(ref_val) = variant.get("$ref").and_then(|v| v.as_str()) {
                let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                self.definitions.get(type_name).cloned()?
            } else {
                let all_of = variant.get("allOf").and_then(|v| v.as_array())?;
                let mut base = None;

                for item in all_of {
                    if let Some(ref_val) = item.get("$ref").and_then(|v| v.as_str()) {
                        let type_name = ref_val.strip_prefix("#/$defs/").unwrap_or(ref_val);
                        if let Some(def) = self.definitions.get(type_name) {
                            base = Some(def.clone());
                            break;
                        }
                    }
                }

                base.unwrap_or_else(|| Value::Object(serde_json::Map::new()))
            };

            let Some(merged_obj) = merged.as_object_mut() else {
                return Some(merged);
            };

            let mut wrapper_props = serde_json::Map::new();
            let mut wrapper_required = Vec::new();

            let mut collect_fields = |schema: &Value| {
                if let Some(props) = schema.get("properties").and_then(|v| v.as_object()) {
                    for (key, value) in props {
                        wrapper_props
                            .entry(key.clone())
                            .or_insert_with(|| value.clone());
                    }
                }
                if let Some(required) = schema.get("required").and_then(|v| v.as_array()) {
                    for req in required {
                        if !wrapper_required.contains(req) {
                            wrapper_required.push(req.clone());
                        }
                    }
                }
            };

            if let Some(all_of) = variant.get("allOf").and_then(|v| v.as_array()) {
                for item in all_of {
                    if item.get("$ref").is_none() {
                        collect_fields(item);
                    }
                }
            }

            collect_fields(variant);

            if !wrapper_props.is_empty() {
                let target_props = merged_obj
                    .entry("properties".to_string())
                    .or_insert_with(|| Value::Object(serde_json::Map::new()));
                if let Some(target_props_obj) = target_props.as_object_mut() {
                    for (key, value) in wrapper_props {
                        target_props_obj.entry(key).or_insert(value);
                    }
                }
            }

            if !wrapper_required.is_empty() {
                let target_required = merged_obj
                    .entry("required".to_string())
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Some(target_required_arr) = target_required.as_array_mut() {
                    for req in wrapper_required {
                        if !target_required_arr.contains(&req) {
                            target_required_arr.push(req);
                        }
                    }
                }
            }

            Some(merged)
        }

        fn anchor_text(title: &str) -> String {
            title.to_lowercase()
        }
    }

    #[derive(Default)]
    struct SideDocs {
        agent: HashMap<String, String>,
        client: HashMap<String, String>,
        protocol: HashMap<String, String>,
        proxy: HashMap<String, String>,
    }

    impl SideDocs {
        fn agent_method_doc(&self, method_name: &str) -> &String {
            match method_name {
                "initialize" => self.agent.get("InitializeRequest").unwrap(),
                "authenticate" => self.agent.get("AuthenticateRequest").unwrap(),
                "auth/login" => self.agent.get("LoginAuthRequest").unwrap(),
                "providers/list" => self.agent.get("ListProvidersRequest").unwrap(),
                "providers/set" => self.agent.get("SetProviderRequest").unwrap(),
                "providers/disable" => self.agent.get("DisableProviderRequest").unwrap(),
                "session/new" => self.agent.get("NewSessionRequest").unwrap(),
                "session/load" => self.agent.get("LoadSessionRequest").unwrap(),
                "session/list" => self.agent.get("ListSessionsRequest").unwrap(),
                "session/delete" => self.agent.get("DeleteSessionRequest").unwrap(),
                "session/fork" => self.agent.get("ForkSessionRequest").unwrap(),
                "session/archive" => self.agent.get("ArchiveSessionRequest").unwrap(),
                "session/unarchive" => self.agent.get("UnarchiveSessionRequest").unwrap(),
                "session/status" => self.agent.get("SessionStatusRequest").unwrap(),
                "session/options" => self.agent.get("SessionOptionsRequest").unwrap(),
                "session/set_title" => self.agent.get("SetSessionTitleRequest").unwrap(),
                "session/resume" => self.agent.get("ResumeSessionRequest").unwrap(),
                "session/set_mode" => self.agent.get("SetSessionModeRequest").unwrap(),
                "session/set_config_option" => {
                    self.agent.get("SetSessionConfigOptionRequest").unwrap()
                }
                "session/prompt" => self.agent.get("PromptRequest").unwrap(),
                "session/cancel" => self
                    .agent
                    .get("CancelSessionNotification")
                    .or_else(|| self.agent.get("CancelNotification"))
                    .unwrap(),
                "session/close" => self.agent.get("CloseSessionRequest").unwrap(),
                "tool_call/cancel" => self.agent.get("CancelToolCallRequest").unwrap(),
                "terminal/cancel" => self.agent.get("CancelTerminalRequest").unwrap(),
                "logout" => self.agent.get("LogoutRequest").unwrap(),
                "auth/logout" => self.agent.get("LogoutAuthRequest").unwrap(),
                "auth/status" => self.agent.get("AuthStatusRequest").unwrap(),
                "quota/status" => self.agent.get("QuotaStatusRequest").unwrap(),
                "mcp/message" => self.agent.get("MessageMcpNotification").unwrap(),
                _ => panic!("Introduced a method? Add it here :)"),
            }
        }

        fn client_method_doc(&self, method_name: &str) -> &String {
            match method_name {
                "session/request_permission" => {
                    self.client.get("RequestPermissionRequest").unwrap()
                }
                "fs/write_text_file" => self.client.get("WriteTextFileRequest").unwrap(),
                "fs/read_text_file" => self.client.get("ReadTextFileRequest").unwrap(),
                "session/update" => self
                    .client
                    .get("UpdateSessionNotification")
                    .or_else(|| self.client.get("SessionNotification"))
                    .unwrap(),
                "terminal/create" => self.client.get("CreateTerminalRequest").unwrap(),
                "terminal/output" => self.client.get("TerminalOutputRequest").unwrap(),
                "terminal/release" => self.client.get("ReleaseTerminalRequest").unwrap(),
                "terminal/wait_for_exit" => self.client.get("WaitForTerminalExitRequest").unwrap(),
                "terminal/kill" => self.client.get("KillTerminalRequest").unwrap(),
                "elicitation/create" => self.client.get("CreateElicitationRequest").unwrap(),
                "elicitation/complete" => {
                    self.client.get("CompleteElicitationNotification").unwrap()
                }
                "auth/status_update" => self.client.get("AuthStatusUpdateNotification").unwrap(),
                "quota/status_update" => self.client.get("QuotaStatusUpdateNotification").unwrap(),
                "mcp/message" => self.client.get("MessageMcpRequest").unwrap(),
                _ => panic!("Introduced a method? Add it here :)"),
            }
        }

        fn proxy_method_doc(&self, method_name: &str) -> &String {
            match method_name {
                "proxy/initialize" => self.proxy.get("InitializeProxyRequest").unwrap(),
                "proxy/successor" => self.proxy.get("ProxySuccessorRequest").unwrap(),
                _ => panic!("Introduced a method? Add it here :)"),
            }
        }

        fn protocol_method_doc(&self, method_name: &str) -> &String {
            match method_name {
                "$/cancel_request" => self.protocol.get("CancelRequestNotification").unwrap(),
                _ => panic!("Introduced a method? Add it here :)"),
            }
        }
    }

    fn schema_rustdoc_path(messages: &[u8]) -> Option<PathBuf> {
        messages.split(|&b| b == b'\n').find_map(|line| {
            let message: Value = serde_json::from_slice(line).ok()?;
            if message["reason"] != "compiler-artifact"
                || message["target"]["name"] != "agent_client_protocol_schema"
            {
                return None;
            }
            message["filenames"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .map(Path::new)
                .find(|path| path.extension().is_some_and(|ext| ext == "json"))
                .map(Path::to_path_buf)
        })
    }

    fn extract_side_docs() -> SideDocs {
        let output = Command::new("cargo")
            .current_dir(super::repo_root())
            .args([
                "+nightly",
                "rustdoc",
                "-p",
                "agent-client-protocol-schema",
                "--lib",
                "--all-features",
                // Ask Cargo, not just rustdoc, for JSON so it reports the artifact path.
                "-Z",
                "unstable-options",
                "--output-format=json",
                "--message-format=json-render-diagnostics",
            ])
            .output()
            .expect("failed to run cargo +nightly rustdoc");

        assert!(
            output.status.success(),
            "Failed to generate rustdoc JSON: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let json_path = schema_rustdoc_path(&output.stdout).expect(
            "cargo rustdoc did not report a JSON artifact for agent-client-protocol-schema",
        );
        let json_content = fs::read_to_string(&json_path).unwrap_or_else(|error| {
            panic!(
                "failed to read rustdoc JSON at {}: {error}",
                json_path.display()
            )
        });
        let doc: Value = serde_json::from_str(&json_content).unwrap_or_else(|error| {
            panic!(
                "rustdoc JSON at {} is not valid JSON: {error}",
                json_path.display()
            )
        });

        side_docs_from_rustdoc(&doc)
    }

    fn side_docs_from_rustdoc(doc: &Value) -> SideDocs {
        let mut side_docs = SideDocs::default();

        if let Some(index) = doc["index"].as_object() {
            for item in index.values() {
                let docs = match item["name"].as_str() {
                    Some("ClientRequest" | "ClientNotification") => &mut side_docs.agent,
                    Some("AgentRequest" | "AgentNotification") => &mut side_docs.client,
                    Some("ProxyRequest" | "ProxyNotification") => &mut side_docs.proxy,
                    Some("ProtocolLevelNotification") => &mut side_docs.protocol,
                    _ => continue,
                };
                if is_current_protocol_item(item)
                    && let Some(variants) = item["inner"]["enum"]["variants"].as_array()
                {
                    for variant_id in variants {
                        if let Some(variant) = index.get(&variant_id.to_string())
                            && let Some(name) = variant["name"].as_str()
                        {
                            docs.insert(
                                name.to_string(),
                                variant["docs"].as_str().unwrap_or_default().to_string(),
                            );
                        }
                    }
                }
            }
        }

        side_docs
    }

    fn is_current_protocol_item(item: &Value) -> bool {
        let Some(filename) = item["span"]["filename"].as_str() else {
            return false;
        };

        let filename = filename.replace('\\', "/");
        if cfg!(feature = "unstable_protocol_v2") {
            filename.starts_with("src/v2/")
                || filename.starts_with("agent-client-protocol-schema/src/v2/")
        } else {
            filename.starts_with("src/v1/")
                || filename.starts_with("agent-client-protocol-schema/src/v1/")
        }
    }

    #[cfg(test)]
    mod tests {
        use super::{
            MarkdownGenerator, is_current_protocol_item, schema_rustdoc_path,
            side_docs_from_rustdoc,
        };
        use serde_json::{Map, json};
        use std::path::Path;

        #[test]
        fn matches_only_current_protocol_paths_with_either_separator() {
            for version in ["v1", "v2"] {
                for prefix in ["src", "agent-client-protocol-schema/src"] {
                    let filename = format!("{prefix}/{version}/agent.rs");
                    for filename in [filename.clone(), filename.replace('/', "\\")] {
                        assert_eq!(
                            is_current_protocol_item(&json!({"span": {"filename": filename}})),
                            (version == "v2") == cfg!(feature = "unstable_protocol_v2"),
                            "{filename}"
                        );
                    }
                }
            }
        }

        #[test]
        fn rejects_missing_spans_and_near_miss_protocol_paths() {
            for item in [
                json!({}),
                json!({"span": null}),
                json!({"span": {}}),
                json!({"span": {"filename": null}}),
                json!({"span": {"filename": 42}}),
            ] {
                assert!(!is_current_protocol_item(&item), "{item}");
            }
            for filename in [
                "src/v20/agent.rs",
                "src/v10/agent.rs",
                "other/src/v1/agent.rs",
                "other/src/v2/agent.rs",
                "agent-client-protocol-schema/src/v10/agent.rs",
                "agent-client-protocol-schema/src/v20/agent.rs",
                "src/v1",
                "src/v2",
                "",
            ] {
                for filename in [filename.to_string(), filename.replace('/', "\\")] {
                    assert!(
                        !is_current_protocol_item(&json!({"span": {"filename": filename}})),
                        "{filename}"
                    );
                }
            }
        }

        #[test]
        fn extracts_current_protocol_method_docs_by_side() {
            let agent: &[&str] = &["ClientRequest", "ClientNotification"];
            let client: &[&str] = &["AgentRequest", "AgentNotification"];
            let proxy: &[&str] = &["ProxyRequest", "ProxyNotification"];
            let protocol: &[&str] = &["ProtocolLevelNotification"];

            let mut index = Map::new();
            let mut insert_item = |item| {
                let id = index.len();
                index.insert(id.to_string(), item);
                id
            };
            for (file, names) in [
                ("agent.rs", agent),
                ("client.rs", client),
                ("proxy.rs", proxy),
                ("protocol_level.rs", protocol),
            ] {
                for version in ["v1", "v2"] {
                    let filename = format!(r"agent-client-protocol-schema\src\{version}\{file}");
                    for name in names {
                        let shared = insert_item(json!({
                            "name": format!("{name}Shared"),
                            "docs": format!("{version} {name} docs")
                        }));
                        let unique = insert_item(json!({
                            "name": format!("{name}{version}Only"),
                            "docs": format!("{version} only")
                        }));
                        insert_item(json!({
                            "name": name,
                            "span": {"filename": filename},
                            "inner": {"enum": {"variants": [shared, unique]}}
                        }));
                    }
                }
            }

            let active = crate::PROTOCOL_VERSION_DIR;
            let side_docs = side_docs_from_rustdoc(&json!({"index": index}));
            for (docs, names) in [
                (&side_docs.agent, agent),
                (&side_docs.client, client),
                (&side_docs.proxy, proxy),
                (&side_docs.protocol, protocol),
            ] {
                assert_eq!(docs.len(), names.len() * 2);
                for name in names {
                    assert_eq!(
                        docs[&format!("{name}Shared")],
                        format!("{active} {name} docs")
                    );
                    assert_eq!(
                        docs[&format!("{name}{active}Only")],
                        format!("{active} only")
                    );
                }
            }
        }

        #[test]
        fn reads_schema_rustdoc_path_from_cargo_artifacts() {
            let messages = br#"{"reason":"compiler-artifact","target":{"name":"other"},"filenames":["/cache/doc/other.json"]}
{"reason":"compiler-artifact","target":{"name":"agent_client_protocol_schema"},"filenames":["/cache/debug/deps/libagent_client_protocol_schema.rmeta"]}
{"reason":"compiler-artifact","target":{"name":"agent_client_protocol_schema"},"filenames":["/shared cache/aarch64-apple-darwin/doc/agent_client_protocol_schema.json"],"fresh":true}
{"reason":"build-finished","success":true}"#;
            assert_eq!(
                schema_rustdoc_path(messages).as_deref(),
                Some(Path::new(
                    "/shared cache/aarch64-apple-darwin/doc/agent_client_protocol_schema.json"
                ))
            );
        }

        #[test]
        fn missing_rustdoc_artifact_has_no_fallback_path() {
            assert_eq!(
                schema_rustdoc_path(br#"{"reason":"build-finished","success":true}"#),
                None
            );
        }

        #[test]
        fn escape_mdx_keeps_braces_in_inline_code() {
            // MDX reads braces in prose as an expression, so they are escaped.
            assert_eq!(
                MarkdownGenerator::escape_mdx("Send {} or <T> | none"),
                "Send \\{\\} or &lt;T&gt; \\| none"
            );
            // Inline code is literal: a backslash there is shown to the reader.
            assert_eq!(
                MarkdownGenerator::escape_mdx("Supplying `{}` means {yes}. Use `{ \"a\": {} }`."),
                "Supplying `{}` means \\{yes\\}. Use `{ \"a\": {} }`."
            );
        }

        #[test]
        fn unconstrained_json_schema_renders_any_value() {
            assert_eq!(MarkdownGenerator::get_type_string(&json!({})), "\"any\"");
            assert_eq!(
                MarkdownGenerator::get_type_string(&json!({"description": "Opaque MCP result"})),
                "\"any\""
            );
            assert_eq!(
                MarkdownGenerator::get_type_string(&json!({
                    "description": "Raw input parameters sent to the tool.",
                    "x-deserialize-default-on-error": true
                })),
                "\"any\""
            );
            assert_eq!(
                MarkdownGenerator::get_type_string(&json!({"type": "object"})),
                "\"object\""
            );
        }

        #[test]
        fn document_union_includes_shared_properties() {
            let mut generator = MarkdownGenerator::new("schema.json");
            let definition = json!({
                "description": "Example union.",
                "discriminator": {
                    "propertyName": "mode"
                },
                "properties": {
                    "message": {
                        "type": "string",
                        "description": "Shared message."
                    },
                    "mode": {
                        "type": "string",
                        "description": "The discriminator."
                    }
                },
                "required": ["message", "mode"],
                "oneOf": [
                    {
                        "description": "First variant.",
                        "properties": {
                            "mode": {
                                "const": "form",
                                "type": "string"
                            }
                        },
                        "required": ["mode"],
                        "type": "object"
                    },
                    {
                        "description": "Second variant.",
                        "properties": {
                            "mode": {
                                "const": "url",
                                "type": "string"
                            }
                        },
                        "required": ["mode"],
                        "type": "object"
                    }
                ]
            });

            generator.document_type(4, "ExampleUnion", &definition);

            assert!(generator.output.contains("**Shared properties:**"));
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"message\" type={\"string\"} required>")
            );
            assert!(generator.output.contains("Shared message."));
            assert!(generator.output.contains("**Variants:**"));
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"form\" type=\"object\">")
            );
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"url\" type=\"object\">"),
            );
            let shared_section = generator.output.split("**Variants:**").next().unwrap_or("");
            assert!(
                !shared_section.contains("<ResponseField name=\"mode\""),
                "discriminator property 'mode' should not appear in shared properties"
            );
        }

        #[test]
        fn document_union_renders_both_any_of_and_one_of() {
            let mut generator = MarkdownGenerator::new("schema.json");
            let definition = json!({
                "description": "Request with scope and mode.",
                "anyOf": [
                    {
                        "description": "Session scope.",
                        "properties": {
                            "sessionId": { "type": "string" }
                        },
                        "required": ["sessionId"],
                        "title": "Session",
                        "type": "object"
                    },
                    {
                        "description": "Request scope.",
                        "properties": {
                            "requestId": { "type": "integer" }
                        },
                        "required": ["requestId"],
                        "title": "Request",
                        "type": "object"
                    }
                ],
                "discriminator": { "propertyName": "mode" },
                "oneOf": [
                    {
                        "description": "Form variant.",
                        "properties": {
                            "mode": { "const": "form", "type": "string" }
                        },
                        "required": ["mode"],
                        "type": "object"
                    },
                    {
                        "description": "URL variant.",
                        "properties": {
                            "mode": { "const": "url", "type": "string" }
                        },
                        "required": ["mode"],
                        "type": "object"
                    }
                ],
                "properties": {
                    "message": { "type": "string", "description": "A message." }
                },
                "required": ["message"],
                "type": "object"
            });

            generator.document_type(4, "TestRequest", &definition);

            // Shared properties rendered
            assert!(generator.output.contains("**Shared properties:**"));
            assert!(generator.output.contains("<ResponseField name=\"message\""));

            // anyOf scope variants use title, not "Object"
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"Session\" type=\"object\">"),
                "should use title 'Session' not 'Object'"
            );
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"Request\" type=\"object\">"),
                "should use title 'Request' not 'Object'"
            );

            // oneOf mode variants rendered under Variants
            assert!(generator.output.contains("**Variants:**"));
            assert!(generator.output.contains("<ResponseField name=\"form\""));
            assert!(generator.output.contains("<ResponseField name=\"url\""));

            // Verify ordering: Variants → Session/Request → form/url
            let variants_pos = generator.output.find("**Variants:**").unwrap();
            let session_pos = generator.output.find("\"Session\"").unwrap();
            let form_pos = generator.output.find("\"form\"").unwrap();
            assert!(variants_pos < session_pos);
            assert!(session_pos < form_pos);
        }

        #[test]
        fn document_union_preserves_nested_ref_any_of_alternatives() {
            let mut generator = MarkdownGenerator::new("schema.json");
            generator.definitions.insert(
                "FormMode".to_string(),
                json!({
                    "anyOf": [
                        {
                            "properties": {
                                "sessionId": { "type": "string" },
                                "toolCallId": { "type": "string" }
                            },
                            "required": ["sessionId"],
                            "title": "Session",
                            "type": "object"
                        },
                        {
                            "properties": {
                                "requestId": { "type": "string" }
                            },
                            "required": ["requestId"],
                            "title": "Request",
                            "type": "object"
                        }
                    ],
                    "properties": {
                        "mode": { "const": "form", "type": "string" },
                        "requestedSchema": { "type": "object" }
                    },
                    "required": ["mode", "requestedSchema"],
                    "type": "object"
                }),
            );
            let definition = json!({
                "oneOf": [
                    { "$ref": "#/$defs/FormMode" },
                    {
                        "properties": {
                            "mode": { "const": "other", "type": "string" }
                        },
                        "required": ["mode"],
                        "type": "object"
                    }
                ]
            });

            generator.document_type(4, "CreateElicitationRequest", &definition);

            assert_scope_alternatives(&generator.output, "anyOf");
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"mode\" type={\"string\"} required>")
            );
            assert!(
                generator.output.contains(
                    "<ResponseField name=\"requestedSchema\" type={\"object\"} required>"
                )
            );
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"sessionId\" type={\"string\"} required>")
            );
            let tool_call_line = generator
                .output
                .lines()
                .find(|line| line.contains("<ResponseField name=\"toolCallId\""))
                .expect("toolCallId should be rendered");
            assert!(
                !tool_call_line.contains("required"),
                "toolCallId should remain optional"
            );
            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"requestId\" type={\"string\"} required>")
            );
        }

        #[test]
        fn document_union_preserves_nested_all_of_one_of_alternatives() {
            let mut generator = MarkdownGenerator::new("schema.json");
            generator.definitions.insert(
                "UrlMode".to_string(),
                json!({
                    "oneOf": [
                        {
                            "properties": {
                                "sessionId": { "type": "string" }
                            },
                            "required": ["sessionId"],
                            "title": "Session",
                            "type": "object"
                        },
                        {
                            "properties": {
                                "requestId": { "type": "string" }
                            },
                            "required": ["requestId"],
                            "title": "Request",
                            "type": "object"
                        }
                    ],
                    "properties": {
                        "mode": { "const": "url", "type": "string" },
                        "url": { "type": "string" }
                    },
                    "required": ["mode", "url"],
                    "type": "object"
                }),
            );
            let definition = json!({
                "oneOf": [
                    {
                        "allOf": [
                            { "$ref": "#/$defs/UrlMode" },
                            {
                                "properties": {
                                    "elicitationId": { "type": "string" }
                                },
                                "required": ["elicitationId"]
                            }
                        ],
                        "title": "URL"
                    },
                    {
                        "properties": {
                            "mode": { "const": "other", "type": "string" }
                        },
                        "required": ["mode"],
                        "type": "object"
                    }
                ]
            });

            generator.document_type(4, "CreateElicitationRequest", &definition);

            assert_scope_alternatives(&generator.output, "oneOf");
            for field in ["mode", "url", "elicitationId", "sessionId", "requestId"] {
                assert!(
                    generator.output.contains(&format!(
                        "<ResponseField name=\"{field}\" type={{\"string\"}} required>"
                    )),
                    "{field} should be rendered with its own required flag"
                );
            }
        }

        fn assert_scope_alternatives(output: &str, keyword: &str) {
            let (shared, alternatives) = output
                .split_once(&format!("**Alternatives (`{keyword}`):**"))
                .expect("scope alternatives should be rendered");
            for field in ["sessionId", "requestId"] {
                assert!(!shared.contains(field), "{field} is not a shared field");
                assert_eq!(
                    output.matches(&format!("name=\"{field}\"")).count(),
                    1,
                    "{field} should be rendered once per mode:\n{output}"
                );
            }

            let (_, session) = alternatives
                .split_once("<ResponseField name=\"Session\"")
                .expect("session scope should be rendered");
            let (session, request) = session
                .split_once("<ResponseField name=\"Request\"")
                .expect("request scope should be rendered");
            assert!(session.contains("name=\"sessionId\""));
            assert!(!session.contains("name=\"requestId\""));
            assert!(request.contains("name=\"requestId\""));
            assert!(!request.contains("name=\"sessionId\""));
        }

        #[test]
        fn document_union_preserves_inline_and_composed_alternatives() {
            let scope = json!({
                "anyOf": [
                    {
                        "title": "Session",
                        "type": "object",
                        "properties": { "sessionId": { "type": "string" } },
                        "required": ["sessionId"]
                    },
                    {
                        "title": "Request",
                        "type": "object",
                        "properties": { "requestId": { "type": "string" } },
                        "required": ["requestId"]
                    }
                ]
            });

            for variant in [
                scope.clone(),
                json!({ "allOf": [{ "type": "object" }, scope] }),
                json!({
                    "allOf": [
                        { "$ref": "#/$defs/ScopeAlias" },
                        { "oneOf": [{ "type": "string" }, { "type": "null" }] }
                    ]
                }),
            ] {
                let mut generator = MarkdownGenerator::new("schema.json");
                generator
                    .definitions
                    .insert("Scope".to_string(), scope.clone());
                generator.definitions.insert(
                    "WrappedScope".to_string(),
                    json!({ "allOf": [{ "$ref": "#/$defs/Scope" }] }),
                );
                generator.definitions.insert(
                    "ScopeAlias".to_string(),
                    json!({ "$ref": "#/$defs/WrappedScope" }),
                );

                generator.document_variant_table_row(&variant);

                assert_scope_alternatives(&generator.output, "anyOf");
                assert_eq!(
                    generator
                        .output
                        .matches("**Alternatives (`anyOf`):**")
                        .count(),
                    1
                );
                if variant.pointer("/allOf/1/oneOf").is_some() {
                    assert_eq!(
                        generator
                            .output
                            .matches("**Alternatives (`oneOf`):**")
                            .count(),
                        1,
                        "independent conjunctive groups should remain separate"
                    );
                }
            }
        }

        #[test]
        fn document_union_links_recursive_alternatives() {
            for target in ["Recursive", "Indirect"] {
                let mut generator = MarkdownGenerator::new("schema.json");
                generator.definitions.insert(
                    "Recursive".to_string(),
                    json!({
                        "anyOf": [
                            { "type": "string" },
                            { "$ref": format!("#/$defs/{target}") }
                        ]
                    }),
                );
                generator.definitions.insert(
                    "Indirect".to_string(),
                    json!({ "oneOf": [{ "$ref": "#/$defs/Recursive" }] }),
                );

                generator.document_variant_table_row(&json!({ "$ref": "#/$defs/Recursive" }));

                assert_eq!(
                    generator
                        .output
                        .matches("**Alternatives (`anyOf`):**")
                        .count(),
                    1,
                    "a recursive definition should not be expanded again"
                );
                assert!(
                    generator
                        .output
                        .contains("See [Recursive](#recursive) for recursive alternatives.")
                );
            }
        }

        #[test]
        fn document_elicitation_request_includes_each_mode_scope() {
            let schema = crate::root_schema_value();
            let mut generator = MarkdownGenerator::new("schema.json");
            generator.definitions = schema["$defs"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(name, definition)| (name.clone(), definition.clone()))
                .collect();

            generator.document_type(
                4,
                "CreateElicitationRequest",
                &schema["$defs"]["CreateElicitationRequest"],
            );

            let (_, form) = generator
                .output
                .split_once("<ResponseField name=\"form\"")
                .unwrap();
            let (form, url) = form
                .split_once("<ResponseField name=\"url\" type=\"object\">")
                .unwrap();
            let (url, other) = url
                .split_once("<ResponseField name=\"other\" type=\"object\">")
                .unwrap();
            // v2 requires exactly one scope; v1 still accepts either.
            let keyword = if cfg!(feature = "unstable_protocol_v2") {
                "oneOf"
            } else {
                "anyOf"
            };
            for mode in [form, url, other] {
                assert_scope_alternatives(mode, keyword);
                assert_eq!(mode.matches("name=\"toolCallId\"").count(), 1);
            }
        }

        #[test]
        fn document_union_renders_enum_variant_values() {
            let mut generator = MarkdownGenerator::new("schema.json");
            let definition = json!({
                "description": "The sender or recipient.",
                "anyOf": [
                    {
                        "enum": ["assistant", "user"],
                        "type": "string"
                    },
                    {
                        "description": "Custom or future role.",
                        "title": "other",
                        "type": "string"
                    }
                ]
            });

            generator.document_type(4, "Role", &definition);

            assert!(
                generator
                    .output
                    .contains("<ResponseField name=\"assistant | user\" type=\"enum\">")
            );
            assert!(
                generator
                    .output
                    .contains("**Values:** `\"assistant\"`, `\"user\"`")
            );
            assert!(!generator.output.contains("<ResponseField name=\"string\""));
        }

        #[test]
        fn generated_mdx_binds_the_union_label_only_when_used() {
            let union = json!({"anyOf": [{"type": "object"}, {"type": "array"}, {"type": "null"}]});
            for (field, uses_union) in [(union, true), (json!({"type": "string"}), false)] {
                let mut generator = MarkdownGenerator::new("schema.json");
                let binding_offset = generator.write_header();
                let definition = json!({
                    "type": "object",
                    "properties": {"first": field, "second": field},
                });
                generator.document_type(4, "Payload", &definition);
                let mdx = generator.finish_document(binding_offset);
                let binding = "export const union = \"union\";";
                if uses_union {
                    assert_eq!(mdx.matches(binding).count(), 1);
                    assert_eq!(mdx.matches("type={union}").count(), 2);
                    assert!(mdx.find(binding).unwrap() < mdx.find("type={union}").unwrap());
                } else {
                    assert!(!mdx.contains(binding));
                    assert!(!mdx.contains("type={union}"));
                }
            }
        }

        #[test]
        fn document_field_renders_string_and_content_annotations() {
            let mut generator = MarkdownGenerator::new("schema.json");
            let definition = json!({
                "properties": {
                    "count": {
                        "format": "future-number-format",
                        "type": "number"
                    },
                    "payload": {
                        "contentEncoding": "base64",
                        "format": "uri",
                        "type": ["string", "null"]
                    }
                },
                "type": "object"
            });

            generator.document_type(4, "AnnotatedPayload", &definition);

            assert!(generator.output.contains("| Format | `uri` |"));
            assert!(generator.output.contains("| Content encoding | `base64` |"));
            assert!(!generator.output.contains("future-number-format"));
        }

        #[test]
        fn document_simple_type_renders_content_annotations() {
            let mut generator = MarkdownGenerator::new("schema.json");
            let definition = json!({
                "contentEncoding": "base64",
                "contentMediaType": "application/octet-stream",
                "type": "string"
            });

            generator.document_type(4, "EncodedBytes", &definition);

            assert!(generator.output.contains("| Content encoding | `base64` |"));
            assert!(
                generator
                    .output
                    .contains("| Content media type | `application/octet-stream` |")
            );
        }
    }
}
