# Port compatibility matrix template

Copy this file for each selected source mod. Do not mark a feature as implemented until it has a test or a reproducible in-game verification.

| Source feature | Source file / symbol | Horizon target (content/native/WASM) | Status | Test / evidence | Notes |
|---|---|---|---|---|---|
| Example: recipe data | `data/**/recipes/**` | Content | Not investigated | — | Verify schema compatibility |
| Example: player event | Java event handler | Native or WASM | Not investigated | — | Find an equivalent Horizon hook |

Allowed status values:

- **Not investigated**: no source analysis yet.
- **Blocked**: required Horizon API or permission is unavailable.
- **Planned**: implementation design exists but is not written.
- **Partial**: only some behavior is implemented.
- **Implemented**: implementation exists and tests pass.
- **Verified in game**: tested in the target Horizon build.

Also record the source mod's exact version, download URL, license, attribution requirements, dependencies, target Minecraft versions and loader, selected Horizon build, Rust toolchain, and any behavior intentionally omitted.
