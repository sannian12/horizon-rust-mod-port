# Porting workflow

## 1. Discover
Run the Search Java mods workflow to query Modrinth. Download its JSON artifact, then manually select a project and exact version.

## 2. Inspect
Run Inspect selected mod with the exact project ID and version ID. The workflow verifies the version belongs to that project, downloads its primary file, and inspects archive paths. It does not execute Java bytecode, Gradle, Maven, or embedded scripts.

## 3. Reimplement in Rust
Identify the source license, source availability, dependencies, game hooks, data formats, and runtime behavior. Reimplement behavior against the actual Horizon Rust SDK/API. Track each feature as implemented, partial, unsupported, or not investigated.

Arbitrary Java bytecode cannot be mechanically converted into equivalent Rust. Non-trivial mods require deliberate redesign and testing.

## 4. Package
This MVP does not fabricate a .hmod build. First verify the supported Horizon SDK/toolchain release, target ABI, manifest schema, linking requirements, and official packaging command. Then add package validation using official Horizon tooling.

## Sources and credentials
- Modrinth: public API; follow current rate limits and terms.
- CurseForge: requires an API key. Store it as the repository Actions secret CURSEFORGE_API_KEY; never commit it.
- GitHub: inspect public source and releases within the source project's license and terms.

## Security
Treat downloaded files as untrusted. This MVP parses ZIP/JAR archive metadata only; it does not run executables, scripts, build tasks, or Java classes.
