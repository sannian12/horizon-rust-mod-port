# Jade 26.3 → Rust porting roadmap

## Evidence baseline

Generated from the official Snownee/Jade source branch 26.3-fabric by workflow run [50600131483](https://github.com/sannian12/horizon-rust-mod-port/actions/runs/50600131483), commit 65e0c626137cc5a3d6f03df2c01777c167e9101e.

| Measure | Result |
|---|---:|
| Archive entries | 555 |
| Java source files | 358 |
| Parsed Java source files | 358 |
| Type declarations | 441 |
| Methods / constructors | 2,546 |
| Static call-expression records | 10,638 |
| Event-like static hints | 462 |
| Imports | 4,355 |
| Feature evidence records | 1,321 |
| Syntax-error files | 3 |
| Oversize files skipped | 0 |

Feature evidence is keyword-based source-line evidence, not a count of implemented features or proof of runtime behavior. The 3 syntax-error files are recorded in the JSON report; parser diagnostics are being added so the next run can identify the first error location in each file.

The inspected Fabric metadata declares Minecraft >=26.3, Fabric API >=0.160.3, and CC-BY-NC-SA-4.0. This is a metadata observation, not a full legal review. Before redistributing a port, preserve attribution and notices, comply with the non-commercial and share-alike conditions, and review the complete license text plus bundled dependency licenses.

## Feature map from static evidence

| Area | Evidence records | Rust implementation workstream |
|---|---:|---|
| HUD / overlay rendering | 188 | Tooltip layout, anchors, render passes, text/icons, scaling |
| Configuration / preferences | 188 | Typed config schema, persistence, profiles, option UI |
| Registry / extension API | 185 | Provider registry, plugin discovery, ordering and overrides |
| Networking / synchronization | 172 | Request/response protocol, codecs, server/client state |
| Block / world inspection | 156 | Raycast target, block state/entity and world context |
| Entity inspection | 123 | Entity snapshot, health/armor/variant and ownership providers |
| Item / inventory inspection | 97 | Item stacks, inventory/container and held-item providers |
| Event-driven lifecycle | 92 | Client/server lifecycle and event subscription |
| Fluid / energy integrations | 46 | Optional storage capability adapters |
| Commands / permissions | 30 | Debug/admin command surface and permission checks |
| Server-side data access | 24 | Authoritative data collection and privacy/visibility rules |
| Mixin / bytecode injection | 20 | Host API hooks replacing Fabric/Mixin interception |

These counts overlap: a source line may contribute to multiple feature categories. Compatibility API shims and source files outside the primary Jade package must be separated from Jade-owned implementation before assigning porting priority.

## Proposed Rust crate boundaries

The boundaries below are a design target, not a claim that the Horizon SDK already exposes these APIs.

- jade-core: lifecycle, plugin registry, provider ordering, shared identifiers and context.
- jade-world: block/entity/item snapshots and safe world-query abstractions.
- jade-providers: core, vanilla, accessibility and universal provider implementations.
- jade-network: protocol messages, codecs, request throttling and synchronization.
- jade-render: tooltip composition, layout, text/icon/item/fluid/progress elements.
- jade-config: typed settings, profiles, persistence and migration.
- jade-compat: optional integrations (for example JEI/REI/ModMenu equivalents) behind feature gates.
- jade-host: the narrow adapter to verified Horizon Rust SDK APIs.
- jade-tests: deterministic fixtures, protocol tests, provider parity tests and golden UI/layout cases.

## Implementation order and acceptance gates

### 0. Host SDK and packaging contract — blocking gate

- Verify the official Horizon Rust SDK version, supported targets, lifecycle hooks, rendering, world access, networking, configuration storage and package manifest.
- Verify the official .hmod packaging command and Android ARM64 target support from SDK documentation or a real SDK toolchain.
- Build a minimal no-op Rust mod and install/load it in the target Rust Minecraft runtime.
- Do not invent host APIs or report an .hmod build until the real toolchain produces and validates one.

### 1. Core runtime and provider registry

- Reconstruct Jade entry points and plugin registration from Jade.java, JadeClient.java, CorePlugin, VanillaPlugin, UniversalPlugin and AccessibilityPlugin.
- Implement stable provider IDs, ordering, enable/disable state, target matching and client/server boundaries.
- Acceptance: registry fixture tests match the source registration inventory and deterministic provider ordering.

### 2. Target acquisition and data providers

- Implement block/entity target acquisition, distance checks, block face, object/mod name and common vanilla details.
- Add server-authoritative data requests only where the original behavior requires server data.
- Acceptance: fixture-based parity tests for each provider, including no-target, out-of-range, hidden/disabled and missing-data cases.

### 3. Network and synchronization

- Map each Jade request/response packet and handshake to explicit Rust message types.
- Preserve validation, bounds, permission checks, version negotiation and rate limits.
- Acceptance: serialization round trips, malformed-packet rejection and client/server integration tests.

### 4. Tooltip UI and configuration

- Port the element model (text, item, fluid, health, progress, sprite, spacing and box/layout elements), then tooltip composition and positioning.
- Port config options, key bindings, profiles and persistence after the core UI host APIs are proven.
- Acceptance: golden layout/render snapshots across GUI scales, screen edges, localization and long text.

### 5. Compatibility, mixin replacement and polish

- Replace each Mixin behavior with an equivalent supported host hook; if no equivalent exists, document the feature as blocked rather than silently dropping it.
- Keep third-party integrations optional and isolated behind feature flags.
- Acceptance: integration matrix and regression tests for every supported optional dependency.

### 6. Release validation

- Run format, clippy, unit, integration and target-specific build checks.
- Produce the .hmod, inspect its manifest and contents, install it in the target runtime, and execute an in-game smoke/regression suite.
- Publish a feature matrix marking each behavior as parity-tested, partial, unsupported or not yet tested.

## Current risks and accuracy limits

1. Tree-sitter parses syntax; it is not a Java compiler or runtime. Current call resolution is heuristic and does not resolve overloads, full types, inheritance, dynamic dispatch or reflection.
2. Event and feature labels are keyword heuristics. They are navigation aids, not a complete semantic inventory.
3. Fabric, Minecraft, Mixin and optional-mod APIs must be mapped to real Horizon APIs; matching names do not imply matching semantics.
4. A successful horizon-port build validates the analysis tool only. It does not validate a Rust Jade implementation or .hmod.
5. The declared CC BY-NC-SA 4.0 terms are a material release constraint. Keep source attribution, license and notices with the port; obtain a proper license review before commercial distribution.

## Next analyzer improvements

- Emit first Tree-sitter error node, line, column and source excerpt for each syntax-error file.
- Distinguish Jade-owned packages from bundled compatibility API shims and third-party source.
- Build a package/type/import index before improving call resolution.
- Recognize Fabric entry points, Jade plugin interfaces, provider interfaces, Mixin targets and packet types explicitly.
- Emit a traceable per-feature source inventory with confidence and unresolved dependencies.
