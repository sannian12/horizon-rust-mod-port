# Verified Horizon target workflow

This document records the current integration contract from the official Horizon modding documentation. Re-check it when updating the pinned Horizon build because the SDK and package rules can change.

## Package kinds

Horizon uses one `.hmod` package format for three mod kinds:

- **Content**: `horizon-mod.toml`, `assets/` and `data/`; no executable code.
- **Native**: a Rust crate using `horizon-mod-api`, packaged with its manifest and resources. The launcher compiles it against the exact pinned Horizon build and local platform.
- **WebAssembly**: Rust source compiled to `mod.wasm`; the game runs it in a sandbox.

Fabric, Forge and NeoForge JARs do not run directly because Horizon does not provide the Java runtime or those loader APIs. Their assets, data and declarative resources may be reusable; behavior must be reimplemented.

## Verified Minecraft 26.3 SDK pin

The verified official SDK build for this project's Minecraft 26.3 target is
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (Nightly 2026-12-13). Its
`research-lock.json` pins Minecraft 26.3. Do not use the current unpinned
Nightly as a substitute: Horizon main has since advanced to Minecraft 26.4.1.

The pinned build publishes native SDK slices for Linux x86-64, macOS ARM64 and
Windows x86-64. It does not publish an Android ARM64 native slice. The portable
WASM target is worth checking, but it still depends on a Horizon client build
for the target host and on the API items used being available to WASM.

See [the verified API mapping](HORIZON_API_MAPPING.md) and the
`Horizon SDK and client runtime smoke test` workflow.

## Official tool

The documented tool is `cargo-horizon-mod`, installed from the official Horizon repository:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
```

Create and build a content package:

```sh
cargo horizon-mod new my_content_mod
cd my_content_mod
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/my_content_mod.hmod
```

Create code-mod scaffolds:

```sh
cargo horizon-mod new my_native_mod --template native
cargo horizon-mod new my_wasm_mod --template wasm
```

Code mods pin an exact Horizon build and fetch its SDK into `.horizon/sdk/`. Do not guess the API version or substitute a nearby game build. Use the SDK pinned by the generated project.

## What this project will automate

1. Discover candidate Java mods and exact versions.
2. Inspect metadata, licenses, dependencies, assets and data without executing untrusted Java code.
3. Build a feature inventory and map each behavior to content, native hooks, or WASM-compatible API.
4. Generate a Rust project scaffold pinned to a selected Horizon build.
5. Reimplement features one by one, with source/license attribution and explicit unsupported markers.
6. Run `cargo horizon-mod check` and build the final `.hmod` with the official tool.

## Safety and correctness

- The Rust static inspector never executes downloaded JARs, embedded scripts, Gradle tasks or Maven plugins. The separate opt-in Fabric runtime-trace workflow may execute the selected mod JAR only in its disposable network-isolated Docker container after the workflow initiator explicitly accepts the Minecraft EULA. It does not execute mod build scripts.
- A source license must permit the intended use. Preserve notices and required attribution; do not assume every Modrinth project permits source porting.
- Native mods are not sandboxed and run with the player's permissions. Prefer WASM when its API coverage is sufficient.
- A Java-to-Rust port is a reimplementation, not a bytecode translation. Require tests and a feature-by-feature compatibility report.
- The exact Horizon SDK build, Rust toolchain and supported host target are part of the build input and must be recorded in the artifact report.
