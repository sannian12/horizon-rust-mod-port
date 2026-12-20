# Headless Java runtime tracing

## What the one-click workflow does

For a Fabric source mod, the one-click assessment can provision a temporary dedicated server using the exact Minecraft version metadata from Mojang and a stable Fabric loader. The workflow requires an explicit boolean acknowledgement of the Minecraft EULA before it creates the server and writes the EULA acceptance file.

The selected mod JAR is copied into the temporary server's mods directory. A Java instrumentation agent built from `tools/java-trace-agent` instruments methods in package prefixes inferred from the selected JAR's metadata and class inventory. It emits bounded JSONL events for selected class-transform attempts and method entry, normal exit and thrown exceptions. A separate optional client stage uses HeadlessMC and the version-matched MC-Runtime-Test mod to boot a client and load a test world. It resolves direct required Modrinth dependencies with checksum verification, but it does not yet replay Jade-specific player actions or verify HUD parity. A class-transform event means the JVM transformer was asked to transform that class; it is not proof that class initialization or a method execution completed. Event records include class, method, JVM descriptor and thread name; they deliberately omit argument and return-value contents.

## Optional client boot/world-load smoke test

For supported Fabric, Forge and NeoForge releases, the one-click workflow resolves the official Mojang Java major version, downloads the pinned HeadlessMC launcher and matching `mc-runtime-test-mod` release, verifies their GitHub SHA-256 asset digests, and installs the selected loader/version before executing the mod. It provisions direct required Modrinth dependencies only, with their Modrinth checksums; unresolved, transitive and non-Modrinth dependencies are reported for manual review. The client is then launched inside a separate Docker container with `--network none`, read-only container root, bounded resources, dropped Linux capabilities, no secrets and only disposable game directories mounted. The container uses Xvfb and Mesa software rendering. This is a boot/world-load check, not a feature-specific test. It does not prove Jade HUD, keybind, entity overlay or interaction behavior. The client stage is gated by the workflow initiator's explicit Minecraft EULA acknowledgement. Quilt currently has no client adapter in this workflow.

## Isolation boundary

The server process runs in a Docker container with:
- `--network none` (no outbound network and no remote player connection);
- read-only container root, with only the temporary server directory mounted writable;
- no Linux capabilities and `no-new-privileges`;
- bounded memory, CPU and process count;
- no repository write token or user secrets mounted into the container.

The host runner downloads Minecraft/Fabric components, client dependencies and container images before isolated execution. The Java agent and server/client processes run only after provisioning. Treat the trace and server logs as untrusted output.

## Static bytecode inventory

Before runtime tracing, the one-click workflow runs the ASM bytecode inspector over the downloaded mod JAR. It inventories bounded class and method signatures, annotations, field declarations/accesses, ordinary method-call instructions and invokedynamic bootstrap sites. This is useful when source code is unavailable and provides a static view of code that may never execute in the runtime scenario. It is not compiler-grade type resolution, full data-flow analysis, or proof that a call site is reachable.

The nested-JAR walk is an inventory aid, not a full dependency resolver: it does not follow manifest `Class-Path`, remote dependencies, arbitrary custom class loaders, or archives nested deeper than the configured depth. Large non-class resources are not extracted; oversized entries can cause the scan to stop at a safety limit.

## Coverage limitations

This is a first-pass server-side runtime trace, not a complete execution proof:
- A dedicated server does not load client-only HUD, screen, keybind or rendering code. The optional client smoke test loads a real client and test world but does not yet drive feature-specific player actions.
- No real player joins, so player interaction, inventory, combat and client/server synchronization paths are not exercised.
- A server-incompatible or client-only mod may fail during startup; the report records this rather than claiming success.
- Idle startup only reaches the code paths naturally invoked during initialization and the short server lifetime.
- Reflection, native code, dynamically generated classes, class-loader edge cases and external dependencies may not be fully instrumented.
- Method traces identify executed methods; they do not capture local variable values, method arguments, return values, full object state or semantic intent.
- A lack of trace events is not proof that a feature is absent.

Feature-complete client testing still requires deterministic player-action replay, explicit assertions for HUD/rendering/keybind/network behavior, and screenshots or state comparisons. The current client smoke harness only checks that the test client reaches its world shutdown marker. Do not treat a window appearing or a successful process exit alone as feature parity.

## Interpretation and porting gates

The workflow labels the trace as startup/idle coverage only. A successful server boot is evidence of basic loader compatibility, not proof that the whole mod can be ported. The license review, complete dependency audit, Horizon API mapping, Rust implementation, official `.hmod` build/check and target-game tests remain independent gates.

## Local agent smoke test

```sh
cd tools/java-trace-agent
mvn --batch-mode package
mkdir -p target/fixture-classes
javac -d target/fixture-classes src/test/java/dev/horizonport/fixture/TraceFixture.java
java -javaagent:target/java-trace-agent.jar=out=target/fixture.jsonl -cp target/fixture-classes dev.horizonport.fixture.TraceFixture
```
