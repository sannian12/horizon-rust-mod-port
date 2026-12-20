# Horizon Rust Mod Port

A Rust-first discovery, analysis and reimplementation toolkit for bringing permitted Minecraft Java-mod functionality to Horizon.

> This project does not mechanically translate arbitrary Java bytecode into equivalent Rust. Java JARs are untrusted source artifacts for static inspection only. Runtime behavior must be deliberately reimplemented against Horizon's Rust mod API, then built and checked with the official Horizon toolchain.

## Current status

- [x] Modrinth project search workflow.
- [x] Selected-version download and static JAR inspection workflow.
- [x] Rust CLI for search and bounded metadata extraction (64 KiB per metadata file; archive entry limit).
- [x] Rust unit tests for common loader metadata recognition.
- [x] CI workflow for Rust formatting, tests and build.\n- [x] Official Horizon content-package smoke-test workflow added.
- [x] Bounded Java AST, method-call evidence, event-hook hints and feature classification.\n- [x] Jade 26.3-fabric source analysis workflow (static-only; result is an Actions artifact).\n- [ ] Compiler-grade cross-file symbol resolution, data-flow and runtime semantics.
- [ ] Rust code-port scaffolding against a pinned Horizon SDK.
- [ ] Feature-by-feature reimplementation, runtime tests and final package validation.

## Horizon compatibility

Horizon uses `.hmod` packages for content, native Rust and WebAssembly mods. Java Forge/Fabric/NeoForge JARs do not run directly on Horizon. Assets and declarative data may be reusable; Java behavior must be reimplemented using the Horizon Rust API.

See [docs/HORIZON_TARGET.md](docs/HORIZON_TARGET.md) for the verified package workflow, [docs/PORTING_WORKFLOW.md](docs/PORTING_WORKFLOW.md) for the staged process, and [docs/JAVA_AST_ANALYSIS.md](docs/JAVA_AST_ANALYSIS.md) for AST analysis details.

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
