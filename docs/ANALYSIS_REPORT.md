# Static analysis and migration preparation

The `horizon-port inspect` command performs bounded, non-executing ZIP/JAR inspection.

## Report contents

- Recognized loader metadata: Fabric, Quilt, Forge, NeoForge and legacy Forge.
- Best-effort nested metadata hints for licenses, dependencies and entrypoints.
- A bounded inventory of embedded Java source paths and compiled class paths.
- Common bundled license/notice filenames.
- Explicit warnings that metadata is not a complete license audit or dependency graph.

The inspector never executes Java bytecode, embedded scripts, Gradle/Maven tasks, or downloaded dependencies. Metadata is capped at 64 KiB per file; archive entries are capped at 100,000; source/class inventories are capped at 20,000 paths each.

## Source repository audit

Run **Audit source license and Java inventory** with a Modrinth project ID. When a public GitHub source URL is available, it inventories Java source paths and common license/notice filenames. It records the project's declared license and source URL.

This is not a legal determination. A license filename alone is not the license text or proof that the desired port is permitted. Manually review the complete license, notices, attribution, non-commercial/share-alike clauses, and bundled/transitive dependencies.

## Generate a Horizon Rust project

Install the official tool first:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
```

Then invoke the wrapper:

```sh
horizon-port scaffold --name example_port --kind native --output-dir ./generated
# or
horizon-port scaffold --name example_port --kind wasm --output-dir ./generated
```

The command invokes `cargo horizon-mod new` directly without a shell. The official generator owns the manifest and SDK template; this project deliberately does not invent Horizon API calls or package manifest fields. Review the generated project's exact pinned Horizon build and SDK before implementing code.

## Porting classification

Every feature should be tracked as one of:

- `content_reusable`: data/assets may be reused after license review.
- `native_mapping_available`: a documented Horizon native API mapping exists.
- `manual_reimplementation`: behavior must be rewritten in Rust.
- `unsupported`: no compatible target API is known.

Java class names and entrypoint metadata are only clues. They do not reveal complete runtime behavior. A feature-level source review and tests remain necessary.
