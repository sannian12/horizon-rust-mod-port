# Horizon 26.3 Rust API mapping for Jade

This document records verified API surfaces from the official Horizon SDK build
`7ec3f5b46c2cd06bff377e8080bffef3e7edff19` (Nightly 2026-12-13). The pinned
build's `research-lock.json` identifies Minecraft 26.3. Do not silently replace
this pin with the current Nightly: the current Horizon main branch has moved to
Minecraft 26.4.1.

Official references:
- [Horizon modding introduction](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/introduction.md)
- [First native mod](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/start/first-mod.md)
- [HUD drawing](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/how-to/client/hud-drawing.md)
- [Hook/Host model](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/concepts/hooks-and-the-host.md)
- [SDK host support](https://github.com/horizon-rust/horizon/blob/7ec3f5b46c2cd06bff377e8080bffef3e7edff19/docs/modding/src/reference/sdk/06-hosts.md)

## Confirmed API mapping

| Jade behavior group | Horizon 26.3 API surface | Porting status |
|---|---|---|
| HUD / overlay | `Hooks::gui_render_post`, `Hooks::gui_layer_post`, `GuiRenderPostEvent.batch`, `DrawContext::{size,fill,text,sprite,item_stack,gui_tooltip,gui_paint,push_clip,pop_clip}` | Supported for a reimplementation; layout, fonts, icons and parity still need porting. |
| HUD visibility / safe placement | `ClientHost::{hud_mode,native_corner_shown,debug_overlay_visible}` | Supported; honor F1/F3 and screen state rather than assuming a fixed HUD region. |
| Crosshair block/entity target | `ClientHost::{crosshair_target,view_hit,raycast,camera,project}` | Supported for client-side reads; `crosshair_target` is the ordinary block-or-entity pick, while `view_hit` / `raycast` are block-ray reads. |
| Entity details | `ClientHost::entity(id)` and `EntityRef` reads such as `entity_name`, `entity_position`, `entity_kind`, `entity_bounding_box`, `entity_eye_position`, `entity_velocity`, `entity_pose` | Broad read surface exists; individual fields can be absent for unsupported entity kinds or stale handles. |
| Block state details | `BlockStatesHost` metadata calls such as `block_state_string`, `block_state_definition`, `block_state_has_block_entity`, `block_state_light_emission`; level/chunk handles for loaded world reads | Partial mapping; do not infer that every Java block-entity field or mod integration is exposed. |
| Item / held stack | `ClientHost::local_held_stack(hand)`, `ItemStack`, item metadata and draw calls | Partial mapping; inventory/menu data must be mapped separately and checked against the pinned SDK. |
| Fluid details | fluid host APIs, `ClientHost::fluid_name`, fluid type properties, `Hooks::fluid_tooltip` | Partial; Jade's third-party fluid/energy provider adapters need separate compatibility work. |
| Client lifecycle | `Hooks::{client_setup,client_tick_post,client_level_load,client_level_unload,client_stopping}` | Supported as lifecycle replacements, but timing/state ownership must be redesigned. |
| Mixin / bytecode patches | No general Java Mixin-to-Rust translation. Horizon has its own native mixin mechanism, with launcher-side build requirements. | Manual redesign only; unsupported injections must remain explicitly blocked. |

API source files at the pinned revision include:
- `crates/horizon-mod-vocab/src/hooks/gui_render_post.rs`
- `crates/horizon-mod-vocab/src/hooks/gui_layer_post.rs`
- `crates/horizon-mod-vocab/src/hooks/client_tick_post.rs`
- `crates/horizon-mod-vocab/src/host/client_view.rs`
- `crates/horizon-mod-vocab/src/host/entities.rs`
- `crates/horizon-mod-vocab/src/host/block_states.rs`
- `crates/horizon-mod-vocab/src/host/draw.rs`

## Client HUD API probe

The workflow `Horizon SDK and client runtime smoke test` creates native and
WebAssembly probe packages pinned to this exact SDK. Both implement
`gui_render_post` and draw `HORIZON_API_PROBE_OK` through the documented
`DrawContext`. CI checks host/WASM API compatibility and packages both project kinds on every
push touching the workflow or this document. The native `.hmod` contains its
Rust source for the launcher's separate `horizon-launcher native-build` step; it
is not a pre-linked native executable. The WASM `.hmod` contains the compiled
`mod.wasm` used by the client smoke test.

A real client launch is separately gated by two explicit workflow confirmations:
the user must own Minecraft Java Edition and accept the Minecraft EULA. When both
are enabled, the workflow prepares the pinned 26.3 resources from Mojang's
published files, starts the official Horizon client under Xvfb/Mesa in its
account-free `--developer-single-player` mode, loads the WebAssembly probe as a
dev mod, and uses a screenshot plus OCR to verify the label was actually drawn.
It uploads the screenshot, client log and `.hmod` packages. A compile-only
success is not reported as a client runtime success.

## Platform caveat: Android ARM64

The pinned 26.3 native SDK release provides compiled slices for Linux x86-64,
macOS ARM64 and Windows x86-64; it does **not** publish an Android ARM64 native
slice. The Linux CI native build and client run therefore do not prove Android
native compatibility. `cargo horizon-mod check` also checks the WebAssembly
target; WASM is the portable route to investigate for other hosts, but it still
requires a Horizon client build that supports that host and the required API
items to be available on WASM. No Android device runtime test is claimed here.

## What this does not prove

- It is a Horizon SDK/API probe, not a Jade port.
- Drawing one HUD label proves the hook can be called and draw commands can be
  submitted; it does not prove Jade's tooltip contents, layouts or feature parity.
- The client smoke test runs the Horizon 26.3 client on Linux x86-64, not Android.
- Mixin semantics, mod-specific providers, server synchronization and multiplayer
  parity still require dedicated feature tests.
