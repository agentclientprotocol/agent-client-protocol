# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.0-beta.10](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.9...schema-v2.0.0-beta.10) - 2026-12-26

### Fixed

- *(unstable-v2)* limit numeric request IDs to safe integers ([#3192](https://github.com/agentclientprotocol/agent-client-protocol/pull/3192))
- *(unstable-v2)* require name and currentValue on unknown types ([#3184](https://github.com/agentclientprotocol/agent-client-protocol/pull/3184))

### Other

- *(unstable-v2)* settle the open questions on session rewind ([#3202](https://github.com/agentclientprotocol/agent-client-protocol/pull/3202))
- *(unstable-v2)* clarify message IDs for prompt retries ([#3198](https://github.com/agentclientprotocol/agent-client-protocol/pull/3198))
- *(unstable)* clarify cursor validation for forks and rewinds ([#3190](https://github.com/agentclientprotocol/agent-client-protocol/pull/3190))
- *(unstable-v2)* clarify replay and recovery after a failed resume ([#3188](https://github.com/agentclientprotocol/agent-client-protocol/pull/3188))
- fix small v2 wording gaps ([#3187](https://github.com/agentclientprotocol/agent-client-protocol/pull/3187))
- allow repeated auth and quota snapshots ([#3181](https://github.com/agentclientprotocol/agent-client-protocol/pull/3181))
- define what happens when resuming an active session fails ([#3182](https://github.com/agentclientprotocol/agent-client-protocol/pull/3182))

## [2.0.0-beta.9](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.8...schema-v2.0.0-beta.9) - 2026-12-22

### Other

- clarify v2 request validation and error responses ([#3176](https://github.com/agentclientprotocol/agent-client-protocol/pull/3176))
- clarify how tool calls reference unavailable sessions during replay ([#3175](https://github.com/agentclientprotocol/agent-client-protocol/pull/3175))
- clarify which snapshot to use for auth and quota updates ([#3174](https://github.com/agentclientprotocol/agent-client-protocol/pull/3174))
- clarify how session/fork works without a cursor ([#3173](https://github.com/agentclientprotocol/agent-client-protocol/pull/3173))
- clarify when to remove items from the background list ([#3172](https://github.com/agentclientprotocol/agent-client-protocol/pull/3172))
- clarify session/set_title errors for missing sessions ([#3171](https://github.com/agentclientprotocol/agent-client-protocol/pull/3171))
- clarify history and cursor rules for session/fork ([#3168](https://github.com/agentclientprotocol/agent-client-protocol/pull/3168))
- clarify querying options and forking inactive sessions ([#3166](https://github.com/agentclientprotocol/agent-client-protocol/pull/3166))
- clarify renaming inactive sessions ([#3165](https://github.com/agentclientprotocol/agent-client-protocol/pull/3165))
- clarify config changes during foreground work in ACP v2 ([#3164](https://github.com/agentclientprotocol/agent-client-protocol/pull/3164))
- clarify replay ordering and live updates in ACP v2 ([#3155](https://github.com/agentclientprotocol/agent-client-protocol/pull/3155))
- clarify validation of initial session config options in v2 ([#3152](https://github.com/agentclientprotocol/agent-client-protocol/pull/3152))

## [2.0.0-beta.8](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.7...schema-v2.0.0-beta.8) - 2026-12-16

### Added

- *(schema)* stabilize session options ([#3133](https://github.com/agentclientprotocol/agent-client-protocol/pull/3133))
- *(unstable)* add token_usage updates and cumulativeUsage ([#3129](https://github.com/agentclientprotocol/agent-client-protocol/pull/3129))

### Fixed

- *(unstable)* make session rewind v2-only ([#3138](https://github.com/agentclientprotocol/agent-client-protocol/pull/3138))

### Other

- update the Java library page and README entry ([#3136](https://github.com/agentclientprotocol/agent-client-protocol/pull/3136))

## [2.0.0-beta.7](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.6...schema-v2.0.0-beta.7) - 2026-12-11

### Added

- *(unstable)* add session/rewind and the session_rewound update ([#3112](https://github.com/agentclientprotocol/agent-client-protocol/pull/3112))
- *(unstable)* add url to quota pools ([#3108](https://github.com/agentclientprotocol/agent-client-protocol/pull/3108))

### Other

- *(unstable)* describe session/fork on its own draft page ([#3100](https://github.com/agentclientprotocol/agent-client-protocol/pull/3100))

## [2.0.0-beta.6](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.5...schema-v2.0.0-beta.6) - 2026-12-09

### Added

- *(unstable)* use ACP error codes for MCP-over-ACP binding failures ([#3093](https://github.com/agentclientprotocol/agent-client-protocol/pull/3093))
- *(schema)* stabilize session titles ([#3090](https://github.com/agentclientprotocol/agent-client-protocol/pull/3090))

### Fixed

- *(unstable-v2)* make usage_update used and size patch fields ([#3091](https://github.com/agentclientprotocol/agent-client-protocol/pull/3091))

### Other

- *(unstable)* recommend a cursor on session/fork ([#3084](https://github.com/agentclientprotocol/agent-client-protocol/pull/3084))
- *(unstable)* clarify optional arrays for session options ([#3080](https://github.com/agentclientprotocol/agent-client-protocol/pull/3080))

## [2.0.0-beta.5](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.4...schema-v2.0.0-beta.5) - 2026-12-07

### Added

- *(schema)* stabilize authentication status ([#3071](https://github.com/agentclientprotocol/agent-client-protocol/pull/3071))
- *(unstable)* add quota/status method and quota/status_update notification ([#3069](https://github.com/agentclientprotocol/agent-client-protocol/pull/3069))
- *(schema)* stabilize speed config option category ([#2997](https://github.com/agentclientprotocol/agent-client-protocol/pull/2997))

## [2.0.0-beta.4](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.3...schema-v2.0.0-beta.4) - 2026-11-23

### Added

- *(unstable)* attribute mcp/message requests to a session and tool call ([#2988](https://github.com/agentclientprotocol/agent-client-protocol/pull/2988))

### Other

- *(unstable-v2)* clarify plain text and Markdown rendering ([#2978](https://github.com/agentclientprotocol/agent-client-protocol/pull/2978))

## [2.0.0-beta.3](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.2...schema-v2.0.0-beta.3) - 2026-11-21

### Other

- *(unstable-v2)* say which description fields may contain Markdown ([#2974](https://github.com/agentclientprotocol/agent-client-protocol/pull/2974))

## [2.0.0-beta.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-beta.1...schema-v2.0.0-beta.2) - 2026-11-21

### Other

- *(schema)* reorder the protocol pages and rename Cancellation ([#2964](https://github.com/agentclientprotocol/agent-client-protocol/pull/2964))

## [2.0.0-beta.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.17...schema-v2.0.0-beta.1) - 2026-11-20

### Added

- *(unstable-v2)* validate wire envelopes by method and direction ([#2932](https://github.com/agentclientprotocol/agent-client-protocol/pull/2932))
- *(schema)* stabilize plan operations ([#2898](https://github.com/agentclientprotocol/agent-client-protocol/pull/2898))
- *(unstable-v2)* make status a patch field on compaction_update ([#2922](https://github.com/agentclientprotocol/agent-client-protocol/pull/2922))

### Fixed

- *(unstable-v2)* enforce elicitation scope and item discriminators ([#2931](https://github.com/agentclientprotocol/agent-client-protocol/pull/2931))
- *(unstable-v2)* make usage_update _meta a metadata patch ([#2933](https://github.com/agentclientprotocol/agent-client-protocol/pull/2933))
- *(unstable-v2)* enforce two schema limits in the Rust types ([#2921](https://github.com/agentclientprotocol/agent-client-protocol/pull/2921))
- *(unstable-v2)* require at least one block in systemPrompt content in the schema ([#2912](https://github.com/agentclientprotocol/agent-client-protocol/pull/2912))

### Other

- move ACP v2 to Preview ([#2961](https://github.com/agentclientprotocol/agent-client-protocol/pull/2961))
- *(unstable-v2)* capitalize Agent and Client in the schema descriptions ([#2960](https://github.com/agentclientprotocol/agent-client-protocol/pull/2960))
- *(unstable-v2)* sweep the pages and descriptions for consistency ([#2959](https://github.com/agentclientprotocol/agent-client-protocol/pull/2959))
- *(unstable-v2)* fix nine small gaps and stale sentences ([#2958](https://github.com/agentclientprotocol/agent-client-protocol/pull/2958))
- *(unstable-v2)* use the pages' requirement keywords in descriptions and restatements ([#2957](https://github.com/agentclientprotocol/agent-client-protocol/pull/2957))
- *(unstable-v2)* scope the config option rules for child sessions and setup responses ([#2951](https://github.com/agentclientprotocol/agent-client-protocol/pull/2951))
- *(unstable-v2)* require cancelling an abandoned elicitation in the schema description ([#2950](https://github.com/agentclientprotocol/agent-client-protocol/pull/2950))
- *(unstable-v2)* word Icon.src as MCP does ([#2948](https://github.com/agentclientprotocol/agent-client-protocol/pull/2948))
- *(schema)* remove the remaining text on malformed-value handling ([#2946](https://github.com/agentclientprotocol/agent-client-protocol/pull/2946))
- *(unstable-v2)* require the unknown state for any session ([#2945](https://github.com/agentclientprotocol/agent-client-protocol/pull/2945))
- *(unstable-v2)* let cancelled cover a child its parent cancels ([#2943](https://github.com/agentclientprotocol/agent-client-protocol/pull/2943))
- *(unstable-v2)* add x-state and x-scope hints to the schema ([#2937](https://github.com/agentclientprotocol/agent-client-protocol/pull/2937))
- *(unstable-v2)* make explicit permission rejection binding ([#2930](https://github.com/agentclientprotocol/agent-client-protocol/pull/2930))
- *(unstable-v2)* scope cancellation to the foreground work it stops ([#2929](https://github.com/agentclientprotocol/agent-client-protocol/pull/2929))
- *(unstable-v2)* clarify what replay_complete guarantees ([#2927](https://github.com/agentclientprotocol/agent-client-protocol/pull/2927))
- *(unstable-v2)* clarify prompt retries after reconnect ([#2926](https://github.com/agentclientprotocol/agent-client-protocol/pull/2926))
- *(unstable-v2)* fix the link of the first v2 changelog entry ([#2917](https://github.com/agentclientprotocol/agent-client-protocol/pull/2917))
- *(unstable-v2)* name error -32000 by its code instead of auth_required ([#2915](https://github.com/agentclientprotocol/agent-client-protocol/pull/2915))
- *(unstable-v2)* remove a Rust path from the ErrorData schema description ([#2916](https://github.com/agentclientprotocol/agent-client-protocol/pull/2916))
- *(unstable-v2)* stop the stable text referring to usage on state snapshots ([#2909](https://github.com/agentclientprotocol/agent-client-protocol/pull/2909))
- *(unstable-v2)* capitalize MAY in the protocol-level notification text ([#2904](https://github.com/agentclientprotocol/agent-client-protocol/pull/2904))
- stop naming the protocol version in spec page prose ([#2903](https://github.com/agentclientprotocol/agent-client-protocol/pull/2903))
- *(unstable-v2)* say protocol-level notifications are optional to act on ([#2893](https://github.com/agentclientprotocol/agent-client-protocol/pull/2893))
- write requirement keywords in capitals where a rule is meant ([#2901](https://github.com/agentclientprotocol/agent-client-protocol/pull/2901))
- *(unstable-v2)* qualify when a replay without replay_complete is truncated ([#2892](https://github.com/agentclientprotocol/agent-client-protocol/pull/2892))
- *(unstable)* remove malformed-value handling from the spec text ([#2891](https://github.com/agentclientprotocol/agent-client-protocol/pull/2891))
- *(unstable-v2)* align the name uniqueness rules for mcpServers and env ([#2890](https://github.com/agentclientprotocol/agent-client-protocol/pull/2890))
- *(unstable-v2)* require unique configId and groupId values ([#2889](https://github.com/agentclientprotocol/agent-client-protocol/pull/2889))
- *(unstable-v2)* say which display strings are plain text and which are Markdown ([#2887](https://github.com/agentclientprotocol/agent-client-protocol/pull/2887))
- *(unstable-v2)* say a failed permission request is not approval ([#2883](https://github.com/agentclientprotocol/agent-client-protocol/pull/2883))
- *(unstable-v2)* say which order session/list returns and that cwd stays the same ([#2882](https://github.com/agentclientprotocol/agent-client-protocol/pull/2882))
- *(unstable-v2)* require an absolute command for stdio MCP servers ([#2878](https://github.com/agentclientprotocol/agent-client-protocol/pull/2878))
- *(unstable-v2)* send a new session's non-idle state after the response ([#2871](https://github.com/agentclientprotocol/agent-client-protocol/pull/2871))

## [2.0.0-alpha.17](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.16...schema-v2.0.0-alpha.17) - 2026-11-18

### Added

- *(unstable-v2)* remove pattern from elicitation string properties ([#2864](https://github.com/agentclientprotocol/agent-client-protocol/pull/2864))
- *(unstable-v2)* add idempotencyKey to session/prompt ([#2847](https://github.com/agentclientprotocol/agent-client-protocol/pull/2847))
- *(unstable)* add session cursors and cursorId on session/fork ([#2843](https://github.com/agentclientprotocol/agent-client-protocol/pull/2843))

### Fixed

- *(unstable-v2)* require at least one change in a diff ([#2858](https://github.com/agentclientprotocol/agent-client-protocol/pull/2858))

### Other

- *(unstable-v2)* word the tool call status rules as Agent rules ([#2859](https://github.com/agentclientprotocol/agent-client-protocol/pull/2859))
- *(unstable-v2)* require Agents to cancel abandoned requests ([#2852](https://github.com/agentclientprotocol/agent-client-protocol/pull/2852))
- *(unstable)* add subagents pages for v2 and the v1 draft ([#2849](https://github.com/agentclientprotocol/agent-client-protocol/pull/2849))

## [2.0.0-alpha.16](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.15...schema-v2.0.0-alpha.16) - 2026-11-14

### Added

- *(unstable-v2)* add skill command entries and skill content blocks ([#2822](https://github.com/agentclientprotocol/agent-client-protocol/pull/2822))
- *(unstable)* add prompt suggestions session update and client capability ([#2821](https://github.com/agentclientprotocol/agent-client-protocol/pull/2821))
- *(unstable-v2)* include subagents in v2 without unstable_subagents ([#2817](https://github.com/agentclientprotocol/agent-client-protocol/pull/2817))
- *(unstable)* replace file plan type with path on markdown plans ([#2815](https://github.com/agentclientprotocol/agent-client-protocol/pull/2815))
- *(unstable-v2)* add replay_complete session update ([#2813](https://github.com/agentclientprotocol/agent-client-protocol/pull/2813))
- *(unstable)* add speed session config option category ([#2809](https://github.com/agentclientprotocol/agent-client-protocol/pull/2809))
- *(unstable)* accept initial config options on session/fork and clarify notifications ([#2794](https://github.com/agentclientprotocol/agent-client-protocol/pull/2794))

### Other

- *(unstable-v2)* ignore command types the client doesn't understand ([#2816](https://github.com/agentclientprotocol/agent-client-protocol/pull/2816))
- *(rust)* fix clippy map_unwrap_or lint in schema generator ([#2806](https://github.com/agentclientprotocol/agent-client-protocol/pull/2806))
- *(unstable)* clarify subagent message views, unknown state, and session references ([#2801](https://github.com/agentclientprotocol/agent-client-protocol/pull/2801))

## [2.0.0-alpha.15](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.14...schema-v2.0.0-alpha.15) - 2026-11-10

### Added

- *(unstable)* add description to AuthAccount ([#2793](https://github.com/agentclientprotocol/agent-client-protocol/pull/2793))
- *(unstable)* add session/options and initial config option values ([#2792](https://github.com/agentclientprotocol/agent-client-protocol/pull/2792))
- *(unstable)* add session tool call content and clarify one-shot subagents ([#2787](https://github.com/agentclientprotocol/agent-client-protocol/pull/2787))

### Other

- *(unstable-v2)* clarify session/cancel only cancels foreground work ([#2776](https://github.com/agentclientprotocol/agent-client-protocol/pull/2776))

## [2.0.0-alpha.14](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.13...schema-v2.0.0-alpha.14) - 2026-11-09

### Added

- *(schema)* stabilize client system prompt ([#2765](https://github.com/agentclientprotocol/agent-client-protocol/pull/2765))

## [2.0.0-alpha.13](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.12...schema-v2.0.0-alpha.13) - 2026-11-02

### Other

- reconcile v1.15 spec text, unstable RFDs and the proxy-chains RFD ([#2743](https://github.com/agentclientprotocol/agent-client-protocol/pull/2743))

## [2.0.0-alpha.12](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.11...schema-v2.0.0-alpha.12) - 2026-10-31

### Added

- *(unstable-v2)* add background work to v2 ([#2738](https://github.com/agentclientprotocol/agent-client-protocol/pull/2738))
- *(unstable)* add session/archive and session/unarchive methods ([#2736](https://github.com/agentclientprotocol/agent-client-protocol/pull/2736))
- *(unstable)* add proxy/initialize and proxy/successor ([#2737](https://github.com/agentclientprotocol/agent-client-protocol/pull/2737))
- *(unstable)* add session/status method ([#2735](https://github.com/agentclientprotocol/agent-client-protocol/pull/2735))
- *(unstable)* add auth/status method and auth/status_update notification ([#2732](https://github.com/agentclientprotocol/agent-client-protocol/pull/2732))
- *(unstable)* add session/set_title method ([#2734](https://github.com/agentclientprotocol/agent-client-protocol/pull/2734))

### Other

- *(rfd)* move client system prompt to preview ([#2739](https://github.com/agentclientprotocol/agent-client-protocol/pull/2739))
- *(schema)* plain-language pass over spec pages and schema descriptions ([#2730](https://github.com/agentclientprotocol/agent-client-protocol/pull/2730))

## [2.0.0-alpha.11](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.10...schema-v2.0.0-alpha.11) - 2026-10-30

### Added

- *(unstable-v2)* remove JSON-RPC batching from v2 ([#2625](https://github.com/agentclientprotocol/agent-client-protocol/pull/2625))
- *(unstable-v2)* add schema types for defined error data ([#2605](https://github.com/agentclientprotocol/agent-client-protocol/pull/2605))
- *(unstable-v2)* accept other JSON values in elicitation content ([#2595](https://github.com/agentclientprotocol/agent-client-protocol/pull/2595))
- *(unstable)* report subagent working directories ([#2593](https://github.com/agentclientprotocol/agent-client-protocol/pull/2593))

### Fixed

- *(unstable-v2)* encode the at-least-one-value rule for select options ([#2662](https://github.com/agentclientprotocol/agent-client-protocol/pull/2662))
- *(unstable-v2)* match MCP's ISO 8601 lastModified ([#2661](https://github.com/agentclientprotocol/agent-client-protocol/pull/2661))
- *(unstable)* use AbsolutePath for subagent cwd and additionalDirectories ([#2660](https://github.com/agentclientprotocol/agent-client-protocol/pull/2660))
- *(unstable-v2)* require type and properties on elicitation requestedSchema ([#2645](https://github.com/agentclientprotocol/agent-client-protocol/pull/2645))
- *(unstable-v2)* allow null error response ids in the generated schema ([#2634](https://github.com/agentclientprotocol/agent-client-protocol/pull/2634))
- *(schema)* allow non-ISO currency units such as credits ([#2621](https://github.com/agentclientprotocol/agent-client-protocol/pull/2621))
- *(unstable-v2)* make usage_update cost a patch field ([#2617](https://github.com/agentclientprotocol/agent-client-protocol/pull/2617))
- *(schema)* mark SessionInfo.additionalDirectories as default-on-null ([#2571](https://github.com/agentclientprotocol/agent-client-protocol/pull/2571))

### Other

- *(schema)* adopt MCP's icon fetch rules ([#2728](https://github.com/agentclientprotocol/agent-client-protocol/pull/2728))
- *(schema)* reject duplicate stdio env names ([#2693](https://github.com/agentclientprotocol/agent-client-protocol/pull/2693))
- *(schema)* align max_turn_requests wording with the docs ([#2717](https://github.com/agentclientprotocol/agent-client-protocol/pull/2717))
- *(schema)* Clients ignore config options of unknown type ([#2712](https://github.com/agentclientprotocol/agent-client-protocol/pull/2712))
- *(schema)* auth methods trigger is a non-empty authMethods list ([#2710](https://github.com/agentclientprotocol/agent-client-protocol/pull/2710))
- *(schema)* initialize can be repeated before other requests ([#2711](https://github.com/agentclientprotocol/agent-client-protocol/pull/2711))
- *(schema)* an unknown plan type still replaces the plan ([#2703](https://github.com/agentclientprotocol/agent-client-protocol/pull/2703))
- *(schema)* resource links are readable by the receiver ([#2706](https://github.com/agentclientprotocol/agent-client-protocol/pull/2706))
- *(schema)* define annotation semantics ([#2704](https://github.com/agentclientprotocol/agent-client-protocol/pull/2704))
- *(schema)* _meta docs forbid assigning meaning to unrecognized keys ([#2701](https://github.com/agentclientprotocol/agent-client-protocol/pull/2701))
- *(schema)* document omission rules for setup-response configOptions ([#2696](https://github.com/agentclientprotocol/agent-client-protocol/pull/2696))
- *(schema)* MCP transport headers take precedence over Client headers ([#2694](https://github.com/agentclientprotocol/agent-client-protocol/pull/2694))
- *(schema)* cancel_request names a request its sender issued ([#2687](https://github.com/agentclientprotocol/agent-client-protocol/pull/2687))
- *(schema)* align the session/close schema doc with the spec ([#2682](https://github.com/agentclientprotocol/agent-client-protocol/pull/2682))
- *(schema)* an empty-string session/list cursor is valid ([#2673](https://github.com/agentclientprotocol/agent-client-protocol/pull/2673))
- *(schema)* ignore cancel_request for unknown or answered requests ([#2672](https://github.com/agentclientprotocol/agent-client-protocol/pull/2672))
- *(unstable)* clean up the SystemPrompt.mode description ([#2668](https://github.com/agentclientprotocol/agent-client-protocol/pull/2668))
- *(schema)* new entities start at protocol defaults, not Client defaults ([#2652](https://github.com/agentclientprotocol/agent-client-protocol/pull/2652))
- *(schema)* git_patch paths match changes, including on Windows ([#2650](https://github.com/agentclientprotocol/agent-client-protocol/pull/2650))
- *(schema)* align close's prompt rule and call pending prompts held ([#2648](https://github.com/agentclientprotocol/agent-client-protocol/pull/2648))
- *(schema)* Clients must not send an empty prompt ([#2647](https://github.com/agentclientprotocol/agent-client-protocol/pull/2647))
- *(schema)* require a boundary after a command name ([#2646](https://github.com/agentclientprotocol/agent-client-protocol/pull/2646))
- *(schema)* require session/resume cwd to match the session ([#2640](https://github.com/agentclientprotocol/agent-client-protocol/pull/2640))
- *(schema)* SessionInfo.additionalDirectories doesn't allow null ([#2638](https://github.com/agentclientprotocol/agent-client-protocol/pull/2638))
- *(schema)* allow a normal response after $/cancel_request ([#2636](https://github.com/agentclientprotocol/agent-client-protocol/pull/2636))
- *(unstable-v2)* scope end-turn Usage fields to the completed work ([#2630](https://github.com/agentclientprotocol/agent-client-protocol/pull/2630))
- *(schema)* define AbsolutePath syntax and reject relative cwd ([#2629](https://github.com/agentclientprotocol/agent-client-protocol/pull/2629))
- *(schema)* state request ID rules for a bidirectional connection ([#2622](https://github.com/agentclientprotocol/agent-client-protocol/pull/2622))
- *(schema)* drop the v1 exclusion note from the v2 refusal stop reason ([#2619](https://github.com/agentclientprotocol/agent-client-protocol/pull/2619))
- *(schema)* resume mcpServers is the complete Client-provided set ([#2614](https://github.com/agentclientprotocol/agent-client-protocol/pull/2614))
- *(schema)* require session/resume cwd to match the session ([#2612](https://github.com/agentclientprotocol/agent-client-protocol/pull/2612))
- *(schema)* define session/list cwd matching ([#2609](https://github.com/agentclientprotocol/agent-client-protocol/pull/2609))
- *(schema)* specify slash command names and invocation ([#2598](https://github.com/agentclientprotocol/agent-client-protocol/pull/2598))
- *(schema)* clarify authMethods obligations, terminal gating and auth/login errors ([#2589](https://github.com/agentclientprotocol/agent-client-protocol/pull/2589))
- *(schema)* define declining a permission request and unknown option IDs ([#2582](https://github.com/agentclientprotocol/agent-client-protocol/pull/2582))
- *(schema)* let cancelled cover stops the user chose through the Agent ([#2576](https://github.com/agentclientprotocol/agent-client-protocol/pull/2576))

## [2.0.0-alpha.10](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.9...schema-v2.0.0-alpha.10) - 2026-10-27

### Added

- *(unstable-v2)* add optional terminal size to terminal_update ([#2550](https://github.com/agentclientprotocol/agent-client-protocol/pull/2550))
- *(unstable-v2)* make ResourceLink.size unsigned and define unknown tool kinds ([#2521](https://github.com/agentclientprotocol/agent-client-protocol/pull/2521))
- *(unstable-v2)* add _meta to DiffPatch, ToolCallPermissionSubject, Icon and the cancelled outcome ([#2517](https://github.com/agentclientprotocol/agent-client-protocol/pull/2517))
- *(unstable-v2)* disallow null request IDs ([#2499](https://github.com/agentclientprotocol/agent-client-protocol/pull/2499))
- *(unstable-v2)* add type discriminator to available commands ([#2494](https://github.com/agentclientprotocol/agent-client-protocol/pull/2494))
- *(unstable)* link session message views and keep identity off chunks ([#2465](https://github.com/agentclientprotocol/agent-client-protocol/pull/2465))
- *(unstable-v2)* define version mismatch errors ([#2412](https://github.com/agentclientprotocol/agent-client-protocol/pull/2412))

### Fixed

- *(unstable-v2)* parse nextCursor and listed session directories strictly ([#2567](https://github.com/agentclientprotocol/agent-client-protocol/pull/2567))
- *(unstable-v2)* don't clear replacement lists on a malformed value ([#2568](https://github.com/agentclientprotocol/agent-client-protocol/pull/2568))
- *(unstable-v2)* keep optional fields of unknown variants verbatim ([#2561](https://github.com/agentclientprotocol/agent-client-protocol/pull/2561))
- *(unstable-v2)* reject a non-object elicitation schema root type ([#2558](https://github.com/agentclientprotocol/agent-client-protocol/pull/2558))
- *(unstable)* null clears session_message participant IDs and message references ([#2555](https://github.com/agentclientprotocol/agent-client-protocol/pull/2555))
- *(unstable-v2)* make ToolCallLocation.line 1-based ([#2546](https://github.com/agentclientprotocol/agent-client-protocol/pull/2546))
- *(unstable-v2)* make terminal exitCode a signed integer ([#2545](https://github.com/agentclientprotocol/agent-client-protocol/pull/2545))
- *(schema)* require exactly one elicitation scope in v2 ([#2498](https://github.com/agentclientprotocol/agent-client-protocol/pull/2498))

### Other

- *(schema)* state null handling for every optional v2 field ([#2570](https://github.com/agentclientprotocol/agent-client-protocol/pull/2570))
- *(schema)* mark DefaultOnNull lists with an x-deserialize hint ([#2569](https://github.com/agentclientprotocol/agent-client-protocol/pull/2569))
- *(schema)* fix broken v2 doc anchors ([#2565](https://github.com/agentclientprotocol/agent-client-protocol/pull/2565))
- *(schema)* put the text-content Markdown rule on the content page ([#2562](https://github.com/agentclientprotocol/agent-client-protocol/pull/2562))
- *(schema)* use one description for every v2 _meta field ([#2560](https://github.com/agentclientprotocol/agent-client-protocol/pull/2560))
- *(schema)* define config option defaults via currentValue and state select invariants ([#2557](https://github.com/agentclientprotocol/agent-client-protocol/pull/2557))
- *(schema)* document the elicitation form-schema subset and unrenderable forms ([#2556](https://github.com/agentclientprotocol/agent-client-protocol/pull/2556))
- *(schema)* say permission tool_call subjects apply as tool_call_update upserts ([#2554](https://github.com/agentclientprotocol/agent-client-protocol/pull/2554))
- *(schema)* specify v2 diff baseline, path uniqueness and patch conflicts ([#2547](https://github.com/agentclientprotocol/agent-client-protocol/pull/2547))
- *(schema)* define tool call field defaults and null resets in v2 ([#2544](https://github.com/agentclientprotocol/agent-client-protocol/pull/2544))
- *(schema)* define switch_mode as changing the mode config option in v2 ([#2543](https://github.com/agentclientprotocol/agent-client-protocol/pull/2543))
- *(schema)* note that titled multi-select items omit type, as in MCP ([#2538](https://github.com/agentclientprotocol/agent-client-protocol/pull/2538))
- *(schema)* ExtNotification can be sent by either side ([#2534](https://github.com/agentclientprotocol/agent-client-protocol/pull/2534))
- *(schema)* include -32800's range in the reserved error codes ([#2531](https://github.com/agentclientprotocol/agent-client-protocol/pull/2531))
- *(schema)* write versioned doc links in source and drop the generator's link rewriting ([#2525](https://github.com/agentclientprotocol/agent-client-protocol/pull/2525))
- *(schema)* define which stop reason applies to v2 cancellations ([#2523](https://github.com/agentclientprotocol/agent-client-protocol/pull/2523))
- *(schema)* mark required v2 fields in the docs and rename ClientAuthCapabilities ([#2522](https://github.com/agentclientprotocol/agent-client-protocol/pull/2522))
- *(schema)* use wire names instead of Rust identifiers in schema descriptions ([#2520](https://github.com/agentclientprotocol/agent-client-protocol/pull/2520))
- *(schema)* define Client handling of unknown v2 session states and tool statuses ([#2510](https://github.com/agentclientprotocol/agent-client-protocol/pull/2510))
- *(schema)* define timeline placement for v2 entities ([#2509](https://github.com/agentclientprotocol/agent-client-protocol/pull/2509))
- *(schema)* define session/cancel as cancelling foreground work in v2 ([#2508](https://github.com/agentclientprotocol/agent-client-protocol/pull/2508))
- *(schema)* write the error pages for v1 and v2 ([#2504](https://github.com/agentclientprotocol/agent-client-protocol/pull/2504))
- *(schema)* define receiver behavior for unknown v2 variants ([#2500](https://github.com/agentclientprotocol/agent-client-protocol/pull/2500))
- *(schema)* define when session/set_config_option is available in v2 ([#2497](https://github.com/agentclientprotocol/agent-client-protocol/pull/2497))
- *(deps)* bump the minor group with 9 updates ([#2437](https://github.com/agentclientprotocol/agent-client-protocol/pull/2437))

## [2.0.0-alpha.9](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.8...schema-v2.0.0-alpha.9) - 2026-10-16

### Added

- *(unstable-v2)* patch upsert _meta by top-level key ([#2372](https://github.com/agentclientprotocol/agent-client-protocol/pull/2372))
- *(unstable)* add client system prompt schema ([#2361](https://github.com/agentclientprotocol/agent-client-protocol/pull/2361))

### Fixed

- *(unstable)* remove next edit suggestions ([#2266](https://github.com/agentclientprotocol/agent-client-protocol/pull/2266))
- *(schema)* align v2 experimental feature compatibility ([#2397](https://github.com/agentclientprotocol/agent-client-protocol/pull/2397))

### Other

- *(unstable-v2)* define foreground state transitions ([#2411](https://github.com/agentclientprotocol/agent-client-protocol/pull/2411))
- *(v2)* clarify replay IDs and unsupported cursors ([#2398](https://github.com/agentclientprotocol/agent-client-protocol/pull/2398))
- *(v2)* align normative cancellation requirements ([#2390](https://github.com/agentclientprotocol/agent-client-protocol/pull/2390))
- *(unstable-v2)* clarify prompt insertion contract ([#2392](https://github.com/agentclientprotocol/agent-client-protocol/pull/2392))
- *(unstable-v2)* clarify foreground work lifecycle ([#2387](https://github.com/agentclientprotocol/agent-client-protocol/pull/2387))
- *(v2)* clarify prompt cancellation when closing sessions ([#2385](https://github.com/agentclientprotocol/agent-client-protocol/pull/2385))
- *(schema)* specify how git_patch writes paths ([#2362](https://github.com/agentclientprotocol/agent-client-protocol/pull/2362))
- *(unstable)* clarify that a forked session is active ([#2359](https://github.com/agentclientprotocol/agent-client-protocol/pull/2359))
- *(schema)* list full v2 session baseline on AgentCapabilities.session ([#2358](https://github.com/agentclientprotocol/agent-client-protocol/pull/2358))
- *(schema)* clarify v2 foreground work can start without a prompt ([#2357](https://github.com/agentclientprotocol/agent-client-protocol/pull/2357))

## [2.0.0-alpha.8](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.7...schema-v2.0.0-alpha.8) - 2026-10-09

### Added

- *(schema)* stabilize session notices ([#2336](https://github.com/agentclientprotocol/agent-client-protocol/pull/2336))
- *(schema)* stabilize session compaction ([#2334](https://github.com/agentclientprotocol/agent-client-protocol/pull/2334))
- *(unstable)* report failures after prompt insertion with an error stop reason ([#2281](https://github.com/agentclientprotocol/agent-client-protocol/pull/2281))

### Fixed

- *(schema)* reject malformed values receivers act on ([#2333](https://github.com/agentclientprotocol/agent-client-protocol/pull/2333))

### Other

- *(schema)* clarify v2 entity IDs are unique per entity type ([#2332](https://github.com/agentclientprotocol/agent-client-protocol/pull/2332))

## [2.0.0-alpha.7](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.6...schema-v2.0.0-alpha.7) - 2026-09-30

### Fixed

- *(unstable)* allow MCP response extensions ([#2265](https://github.com/agentclientprotocol/agent-client-protocol/pull/2265))

## [2.0.0-alpha.6](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.5...schema-v2.0.0-alpha.6) - 2026-09-30

### Added

- *(unstable-v2)* return available commands in session responses ([#2259](https://github.com/agentclientprotocol/agent-client-protocol/pull/2259))
- *(unstable)* Initial RFD and schema for subagents ([#1992](https://github.com/agentclientprotocol/agent-client-protocol/pull/1992))
- *(unstable)* make MCP-over-ACP request-scoped ([#2223](https://github.com/agentclientprotocol/agent-client-protocol/pull/2223))

## [2.0.0-alpha.5](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.4...schema-v2.0.0-alpha.5) - 2026-09-18

### Added

- *(unstable-v2)* return message ID on prompt insertion ([#2175](https://github.com/agentclientprotocol/agent-client-protocol/pull/2175))

## [2.0.0-alpha.4](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.3...schema-v2.0.0-alpha.4) - 2026-09-17

### Added

- *(schema)* stabilize tool call name ([#2166](https://github.com/agentclientprotocol/agent-client-protocol/pull/2166))
- *(unstable)* add session notices schema ([#2004](https://github.com/agentclientprotocol/agent-client-protocol/pull/2004))

## [2.0.0-alpha.3](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.2...schema-v2.0.0-alpha.3) - 2026-08-20

### Added

- *(unstable)* add session compaction updates ([#2002](https://github.com/agentclientprotocol/agent-client-protocol/pull/2002))
- *(schema)* stabilize terminal authentication ([#2000](https://github.com/agentclientprotocol/agent-client-protocol/pull/2000))
- *(schema)* stabilize elicitation ([#1779](https://github.com/agentclientprotocol/agent-client-protocol/pull/1779))

### Other

- *(rfd)* Move terminal auth to preview ([#1796](https://github.com/agentclientprotocol/agent-client-protocol/pull/1796))

## [2.0.0-alpha.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/schema-v2.0.0-alpha.1...schema-v2.0.0-alpha.2) - 2026-07-21

### Added

- *(unstable)* add tool call name ([#1752](https://github.com/agentclientprotocol/agent-client-protocol/pull/1752))
- *(unstable-v2)* add cancelled variant to tool call and plan item ([#1750](https://github.com/agentclientprotocol/agent-client-protocol/pull/1750))

## [2.0.0-alpha.1](https://github.com/agentclientprotocol/agent-client-protocol/releases/tag/schema-v2.0.0-alpha.1) - 2026-07-20

### Added

- *(unstable-v2)* add v2 semantic string types ([#1742](https://github.com/agentclientprotocol/agent-client-protocol/pull/1742))
- *(unstable-v2)* rename diff patch payload to text ([#1730](https://github.com/agentclientprotocol/agent-client-protocol/pull/1730))
- *(unstable-v2)* add v2 terminal output surface ([#1679](https://github.com/agentclientprotocol/agent-client-protocol/pull/1679))

### Fixed

- *(unstable-v2)* gate v2 auth methods on authMethods ([#1728](https://github.com/agentclientprotocol/agent-client-protocol/pull/1728))
- *(schema)* remove enum discriminators from invalid schemas ([#1612](https://github.com/agentclientprotocol/agent-client-protocol/pull/1612))

### Other

- *(unstable-v2)* clarify idle session semantics ([#1729](https://github.com/agentclientprotocol/agent-client-protocol/pull/1729))
- enable schema v2 releases ([#1632](https://github.com/agentclientprotocol/agent-client-protocol/pull/1632))
