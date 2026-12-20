# Horizon Rust Mod Port

A Rust-first discovery, analysis and reimplementation toolkit for bringing permitted Minecraft Java-mod functionality to Horizon.

> This project does not mechanically translate arbitrary Java bytecode into equivalent Rust. Java JARs are untrusted: static inspection never executes them, and optional runtime tracing executes the selected mod only inside a disposable network-isolated container. Runtime evidence is partial; behavior must still be deliberately reimplemented against Horizon's Rust mod API, then built and checked with the official Horizon toolchain.

## Current status

- [x] Modrinth project search workflow.
- [x] Selected-version download and static JAR inspection workflow.
- [x] Rust CLI for search and bounded metadata extraction (64 KiB per metadata file; archive entry limit).
- [x] Rust unit tests for common loader metadata recognition.
- [x] CI workflow for Rust formatting, tests and build.
- [x] Official Horizon content-package smoke-test workflow added.
- [x] Bounded Java AST, method-call evidence, event-hook hints and feature classification.
- [x] Jade 26.3-fabric source analysis workflow (static-only; result is an Actions artifact).
- [x] Bounded ASM Java runtime trace agent with a passing headless JVM fixture test.
- [x] Bounded ASM bytecode inventory for class/method signatures, annotations, field accesses, method calls and invokedynamic sites, including recursively scanned nested JARs (depth 2).
- [x] One-click workflow source repository download, Java AST inventory, license/dependency evidence and static risk classification.
- [x] Optional isolated headless Fabric dedicated-server startup trace (EULA-gated; server-side startup/idle coverage only).
- [x] Optional isolated headless Minecraft client boot/world-load smoke test for supported Fabric/Forge/NeoForge versions (EULA-gated; no feature-specific gameplay assertions yet).
- [x] Recursive required Modrinth dependency provisioning with checksum verification, depth/count/size bounds and project-version conflict detection for the optional client smoke test.
- [ ] Feature-specific headless client gameplay harness and deterministic player-action replay (the current client stage only boots and loads a test world).
- [ ] Non-Modrinth dependency acquisition, full semantic data-flow and compiler-grade bytecode analysis.
- [ ] Compiler-grade cross-file symbol resolution, data-flow and runtime semantics.
- [ ] Rust code-port scaffolding against a pinned Horizon SDK.
- [ ] Feature-by-feature reimplementation, runtime tests and final package validation.

## Horizon compatibility

Horizon uses `.hmod` packages for content, native Rust and WebAssembly mods. Java Forge/Fabric/NeoForge JARs do not run directly on Horizon. Assets and declarative data may be reusable; Java behavior must be reimplemented using the Horizon Rust API.

See [docs/HORIZON_TARGET.md](docs/HORIZON_TARGET.md) for the verified package workflow, [docs/PORTING_WORKFLOW.md](docs/PORTING_WORKFLOW.md) for the staged process, and [docs/JAVA_AST_ANALYSIS.md](docs/JAVA_AST_ANALYSIS.md) for AST analysis details. See [docs/JAVA_RUNTIME_TRACE.md](docs/JAVA_RUNTIME_TRACE.md) for the headless runtime tracing design and its coverage boundaries.

## Repository layout

- `crates/horizon-port`: Rust discovery and inspection CLI.
- `.github/workflows/search-java-mod.yml`: Modrinth search.
- `.github/workflows/inspect-selected-mod.yml`: selected version inspection.
- `.github/workflows/ci.yml`: Rust format, test and build checks.
- `.github/workflows/horizon-package-smoke.yml`: official content-package smoke test.
- `docs/`: porting, safety and Horizon integration notes.

## Local development

The discovery CLI uses a stable Rust toolchain:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo build --workspace
cargo run -p horizon-port -- --help
```

## One-click assessment and Rust scaffold

Run **One-click Java mod assessment and Rust scaffold** in GitHub Actions. Enter a Modrinth search query (or an exact project ID), Minecraft version, source loader and desired Horizon Rust template. The workflow ranks up to 50 Modrinth search results by Modrinth relevance score (with follows and downloads as deterministic tie-breakers), then selects the highest-ranked project that has a published version matching the exact game version and loader. The handoff includes candidate-ranking.json and records the selection method and rank in selected-project.json. It also includes workflow-stage-status.json so failures and skipped optional stages remain visible even when the handoff job completes. It downloads that exact version, resolves the Modrinth source URL, and when a public GitHub source repository is available downloads its bounded source archive for Rust/Tree-sitter Java AST analysis. It also collects license and dependency-manifest evidence, classifies obvious static risks (missing license evidence, Mixin/access wideners, native libraries and service-loader extensions), creates an official Horizon Rust scaffold, and uploads a ZIP handoff with the reports and scaffold.

For Fabric, the workflow can also provision a temporary headless dedicated server from the official Mojang version metadata and Fabric installer. The workflow asks the initiator to explicitly accept the Minecraft EULA before creating that server. The original mod runs in disposable Docker containers with networking disabled, read-only container root, no Linux capabilities, bounded CPU/memory and no repository write permission. The client stage uses a virtual X display and a boot/world-load harness; it does not yet replay Jade-specific HUD or player actions. It recursively provisions required Modrinth dependencies with hash verification, bounded depth/count/size, and detects conflicting versions requested for the same project. Non-Modrinth or unresolved dependencies remain visible for manual review. An ASM Java agent records bounded method entry/exit/throw events for package prefixes inferred from the selected mod JAR. This first runtime pass covers server startup and idle only; it does not exercise player actions, client HUD/rendering, or prove all code paths. Quilt/Forge/NeoForge currently receive static inspection only.

This is the current one-run discovery and assessment path. The output is deliberately labelled **scaffold only**: it is not a finished port and is not an importable .hmod. The workflow executes Java bytecode only in the described disposable network-isolated container when the EULA gate is accepted. It does not execute Gradle/Maven build scripts or embedded installers. Dynamic traces cover only paths actually reached by the headless server; client-side behavior, complete dependency/license auditing, feature-by-feature Rust implementation, and game parity tests remain unfinished. Those gates must be completed before a real .hmod can be built and called importable. A generic Java mod cannot safely or correctly be converted into an equivalent Rust mod by a single mechanical code-generation step.

## Search and select

Run **Search Java mods** from GitHub Actions and provide a query. Download the `mod-search-results` artifact, choose a project and exact version, then run **Inspect selected mod** with the project ID and version ID.

GitHub's `workflow_dispatch` inputs cannot populate a live dropdown from a previous API response, so the current workflow uses two runs: search first, select second.

## Important limitations

- CurseForge search is not yet implemented; it requires a user-provided API key stored as a GitHub Actions secret.
- Static inspection does not prove behavioral compatibility.
- The official Horizon toolchain is required for a valid `.hmod`; this repository must not invent manifest fields or SDK APIs.
- Native code is trusted code, not sandboxed. WASM is sandboxed but may not expose every API.

## License

The tooling in this repository is MIT-licensed. This does not change the license of any third-party mod selected for porting; each source project must be reviewed separately.


## Analysis safety and report limitations

The inspector performs static ZIP/JAR inspection only. It does not execute Java bytecode, Gradle/Maven builds, embedded scripts, or downloaded dependencies. Its license and dependency findings are metadata hints, not a complete legal or compatibility audit. See [the analysis report contract](docs/ANALYSIS_REPORT.md) and [Java AST analysis notes](docs/JAVA_AST_ANALYSIS.md) for report fields, static-analysis boundaries and next milestones.
