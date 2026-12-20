# Java AST、调用关系与模组语义证据

## 当前实现

`horizon-port inspect` 会对 ZIP/JAR 中的 Java 源文件使用 Tree-sitter Java grammar 建立语法树，并输出：

- package / import
- class、interface、enum、record、annotation 类型声明及源码行号
- method / constructor 声明及注解提示
- 每个方法中的调用表达式，形成调用者到调用表达式的静态边
- 看起来像事件注册、监听器、订阅、回调的调用点和注解
- HUD、方块/世界、实体、物品/容器、流体/能源、事件生命周期、网络同步、配置、Mixin、注册 API、服务端数据、命令等功能证据

输入限制：单个 Java 源文件最多 1 MiB，全部 Java 源文件最多 32 MiB；归档条目上限沿用检查器的 100,000。超限源文件会跳过并计数，不执行 Java bytecode、Gradle/Maven、脚本或下载的依赖。

## 调用图和语义边界

当前调用边以 AST 中的方法调用表达式为节点，调用者可定位到当前类和方法。分析器会记录每个类型的 package-qualified name，并尝试解析同文件内唯一匹配的方法名；对于唯一匹配的项目类接收者（例如 `SomePlugin.register()` 或完全限定类名），也会尝试跨文件匹配唯一方法名。遇到同名类或重载方法时保持 unresolved，避免猜测；匹配不等于类型证明。它**不是**编译器级的完整调用图。没有 classpath/type solver 时，重载解析、动态分派、继承实现、反射、lambda 闭包目标和外部库调用目标无法可靠绑定。事件识别基于方法名、调用表达式和注解的规则线索，可能有误报/漏报。

功能语义包含 AST 控制结构统计（分支、循环、异常、Lambda、赋值、字段访问、返回/抛出等）和可追溯的文本证据分类，但不等于完整理解数据依赖、别名、线程模型、生命周期或运行时行为。后续应加入 import-aware 类型消歧、参数/返回类型签名、继承/接口解析、Mixin target 解析、Fabric/NeoForge API 适配规则、数据流与状态机摘要，并用真实模组逐项校准规则。

## Jade 真实样本

GitHub Actions 的 **Analyze Jade Java source (AST)** 工作流默认分析官方 `Snownee/Jade` 的 `26.3-fabric` 分支。它只下载源码 ZIP 并对文本进行静态解析，不运行上游构建脚本。分析结果以 Artifact 交付。

Jade 的该分支声明 CC BY-NC-SA 4.0。任何基于其受版权保护源码的改编/再发布都必须先由项目维护者核实许可适用范围，并满足署名、非商业、相同方式共享等条件。该工具不会作法律结论；上游依赖和单独许可的文件也必须逐项审查。
