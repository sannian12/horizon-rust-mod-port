# Horizon Rust Mod Port

> **中文 / English** · Rust 优先的 Minecraft Java 模组分析与 Horizon 移植辅助工具。  
> A Rust-first toolkit for analyzing Minecraft Java mods and assisting their reimplementation for Horizon.

---

# 中文文档

## 项目简介

本项目用于搜索 Minecraft Java 模组、检查 JAR 与源码、收集运行时证据，并生成面向 Horizon Rust 模组的移植计划和工程脚手架。

**本项目不会把任意 Java 字节码机械翻译成等价 Rust。** Java 模组及其构建脚本均视为不可信输入。静态分析不会执行 JAR；可选运行时追踪只在一次性、禁网、受资源限制的容器中执行选定模组。分析结果只覆盖实际检查或运行到的路径，不能证明功能兼容。

## 当前能力

- [x] Modrinth 模组搜索、候选排序和版本筛选工作流。
- [x] 下载指定版本并进行有界 JAR 静态检查。
- [x] Rust CLI：搜索、元数据提取、Java AST 分析。
- [x] Java Tree-sitter AST：包、导入、类、方法、调用边和控制流证据。
- [x] 基于显式导入、通配符导入和同包信息的有限跨文件类解析。
- [x] 方法参数数量辅助消歧；重载、泛型和真实类型推断仍不保证解析。
- [x] Mixin 注解、Mixin 配置文件和 Access Widener 资源清单。
- [x] 静态调用依赖图和带证据位置的 Rust 功能模块映射计划。
- [x] Jade 26.3 Fabric 源码静态分析工作流。
- [x] ASM 字节码清单和受限 Java Agent 运行时追踪。
- [x] 可选隔离 Fabric 服务端启动追踪。
- [x] 可选无头客户端启动/世界加载 smoke test。
- [x] 递归解析必需 Modrinth 依赖，并校验下载来源、版本、哈希和资源上限。
- [ ] 完整 Java 编译器级类型解析、继承/接口解析和数据流分析。
- [ ] Mixin 目标重映射、注入点验证和完整运行时语义。
- [ ] 特定游戏行为的自动化玩家操作、HUD 对比和回归测试。
- [ ] 针对已核实 Horizon SDK API 的完整 Rust 功能实现。
- [ ] 真实游戏环境中的功能兼容验证和最终 `.hmod` 发布。

## Horizon 兼容性

Horizon 使用 `.hmod` 内容包，并支持原生 Rust 与 WebAssembly 模组。Fabric、Forge、NeoForge Java JAR 不能直接在 Horizon 中运行。贴图、声音、配置和声明式数据可能可复用；Java 行为必须使用 Horizon 官方 Rust API 重新实现。

请先阅读：
- [Horizon 目标平台和官方打包流程](docs/HORIZON_TARGET.md)
- [移植工作流](docs/PORTING_WORKFLOW.md)
- [Java AST 分析说明](docs/JAVA_AST_ANALYSIS.md)
- [Java 运行时追踪设计](docs/JAVA_RUNTIME_TRACE.md)
- [分析报告字段和边界](docs/ANALYSIS_REPORT.md)

## 仓库结构

- `crates/horizon-port`：Rust 搜索、JAR 检查和分析 CLI。
- `.github/workflows/one-click-port-assessment.yml`：一键模组评估和 Rust 脚手架工作流。
- `.github/workflows/ci.yml`：格式、测试、Clippy 和构建检查。
- `.github/workflows/horizon-package-smoke.yml`：官方 Horizon 内容包 smoke test。
- `.github/workflows/java-runtime-trace-smoke.yml`：Java Agent 夹具测试。
- `docs/`：平台、分析、安全和移植说明。

## 本地开发

需要稳定版 Rust 工具链：

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo run -p horizon-port -- --help
```

## 一键评估和交付

在 GitHub Actions 中运行 **One-click Java mod assessment and Rust scaffold**，输入 Modrinth 搜索词或精确项目 ID、Minecraft 版本、Loader 和 Horizon Rust 模板。

工作流会：
1. 搜索最多 50 个候选，按 Modrinth 相关度及人气信息排序。
2. 选择具有目标游戏版本和 Loader 发布版本的候选。
3. 下载 JAR 并检查哈希、元数据、源码仓库、许可证和依赖证据。
4. 执行有界 Java AST 和 ASM 字节码分析。
5. 在启用 EULA 门槛后，按工作流配置运行可选隔离服务端/客户端 smoke test。
6. 输出评估报告、阶段状态、依赖证据、Rust 移植计划和官方工具生成的脚手架。

客户端依赖安装只自动处理必需的 Modrinth 依赖，并设置依赖数量、深度、单文件和总下载大小上限。非 Modrinth、未解析或冲突依赖会保留为人工审查事项。

## 安全边界与重要限制

- 静态检查不执行 Java 字节码、Gradle/Maven 构建脚本或嵌入式安装器。
- 可选运行时测试在禁网、只读根文件系统、有限 CPU/内存/PID 的容器中运行；容器隔离不是绝对安全保证。
- AST、调用边、Mixin 和功能分类均属于静态证据，不是完整 Java 语义或运行时覆盖率。
- 参数数量只能辅助方法重载筛选，不能代替参数类型检查。
- Mixin/Access Widener 清单不等于注入点成功，也不代表可自动转换。
- Rust 功能映射计划是待实现清单，不是已经实现的模块。
- 只有使用核实过的官方 Horizon 工具链成功构建并经过目标环境测试，才能称为可导入 `.hmod`。

## 许可证

本仓库工具代码采用 MIT 许可证。被分析或移植的第三方模组仍受其自身许可证约束。移植前必须单独核对源码、资源、依赖及其许可证要求。对于 Jade 等采用 CC BY-NC-SA 4.0 的项目，必须遵守署名、非商业和相同方式共享等适用条件；本仓库不会替代法律审查。

---

# English Documentation

## Overview

This project helps discover Minecraft Java mods, inspect JARs and source repositories, collect bounded runtime evidence, and prepare Rust porting plans and project scaffolds for Horizon.

**It does not mechanically translate arbitrary Java bytecode into equivalent Rust.** Java mods and their build scripts are treated as untrusted input. Static analysis does not execute JARs. Optional runtime tracing runs the selected mod only in a disposable, network-isolated, resource-limited container. Evidence covers only inspected or reached paths and does not prove behavioral compatibility.

## Current capabilities

- [x] Modrinth search, candidate ranking, and version selection workflows.
- [x] Bounded static inspection of selected JAR versions.
- [x] Rust CLI for discovery, metadata extraction, and Java AST analysis.
- [x] Tree-sitter inventory of packages, imports, classes, methods, call edges, and control-flow evidence.
- [x] Limited cross-file class resolution using explicit imports, wildcard imports, and same-package evidence.
- [x] Argument-count-assisted method disambiguation; overloads, generics, and type inference are not compiler-grade.
- [x] Mixin annotation, Mixin config, and Access Widener resource inventory.
- [x] Static call dependency graph and evidence-backed Rust feature mapping plan.
- [x] Static source analysis workflow for Jade 26.3 Fabric.
- [x] ASM bytecode inventory and bounded Java Agent runtime tracing.
- [x] Optional isolated Fabric dedicated-server startup tracing.
- [x] Optional headless client boot/world-load smoke test.
- [x] Recursive required Modrinth dependency resolution with source, version, hash, and resource-limit checks.
- [ ] Full compiler-grade Java type, inheritance/interface, and data-flow analysis.
- [ ] Mixin target remapping, injection-point validation, and complete runtime semantics.
- [ ] Feature-specific gameplay actions, HUD comparison, and regression tests.
- [x] Verified Horizon 26.3 SDK pin and Jade-to-Horizon API mapping document.
- [x] Automated Horizon native API compile/build probe; optional Minecraft-ownership/EULA-gated Horizon client hook runtime test.
- [ ] Complete Rust feature implementation against verified Horizon SDK APIs.
- [ ] In-game compatibility validation and final `.hmod` release.

## Horizon compatibility

Horizon uses `.hmod` content packages and supports native Rust and WebAssembly mods. Fabric, Forge, and NeoForge Java JARs do not run directly on Horizon. Textures, sounds, configuration, and declarative data may be reusable; Java behavior must be reimplemented with the official Horizon Rust API.

Read the platform and workflow documentation:
- [Horizon target and official packaging](docs/HORIZON_TARGET.md)
- [Verified Horizon 26.3 API mapping](docs/HORIZON_API_MAPPING.md)
- [Porting workflow](docs/PORTING_WORKFLOW.md)
- [Java AST analysis](docs/JAVA_AST_ANALYSIS.md)
- [Java runtime tracing](docs/JAVA_RUNTIME_TRACE.md)
- [Analysis report contract](docs/ANALYSIS_REPORT.md)

## Repository layout

- `crates/horizon-port`: Rust discovery, JAR inspection, and analysis CLI.
- `.github/workflows/one-click-port-assessment.yml`: one-click assessment and Rust scaffold workflow.
- `.github/workflows/ci.yml`: formatting, tests, Clippy, and build checks.
- `.github/workflows/horizon-package-smoke.yml`: official Horizon package smoke test.\n- `.github/workflows/horizon-sdk-client-smoke.yml`: pinned 26.3 SDK API build and Minecraft-ownership/EULA-gated client runtime probe.
- `.github/workflows/java-runtime-trace-smoke.yml`: Java Agent fixture test.
- `docs/`: platform, analysis, safety, and porting documentation.

## Local development

Install the stable Rust toolchain:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo run -p horizon-port -- --help
```

## One-click assessment and handoff

Run **One-click Java mod assessment and Rust scaffold** from GitHub Actions. Provide a Modrinth query or exact project ID, Minecraft version, loader, and Horizon Rust template.

The workflow ranks up to 50 candidates, selects a compatible published version, downloads and inspects the JAR, gathers source/license/dependency evidence, performs bounded Java AST and ASM analysis, optionally runs isolated server/client smoke tests behind the EULA gate, and uploads reports, stage status, dependency evidence, a Rust port plan, and an official-tool-generated scaffold.

Only required Modrinth dependencies are automatically provisioned for the client smoke test. Dependency count, depth, per-file size, and aggregate download size are bounded. Non-Modrinth, unresolved, or conflicting dependencies remain manual-review items.

## Security boundaries and limitations

- Static inspection does not execute Java bytecode, Gradle/Maven build scripts, or embedded installers.
- Optional runtime tests use containers configured with network disabled, read-only root filesystems, and CPU/memory/PID limits; container isolation is not an absolute security guarantee.
- AST, call edges, Mixin findings, and feature classifications are static evidence, not complete Java semantics or runtime coverage.
- Argument counts can help filter overload candidates but do not replace parameter type checking.
- Mixin and Access Widener inventories do not prove injection success or enable automatic translation.
- The Rust feature mapping plan is a work list, not an implemented mod.
- A package may be called an importable `.hmod` only after it is built with a verified official Horizon toolchain and tested in the target environment.

## License

The tooling in this repository is MIT-licensed. Third-party mods remain governed by their own licenses. Review source, assets, dependencies, and license obligations separately before porting. Projects such as Jade that use CC BY-NC-SA 4.0 require compliance with applicable attribution, non-commercial, and share-alike terms. This repository does not replace legal review.
