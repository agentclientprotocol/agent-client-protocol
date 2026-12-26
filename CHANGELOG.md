# Changelog

## [Unreleased]

## [1.26.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.26.1...v1.26.2) - 2026-12-26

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

## [1.26.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.26.0...v1.26.1) - 2026-12-22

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

## [1.26.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.25.0...v1.26.0) - 2026-12-16

### Added

- *(schema)* stabilize session options ([#3133](https://github.com/agentclientprotocol/agent-client-protocol/pull/3133))
- *(unstable)* add token_usage updates and cumulativeUsage ([#3129](https://github.com/agentclientprotocol/agent-client-protocol/pull/3129))

### Fixed

- *(unstable)* make session rewind v2-only ([#3138](https://github.com/agentclientprotocol/agent-client-protocol/pull/3138))

### Other

- update the Java library page and README entry ([#3136](https://github.com/agentclientprotocol/agent-client-protocol/pull/3136))
- *(unstable)* describe the v1 Quota exceeded error data by its fields ([#3117](https://github.com/agentclientprotocol/agent-client-protocol/pull/3117))

## [1.25.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.24.0...v1.25.0) - 2026-12-11

### Added

- *(unstable)* add session/rewind and the session_rewound update ([#3112](https://github.com/agentclientprotocol/agent-client-protocol/pull/3112))
- *(unstable)* add url to quota pools ([#3108](https://github.com/agentclientprotocol/agent-client-protocol/pull/3108))

### Other

- *(unstable)* align session options docs before stabilization ([#3111](https://github.com/agentclientprotocol/agent-client-protocol/pull/3111))
- *(v1)* name -32800 Request cancelled in cancellation docs ([#3105](https://github.com/agentclientprotocol/agent-client-protocol/pull/3105))
- *(unstable)* describe session/fork on its own draft page ([#3100](https://github.com/agentclientprotocol/agent-client-protocol/pull/3100))

## [1.24.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.23.1...v1.24.0) - 2026-12-09

### Added

- *(unstable)* use ACP error codes for MCP-over-ACP binding failures ([#3093](https://github.com/agentclientprotocol/agent-client-protocol/pull/3093))
- *(schema)* stabilize session titles ([#3090](https://github.com/agentclientprotocol/agent-client-protocol/pull/3090))

### Fixed

- *(unstable-v2)* make usage_update used and size patch fields ([#3091](https://github.com/agentclientprotocol/agent-client-protocol/pull/3091))

### Other

- *(unstable)* fix session options capability path and RFD anchor ([#3085](https://github.com/agentclientprotocol/agent-client-protocol/pull/3085))
- *(unstable)* recommend a cursor on session/fork ([#3084](https://github.com/agentclientprotocol/agent-client-protocol/pull/3084))
- *(unstable)* clarify optional arrays for session options ([#3080](https://github.com/agentclientprotocol/agent-client-protocol/pull/3080))

## [1.23.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.23.0...v1.23.1) - 2026-12-07

### Other

- *(v1)* use wire names and existing anchors in Rust capability docs ([#3043](https://github.com/agentclientprotocol/agent-client-protocol/pull/3043))

## [1.23.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.22.0...v1.23.0) - 2026-12-07

### Added

- *(schema)* stabilize authentication status ([#3071](https://github.com/agentclientprotocol/agent-client-protocol/pull/3071))
- *(unstable)* add quota/status method and quota/status_update notification ([#3069](https://github.com/agentclientprotocol/agent-client-protocol/pull/3069))
- *(schema)* stabilize speed config option category ([#2997](https://github.com/agentclientprotocol/agent-client-protocol/pull/2997))

### Other

- *(libraries)* update Rust SDK role builders and example links ([#3056](https://github.com/agentclientprotocol/agent-client-protocol/pull/3056))
- *(v1)* require the cancelled stop reason in Rust cancellation docs ([#3042](https://github.com/agentclientprotocol/agent-client-protocol/pull/3042))
- *(rust)* decode params by method without cloning them ([#3022](https://github.com/agentclientprotocol/agent-client-protocol/pull/3022))

## [1.22.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.21.2...v1.22.0) - 2026-11-23

### Added

- *(unstable)* attribute mcp/message requests to a session and tool call ([#2988](https://github.com/agentclientprotocol/agent-client-protocol/pull/2988))

### Fixed

- *(schema)* reject a malformed MCP transport instead of launching it as stdio ([#2982](https://github.com/agentclientprotocol/agent-client-protocol/pull/2982))
- *(schema)* reject string payloads for v1 boolean config setters ([#2981](https://github.com/agentclientprotocol/agent-client-protocol/pull/2981))

### Other

- *(unstable-v2)* clarify plain text and Markdown rendering ([#2978](https://github.com/agentclientprotocol/agent-client-protocol/pull/2978))

## [1.21.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.21.1...v1.21.2) - 2026-11-21

### Other

- *(unstable-v2)* say which description fields may contain Markdown ([#2974](https://github.com/agentclientprotocol/agent-client-protocol/pull/2974))

## [1.21.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.21.0...v1.21.1) - 2026-11-21

### Other

- *(rust)* narrow Clippy exceptions and box large v2 payloads ([#2972](https://github.com/agentclientprotocol/agent-client-protocol/pull/2972))

## [1.21.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.20.0...v1.21.0) - 2026-11-21

### Added

- *(rust)* re-export IndexMap from the schema crate ([#2970](https://github.com/agentclientprotocol/agent-client-protocol/pull/2970))

### Other

- *(schema)* reorder the protocol pages and rename Cancellation ([#2964](https://github.com/agentclientprotocol/agent-client-protocol/pull/2964))

## [1.20.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.19.0...v1.20.0) - 2026-11-20

### Added

- *(schema)* stabilize subagent sessions ([#2939](https://github.com/agentclientprotocol/agent-client-protocol/pull/2939))
- *(schema)* stabilize plan operations ([#2898](https://github.com/agentclientprotocol/agent-client-protocol/pull/2898))
- *(unstable-v2)* make status a patch field on compaction_update ([#2922](https://github.com/agentclientprotocol/agent-client-protocol/pull/2922))

### Fixed

- *(unstable-v2)* enforce elicitation scope and item discriminators ([#2931](https://github.com/agentclientprotocol/agent-client-protocol/pull/2931))
- *(unstable-v2)* make usage_update _meta a metadata patch ([#2933](https://github.com/agentclientprotocol/agent-client-protocol/pull/2933))
- *(rust)* omit absent params instead of writing "params": null ([#2920](https://github.com/agentclientprotocol/agent-client-protocol/pull/2920))
- *(unstable-v2)* enforce two schema limits in the Rust types ([#2921](https://github.com/agentclientprotocol/agent-client-protocol/pull/2921))
- *(unstable-v2)* require at least one block in systemPrompt content in the schema ([#2912](https://github.com/agentclientprotocol/agent-client-protocol/pull/2912))
- *(rust)* keep the key order of maps in the v2 and unstable types ([#2894](https://github.com/agentclientprotocol/agent-client-protocol/pull/2894))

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
- *(unstable-v2)* name error -32000 by its code instead of auth_required ([#2915](https://github.com/agentclientprotocol/agent-client-protocol/pull/2915))
- *(unstable-v2)* remove a Rust path from the ErrorData schema description ([#2916](https://github.com/agentclientprotocol/agent-client-protocol/pull/2916))
- *(unstable-v2)* stop the stable text referring to usage on state snapshots ([#2909](https://github.com/agentclientprotocol/agent-client-protocol/pull/2909))
- *(unstable-v2)* capitalize MAY in the protocol-level notification text ([#2904](https://github.com/agentclientprotocol/agent-client-protocol/pull/2904))
- stop naming the protocol version in spec page prose ([#2903](https://github.com/agentclientprotocol/agent-client-protocol/pull/2903))
- *(unstable-v2)* say protocol-level notifications are optional to act on ([#2893](https://github.com/agentclientprotocol/agent-client-protocol/pull/2893))
- write requirement keywords in capitals where a rule is meant ([#2901](https://github.com/agentclientprotocol/agent-client-protocol/pull/2901))
- *(unstable)* describe parent work after the prompt response for subagents ([#2896](https://github.com/agentclientprotocol/agent-client-protocol/pull/2896))
- *(unstable-v2)* qualify when a replay without replay_complete is truncated ([#2892](https://github.com/agentclientprotocol/agent-client-protocol/pull/2892))
- *(unstable)* remove malformed-value handling from the spec text ([#2891](https://github.com/agentclientprotocol/agent-client-protocol/pull/2891))
- *(unstable-v2)* align the name uniqueness rules for mcpServers and env ([#2890](https://github.com/agentclientprotocol/agent-client-protocol/pull/2890))
- *(unstable-v2)* require unique configId and groupId values ([#2889](https://github.com/agentclientprotocol/agent-client-protocol/pull/2889))
- *(unstable-v2)* say which display strings are plain text and which are Markdown ([#2887](https://github.com/agentclientprotocol/agent-client-protocol/pull/2887))
- *(unstable-v2)* say a failed permission request is not approval ([#2883](https://github.com/agentclientprotocol/agent-client-protocol/pull/2883))
- *(unstable-v2)* say which order session/list returns and that cwd stays the same ([#2882](https://github.com/agentclientprotocol/agent-client-protocol/pull/2882))
- *(unstable-v2)* require an absolute command for stdio MCP servers ([#2878](https://github.com/agentclientprotocol/agent-client-protocol/pull/2878))
- *(unstable-v2)* send a new session's non-idle state after the response ([#2871](https://github.com/agentclientprotocol/agent-client-protocol/pull/2871))

## [1.19.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.18.0...v1.19.0) - 2026-11-18

### Added

- *(unstable-v2)* remove pattern from elicitation string properties ([#2864](https://github.com/agentclientprotocol/agent-client-protocol/pull/2864))
- *(unstable-v2)* add idempotencyKey to session/prompt ([#2847](https://github.com/agentclientprotocol/agent-client-protocol/pull/2847))
- *(schema)* add method-aware payload dispatch ([#2846](https://github.com/agentclientprotocol/agent-client-protocol/pull/2846))
- *(unstable)* add session cursors and cursorId on session/fork ([#2843](https://github.com/agentclientprotocol/agent-client-protocol/pull/2843))

### Fixed

- *(unstable-v2)* require at least one change in a diff ([#2858](https://github.com/agentclientprotocol/agent-client-protocol/pull/2858))

### Other

- *(unstable-v2)* word the tool call status rules as Agent rules ([#2859](https://github.com/agentclientprotocol/agent-client-protocol/pull/2859))
- *(unstable-v2)* require Agents to cancel abandoned requests ([#2852](https://github.com/agentclientprotocol/agent-client-protocol/pull/2852))
- *(unstable)* add subagents pages for v2 and the v1 draft ([#2849](https://github.com/agentclientprotocol/agent-client-protocol/pull/2849))

## [1.18.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.17.0...v1.18.0) - 2026-11-14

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

## [1.17.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.16.0...v1.17.0) - 2026-11-10

### Added

- *(unstable)* add description to AuthAccount ([#2793](https://github.com/agentclientprotocol/agent-client-protocol/pull/2793))
- *(unstable)* add session/options and initial config option values ([#2792](https://github.com/agentclientprotocol/agent-client-protocol/pull/2792))
- *(unstable)* add session tool call content and clarify one-shot subagents ([#2787](https://github.com/agentclientprotocol/agent-client-protocol/pull/2787))

### Other

- *(unstable-v2)* clarify session/cancel only cancels foreground work ([#2776](https://github.com/agentclientprotocol/agent-client-protocol/pull/2776))

## [1.16.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.15.1...v1.16.0) - 2026-11-09

### Added

- *(schema)* stabilize client system prompt ([#2765](https://github.com/agentclientprotocol/agent-client-protocol/pull/2765))

## [1.15.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.15.0...v1.15.1) - 2026-11-02

### Other

- reconcile v1.15 spec text, unstable RFDs and the proxy-chains RFD ([#2743](https://github.com/agentclientprotocol/agent-client-protocol/pull/2743))

## [1.15.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.14.0...v1.15.0) - 2026-10-31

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

## [1.14.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.13.0...v1.14.0) - 2026-10-30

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

## [1.13.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.12.0...v1.13.0) - 2026-10-27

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

## [1.12.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.11.0...v1.12.0) - 2026-10-16

### Added

- *(unstable-v2)* patch upsert _meta by top-level key ([#2372](https://github.com/agentclientprotocol/agent-client-protocol/pull/2372))
- *(unstable)* add client system prompt schema ([#2361](https://github.com/agentclientprotocol/agent-client-protocol/pull/2361))
- *(rust)* implement Eq for content blocks ([#2352](https://github.com/agentclientprotocol/agent-client-protocol/pull/2352))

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

## [1.11.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.10.2...v1.11.0) - 2026-10-09

### Added

- *(schema)* stabilize session notices ([#2336](https://github.com/agentclientprotocol/agent-client-protocol/pull/2336))
- *(schema)* stabilize session compaction ([#2334](https://github.com/agentclientprotocol/agent-client-protocol/pull/2334))
- *(unstable)* report failures after prompt insertion with an error stop reason ([#2281](https://github.com/agentclientprotocol/agent-client-protocol/pull/2281))

### Fixed

- *(schema)* reject malformed values receivers act on ([#2333](https://github.com/agentclientprotocol/agent-client-protocol/pull/2333))

### Other

- *(schema)* clarify v2 entity IDs are unique per entity type ([#2332](https://github.com/agentclientprotocol/agent-client-protocol/pull/2332))
- *(rust)* compare empty collections with assert_eq! ([#2279](https://github.com/agentclientprotocol/agent-client-protocol/pull/2279))

## [1.10.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.10.1...v1.10.2) - 2026-10-01

### Fixed

- *(rust)* remove skipped-entry deserialization logging ([#2273](https://github.com/agentclientprotocol/agent-client-protocol/pull/2273))

### Fixed

- *(rust)* silently skip malformed list entries without logging Serde errors or private payload values. The `tracing` feature remains available as a backwards-compatible no-op.

## [1.10.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.10.0...v1.10.1) - 2026-09-30

### Fixed

- *(unstable)* allow MCP response extensions ([#2265](https://github.com/agentclientprotocol/agent-client-protocol/pull/2265))

## [1.10.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.9.1...v1.10.0) - 2026-09-30

### Added

- *(unstable-v2)* return available commands in session responses ([#2259](https://github.com/agentclientprotocol/agent-client-protocol/pull/2259))
- *(unstable)* Initial RFD and schema for subagents ([#1992](https://github.com/agentclientprotocol/agent-client-protocol/pull/1992))
- *(unstable)* make MCP-over-ACP request-scoped ([#2223](https://github.com/agentclientprotocol/agent-client-protocol/pull/2223))

## [1.9.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.9.0...v1.9.1) - 2026-09-18

### Fixed

- *(rust)* accept null for defaultable payloads ([#2178](https://github.com/agentclientprotocol/agent-client-protocol/pull/2178))

## [1.9.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.8.0...v1.9.0) - 2026-09-18

### Added

- *(unstable-v2)* return message ID on prompt insertion ([#2175](https://github.com/agentclientprotocol/agent-client-protocol/pull/2175))
- *(unstable)* add v1 session notice capability ([#2171](https://github.com/agentclientprotocol/agent-client-protocol/pull/2171))

### Other

- *(unstable-v2)* cover stateful tool and terminal patches ([#2174](https://github.com/agentclientprotocol/agent-client-protocol/pull/2174))

## [1.8.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.7.0...v1.8.0) - 2026-09-17

### Added

- *(schema)* stabilize tool call name ([#2166](https://github.com/agentclientprotocol/agent-client-protocol/pull/2166))
- *(unstable)* add session notices schema ([#2004](https://github.com/agentclientprotocol/agent-client-protocol/pull/2004))

### Other

- *(deps)* bump actions-rust-lang/setup-rust-toolchain from 1.17.0 to 2.0.0 ([#2156](https://github.com/agentclientprotocol/agent-client-protocol/pull/2156))

## [1.7.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.6.0...v1.7.0) - 2026-08-20

### Added

- *(unstable)* add session compaction updates ([#2002](https://github.com/agentclientprotocol/agent-client-protocol/pull/2002))
- *(schema)* stabilize terminal authentication ([#2000](https://github.com/agentclientprotocol/agent-client-protocol/pull/2000))
- *(rust)* make schemars optional ([#1939](https://github.com/agentclientprotocol/agent-client-protocol/pull/1939))
- *(schema)* stabilize elicitation ([#1779](https://github.com/agentclientprotocol/agent-client-protocol/pull/1779))

### Other

- *(unstable-v2)* remove conversion helpers ([#1809](https://github.com/agentclientprotocol/agent-client-protocol/pull/1809))
- *(rfd)* Move terminal auth to preview ([#1796](https://github.com/agentclientprotocol/agent-client-protocol/pull/1796))

## [1.6.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.5.0...v1.6.0) - 2026-07-21

### Added

- *(unstable)* add tool call name ([#1752](https://github.com/agentclientprotocol/agent-client-protocol/pull/1752))
- *(unstable-v2)* add cancelled variant to tool call and plan item ([#1750](https://github.com/agentclientprotocol/agent-client-protocol/pull/1750))

## [1.5.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.4.0...v1.5.0) - 2026-07-20

### Added

- *(unstable-v2)* add v2 semantic string types ([#1742](https://github.com/agentclientprotocol/agent-client-protocol/pull/1742))
- *(unstable-v2)* rename diff patch payload to text ([#1730](https://github.com/agentclientprotocol/agent-client-protocol/pull/1730))
- *(unstable-v2)* add v2 terminal output surface ([#1679](https://github.com/agentclientprotocol/agent-client-protocol/pull/1679))

### Fixed

- *(unstable-v2)* gate v2 auth methods on authMethods ([#1728](https://github.com/agentclientprotocol/agent-client-protocol/pull/1728))
- *(unstable-v2)* Clean up conversion helpers ([#1640](https://github.com/agentclientprotocol/agent-client-protocol/pull/1640))
- *(schema)* remove enum discriminators from invalid schemas ([#1612](https://github.com/agentclientprotocol/agent-client-protocol/pull/1612))

### Other

- *(unstable-v2)* clarify idle session semantics ([#1729](https://github.com/agentclientprotocol/agent-client-protocol/pull/1729))

## [1.4.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.3.0...v1.4.0) - 2026-07-06

### Added

- *(unstable)* Add descriptions to elicitation enum options ([#1397](https://github.com/agentclientprotocol/agent-client-protocol/pull/1397))

## [1.3.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.2.0...v1.3.0) - 2026-07-06

### Added

- *(schema)* Stabilize boolean session config options ([#1604](https://github.com/agentclientprotocol/agent-client-protocol/pull/1604))
- *(unstable-v2)* tighten v2 field validation ([#1587](https://github.com/agentclientprotocol/agent-client-protocol/pull/1587))
- *(unstable-v2)* New diff format ([#1586](https://github.com/agentclientprotocol/agent-client-protocol/pull/1586))
- *(unstable-v2)* Unify session/load and session/resume ([#1584](https://github.com/agentclientprotocol/agent-client-protocol/pull/1584))
- *(unstable-v2)* require more session methods by default ([#1578](https://github.com/agentclientprotocol/agent-client-protocol/pull/1578))
- *(unstable-v2)* More flexible permission requests ([#1577](https://github.com/agentclientprotocol/agent-client-protocol/pull/1577))
- *(unstable-v2)* Align v2 Content types with the latest MCP spec ([#1576](https://github.com/agentclientprotocol/agent-client-protocol/pull/1576))
- *(unstable-v2)* Unify the ID naming conventions across the schema ([#1567](https://github.com/agentclientprotocol/agent-client-protocol/pull/1567))
- *(unstable-v2)* require typed config values ([#1561](https://github.com/agentclientprotocol/agent-client-protocol/pull/1561))

### Fixed

- *(schema)* Reject malformed protocol fields ([#1583](https://github.com/agentclientprotocol/agent-client-protocol/pull/1583))
- *(unstable)* remove URL elicitation error ([#1574](https://github.com/agentclientprotocol/agent-client-protocol/pull/1574))
- *(unstable-v2)* Preserve meta update signals in v2 ([#1573](https://github.com/agentclientprotocol/agent-client-protocol/pull/1573))
- *(unstable-v2)* Continue to make more enums future compatible ([#1571](https://github.com/agentclientprotocol/agent-client-protocol/pull/1571))
- *(unstable-v2)* Make empty MCP arrays optional ([#1570](https://github.com/agentclientprotocol/agent-client-protocol/pull/1570))
- *(unstable-v2)* Make all session lifecycle requests consistent ([#1555](https://github.com/agentclientprotocol/agent-client-protocol/pull/1555))

### Other

- *(schema)* Clean up generated documentation and make wording more consistent ([#1568](https://github.com/agentclientprotocol/agent-client-protocol/pull/1568))
- *(rust)* Box v2 protocol enum variants ([#1562](https://github.com/agentclientprotocol/agent-client-protocol/pull/1562))

## [1.2.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.1.0...v1.2.0) - 2026-06-29

### Added

- *(schema)* Stabilize request cancellation ([#1549](https://github.com/agentclientprotocol/agent-client-protocol/pull/1549))
- *(unstable-v2)* use EnvVariable for terminal auth env ([#1522](https://github.com/agentclientprotocol/agent-client-protocol/pull/1522))
- *(unstable-v2)* Require auth logout support ([#1520](https://github.com/agentclientprotocol/agent-client-protocol/pull/1520))
- *(unstable-v2)* Group v2 auth methods under auth/* ([#1519](https://github.com/agentclientprotocol/agent-client-protocol/pull/1519))
- *(unstable-v2)* require v2 implementation info ([#1517](https://github.com/agentclientprotocol/agent-client-protocol/pull/1517))

### Fixed

- *(unstable-v2)* allow null auth capabilities ([#1539](https://github.com/agentclientprotocol/agent-client-protocol/pull/1539))
- Deserialization leniency part 2 ([#1526](https://github.com/agentclientprotocol/agent-client-protocol/pull/1526))
- *(unstable-v2)* make mcpServers optional in new sessions ([#1523](https://github.com/agentclientprotocol/agent-client-protocol/pull/1523))
- *(rust)* Clean up Protocol version handling ([#1515](https://github.com/agentclientprotocol/agent-client-protocol/pull/1515))

### Other

- *(unstable-v2)* reorder v2 content fields ([#1541](https://github.com/agentclientprotocol/agent-client-protocol/pull/1541))
- *(unstable-v2)* Clean up client schema types ([#1540](https://github.com/agentclientprotocol/agent-client-protocol/pull/1540))
- *(schema)* correct Implementation description ([#1518](https://github.com/agentclientprotocol/agent-client-protocol/pull/1518))

## [1.1.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v1.0.0...v1.1.0) - 2026-06-24

### Added

- *(schema)* Stabilize model_config option category ([#1502](https://github.com/agentclientprotocol/agent-client-protocol/pull/1502))

## [1.0.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.14.0...v1.0.0) - 2026-06-24

### Added

- *(unstable)* Add boolean config option capabilities ([#1490](https://github.com/agentclientprotocol/agent-client-protocol/pull/1490))

## [0.14.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.8...v0.14.0) - 2026-06-18

### Added

- *(rust)* Expose v1 schema types only under v1 module ([#1457](https://github.com/agentclientprotocol/agent-client-protocol/pull/1457))

## [0.13.8](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.7...v0.13.8) - 2026-06-18

### Other

- *(rust)* Move schema crate into workspace subdirectory ([#1456](https://github.com/agentclientprotocol/agent-client-protocol/pull/1456))
- various cleanups ([#1453](https://github.com/agentclientprotocol/agent-client-protocol/pull/1453))
- Clarify schema release versioning docs ([#1443](https://github.com/agentclientprotocol/agent-client-protocol/pull/1443))

## [0.13.7](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.6...v0.13.7) - 2026-06-16

### Added

- *(unstable-v2)* Add streaming tool-call content in v2 ([#1407](https://github.com/agentclientprotocol/agent-client-protocol/pull/1407))
- *(unstable-v2)* Add v2 whole-message session updates ([#1396](https://github.com/agentclientprotocol/agent-client-protocol/pull/1396))
- *(unstable-v2)* Unify v2 tool call updates ([#1390](https://github.com/agentclientprotocol/agent-client-protocol/pull/1390))
- *(unstable-v2)* Require auth method type discriminator in v2 ([#1387](https://github.com/agentclientprotocol/agent-client-protocol/pull/1387))
- *(unstable-v2)* Nest session-scoped capabilities under session ([#1373](https://github.com/agentclientprotocol/agent-client-protocol/pull/1373))

### Fixed

- *(rust)* Preserve JSON object key order ([#1393](https://github.com/agentclientprotocol/agent-client-protocol/pull/1393))
- *(schema)* Add missing _meta fields to protocol schemas ([#1440](https://github.com/agentclientprotocol/agent-client-protocol/pull/1440))
- *(unstable-v2)* Tolerate errors in v1/v2 conversions ([#1420](https://github.com/agentclientprotocol/agent-client-protocol/pull/1420))
- *(unstable-v2)* Clean up old agent auth deserialization ([#1388](https://github.com/agentclientprotocol/agent-client-protocol/pull/1388))

### Other

- Setup separate publishes for JSON Schemas ([#1377](https://github.com/agentclientprotocol/agent-client-protocol/pull/1377))

## [0.13.6](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.5...v0.13.6) - 2026-06-05

### Added

- *(schema)* Stabilize optional message IDs ([#1372](https://github.com/agentclientprotocol/agent-client-protocol/pull/1372))
- *(schema)* Stabilize session usage updates ([#1371](https://github.com/agentclientprotocol/agent-client-protocol/pull/1371))
- *(schema)* Stabilize session/delete ([#1370](https://github.com/agentclientprotocol/agent-client-protocol/pull/1370))
- *(unstable-v2)* Remove MCP SSE transport and make stdio opt-in ([#1368](https://github.com/agentclientprotocol/agent-client-protocol/pull/1368))
- *(unstable-v2)* Clean up capability objects ([#1367](https://github.com/agentclientprotocol/agent-client-protocol/pull/1367))
- *(unstable-v2)* Require message IDs in v2 chunks ([#1352](https://github.com/agentclientprotocol/agent-client-protocol/pull/1352))
- *(unstable-v2)* Adopt plan_update as v2 plan shape ([#1347](https://github.com/agentclientprotocol/agent-client-protocol/pull/1347))
- *(unstable-v2)* Remove v2 client filesystem and terminal surface ([#1346](https://github.com/agentclientprotocol/agent-client-protocol/pull/1346))

### Fixed

- *(unstable)* Fix plan capability key ([#1369](https://github.com/agentclientprotocol/agent-client-protocol/pull/1369))

### Other

- *(rfd)* Add JSON-RPC batch guidance for v2 ([#1348](https://github.com/agentclientprotocol/agent-client-protocol/pull/1348))
- *(rfd)* Split end-turn token usage from session usage ([#1345](https://github.com/agentclientprotocol/agent-client-protocol/pull/1345))
- *(rfd)* Clarify agent-owned message IDs in RFDs ([#1344](https://github.com/agentclientprotocol/agent-client-protocol/pull/1344))
- *(deps)* bump the minor group with 5 updates ([#1341](https://github.com/agentclientprotocol/agent-client-protocol/pull/1341))
- Render feature docs in docs.rs ([#1331](https://github.com/agentclientprotocol/agent-client-protocol/pull/1331))

## [0.13.5](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.4...v0.13.5) - 2026-06-01

### Added

- *(schema)* Experiment annotating lenient deserialize opportunities ([#1328](https://github.com/agentclientprotocol/agent-client-protocol/pull/1328))
- Stabilize additionalDirectories for sessions ([#1327](https://github.com/agentclientprotocol/agent-client-protocol/pull/1327))
- *(unstable)* Remove unstable session model API ([#1325](https://github.com/agentclientprotocol/agent-client-protocol/pull/1325))
- *(unstable-v2)* Remove dedicated session modes and models apis from v2 ([#1324](https://github.com/agentclientprotocol/agent-client-protocol/pull/1324))
- *(unstable)* Add v2 enum extension RFD and fallbacks ([#1304](https://github.com/agentclientprotocol/agent-client-protocol/pull/1304))

### Other

- Move existing protocol docs to v1 ([#1326](https://github.com/agentclientprotocol/agent-client-protocol/pull/1326))
- Add some draft v2 protocol docs and schema ([#1306](https://github.com/agentclientprotocol/agent-client-protocol/pull/1306))

## [0.13.4](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.3...v0.13.4) - 2026-05-27

### Added

- *(unstable)* Add unstable plan operations ([#1299](https://github.com/agentclientprotocol/agent-client-protocol/pull/1299))

## [0.13.3](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.2...v0.13.3) - 2026-05-22

### Added

- Stabilize logout method ([#1273](https://github.com/agentclientprotocol/agent-client-protocol/pull/1273))

### Fixed

- *(unstable)* Rename provider method types to singular ([#1272](https://github.com/agentclientprotocol/agent-client-protocol/pull/1272))

### Other

- *(rfd)* Move additional directories RFD to Preview ([#1276](https://github.com/agentclientprotocol/agent-client-protocol/pull/1276))
- Add schema download note to schema page ([#1269](https://github.com/agentclientprotocol/agent-client-protocol/pull/1269))
- *(deps)* bump num-conv from 0.2.1 to 0.2.2 in the minor group ([#1244](https://github.com/agentclientprotocol/agent-client-protocol/pull/1244))
- Set minimum supported Rust version ([#1232](https://github.com/agentclientprotocol/agent-client-protocol/pull/1232))
- Document ACP versioning semantics ([#1229](https://github.com/agentclientprotocol/agent-client-protocol/pull/1229))

## [0.13.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.1...v0.13.2) - 2026-05-17

### Fixed

- *(unstable)* Update additionalDirectories guidance ([#1227](https://github.com/agentclientprotocol/agent-client-protocol/pull/1227))

## [0.13.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.13.0...v0.13.1) - 2026-05-16

### Added

- *(unstable)* Add unstable session delete support ([#1216](https://github.com/agentclientprotocol/agent-client-protocol/pull/1216))

## [0.13.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.12.2...v0.13.0) - 2026-05-12

### Added

- *(unstable)* Add experimental MCP-over-ACP message types ([#1185](https://github.com/agentclientprotocol/agent-client-protocol/pull/1185))

### Other

- add unstable mcp-over-acp additions to the schema ([#1173](https://github.com/agentclientprotocol/agent-client-protocol/pull/1173))
- *(deps)* bump the minor group with 3 updates ([#1178](https://github.com/agentclientprotocol/agent-client-protocol/pull/1178))
- *(deps)* bump the minor group with 2 updates ([#1121](https://github.com/agentclientprotocol/agent-client-protocol/pull/1121))
- *(unstable)* Start setting up v2 Schema scaffolding for experimentation ([#1099](https://github.com/agentclientprotocol/agent-client-protocol/pull/1099))
- reorganize to v1 module ([#1094](https://github.com/agentclientprotocol/agent-client-protocol/pull/1094))

## [0.12.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.12.1...v0.12.2) - 2026-04-23

### Added

- Stabilize session/close ([#1062](https://github.com/agentclientprotocol/agent-client-protocol/pull/1062))
- Stabilize session/resume ([#1051](https://github.com/agentclientprotocol/agent-client-protocol/pull/1051))

## [0.12.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.12.0...v0.12.1) - 2026-04-21

### Other

- *(unstable)* Remove RequiredNullable dead code ([#1026](https://github.com/agentclientprotocol/agent-client-protocol/pull/1026))
- Optional current provider ([#1021](https://github.com/agentclientprotocol/agent-client-protocol/pull/1021))

## [0.12.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.7...v0.12.0) - 2026-04-17

### Added

- *(rust-only)* Remove unused RPC message schema types (schema.json unchanged) ([#1009](https://github.com/agentclientprotocol/agent-client-protocol/pull/1009))
- *(rust-only)* better tolerate malformed optional fields in deserialization ([#1006](https://github.com/agentclientprotocol/agent-client-protocol/pull/1006))

### Fixed

- *(rpc)* preserve '_' prefix for extension methods and reject empty ext ([#883](https://github.com/agentclientprotocol/agent-client-protocol/pull/883))

## [0.11.7](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.6...v0.11.7) - 2026-04-15

### Added

- *(unstable)* Initial implementation of providers ([#899](https://github.com/agentclientprotocol/agent-client-protocol/pull/899))

### Other

- *(rfd)* Move session/close to Preview ([#970](https://github.com/agentclientprotocol/agent-client-protocol/pull/970))
- *(rfd)* Move session/resume to Preview ([#969](https://github.com/agentclientprotocol/agent-client-protocol/pull/969))

## [0.11.6](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.5...v0.11.6) - 2026-04-14

### Fixed

- *(unstable)* Move elicitation scope into mode variants ([#966](https://github.com/agentclientprotocol/agent-client-protocol/pull/966))

## [0.11.5](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.4...v0.11.5) - 2026-04-09

### Added

- *(unstable)* elicitation for session, tool call, and requests ([#792](https://github.com/agentclientprotocol/agent-client-protocol/pull/792))

## [0.11.4](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.3...v0.11.4) - 2026-03-28

### Added

- *(unstable)* initial unstable nes implementation ([#754](https://github.com/agentclientprotocol/agent-client-protocol/pull/754))
- *(unstable)* initial additional directories implementation ([#838](https://github.com/agentclientprotocol/agent-client-protocol/pull/838))

### Other

- properly interpolate variables in generate.rs error messages ([#862](https://github.com/agentclientprotocol/agent-client-protocol/pull/862))
- add tests for content file ([#850](https://github.com/agentclientprotocol/agent-client-protocol/pull/850))
- Update README.md ([#836](https://github.com/agentclientprotocol/agent-client-protocol/pull/836))

## [0.11.3](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.2...v0.11.3) - 2026-03-18

### Added

- *(unstable)* More robust schema for elicitation types ([#771](https://github.com/agentclientprotocol/agent-client-protocol/pull/771))
- *(unstable)* initial implementation for the logout method capability ([#751](https://github.com/agentclientprotocol/agent-client-protocol/pull/751))
- *(rust-only)* Add meta getter for AuthMethod enum ([#725](https://github.com/agentclientprotocol/agent-client-protocol/pull/725))

### Other

- initial implementation: elicitation ([#769](https://github.com/agentclientprotocol/agent-client-protocol/pull/769))

## [0.11.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.1...v0.11.2) - 2026-03-11

### Fixed

- *(unstable)* Complete session/stop → session/close rename ([#724](https://github.com/agentclientprotocol/agent-client-protocol/pull/724))

### Other

- Update ecosystem docs for new clients and libraries ([#715](https://github.com/agentclientprotocol/agent-client-protocol/pull/715))

## [0.11.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.11.0...v0.11.1) - 2026-03-09

### Added

- *(unstable)* Remove unused auth_methods from Error type ([#708](https://github.com/agentclientprotocol/agent-client-protocol/pull/708))
- Stabilize session/list and session_info_update ([#705](https://github.com/agentclientprotocol/agent-client-protocol/pull/705))
- *(unstable)* Rename unstable session/stop method to session/close ([#701](https://github.com/agentclientprotocol/agent-client-protocol/pull/701))
- *(unstable)* Add config option type for boolean on/off toggles ([#576](https://github.com/agentclientprotocol/agent-client-protocol/pull/576))

### Other

- *(rfd)* Move initial registry RFD to completed ([#706](https://github.com/agentclientprotocol/agent-client-protocol/pull/706))
- *(deps)* bump quote from 1.0.44 to 1.0.45 in the minor group ([#698](https://github.com/agentclientprotocol/agent-client-protocol/pull/698))

## [0.11.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.8...v0.11.0) - 2026-03-04

### Added

- *(unstable)* implementation for unstable session/stop ([#583](https://github.com/agentclientprotocol/agent-client-protocol/pull/583))
- *(unstable)* implement message id rfd ([#581](https://github.com/agentclientprotocol/agent-client-protocol/pull/581))
- *(unstable)* Initial support for various auth methods ([#588](https://github.com/agentclientprotocol/agent-client-protocol/pull/588))

### Fixed

- Align struct naming and documentation ([#637](https://github.com/agentclientprotocol/agent-client-protocol/pull/637))
- remove duplicate word typos across docs and source ([#606](https://github.com/agentclientprotocol/agent-client-protocol/pull/606))
- use impl IntoOption<Meta> for CancelRequestNotification::meta() ([#467](https://github.com/agentclientprotocol/agent-client-protocol/pull/467))
- avoid redundant JSON validation in extension notification decoding ([#459](https://github.com/agentclientprotocol/agent-client-protocol/pull/459))

### Other

- Clean up some builder pattern inconsistencies ([#635](https://github.com/agentclientprotocol/agent-client-protocol/pull/635))
- fix incomplete sentence in KillTerminalCommandRequest doc comment ([#608](https://github.com/agentclientprotocol/agent-client-protocol/pull/608))
- *(deps)* bump the minor group with 2 updates ([#563](https://github.com/agentclientprotocol/agent-client-protocol/pull/563))
- *(deps)* bump strum from 0.27.2 to 0.28.0 ([#564](https://github.com/agentclientprotocol/agent-client-protocol/pull/564))
- *(deps)* bump the minor group with 3 updates ([#518](https://github.com/agentclientprotocol/agent-client-protocol/pull/518))
- *(deps)* bump the minor group with 4 updates ([#480](https://github.com/agentclientprotocol/agent-client-protocol/pull/480))

## [0.10.8](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.7...v0.10.8) - 2026-02-04

### Added

- Stabilize Session Config Options ([#411](https://github.com/agentclientprotocol/agent-client-protocol/pull/411))
- *(unstable)* Add unstable support for session usage ([#454](https://github.com/agentclientprotocol/agent-client-protocol/pull/454))

## [0.10.7](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.6...v0.10.7) - 2026-01-15

### Fixed

- *(schema)* Add missing titles for enum variants in schema ([#384](https://github.com/agentclientprotocol/agent-client-protocol/pull/384))
- *(unstable)* Add missing session capabilities builder method ([#380](https://github.com/agentclientprotocol/agent-client-protocol/pull/380))
- *(unstable)* Add copy to SessionConfigOptionCategory ([#368](https://github.com/agentclientprotocol/agent-client-protocol/pull/368))

### Other

- *(rfd)* Session Config Options to Preview stage ([#378](https://github.com/agentclientprotocol/agent-client-protocol/pull/378))
- *(deps)* bump the minor group with 5 updates ([#375](https://github.com/agentclientprotocol/agent-client-protocol/pull/375))

## [0.10.6](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.5...v0.10.6) - 2026-01-09

### Added

- *(unstable)* Add a category to session config options ([#366](https://github.com/agentclientprotocol/agent-client-protocol/pull/366))
- *(unstable)* Add a request cancelled error constructor ([#347](https://github.com/agentclientprotocol/agent-client-protocol/pull/347))

### Fixed

- *(error)* Add human readable titles for error code variants ([#367](https://github.com/agentclientprotocol/agent-client-protocol/pull/367))

### Other

- *(deps)* bump the minor group with 2 updates ([#362](https://github.com/agentclientprotocol/agent-client-protocol/pull/362))
- *(deps)* bump the minor group across 1 directory with 7 updates ([#358](https://github.com/agentclientprotocol/agent-client-protocol/pull/358))

## [0.10.5](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.4...v0.10.5) - 2025-12-17

### Added

- *(unstable)* Make constructing SessionConfigSelects on the Rust side nicer ([#343](https://github.com/agentclientprotocol/agent-client-protocol/pull/343))

## [0.10.4](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.3...v0.10.4) - 2025-12-16

### Added

- *(unstable)* Draft implementation of session config options ([#339](https://github.com/agentclientprotocol/agent-client-protocol/pull/339))

## [0.10.3](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.2...v0.10.3) - 2025-12-15

### Added

- *(unstable)* add SessionInfoUpdate to SessionUpdate enum ([#334](https://github.com/agentclientprotocol/agent-client-protocol/pull/334))
- *(rust-only)* Introduce MaybeUndefined type to allow for distinguishing between null and undefined ([#337](https://github.com/agentclientprotocol/agent-client-protocol/pull/337))

## [0.10.2](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.1...v0.10.2) - 2025-12-11

### Added

- *(unstable)* add cwd and mcp_servers to session/fork ([#333](https://github.com/agentclientprotocol/agent-client-protocol/pull/333))
- *(unstable)* Draft implementation of session/resume ([#324](https://github.com/agentclientprotocol/agent-client-protocol/pull/324))

## [0.10.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.10.0...v0.10.1) - 2025-12-09

### Added

- *(unstable)* Draft implementation of `$/cancel_request` notification ([#303](https://github.com/agentclientprotocol/agent-client-protocol/pull/303))

### Fixed

- *(schema)* Add title field back ([#321](https://github.com/agentclientprotocol/agent-client-protocol/pull/321))

## [0.10.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.9.1...v0.10.0) - 2025-12-06

This release mostly contains several nice quality-of-life improvements for the Rust version of the schema, as well as an unstable draft implementation of session/fork for people to start trying out.

### Added

- *(rust-only)* More convenient builder method params ([#313](https://github.com/agentclientprotocol/agent-client-protocol/pull/313))
- *(unstable)* Draft implementation of session/fork ([#311](https://github.com/agentclientprotocol/agent-client-protocol/pull/311))
- *(rust-only)*: Provide nicer interface to `ErrorCode` and add them to the docs ([#301](https://github.com/agentclientprotocol/agent-client-protocol/pull/301))

### Fixed

- *(rust)* Make new methods consistent for all id params ([#306](https://github.com/agentclientprotocol/agent-client-protocol/pull/306))

### Other

- Bump the minor group with 2 updates ([#310](https://github.com/agentclientprotocol/agent-client-protocol/pull/310))
- *(rust)* Move to a more typical rust lib setup ([#299](https://github.com/agentclientprotocol/agent-client-protocol/pull/299))

## [0.9.1](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.9.0...v0.9.1) - 2025-12-01

### Fixed

- Remove incorrect discriminator on `McpServer` type ([#292](https://github.com/agentclientprotocol/agent-client-protocol/pull/292))

## [0.9.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.8.0...v0.9.0) - 2025-12-01

This release defines the `_meta` properties in the schema as intended and currently used, which is always an object of key/value pairs, with string keys and arbitrary values.

While this is how everyone is using them, it became clear in code generation that the types weren't quite matching up to the expected usage. This should alleviate some extra checks on the implementer side.

### Added

- [**breaking**] Provide clearer schema for \_meta properties ([#290](https://github.com/agentclientprotocol/agent-client-protocol/pull/290))

## [0.8.0](https://github.com/agentclientprotocol/agent-client-protocol/compare/v0.7.0...v0.8.0) - 2025-11-28

Some follow-up changes from 0.7.0. Most of the changes were in the Rust schema to make things a bit easier to work with.

However, there were some further cleanups to the JSON schema to remove some $ref indirection where possible to have the schema be a bit flatter.

There are also some fixes that were causing issues with code generators related to Extension methods, these now have concrete types in the schema as well.

**Rust**: There are some breaking changes to the `OutgoingMessage` types and other low-level RPC types to make them generate clearer JSON schema representations. Likely these are only used by SDKs, but they moved to tuple enum variants.

Also, rather than having free-floating `V0` and `V1` constants, these are now associated constants on the `ProtocolVersion` type itself.

### Fixed

- Broken doctest and test in CI ([#267](https://github.com/agentclientprotocol/agent-client-protocol/pull/267))

### Other

- Remove some nesting of the JSON schema ([#278](https://github.com/agentclientprotocol/agent-client-protocol/pull/278))
- Easier ids in constructors ([#275](https://github.com/agentclientprotocol/agent-client-protocol/pull/275))
- Exhaustive RPC types ([#272](https://github.com/agentclientprotocol/agent-client-protocol/pull/272))
- Easier `new` methods for ExtRequest + ExtNotification ([#271](https://github.com/agentclientprotocol/agent-client-protocol/pull/271))
- Protocol Version constants ([#270](https://github.com/agentclientprotocol/agent-client-protocol/pull/270))
- Cleanup Rust example from schema docs ([#269](https://github.com/agentclientprotocol/agent-client-protocol/pull/269))
- Introduce helper methods to get the corresponding method name of a ([#268](https://github.com/agentclientprotocol/agent-client-protocol/pull/268))

## 0.7.0 (2025-11-25)

This is a big release as we move towards a v1.0 release of the JSON Schema.

This should be the final form, we just want to go through the motions of upgrading all of the SDKs to verify no further changes are needed.

**NOTE: The Protocol version is already, and remains, `1`. This is just for the JSON Schema itself.** There are no breaking changes to the protocol, we just reworked the schema representation to be more compliant with code generation tooling for the various SDKs.

We also now have two variants of the schema attached to the release:

**Stable**

- schema.json
- meta.json

**Unstable**

- schema.unstable.json
- meta.unstable.json

As we have more [RFD](https://agentclientprotocol.com/rfds/about) implementations in progress, this will allow us to iterate on the schema without requiring SDKs to churn through the changes.

For SDK authors, it is important if you use the unstable version, to make sure the unstable features are behind a flag of some kind with clear direction to your users about the state of these features. But this will also allow teams to start testing the unstable features and provide feedback to the RFD authors.

### Rust

The Rust crate, `agent-client-protocol-schema` has major breaking changes. All exported type are now marked as `#[non_exhaustive]`. Since the schema itself is JSON, and we can introduce new fields and variants in a non-breaking way, we wanted to allow for the same behavior in the Rust library.

All enum variants are also tuple variants now, with their own structs. This made it nicer to represent in the JSON Schema, and also made sure we have `_meta` fields on all variants.

This upgrade will likely come with a lot of compilation errors, but ideally upgrading will be more painless in the future.

## 0.6.3 (2025-10-30)

### Protocol

- Add `discriminator` fields to the schema.json for tagged enums to aid with code generation in language tooling.

## 0.6.2 (2025-10-24)

### Protocol

Fix incorrectly named `_meta` field on `SetSessionModeResponse`

## 0.6.1 (2025-10-24)

### Protocol

- No changes

### Rust

- Make `Implementation` fields public

## 0.6.0 (2025-10-24)

### Protocol

- Add ability for agents and clients to provide information about their implementation https://github.com/agentclientprotocol/agent-client-protocol/pull/192

## 0.5.0 (2025-10-23)

### Protocol

- JSON Schema: More consistent inlining for enum representations to fix issues with code generation in language tooling.
- Provide more schema-level information about JSON-RPC format.
- Provide missing `_meta` fields on certain enum variants.

### Rust

- More consistent enum usage. Enums are always either newtype or struct variants within a single enum, not mixed.

## 0.4.11 (2025-10-20)

### Protocol

- No changes

### Rust

- Make id types easier to create and add `PartialEq` and `Eq` impls for as many types as possible.

## 0.4.10 (2025-10-16)

### Protocol

- No changes

### Rust

- Export `Result` type with a default of `acp::Error`

## 0.4.9 (2025-10-13)

- Fix schema publishing

## 0.4.8 (2025-10-13)

- Fix publishing

## 0.4.7 (2025-10-13)

### Protocol

- Schema uploaded to GitHub releases

### Rust

- SDK has moved to https://github.com/agentclientprotocol/rust-sdk
- Start publishing schema types to crates.io: https://crates.io/crates/agent-client-protocol-schema

## 0.4.6 (2025-10-10)

### Protocol

- No changes

### Rust

- Fix: support all valid JSON-RPC ids (int, string, null)

## 0.4.5 (2025-10-02)

### Protocol

- No changes

### Typescript

- **Unstable** initial support for model selection.

## 0.4.4 (2025-09-30)

### Protocol

- No changes

### Rust

- Provide default trait implementations for optional capability-based `Agent` and `Client` methods.

### Typescript

- Correctly mark capability-based `Agent` and `Client` methods as optional.

## 0.4.3 (2025-09-25)

### Protocol

- Defined `Resource not found` error type as code `-32002` (same as MCP)

### Rust

- impl `Agent` and `Client` for `Rc<T>` and `Arc<T>` where `T` implements either trait.

## 0.4.2 (2025-09-22)

### Rust

**Unstable** fix missing method for model selection in Rust library.

## 0.4.1 (2025-09-22)

### Protocol

**Unstable** initial support for model selection.

## 0.4.0 (2025-09-17)

### Protocol

No changes.

### Rust Library

- Make `Agent` and `Client` dyn compatible (you'll need to annotate them with `#[async_trait]`) [#97](https://github.com/agentclientprotocol/agent-client-protocol/pull/97)
- `ext_method` and `ext_notification` methods are now more consistent with the other trait methods [#95](https://github.com/agentclientprotocol/agent-client-protocol/pull/95)
  - There are also distinct types for `ExtRequest`, `ExtResponse`, and `ExtNotification`
- Rexport `serde_json::RawValue` for easier use [#95](https://github.com/agentclientprotocol/agent-client-protocol/pull/95)

### Typescript Library

- Use Stream abstraction instead of raw byte streams [#93](https://github.com/agentclientprotocol/agent-client-protocol/pull/93)
  - Makes it easier to use with websockets instead of stdio
- Improve type safety for method map helpers [#94](https://github.com/agentclientprotocol/agent-client-protocol/pull/94)
