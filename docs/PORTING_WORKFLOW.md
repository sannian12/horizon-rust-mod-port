# Porting workflow

## 1. Discover
Run the one-click workflow with a Modrinth query or an exact project ID. Search results are ranked by Modrinth relevance score, with follows and downloads used only as tie-breakers. The workflow checks candidates in that order and selects the first one with a published version matching the exact Minecraft version and loader. Review `candidate-ranking.json` and `selected-project.json` in the handoff to see the ranking and why that project was selected. Supplying an exact project ID bypasses search ranking.

The separate Search Java mods workflow remains useful when you want to inspect results and choose a project manually before running the inspection workflow.

## 2. Inspect
Run Inspect selected mod with the exact project ID and version ID. The workflow verifies the version belongs to that project, downloads its primary file, and inspects archive paths. The Rust CLI extracts common loader metadata files with a 64 KiB per-file cap. It does not execute Java bytecode, Gradle, Maven, or embedded scripts.

## 3. Establish legal and technical scope
Before porting, record the source mod's exact version, license, attribution requirements, dependencies, supported loaders and Minecraft versions. A public download does not automatically grant permission to redistribute or create a derivative work. If the license is incompatible or unclear, stop and ask for permission or choose another source.

## 4. Build a feature inventory
Use the template in PORT_COMPATIBILITY_MATRIX.md. Separate data/assets from runtime behavior. Map each behavior to one of:
- Content data and resources.
- Native Rust hooks and API.
- WebAssembly-compatible Rust API.

Mark missing Horizon API coverage as blocked instead of inventing a hook.

## 5. Reimplement in Rust
Implement behavior against the exact Horizon SDK build pinned by the generated project. Arbitrary Java bytecode cannot be mechanically converted into equivalent Rust. Non-trivial mods require deliberate redesign, tests, and feature-by-feature review.

## 6. Build and validate
Use the official `cargo horizon-mod` tool. Run `cargo horizon-mod check` and `cargo horizon-mod build`, then test in the matching Horizon game build. Keep the SDK pin, Rust toolchain and target platform in the report.

## Sources and credentials
- Modrinth: public API; follow current rate limits and terms.
- CurseForge: not implemented yet; requires an API key. Store it as a repository Actions secret and never commit it.
- GitHub: inspect public source and releases only within the source project's license and terms.

## Security
Treat downloaded files as untrusted. Static inspection must not run executables, scripts, build tasks, Java classes or untrusted annotation processors. Native Horizon mods are trusted code and are not sandboxed; prefer WASM when the required API is available there.


## 7. Resolve client smoke-test dependencies

The optional client smoke test recursively follows required Modrinth dependencies. Resolution is bounded to 50 dependencies and depth 8; each file is limited to 200 MiB and the aggregate download to 500 MiB. Files must come from the Modrinth CDN, match the selected Minecraft version and loader, and pass SHA-512 or SHA-1 verification. If two required paths request different versions of the same project, that project is reported as unresolved instead of silently installing both. Dependencies without a Modrinth project/version ID are also recorded as unresolved. Optional and non-Modrinth dependencies are not automatically acquired.
