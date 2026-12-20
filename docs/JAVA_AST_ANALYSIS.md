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

调用边以 AST 方法调用表达式为基础，并保留调用者、接收者、参数数量和源码行号。分析器记录每个源文件的 package/import，并尝试用显式 import、通配符 import、同包信息或完全限定名消歧项目内类；方法候选再按参数数量筛选。相同参数数量的重载、参数类型、泛型、继承/接口、动态分派、反射、lambda 闭包目标和外部库调用仍无法可靠绑定。解析结果是静态证据，不是编译器级类型证明。事件识别基于方法名、调用表达式和注解的规则线索，可能有误报/漏报。

分析器还会记录方法参数类型/返回类型文本、构建有限的跨文件调用依赖图，并把识别到的功能证据映射到建议的 Rust 模块文件名。它会从 Java 注解中记录 Mixin 类/方法提示，并从 JAR 中提取 `.mixins.json`、Fabric 元数据中的 Mixin 声明以及 `.accesswidener`/`.aw` 文件条目。上述信息只用于定位待人工审查的移植点：不会验证 Mixin target、注入点、映射版本或 Access Widener 在目标游戏中的有效性。功能证据也不等于完整理解数据依赖、别名、线程模型、生命周期或运行时行为。

## Jade 真实样本

GitHub Actions 的 **Analyze Jade Java source (AST)** 工作流默认分析官方 `Snownee/Jade` 的 `26.3-fabric` 分支。它只下载源码 ZIP 并对文本进行静态解析，不运行上游构建脚本。分析结果以 Artifact 交付。

Jade 的该分支声明 CC BY-NC-SA 4.0。任何基于其受版权保护源码的改编/再发布都必须先由项目维护者核实许可适用范围，并满足署名、非商业、相同方式共享等条件。该工具不会作法律结论；上游依赖和单独许可的文件也必须逐项审查。
