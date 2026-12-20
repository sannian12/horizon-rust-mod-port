# Headless Java runtime tracing

## What the one-click workflow does

For a Fabric source mod, the one-click assessment can provision a temporary dedicated server using the exact Minecraft version metadata from Mojang and a stable Fabric loader. The workflow requires an explicit boolean acknowledgement of the Minecraft EULA before it creates the server and writes the EULA acceptance file.

The selected mod JAR is copied into the temporary server's mods directory. A Java instrumentation agent built from `tools/java-trace-agent` instruments methods in package prefixes inferred from the selected JAR's metadata and class inventory. It emits bounded JSONL events for selected class-transform attempts and method entry, normal exit and thrown exceptions. A class-transform event means the JVM transformer was asked to transform that class; it is not proof that class initialization or a method execution completed. Event records include class, method, JVM descriptor and thread name; they deliberately omit argument and return-value contents.

## Isolation boundary

The server process runs in a Docker container with:
- `--network none` (no outbound network and no remote player connection);
- read-only container root, with only the temporary server directory mounted writable;
- no Linux capabilities and `no-new-privileges`;
- bounded memory, CPU and process count;
- no repository write token or user secrets mounted into the container.

The host runner downloads Minecraft/Fabric components and the container image before the isolated execution. The Java agent and server run only after provisioning. Treat the trace and server logs as untrusted output.

## Static bytecode inventory

Before runtime tracing, the one-click workflow runs the ASM bytecode inspector over the downloaded mod JAR. It inventories bounded class and method signatures, annotations, field declarations/accesses, ordinary method-call instructions and invokedynamic bootstrap sites. This is useful when source code is unavailable and provides a static view of code that may never execute in the runtime scenario. It is not compiler-grade type resolution, full data-flow analysis, or proof that a call site is reachable.

The nested-JAR walk is an inventory aid, not a full dependency resolver: it does not follow manifest `Class-Path`, remote dependencies, arbitrary custom class loaders, or archives nested deeper than the configured depth. Large non-class resources are not extracted; oversized entries can cause the scan to stop at a safety limit.

## Coverage limitations

This is a first-pass server-side runtime trace, not a complete execution proof:
- A dedicated server does not load client-only HUD, screen, keybind or rendering code.
- No real player joins, so player interaction, inventory, combat and client/server synchronization paths are not exercised.
- A server-incompatible or client-only mod may fail during startup; the report records this rather than claiming success.
- Idle startup only reaches the code paths naturally invoked during initialization and the short server lifetime.
- Reflection, native code, dynamically generated classes, class-loader edge cases and external dependencies may not be fully instrumented.
- Method traces identify executed methods; they do not capture local variable values, method arguments, return values, full object state or semantic intent.
- A lack of trace events is not proof that a feature is absent.

For full coverage, a later client harness must provision a matching Fabric client under a virtual display (for example Xvfb plus Mesa software rendering), drive deterministic player actions, and compare screenshots/state/network observations. Client-only testing must remain a separate capability from this server adapter. Before implementing it, verify the exact Minecraft version's official client artifact and Java runtime requirements, Fabric client bootstrap, offline test-account/session behavior, resource-pack loading, and whether the mod's required APIs work under software rendering. Do not treat an Xvfb window appearing as a successful game test; require a known world-ready signal and a deterministic action/replay fixture. Keep client execution opt-in and isolated, and do not place account tokens or credentials in the runner.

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
