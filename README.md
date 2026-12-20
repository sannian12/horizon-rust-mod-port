# Horizon Rust Mod Port

A Rust-first toolkit for discovering Java Minecraft mods, inspecting their source artifacts, and preparing a documented Rust port for Horizon.

> **Important:** This project does not mechanically translate arbitrary Java bytecode into equivalent Rust. Java artifacts are treated as inputs for discovery and inspection only. Runtime behavior must be reimplemented against the supported Horizon Rust SDK/API. Features that cannot yet be mapped are recorded as unsupported or pending.

## Current status

This repository starts with a safe discovery-and-inspection MVP:

1. Search Modrinth for Java/Forge/Fabric/Quilt projects.
2. Export search results as a JSON artifact for human selection.
3. Inspect a selected Modrinth project version and download its JAR as an input artifact.
4. Record metadata and archive entries without executing Java classes or build scripts.

CurseForge search is planned and requires a user-provided `CURSEFORGE_API_KEY` GitHub Actions secret. GitHub-hosted source projects can be inspected in a later stage.

## Repository layout

- `crates/horizon-port`: Rust command-line application.
- `.github/workflows/search-java-mod.yml`: search workflow.
- `.github/workflows/inspect-selected-mod.yml`: selected-version inspection workflow.
- `docs/PORTING_WORKFLOW.md`: porting process and safety notes.

## Local development

Requires a stable Rust toolchain.

```sh
cargo build --workspace
cargo test --workspace
cargo run -p horizon-port -- --help
```

## GitHub Actions workflow

Run **Search Java mods** from the Actions tab and provide a query. Download the generated `mod-search-results` artifact, choose a project and version, then run **Inspect selected mod** with the exact Modrinth project ID and version ID.

GitHub's `workflow_dispatch` inputs do not populate a live dropdown from an API response, so this MVP uses a two-run search-then-select process.

## Horizon output

The MVP does not claim to produce a valid `.hmod` yet. A real package build must be wired to the exact Horizon SDK/toolchain version and its documented manifest, ABI, and packaging commands. Until that contract is verified, the CLI produces inspection and port-planning data only.
