# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.39.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.39.1...schema-v1.39.2) - 2026-12-26

### Other

- *(unstable)* clarify cursor validation for forks and rewinds ([#3190](https://github.com/agentclientprotocol/agent-client-protocol/pull/3190))
- allow repeated auth and quota snapshots ([#3181](https://github.com/agentclientprotocol/agent-client-protocol/pull/3181))

## [1.39.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.39.0...schema-v1.39.1) - 2026-12-22

### Other

- clarify how tool calls reference unavailable sessions during replay ([#3175](https://github.com/agentclientprotocol/agent-client-protocol/pull/3175))
- clarify which snapshot to use for auth and quota updates ([#3174](https://github.com/agentclientprotocol/agent-client-protocol/pull/3174))
- clarify how session/fork works without a cursor ([#3173](https://github.com/agentclientprotocol/agent-client-protocol/pull/3173))
- clarify session/set_title errors for missing sessions ([#3171](https://github.com/agentclientprotocol/agent-client-protocol/pull/3171))
- clarify history and cursor rules for session/fork ([#3168](https://github.com/agentclientprotocol/agent-client-protocol/pull/3168))
- clarify querying options and forking inactive sessions ([#3166](https://github.com/agentclientprotocol/agent-client-protocol/pull/3166))
- clarify renaming inactive sessions ([#3165](https://github.com/agentclientprotocol/agent-client-protocol/pull/3165))

## [1.39.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.38.0...schema-v1.39.0) - 2026-12-16

### Added

- *(schema)* stabilize session options ([#3133](https://github.com/agentclientprotocol/agent-client-protocol/pull/3133))
- *(unstable)* add token_usage updates and cumulativeUsage ([#3129](https://github.com/agentclientprotocol/agent-client-protocol/pull/3129))

### Fixed

- *(unstable)* make session rewind v2-only ([#3138](https://github.com/agentclientprotocol/agent-client-protocol/pull/3138))

### Other

- update the Java library page and README entry ([#3136](https://github.com/agentclientprotocol/agent-client-protocol/pull/3136))
- *(unstable)* describe the v1 Quota exceeded error data by its fields ([#3117](https://github.com/agentclientprotocol/agent-client-protocol/pull/3117))

## [1.38.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.37.0...schema-v1.38.0) - 2026-12-11

### Added

- *(unstable)* add session/rewind and the session_rewound update ([#3112](https://github.com/agentclientprotocol/agent-client-protocol/pull/3112))
- *(unstable)* add url to quota pools ([#3108](https://github.com/agentclientprotocol/agent-client-protocol/pull/3108))

### Other

- *(unstable)* align session options docs before stabilization ([#3111](https://github.com/agentclientprotocol/agent-client-protocol/pull/3111))
- *(v1)* name -32800 Request cancelled in cancellation docs ([#3105](https://github.com/agentclientprotocol/agent-client-protocol/pull/3105))
- *(unstable)* describe session/fork on its own draft page ([#3100](https://github.com/agentclientprotocol/agent-client-protocol/pull/3100))

## [1.37.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.36.1...schema-v1.37.0) - 2026-12-09

### Added

- *(unstable)* use ACP error codes for MCP-over-ACP binding failures ([#3093](https://github.com/agentclientprotocol/agent-client-protocol/pull/3093))
- *(schema)* stabilize session titles ([#3090](https://github.com/agentclientprotocol/agent-client-protocol/pull/3090))

### Other

- *(unstable)* fix session options capability path and RFD anchor ([#3085](https://github.com/agentclientprotocol/agent-client-protocol/pull/3085))
- *(unstable)* recommend a cursor on session/fork ([#3084](https://github.com/agentclientprotocol/agent-client-protocol/pull/3084))
- *(unstable)* clarify optional arrays for session options ([#3080](https://github.com/agentclientprotocol/agent-client-protocol/pull/3080))

## [1.36.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.36.0...schema-v1.36.1) - 2026-12-07

### Other

- *(v1)* use wire names and existing anchors in Rust capability docs ([#3043](https://github.com/agentclientprotocol/agent-client-protocol/pull/3043))

## [1.36.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.35.0...schema-v1.36.0) - 2026-12-07

### Added

- *(schema)* stabilize authentication status ([#3071](https://github.com/agentclientprotocol/agent-client-protocol/pull/3071))
- *(unstable)* add quota/status method and quota/status_update notification ([#3069](https://github.com/agentclientprotocol/agent-client-protocol/pull/3069))
- *(schema)* stabilize speed config option category ([#2997](https://github.com/agentclientprotocol/agent-client-protocol/pull/2997))

### Other

- *(libraries)* update Rust SDK role builders and example links ([#3056](https://github.com/agentclientprotocol/agent-client-protocol/pull/3056))
- *(v1)* require the cancelled stop reason in Rust cancellation docs ([#3042](https://github.com/agentclientprotocol/agent-client-protocol/pull/3042))

## [1.35.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.34.1...schema-v1.35.0) - 2026-11-23

### Added

- *(unstable)* attribute mcp/message requests to a session and tool call ([#2988](https://github.com/agentclientprotocol/agent-client-protocol/pull/2988))

### Fixed

- *(schema)* reject string payloads for v1 boolean config setters ([#2981](https://github.com/agentclientprotocol/agent-client-protocol/pull/2981))

## [1.34.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.34.0...schema-v1.34.1) - 2026-11-21

### Other

- *(schema)* reorder the protocol pages and rename Cancellation ([#2964](https://github.com/agentclientprotocol/agent-client-protocol/pull/2964))

## [1.34.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.33.0...schema-v1.34.0) - 2026-11-20

### Added

- *(schema)* stabilize subagent sessions ([#2939](https://github.com/agentclientprotocol/agent-client-protocol/pull/2939))
- *(schema)* stabilize plan operations ([#2898](https://github.com/agentclientprotocol/agent-client-protocol/pull/2898))

### Other

- *(schema)* remove the remaining text on malformed-value handling ([#2946](https://github.com/agentclientprotocol/agent-client-protocol/pull/2946))
- write requirement keywords in capitals where a rule is meant ([#2901](https://github.com/agentclientprotocol/agent-client-protocol/pull/2901))
- *(unstable)* describe parent work after the prompt response for subagents ([#2896](https://github.com/agentclientprotocol/agent-client-protocol/pull/2896))
- *(unstable)* remove malformed-value handling from the spec text ([#2891](https://github.com/agentclientprotocol/agent-client-protocol/pull/2891))

## [1.33.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.32.0...schema-v1.33.0) - 2026-11-18

### Added

- *(unstable)* add session cursors and cursorId on session/fork ([#2843](https://github.com/agentclientprotocol/agent-client-protocol/pull/2843))

### Other

- *(unstable)* add subagents pages for v2 and the v1 draft ([#2849](https://github.com/agentclientprotocol/agent-client-protocol/pull/2849))

## [1.32.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.31.0...schema-v1.32.0) - 2026-11-14

### Added

- *(unstable)* add prompt suggestions session update and client capability ([#2821](https://github.com/agentclientprotocol/agent-client-protocol/pull/2821))
- *(unstable)* replace file plan type with path on markdown plans ([#2815](https://github.com/agentclientprotocol/agent-client-protocol/pull/2815))
- *(unstable)* add speed session config option category ([#2809](https://github.com/agentclientprotocol/agent-client-protocol/pull/2809))
- *(unstable)* accept initial config options on session/fork and clarify notifications ([#2794](https://github.com/agentclientprotocol/agent-client-protocol/pull/2794))

### Other

- *(rust)* fix clippy map_unwrap_or lint in schema generator ([#2806](https://github.com/agentclientprotocol/agent-client-protocol/pull/2806))
- *(unstable)* clarify subagent message views, unknown state, and session references ([#2801](https://github.com/agentclientprotocol/agent-client-protocol/pull/2801))

## [1.31.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.30.0...schema-v1.31.0) - 2026-11-10

### Added

- *(unstable)* add description to AuthAccount ([#2793](https://github.com/agentclientprotocol/agent-client-protocol/pull/2793))
- *(unstable)* add session/options and initial config option values ([#2792](https://github.com/agentclientprotocol/agent-client-protocol/pull/2792))
- *(unstable)* add session tool call content and clarify one-shot subagents ([#2787](https://github.com/agentclientprotocol/agent-client-protocol/pull/2787))

## [1.30.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.29.1...schema-v1.30.0) - 2026-11-09

### Added

- *(schema)* stabilize client system prompt ([#2765](https://github.com/agentclientprotocol/agent-client-protocol/pull/2765))

## [1.29.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.29.0...schema-v1.29.1) - 2026-11-02

### Other

- reconcile v1.15 spec text, unstable RFDs and the proxy-chains RFD ([#2743](https://github.com/agentclientprotocol/agent-client-protocol/pull/2743))

## [1.29.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.28.0...schema-v1.29.0) - 2026-10-31

### Added

- *(unstable)* add session/archive and session/unarchive methods ([#2736](https://github.com/agentclientprotocol/agent-client-protocol/pull/2736))
- *(unstable)* add proxy/initialize and proxy/successor ([#2737](https://github.com/agentclientprotocol/agent-client-protocol/pull/2737))
- *(unstable)* add session/status method ([#2735](https://github.com/agentclientprotocol/agent-client-protocol/pull/2735))
- *(unstable)* add auth/status method and auth/status_update notification ([#2732](https://github.com/agentclientprotocol/agent-client-protocol/pull/2732))
- *(unstable)* add session/set_title method ([#2734](https://github.com/agentclientprotocol/agent-client-protocol/pull/2734))

### Other

- *(rfd)* move client system prompt to preview ([#2739](https://github.com/agentclientprotocol/agent-client-protocol/pull/2739))
- *(schema)* plain-language pass over spec pages and schema descriptions ([#2730](https://github.com/agentclientprotocol/agent-client-protocol/pull/2730))

## [1.28.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.27.0...schema-v1.28.0) - 2026-10-30

### Added

- *(unstable)* report subagent working directories ([#2593](https://github.com/agentclientprotocol/agent-client-protocol/pull/2593))

### Fixed

- *(schema)* allow non-ISO currency units such as credits ([#2621](https://github.com/agentclientprotocol/agent-client-protocol/pull/2621))

## [1.27.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.26.0...schema-v1.27.0) - 2026-10-27

### Added

- *(unstable)* link session message views and keep identity off chunks ([#2465](https://github.com/agentclientprotocol/agent-client-protocol/pull/2465))

### Fixed

- *(unstable)* null clears session_message participant IDs and message references ([#2555](https://github.com/agentclientprotocol/agent-client-protocol/pull/2555))
- *(unstable-v2)* make ToolCallLocation.line 1-based ([#2546](https://github.com/agentclientprotocol/agent-client-protocol/pull/2546))

### Other

- *(schema)* mark DefaultOnNull lists with an x-deserialize hint ([#2569](https://github.com/agentclientprotocol/agent-client-protocol/pull/2569))
- *(schema)* note that titled multi-select items omit type, as in MCP ([#2538](https://github.com/agentclientprotocol/agent-client-protocol/pull/2538))
- *(schema)* ExtNotification can be sent by either side ([#2534](https://github.com/agentclientprotocol/agent-client-protocol/pull/2534))
- *(schema)* include -32800's range in the reserved error codes ([#2531](https://github.com/agentclientprotocol/agent-client-protocol/pull/2531))
- *(schema)* write versioned doc links in source and drop the generator's link rewriting ([#2525](https://github.com/agentclientprotocol/agent-client-protocol/pull/2525))
- *(schema)* use wire names instead of Rust identifiers in schema descriptions ([#2520](https://github.com/agentclientprotocol/agent-client-protocol/pull/2520))
- *(schema)* write the error pages for v1 and v2 ([#2504](https://github.com/agentclientprotocol/agent-client-protocol/pull/2504))
- *(deps)* bump the minor group with 9 updates ([#2437](https://github.com/agentclientprotocol/agent-client-protocol/pull/2437))

## [1.26.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.25.0...schema-v1.26.0) - 2026-10-16

### Added

- *(unstable)* add client system prompt schema ([#2361](https://github.com/agentclientprotocol/agent-client-protocol/pull/2361))

### Fixed

- *(unstable)* remove next edit suggestions ([#2266](https://github.com/agentclientprotocol/agent-client-protocol/pull/2266))

### Other

- *(unstable)* clarify that a forked session is active ([#2359](https://github.com/agentclientprotocol/agent-client-protocol/pull/2359))

## [1.25.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.24.1...schema-v1.25.0) - 2026-10-09

### Added

- *(schema)* stabilize session notices ([#2336](https://github.com/agentclientprotocol/agent-client-protocol/pull/2336))
- *(schema)* stabilize session compaction ([#2334](https://github.com/agentclientprotocol/agent-client-protocol/pull/2334))
- *(unstable)* report failures after prompt insertion with an error stop reason ([#2281](https://github.com/agentclientprotocol/agent-client-protocol/pull/2281))

### Fixed

- *(schema)* reject malformed values receivers act on ([#2333](https://github.com/agentclientprotocol/agent-client-protocol/pull/2333))

## [1.24.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.24.0...schema-v1.24.1) - 2026-09-30

### Fixed

- *(unstable)* allow MCP response extensions ([#2265](https://github.com/agentclientprotocol/agent-client-protocol/pull/2265))

## [1.24.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.23.0...schema-v1.24.0) - 2026-09-30

### Added

- *(unstable)* Initial RFD and schema for subagents ([#1992](https://github.com/agentclientprotocol/agent-client-protocol/pull/1992))
- *(unstable)* make MCP-over-ACP request-scoped ([#2223](https://github.com/agentclientprotocol/agent-client-protocol/pull/2223))

## [1.23.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.22.0...schema-v1.23.0) - 2026-09-18

### Added

- *(unstable)* add v1 session notice capability ([#2171](https://github.com/agentclientprotocol/agent-client-protocol/pull/2171))

## [1.22.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.21.0...schema-v1.22.0) - 2026-09-17

### Added

- *(schema)* stabilize tool call name ([#2166](https://github.com/agentclientprotocol/agent-client-protocol/pull/2166))
- *(unstable)* add session notices schema ([#2004](https://github.com/agentclientprotocol/agent-client-protocol/pull/2004))

## [1.21.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.20.0...schema-v1.21.0) - 2026-08-20

### Added

- *(unstable)* add session compaction updates ([#2002](https://github.com/agentclientprotocol/agent-client-protocol/pull/2002))
- *(schema)* stabilize terminal authentication ([#2000](https://github.com/agentclientprotocol/agent-client-protocol/pull/2000))
- *(schema)* stabilize elicitation ([#1779](https://github.com/agentclientprotocol/agent-client-protocol/pull/1779))

### Other

- *(rfd)* Move terminal auth to preview ([#1796](https://github.com/agentclientprotocol/agent-client-protocol/pull/1796))

## [1.20.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.19.1...schema-v1.20.0) - 2026-07-21

### Added

- *(unstable)* add tool call name ([#1752](https://github.com/agentclientprotocol/agent-client-protocol/pull/1752))

## [1.19.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.19.0...schema-v1.19.1) - 2026-07-20

### Fixed

- *(schema)* remove enum discriminators from invalid schemas ([#1612](https://github.com/agentclientprotocol/agent-client-protocol/pull/1612))

## [1.19.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.18.0...schema-v1.19.0) - 2026-07-06

### Added

- *(unstable)* Add descriptions to elicitation enum options ([#1397](https://github.com/agentclientprotocol/agent-client-protocol/pull/1397))

## [1.18.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.17.0...schema-v1.18.0) - 2026-07-06

### Added

- *(schema)* Stabilize boolean session config options ([#1604](https://github.com/agentclientprotocol/agent-client-protocol/pull/1604))
- *(unstable-v2)* Unify the ID naming conventions across the schema ([#1567](https://github.com/agentclientprotocol/agent-client-protocol/pull/1567))

### Fixed

- *(schema)* Reject malformed protocol fields ([#1583](https://github.com/agentclientprotocol/agent-client-protocol/pull/1583))
- *(unstable)* remove URL elicitation error ([#1574](https://github.com/agentclientprotocol/agent-client-protocol/pull/1574))
- *(unstable-v2)* Continue to make more enums future compatible ([#1571](https://github.com/agentclientprotocol/agent-client-protocol/pull/1571))

### Other

- *(schema)* Clean up generated documentation and make wording more consistent ([#1568](https://github.com/agentclientprotocol/agent-client-protocol/pull/1568))

## [1.17.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.16.0...schema-v1.17.0) - 2026-06-29

### Added

- *(schema)* Stabilize request cancellation ([#1549](https://github.com/agentclientprotocol/agent-client-protocol/pull/1549))

### Fixed

- Deserialization leniency part 2 ([#1526](https://github.com/agentclientprotocol/agent-client-protocol/pull/1526))
- *(unstable-v2)* make mcpServers optional in new sessions ([#1523](https://github.com/agentclientprotocol/agent-client-protocol/pull/1523))

### Other

- *(unstable-v2)* Clean up client schema types ([#1540](https://github.com/agentclientprotocol/agent-client-protocol/pull/1540))
- *(schema)* correct Implementation description ([#1518](https://github.com/agentclientprotocol/agent-client-protocol/pull/1518))

## [1.16.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.15.0...schema-v1.16.0) - 2026-06-24

### Added

- *(schema)* Stabilize model_config option category ([#1502](https://github.com/agentclientprotocol/agent-client-protocol/pull/1502))

## [1.15.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.14.0...schema-v1.15.0) - 2026-06-24

### Added

- *(unstable)* Add boolean config option capabilities ([#1490](https://github.com/agentclientprotocol/agent-client-protocol/pull/1490))

## [1.14.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v1.13.7...schema-v1.14.0) - 2026-06-18

### Added

- Add unstable model config category ([#1455](https://github.com/agentclientprotocol/agent-client-protocol/pull/1455))

### Other

- Clean up missing documentation on various schemas and builder ([#1454](https://github.com/agentclientprotocol/agent-client-protocol/pull/1454))
- various cleanups ([#1453](https://github.com/agentclientprotocol/agent-client-protocol/pull/1453))
- Clarify schema release versioning docs ([#1443](https://github.com/agentclientprotocol/agent-client-protocol/pull/1443))

## [1.13.7](https://github.com/agentclientprotocol/agent-client-protocol/releases/tag/schema-v1.13.7) - 2026-06-16

### Fixed

- *(schema)* Add missing _meta fields to protocol schemas ([#1440](https://github.com/agentclientprotocol/agent-client-protocol/pull/1440))
- *(rust)* Preserve JSON object key order ([#1393](https://github.com/agentclientprotocol/agent-client-protocol/pull/1393))

### Other

- Fix versioning for new schema git releases ([#1382](https://github.com/agentclientprotocol/agent-client-protocol/pull/1382))
- Setup separate publishes for JSON Schemas ([#1377](https://github.com/agentclientprotocol/agent-client-protocol/pull/1377))
