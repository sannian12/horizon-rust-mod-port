# Java AST、调用关系与模组语义证据

## 当前实现

`horizon-port inspect` 会对 ZIP/JAR 中的 Java 源文件使用 Tree-sitter Java grammar 建立语法树，并输出：

- package / import
- class、interface、enum、record、annotation 类型声明及源码行号
- method / constructor 声明及注解提示
- 每个方法中的调用表达式，形成调用者到调用表达式的静态边
- 看起来像事件注册、监听器、订阅、回调的调用点和注解，并提取调用参数中的方法引用/lambda 回调线索
- Mixin 类目标（class literal / `targets`）、注入方法、`@At` 注入点与成员 target、ordinal、shift、cancellable 等静态字段
- 方法引用回调的调用者、源码行、可解析目标及其依赖图边
- HUD、方块/世界、实体、物品/容器、流体/能源、事件生命周期、网络同步、配置、Mixin、注册 API、服务端数据、命令等功能证据

输入限制：单个 Java 源文件最多 1 MiB，全部 Java 源文件最多 32 MiB；归档条目上限沿用检查器的 100,000。超限源文件会跳过并计数，不执行 Java bytecode、Gradle/Maven、脚本或下载的依赖。

## 调用图和语义边界

调用边以 AST 方法调用表达式为基础，并保留调用者、接收者、参数数量和源码行号。分析器记录每个源文件的 package/import，并尝试用显式 import、通配符 import、同包信息或完全限定名消歧项目内类；方法候选再按参数数量筛选。相同参数数量的重载、参数类型、泛型、继承/接口、动态分派、反射、lambda 闭包目标和外部库调用仍无法可靠绑定。解析结果是静态证据，不是编译器级类型证明。事件识别基于方法名、调用表达式和注解的规则线索，可能有误报/漏报。

分析器还会记录方法参数类型/返回类型文本、构建有限的跨文件调用依赖图，并把识别到的功能证据映射到建议的 Rust 模块文件名。Mixin 证据会尽量解析 `@Mixin` 的 class literal / `targets`、注入器的 `method`、嵌套 `@At` 的 `value` / `target`、`ordinal` / `shift` 以及 `cancellable`，并保留原始注解参数供人工复核。事件证据会保留注册调用中的方法引用和 lambda 表达式；对形如 `this::handler` 或 `Type::handler` 的引用，分析器尝试按 owner 和方法名关联到源码方法，再将回调边并入依赖图。它也会从 JAR 中提取 `.mixins.json`、Fabric 元数据中的 Mixin 声明以及 `.accesswidener`/`.aw` 条目，以及 Fabric `classTweaker v1` 的 `.classtweaker` 访问/扩展条目。上述信息只用于定位待人工审查的移植点：不会验证 Mixin target、注入点、映射版本、Access Widener 或 ClassTweaker 条目在目标游戏中的有效性。方法引用关联不检查重载参数/返回类型，也无法完整解析变量接收者、继承、动态分派、反射和 lambda 内部调用；事件 API 识别仍是启发式线索。功能证据也不等于完整理解数据依赖、别名、线程模型、生命周期或运行时行为。

## Jade 真实样本

GitHub Actions 的 **Analyze Jade Java source (AST)** 工作流默认分析官方 `Snownee/Jade` 的 `26.3-fabric` 分支。它只下载源码 ZIP 并对文本进行静态解析，不运行上游构建脚本。分析结果以 Artifact 交付。

Jade 的该分支声明 CC BY-NC-SA 4.0。任何基于其受版权保护源码的改编/再发布都必须先由项目维护者核实许可适用范围，并满足署名、非商业、相同方式共享等条件。该工具不会作法律结论；上游依赖和单独许可的文件也必须逐项审查。
