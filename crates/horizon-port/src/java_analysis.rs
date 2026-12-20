use serde::Serialize;
use std::collections::BTreeMap;
use tree_sitter::{Node, Parser};

const MAX_DECLARATIONS_TOTAL: usize = 20_000;
const MAX_EVENT_HOOKS: usize = 20_000;
const MAX_CALL_EDGES_TOTAL: usize = 100_000;
const MAX_FEATURE_EVIDENCE: usize = 2_000;

#[derive(Debug, Default, Serialize)]
pub struct JavaAnalysis {
    pub parsed_source_files: usize,
    pub syntax_error_files: usize,
    pub syntax_error_paths: Vec<String>,
    pub syntax_error_details: Vec<SyntaxErrorDetail>,
    pub skipped_oversize_files: usize,
    pub packages: Vec<String>,
    pub imports: Vec<String>,
    pub classes: Vec<ClassInfo>,
    pub methods: Vec<MethodInfo>,
    pub call_edges: Vec<CallEdge>,
    pub event_hooks: Vec<EventHook>,
    pub control_flow: ControlFlowSummary,
    pub feature_evidence: Vec<FeatureEvidence>,
    pub limitations: Vec<String>,
    pub source_units: Vec<SourceUnitInfo>,
    pub import_bindings: Vec<ImportInfo>,
    pub integration_evidence: Vec<IntegrationEvidence>,
    pub mixin_evidence: Vec<MixinEvidence>,
    pub callback_references: Vec<CallbackReference>,
    pub dependency_graph: DependencyGraph,
}

#[derive(Debug, Serialize)]
pub struct SourceUnitInfo {
    pub source_file: String,
    pub package_name: String,
}

#[derive(Debug, Serialize)]
pub struct ImportInfo {
    pub source_file: String,
    pub import_name: String,
    pub is_static: bool,
    pub is_wildcard: bool,
}

#[derive(Debug, Serialize)]
pub struct IntegrationEvidence {
    pub source_file: String,
    pub kind: String,
    pub symbol: String,
    pub line: usize,
    pub annotation: String,
}

#[derive(Debug, Serialize)]
pub struct MixinEvidence {
    pub source_file: String,
    pub owner: String,
    pub member: String,
    pub annotation: String,
    pub raw_arguments: String,
    pub target_classes: Vec<String>,
    pub target_methods: Vec<String>,
    pub injection_points: Vec<String>,
    pub at_targets: Vec<String>,
    pub ordinal: Option<i64>,
    pub shift: Option<String>,
    pub cancellable: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CallbackReference {
    pub source_file: String,
    pub caller: String,
    pub expression: String,
    pub line: usize,
    pub resolved_target: Option<String>,
    pub resolution: String,
}

#[derive(Debug, Default, Serialize)]
pub struct DependencyGraph {
    pub nodes: Vec<String>,
    pub edges: Vec<DependencyEdge>,
    pub unresolved_call_count: usize,
}

#[derive(Debug, Serialize)]
pub struct DependencyEdge {
    pub source_file: String,
    pub from: String,
    pub to: String,
    pub line: usize,
    pub resolution: String,
}

#[derive(Debug, Serialize)]
pub struct SyntaxErrorDetail {
    pub source_file: String,
    pub line: usize,
    pub column: usize,
    pub node_kind: String,
    pub excerpt: String,
}

#[derive(Debug, Default, Serialize)]
pub struct ControlFlowSummary {
    pub conditionals: usize,
    pub loops: usize,
    pub switches: usize,
    pub try_blocks: usize,
    pub lambdas: usize,
    pub field_declarations: usize,
    pub object_creations: usize,
    pub method_references: usize,
    pub assignments: usize,
    pub field_accesses: usize,
    pub return_statements: usize,
    pub throw_statements: usize,
    pub synchronized_blocks: usize,
}

#[derive(Debug, Serialize)]
pub struct ClassInfo {
    pub source_file: String,
    pub package_name: String,
    pub qualified_name: String,
    pub kind: String,
    pub line: usize,
    pub annotations: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct MethodInfo {
    pub source_file: String,
    pub owner: String,
    pub name: String,
    pub line: usize,
    pub annotations: Vec<String>,
    pub parameter_types: Vec<String>,
    pub return_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CallEdge {
    pub source_file: String,
    pub caller: String,
    pub callee_name: String,
    pub receiver: Option<String>,
    pub callee_expression: String,
    pub argument_count: Option<usize>,
    pub resolved_target: Option<String>,
    pub resolution: String,
    pub line: usize,
    pub event_like: bool,
}

#[derive(Debug, Serialize)]
pub struct EventHook {
    pub source_file: String,
    pub owner: String,
    pub method: String,
    pub line: usize,
    pub reason: String,
    pub callback_references: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct FeatureEvidence {
    pub feature: String,
    pub evidence_count: usize,
    pub examples: Vec<String>,
}


fn annotation_invocations(text: &str) -> Vec<(String, String)> {
    let bytes = text.as_bytes();
    let mut found = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        if bytes[index] != b'@' { index += 1; continue; }
        let start = index + 1;
        let mut end = start;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_' || bytes[end] == b'.' || bytes[end] == b'(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| node_text(child, source))
}

fn annotation_hints(node: Node<'_>, source: &str) -> Vec<String> {
    let mut annotations = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            for token in node_text(child, source)
                .split_whitespace()
                .filter(|part| part.starts_with('@'))
            {
                let cleaned = token
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.');
                if !cleaned.is_empty() {
                    annotations.push(cleaned.to_string());
                }
            }
        }
    }
    annotations.sort();
    annotations.dedup();
    annotations
}

fn is_event_like(name: &str, expression: &str) -> bool {
    let lower = format!("{name} {expression}").to_ascii_lowercase();
    [
        "register",
        "listener",
        "subscribe",
        "event",
        "callback",
        "hook",
        "onclient",
        "onserver",
        "onrender",
        "onregister",
        "addlistener",
        "registerevent",
        "registerfor",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn first_syntax_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(error) = first_syntax_error(child) {
            return Some(error);
        }
    }
    None
}

fn record_syntax_error(path: &str, source: &str, error: Node<'_>, output: &mut JavaAnalysis) {
    if output.syntax_error_details.len() >= 2_000 {
        return;
    }
    let position = error.start_position();
    let excerpt = source
        .lines()
        .nth(position.row)
        .unwrap_or("")
        .trim()
        .chars()
        .take(240)
        .collect();
    output.syntax_error_details.push(SyntaxErrorDetail {
        source_file: path.to_string(),
        line: position.row + 1,
        column: position.column + 1,
        node_kind: error.kind().to_string(),
        excerpt,
    });
}

fn update_control_flow(kind: &str, summary: &mut ControlFlowSummary) {
    match kind {
        "if_statement" => summary.conditionals += 1,
        "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement" => {
            summary.loops += 1;
        }
        "switch_expression" => summary.switches += 1,
        "try_statement" | "try_with_resources_statement" | "catch_clause" => {
            summary.try_blocks += 1;
        }
        "lambda_expression" => summary.lambdas += 1,
        "field_declaration" => summary.field_declarations += 1,
        "object_creation_expression" => summary.object_creations += 1,
        "method_reference" => summary.method_references += 1,
        "assignment_expression" => summary.assignments += 1,
        "field_access" => summary.field_accesses += 1,
        "return_statement" => summary.return_statements += 1,
        "throw_statement" => summary.throw_statements += 1,
        "synchronized_statement" => summary.synchronized_blocks += 1,
        _ => {}
    }
}

fn walk_ast(
    node: Node<'_>,
    source: &str,
    path: &str,
    package_name: &str,
    owner: &str,
    method: &str,
    output: &mut JavaAnalysis,
) {
    let kind = node.kind();
    update_control_flow(kind, &mut output.control_flow);

    let mut next_owner = owner.to_string();
    let mut next_method = method.to_string();

    if matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    ) {
        if let Some(name) = field_text(node, "name", source) {
            let qualified = if owner.is_empty() {
                if package_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{package_name}.{name}")
                }
            } else {
                format!("{}${}", owner, name)
            };
            let annotations = annotation_hints(node, source);
            let mut modifier_cursor = node.walk();
            if let Some(modifiers) = node.children(&mut modifier_cursor).find(|child| child.kind() == "modifiers") {
                build_mixin_evidence(path, &qualified, "<class>", node_text(modifiers, source), output);
            }
            for annotation in &annotations {
                if annotation.to_ascii_lowercase().contains("mixin")
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_class_annotation".to_string(),
                        symbol: qualified.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.classes.len() < MAX_DECLARATIONS_TOTAL {
                output.classes.push(ClassInfo {
                    source_file: path.to_string(),
                    package_name: package_name.to_string(),
                    qualified_name: qualified.clone(),
                    kind: kind.trim_end_matches("_declaration").to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                });
            }
            next_owner = qualified;
        }
    }

    if matches!(kind, "method_declaration" | "constructor_declaration") {
        if let Some(name) = field_text(node, "name", source) {
            next_method = format!("{next_owner}#{name}");
            let parameters = node.child_by_field_name("parameters");
            let parameter_types = parameters
                .map(|params| {
                    let mut values = Vec::new();
                    let mut cursor = params.walk();
                    for parameter in params.named_children(&mut cursor) {
                        if let Some(parameter_type) = parameter.child_by_field_name("type") {
                            values.push(node_text(parameter_type, source).trim().to_string());
                        }
                    }
                    values
                })
                .unwrap_or_default();
            let return_type = field_text(node, "type", source).map(|value| value.trim().to_string());
            let annotations = annotation_hints(node, source);
            let mut modifier_cursor = node.walk();
            if let Some(modifiers) = node.children(&mut modifier_cursor).find(|child| child.kind() == "modifiers") {
                build_mixin_evidence(path, &next_owner, name, node_text(modifiers, source), output);
            }
            for annotation in &annotations {
                let lower = annotation.to_ascii_lowercase();
                if ["inject", "redirect", "modifyarg", "modifyvariable", "wrapoperation", "overwrite", "shadow", "accessor", "invoker"]
                    .iter()
                    .any(|needle| lower.contains(needle))
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_method_annotation".to_string(),
                        symbol: next_method.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.methods.len() < MAX_DECLARATIONS_TOTAL {
                output.methods.push(MethodInfo {
                    source_file: path.to_string(),
                    owner: next_owner.clone(),
                    name: name.to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                    parameter_types,
                    return_type,
                });
            }
        }
    }

    if kind == "package_declaration" || kind == "import_declaration" {
        let value = node_text(node, source)
            .trim()
            .trim_end_matches(';')
            .to_string();
        if kind == "package_declaration" && !output.packages.contains(&value) {
            output.packages.push(value);
        } else if kind == "import_declaration" && output.imports.len() < 50_000 {
            let import_text = value.trim_start_matches("import").trim();
            let is_static = import_text.starts_with("static ");
            let import_name = import_text.trim_start_matches("static ").trim().to_string();
            let is_wildcard = import_name.ends_with(".*");
            output.imports.push(value);
            if output.import_bindings.len() < 50_000 {
                output.import_bindings.push(ImportInfo {
                    source_file: path.to_string(),
                    import_name,
                    is_static,
                    is_wildcard,
                });
            }
        }
    }

    if kind == "method_reference" && output.callback_references.len() < MAX_CALL_EDGES_TOTAL {
        output.callback_references.push(CallbackReference {
            source_file: path.to_string(),
            caller: if next_method.is_empty() { format!("{next_owner}#<initializer>") } else { next_method.clone() },
            expression: node_text(node, source).trim().to_string(),
            line: node.start_position().row + 1,
            resolved_target: None,
            resolution: "unresolved; callback method reference".to_string(),
        });
    }

    if kind == "method_invocation" && output.call_edges.len() < MAX_CALL_EDGES_TOTAL {
        let name = field_text(node, "name", source).unwrap_or("<unknown>");
        let expression = node_text(node, source).trim().to_string();
        let receiver = field_text(node, "object", source).map(str::to_string);
        let event_like = is_event_like(name, &expression);
        let line = node.start_position().row + 1;
        let caller = if next_method.is_empty() {
            format!("{next_owner}#<initializer>")
        } else {
            next_method.clone()
        };
        output.call_edges.push(CallEdge {
            source_file: path.to_string(),
            caller: caller.clone(),
            callee_name: name.to_string(),
            receiver,
            callee_expression: expression,
            argument_count: node
                .child_by_field_name("arguments")
                .map(|arguments| arguments.named_child_count()),
            resolved_target: None,
            resolution: "unresolved; expression-only static edge".to_string(),
            line,
            event_like,
        });
        let mut callbacks = Vec::new();
        if let Some(arguments) = node.child_by_field_name("arguments") { callback_expressions(arguments, source, &mut callbacks); }
        if event_like && output.event_hooks.len() < MAX_EVENT_HOOKS {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: caller,
                line,
                reason: format!("method invocation resembles event/listener registration: {name}"),
                callback_references: callbacks.clone(),
            });
        }
    }

    if matches!(kind, "marker_annotation" | "annotation") {
        let annotation = node_text(node, source);
        let lower = annotation.to_ascii_lowercase();
        if (lower.contains("subscribe") || lower.contains("event") || lower.contains("callback"))
            && output.event_hooks.len() < MAX_EVENT_HOOKS
        {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: if next_method.is_empty() {
                    next_owner.clone()
                } else {
                    next_method.clone()
                },
                line: node.start_position().row + 1,
                reason: format!("event-related annotation: {}", annotation.trim()),
                callback_references: Vec::new(),
            });
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ast(child, source, path, package_name, &next_owner, &next_method, output);
    }
}

fn resolve_same_file_calls(output: &mut JavaAnalysis, method_start: usize, call_start: usize) {
    let methods = &output.methods[method_start..];
    for edge in &mut output.call_edges[call_start..] {
        if edge
            .receiver
            .as_deref()
            .is_some_and(|receiver| receiver != "this" && receiver != "super")
        {
            continue;
        }
        let mut candidates = methods.iter().filter(|method| {
            method.name == edge.callee_name
                && edge.argument_count == Some(method.parameter_types.len())
        });
        if let Some(target) = candidates.next() {
            if candidates.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", target.owner, target.name));
                edge.resolution =
                    "unique same-file method-name match; type checking not performed".to_string();
            }
        }
    }
}
pub fn resolve_project_calls(output: &mut JavaAnalysis) {
    for callback in &mut output.callback_references {
        let Some((receiver, method_name)) = callback.expression.rsplit_once("::") else { continue; };
        let owner_hint = if receiver == "this" || receiver == "super" {
            callback.caller.split('#').next().unwrap_or("")
        } else {
            receiver.rsplit('.').next().unwrap_or(receiver)
        };
        let mut candidates = output.methods.iter().filter(|method| {
            method.name == method_name
                && (method.owner == owner_hint
                    || method.owner.rsplit(|ch| ch == '.' || ch == '
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    for callback in &output.callback_references {
        if let Some(target) = &callback.resolved_target {
            if !nodes.contains(&callback.caller) { nodes.push(callback.caller.clone()); }
            if !nodes.contains(target) { nodes.push(target.clone()); }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: callback.source_file.clone(),
                    from: callback.caller.clone(),
                    to: target.clone(),
                    line: callback.line,
                    resolution: format!("callback reference: {}", callback.resolution),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn extracts_mixin_targets_injection_points_and_constraints() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            r#"package example;
                @Mixin(targets = "net.minecraft.client.gui.Gui")
                class MixinHud {
                    @Inject(method = {"render", "renderOverlay"}, at = @At(value = "INVOKE", target = "Lnet/minecraft/client/gui/Gui;draw()V", ordinal = 1, shift = At.Shift.AFTER), cancellable = true)
                    void inject() {}
                }"#,
            &mut report,
        );
        let class = report.mixin_evidence.iter().find(|item| item.annotation == "Mixin").expect("Mixin evidence");
        assert!(class.target_classes.iter().any(|target| target == "net.minecraft.client.gui.Gui"));
        let inject = report.mixin_evidence.iter().find(|item| item.annotation == "Inject").expect("Inject evidence");
        assert_eq!(inject.target_methods, vec!["render", "renderOverlay"]);
        assert!(inject.injection_points.iter().any(|point| point == "INVOKE"));
        assert!(inject.at_targets.iter().any(|target| target.contains("Gui;draw()V")));
        assert_eq!(inject.ordinal, Some(1));
        assert_eq!(inject.shift.as_deref(), Some("At.Shift.AFTER"));
        assert_eq!(inject.cancellable, Some(true));
    }

    #[test]
    fn records_event_callback_references_in_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/Events.java",
            "package example; class Events { void init() { Event.register(this::onTick); } void onTick() {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        assert!(report.event_hooks.iter().any(|hook| hook.callback_references.iter().any(|item| item == "this::onTick")));
        assert!(report.callback_references.iter().any(|item| item.resolved_target.as_deref() == Some("example.Events#onTick")));
        assert!(report.dependency_graph.edges.iter().any(|edge| edge.to == "example.Events#onTick" && edge.resolution.contains("callback reference")));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
) { end += 1; }
        if end == start { index += 1; continue; }
        let name = text[start..end].to_string();
        let mut cursor = end;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
        if cursor >= bytes.len() || bytes[cursor] != b'(' { found.push((name, String::new())); index = end; continue; }
        let args_start = cursor + 1;
        cursor += 1;
        let mut depth = 1usize;
        let mut in_string = false;
        let mut escaped = false;
        while cursor < bytes.len() && depth > 0 {
            let ch = bytes[cursor];
            if in_string {
                if escaped { escaped = false; }
                else if ch == b'\\' { escaped = true; }
                else if ch == b'"' { in_string = false; }
            } else if ch == b'"' { in_string = true; }
            else if ch == b'(' { depth += 1; }
            else if ch == b')' { depth -= 1; }
            cursor += 1;
        }
        let args_end = cursor.saturating_sub(1);
        found.push((name, text[args_start..args_end].to_string()));
        index = end;
    }
    found
}

fn named_string_values(arguments: &str, key: &str) -> Vec<String> {
    let bytes = arguments.as_bytes();
    let mut values = Vec::new();
    let mut index = 0usize;
    while index + key.len() <= bytes.len() {
        if bytes[index..].starts_with(key.as_bytes()) {
            let before_ok = index == 0 || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_');
            let after = index + key.len();
            let after_ok = after == bytes.len() || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
            if before_ok && after_ok {
                let mut cursor = after;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
                if cursor < bytes.len() && bytes[cursor] == b'=' {
                    cursor += 1;
                    while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
                    while cursor < bytes.len() && bytes[cursor] != b'"' && bytes[cursor] != b',' && bytes[cursor] != b'}' { cursor += 1; }
                    while cursor < bytes.len() && bytes[cursor] == b'"' {
                        cursor += 1;
                        let start = cursor;
                        let mut escaped = false;
                        while cursor < bytes.len() {
                            if escaped { escaped = false; }
                            else if bytes[cursor] == b'\\' { escaped = true; }
                            else if bytes[cursor] == b'"' { break; }
                            cursor += 1;
                        }
                        if cursor <= bytes.len() { values.push(arguments[start..cursor].to_string()); }
                        if cursor < bytes.len() { cursor += 1; }
                        while cursor < bytes.len() && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b',') { cursor += 1; }
                    }
                }
            }
        }
        index += 1;
    }
    values
}

fn class_literal_values(arguments: &str) -> Vec<String> {
    let mut values = Vec::new();
    for token in arguments.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| node_text(child, source))
}

fn annotation_hints(node: Node<'_>, source: &str) -> Vec<String> {
    let mut annotations = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            for token in node_text(child, source)
                .split_whitespace()
                .filter(|part| part.starts_with('@'))
            {
                let cleaned = token
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.');
                if !cleaned.is_empty() {
                    annotations.push(cleaned.to_string());
                }
            }
        }
    }
    annotations.sort();
    annotations.dedup();
    annotations
}

fn is_event_like(name: &str, expression: &str) -> bool {
    let lower = format!("{name} {expression}").to_ascii_lowercase();
    [
        "register",
        "listener",
        "subscribe",
        "event",
        "callback",
        "hook",
        "onclient",
        "onserver",
        "onrender",
        "onregister",
        "addlistener",
        "registerevent",
        "registerfor",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn first_syntax_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(error) = first_syntax_error(child) {
            return Some(error);
        }
    }
    None
}

fn record_syntax_error(path: &str, source: &str, error: Node<'_>, output: &mut JavaAnalysis) {
    if output.syntax_error_details.len() >= 2_000 {
        return;
    }
    let position = error.start_position();
    let excerpt = source
        .lines()
        .nth(position.row)
        .unwrap_or("")
        .trim()
        .chars()
        .take(240)
        .collect();
    output.syntax_error_details.push(SyntaxErrorDetail {
        source_file: path.to_string(),
        line: position.row + 1,
        column: position.column + 1,
        node_kind: error.kind().to_string(),
        excerpt,
    });
}

fn update_control_flow(kind: &str, summary: &mut ControlFlowSummary) {
    match kind {
        "if_statement" => summary.conditionals += 1,
        "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement" => {
            summary.loops += 1;
        }
        "switch_expression" => summary.switches += 1,
        "try_statement" | "try_with_resources_statement" | "catch_clause" => {
            summary.try_blocks += 1;
        }
        "lambda_expression" => summary.lambdas += 1,
        "field_declaration" => summary.field_declarations += 1,
        "object_creation_expression" => summary.object_creations += 1,
        "method_reference" => summary.method_references += 1,
        "assignment_expression" => summary.assignments += 1,
        "field_access" => summary.field_accesses += 1,
        "return_statement" => summary.return_statements += 1,
        "throw_statement" => summary.throw_statements += 1,
        "synchronized_statement" => summary.synchronized_blocks += 1,
        _ => {}
    }
}

fn walk_ast(
    node: Node<'_>,
    source: &str,
    path: &str,
    package_name: &str,
    owner: &str,
    method: &str,
    output: &mut JavaAnalysis,
) {
    let kind = node.kind();
    update_control_flow(kind, &mut output.control_flow);

    let mut next_owner = owner.to_string();
    let mut next_method = method.to_string();

    if matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    ) {
        if let Some(name) = field_text(node, "name", source) {
            let qualified = if owner.is_empty() {
                if package_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{package_name}.{name}")
                }
            } else {
                format!("{}${}", owner, name)
            };
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                if annotation.to_ascii_lowercase().contains("mixin")
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_class_annotation".to_string(),
                        symbol: qualified.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.classes.len() < MAX_DECLARATIONS_TOTAL {
                output.classes.push(ClassInfo {
                    source_file: path.to_string(),
                    package_name: package_name.to_string(),
                    qualified_name: qualified.clone(),
                    kind: kind.trim_end_matches("_declaration").to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                });
            }
            next_owner = qualified;
        }
    }

    if matches!(kind, "method_declaration" | "constructor_declaration") {
        if let Some(name) = field_text(node, "name", source) {
            next_method = format!("{next_owner}#{name}");
            let parameters = node.child_by_field_name("parameters");
            let parameter_types = parameters
                .map(|params| {
                    let mut values = Vec::new();
                    let mut cursor = params.walk();
                    for parameter in params.named_children(&mut cursor) {
                        if let Some(parameter_type) = parameter.child_by_field_name("type") {
                            values.push(node_text(parameter_type, source).trim().to_string());
                        }
                    }
                    values
                })
                .unwrap_or_default();
            let return_type = field_text(node, "type", source).map(|value| value.trim().to_string());
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                let lower = annotation.to_ascii_lowercase();
                if ["inject", "redirect", "modifyarg", "modifyvariable", "wrapoperation", "overwrite", "shadow", "accessor", "invoker"]
                    .iter()
                    .any(|needle| lower.contains(needle))
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_method_annotation".to_string(),
                        symbol: next_method.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.methods.len() < MAX_DECLARATIONS_TOTAL {
                output.methods.push(MethodInfo {
                    source_file: path.to_string(),
                    owner: next_owner.clone(),
                    name: name.to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                    parameter_types,
                    return_type,
                });
            }
        }
    }

    if kind == "package_declaration" || kind == "import_declaration" {
        let value = node_text(node, source)
            .trim()
            .trim_end_matches(';')
            .to_string();
        if kind == "package_declaration" && !output.packages.contains(&value) {
            output.packages.push(value);
        } else if kind == "import_declaration" && output.imports.len() < 50_000 {
            let import_text = value.trim_start_matches("import").trim();
            let is_static = import_text.starts_with("static ");
            let import_name = import_text.trim_start_matches("static ").trim().to_string();
            let is_wildcard = import_name.ends_with(".*");
            output.imports.push(value);
            if output.import_bindings.len() < 50_000 {
                output.import_bindings.push(ImportInfo {
                    source_file: path.to_string(),
                    import_name,
                    is_static,
                    is_wildcard,
                });
            }
        }
    }

    if kind == "method_invocation" && output.call_edges.len() < MAX_CALL_EDGES_TOTAL {
        let name = field_text(node, "name", source).unwrap_or("<unknown>");
        let expression = node_text(node, source).trim().to_string();
        let receiver = field_text(node, "object", source).map(str::to_string);
        let event_like = is_event_like(name, &expression);
        let line = node.start_position().row + 1;
        let caller = if next_method.is_empty() {
            format!("{next_owner}#<initializer>")
        } else {
            next_method.clone()
        };
        output.call_edges.push(CallEdge {
            source_file: path.to_string(),
            caller: caller.clone(),
            callee_name: name.to_string(),
            receiver,
            callee_expression: expression,
            argument_count: node
                .child_by_field_name("arguments")
                .map(|arguments| arguments.named_child_count()),
            resolved_target: None,
            resolution: "unresolved; expression-only static edge".to_string(),
            line,
            event_like,
        });
        if event_like && output.event_hooks.len() < MAX_EVENT_HOOKS {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: caller,
                line,
                reason: format!("method invocation resembles event/listener registration: {name}"),
            });
        }
    }

    if matches!(kind, "marker_annotation" | "annotation") {
        let annotation = node_text(node, source);
        let lower = annotation.to_ascii_lowercase();
        if (lower.contains("subscribe") || lower.contains("event") || lower.contains("callback"))
            && output.event_hooks.len() < MAX_EVENT_HOOKS
        {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: if next_method.is_empty() {
                    next_owner.clone()
                } else {
                    next_method.clone()
                },
                line: node.start_position().row + 1,
                reason: format!("event-related annotation: {}", annotation.trim()),
            });
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ast(child, source, path, package_name, &next_owner, &next_method, output);
    }
}

fn resolve_same_file_calls(output: &mut JavaAnalysis, method_start: usize, call_start: usize) {
    let methods = &output.methods[method_start..];
    for edge in &mut output.call_edges[call_start..] {
        if edge
            .receiver
            .as_deref()
            .is_some_and(|receiver| receiver != "this" && receiver != "super")
        {
            continue;
        }
        let mut candidates = methods.iter().filter(|method| {
            method.name == edge.callee_name
                && edge.argument_count == Some(method.parameter_types.len())
        });
        if let Some(target) = candidates.next() {
            if candidates.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", target.owner, target.name));
                edge.resolution =
                    "unique same-file method-name match; type checking not performed".to_string();
            }
        }
    }
}
pub fn resolve_project_calls(output: &mut JavaAnalysis) {
    for edge in &mut output.call_edges {
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
)) {
        if let Some(class_name) = token.strip_suffix(".class") {
            if !class_name.is_empty() { values.push(class_name.to_string()); }
        }
    }
    values.sort();
    values.dedup();
    values
}

fn named_value_token(arguments: &str, key: &str) -> Option<String> {
    arguments.split(|ch: char| ch == ',' || ch == ')').find_map(|part| {
        let value = part.trim().strip_prefix(key)?.trim().strip_prefix('=')?.trim();
        if value.is_empty() { None } else { Some(value.trim_matches('"').to_string()) }
    })
}

fn first_string_literal(arguments: &str) -> Option<String> {
    let start = arguments.find('"')? + 1;
    let rest = &arguments[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn numeric_argument(arguments: &str, key: &str) -> Option<i64> {
    arguments.split(|ch: char| ch == ',' || ch == ')')
        .find_map(|part| part.trim().strip_prefix(key).and_then(|v| v.trim().strip_prefix('='))?.trim().parse().ok())
}

fn boolean_argument(arguments: &str, key: &str) -> Option<bool> {
    arguments.split(|ch: char| ch == ',' || ch == ')')
        .find_map(|part| part.trim().strip_prefix(key).and_then(|v| v.trim().strip_prefix('='))?.trim().parse().ok())
}

fn build_mixin_evidence(path: &str, owner: &str, member: &str, raw_modifiers: &str, output: &mut JavaAnalysis) {
    for (annotation, arguments) in annotation_invocations(raw_modifiers) {
        let simple = annotation.rsplit('.').next().unwrap_or(&annotation);
        let lower = simple.to_ascii_lowercase();
        let is_mixin = lower == "mixin";
        let is_injector = ["inject", "redirect", "modifyarg", "modifyvariable", "modifyconstant", "modifyexpressionvalue", "modifyreceiver", "modifyreturnvalue", "wrapoperation", "wrapwithcondition", "overwrite", "shadow", "accessor", "invoker"].contains(&lower.as_str());
        if !is_mixin && !is_injector { continue; }
        let mut injection_points = Vec::new();
        let mut at_targets = Vec::new();
        let mut ordinal = None;
        let mut shift = None;
        for (nested_name, nested_args) in annotation_invocations(&arguments) {
            if nested_name.rsplit('.').next() == Some("At") {
                let mut points = named_string_values(&nested_args, "value");
                if points.is_empty() { points.extend(first_string_literal(&nested_args)); }
                injection_points.extend(points);
                at_targets.extend(named_string_values(&nested_args, "target"));
                ordinal = ordinal.or_else(|| numeric_argument(&nested_args, "ordinal"));
                shift = shift.or_else(|| named_value_token(&nested_args, "shift"));
            }
        }
        let mut target_classes = named_string_values(&arguments, "targets");
        target_classes.extend(class_literal_values(&arguments));
        target_classes.sort();
        target_classes.dedup();
        if output.mixin_evidence.len() < MAX_DECLARATIONS_TOTAL {
            output.mixin_evidence.push(MixinEvidence {
                source_file: path.to_string(),
                owner: owner.to_string(),
                member: member.to_string(),
                annotation: simple.to_string(),
                raw_arguments: arguments.chars().take(2_000).collect(),
                target_classes,
                target_methods: named_string_values(&arguments, "method"),
                injection_points,
                at_targets,
                ordinal,
                shift,
                cancellable: boolean_argument(&arguments, "cancellable"),
            });
        }
    }
}

fn callback_expressions(node: Node<'_>, source: &str, output: &mut Vec<String>) {
    if matches!(node.kind(), "method_reference" | "lambda_expression") && output.len() < 64 {
        output.push(node_text(node, source).trim().chars().take(300).collect());
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) { callback_expressions(child, source, output); }
}

fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| node_text(child, source))
}

fn annotation_hints(node: Node<'_>, source: &str) -> Vec<String> {
    let mut annotations = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            for token in node_text(child, source)
                .split_whitespace()
                .filter(|part| part.starts_with('@'))
            {
                let cleaned = token
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.');
                if !cleaned.is_empty() {
                    annotations.push(cleaned.to_string());
                }
            }
        }
    }
    annotations.sort();
    annotations.dedup();
    annotations
}

fn is_event_like(name: &str, expression: &str) -> bool {
    let lower = format!("{name} {expression}").to_ascii_lowercase();
    [
        "register",
        "listener",
        "subscribe",
        "event",
        "callback",
        "hook",
        "onclient",
        "onserver",
        "onrender",
        "onregister",
        "addlistener",
        "registerevent",
        "registerfor",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn first_syntax_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(error) = first_syntax_error(child) {
            return Some(error);
        }
    }
    None
}

fn record_syntax_error(path: &str, source: &str, error: Node<'_>, output: &mut JavaAnalysis) {
    if output.syntax_error_details.len() >= 2_000 {
        return;
    }
    let position = error.start_position();
    let excerpt = source
        .lines()
        .nth(position.row)
        .unwrap_or("")
        .trim()
        .chars()
        .take(240)
        .collect();
    output.syntax_error_details.push(SyntaxErrorDetail {
        source_file: path.to_string(),
        line: position.row + 1,
        column: position.column + 1,
        node_kind: error.kind().to_string(),
        excerpt,
    });
}

fn update_control_flow(kind: &str, summary: &mut ControlFlowSummary) {
    match kind {
        "if_statement" => summary.conditionals += 1,
        "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement" => {
            summary.loops += 1;
        }
        "switch_expression" => summary.switches += 1,
        "try_statement" | "try_with_resources_statement" | "catch_clause" => {
            summary.try_blocks += 1;
        }
        "lambda_expression" => summary.lambdas += 1,
        "field_declaration" => summary.field_declarations += 1,
        "object_creation_expression" => summary.object_creations += 1,
        "method_reference" => summary.method_references += 1,
        "assignment_expression" => summary.assignments += 1,
        "field_access" => summary.field_accesses += 1,
        "return_statement" => summary.return_statements += 1,
        "throw_statement" => summary.throw_statements += 1,
        "synchronized_statement" => summary.synchronized_blocks += 1,
        _ => {}
    }
}

fn walk_ast(
    node: Node<'_>,
    source: &str,
    path: &str,
    package_name: &str,
    owner: &str,
    method: &str,
    output: &mut JavaAnalysis,
) {
    let kind = node.kind();
    update_control_flow(kind, &mut output.control_flow);

    let mut next_owner = owner.to_string();
    let mut next_method = method.to_string();

    if matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    ) {
        if let Some(name) = field_text(node, "name", source) {
            let qualified = if owner.is_empty() {
                if package_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{package_name}.{name}")
                }
            } else {
                format!("{}${}", owner, name)
            };
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                if annotation.to_ascii_lowercase().contains("mixin")
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_class_annotation".to_string(),
                        symbol: qualified.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.classes.len() < MAX_DECLARATIONS_TOTAL {
                output.classes.push(ClassInfo {
                    source_file: path.to_string(),
                    package_name: package_name.to_string(),
                    qualified_name: qualified.clone(),
                    kind: kind.trim_end_matches("_declaration").to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                });
            }
            next_owner = qualified;
        }
    }

    if matches!(kind, "method_declaration" | "constructor_declaration") {
        if let Some(name) = field_text(node, "name", source) {
            next_method = format!("{next_owner}#{name}");
            let parameters = node.child_by_field_name("parameters");
            let parameter_types = parameters
                .map(|params| {
                    let mut values = Vec::new();
                    let mut cursor = params.walk();
                    for parameter in params.named_children(&mut cursor) {
                        if let Some(parameter_type) = parameter.child_by_field_name("type") {
                            values.push(node_text(parameter_type, source).trim().to_string());
                        }
                    }
                    values
                })
                .unwrap_or_default();
            let return_type = field_text(node, "type", source).map(|value| value.trim().to_string());
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                let lower = annotation.to_ascii_lowercase();
                if ["inject", "redirect", "modifyarg", "modifyvariable", "wrapoperation", "overwrite", "shadow", "accessor", "invoker"]
                    .iter()
                    .any(|needle| lower.contains(needle))
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_method_annotation".to_string(),
                        symbol: next_method.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.methods.len() < MAX_DECLARATIONS_TOTAL {
                output.methods.push(MethodInfo {
                    source_file: path.to_string(),
                    owner: next_owner.clone(),
                    name: name.to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                    parameter_types,
                    return_type,
                });
            }
        }
    }

    if kind == "package_declaration" || kind == "import_declaration" {
        let value = node_text(node, source)
            .trim()
            .trim_end_matches(';')
            .to_string();
        if kind == "package_declaration" && !output.packages.contains(&value) {
            output.packages.push(value);
        } else if kind == "import_declaration" && output.imports.len() < 50_000 {
            let import_text = value.trim_start_matches("import").trim();
            let is_static = import_text.starts_with("static ");
            let import_name = import_text.trim_start_matches("static ").trim().to_string();
            let is_wildcard = import_name.ends_with(".*");
            output.imports.push(value);
            if output.import_bindings.len() < 50_000 {
                output.import_bindings.push(ImportInfo {
                    source_file: path.to_string(),
                    import_name,
                    is_static,
                    is_wildcard,
                });
            }
        }
    }

    if kind == "method_invocation" && output.call_edges.len() < MAX_CALL_EDGES_TOTAL {
        let name = field_text(node, "name", source).unwrap_or("<unknown>");
        let expression = node_text(node, source).trim().to_string();
        let receiver = field_text(node, "object", source).map(str::to_string);
        let event_like = is_event_like(name, &expression);
        let line = node.start_position().row + 1;
        let caller = if next_method.is_empty() {
            format!("{next_owner}#<initializer>")
        } else {
            next_method.clone()
        };
        output.call_edges.push(CallEdge {
            source_file: path.to_string(),
            caller: caller.clone(),
            callee_name: name.to_string(),
            receiver,
            callee_expression: expression,
            argument_count: node
                .child_by_field_name("arguments")
                .map(|arguments| arguments.named_child_count()),
            resolved_target: None,
            resolution: "unresolved; expression-only static edge".to_string(),
            line,
            event_like,
        });
        if event_like && output.event_hooks.len() < MAX_EVENT_HOOKS {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: caller,
                line,
                reason: format!("method invocation resembles event/listener registration: {name}"),
            });
        }
    }

    if matches!(kind, "marker_annotation" | "annotation") {
        let annotation = node_text(node, source);
        let lower = annotation.to_ascii_lowercase();
        if (lower.contains("subscribe") || lower.contains("event") || lower.contains("callback"))
            && output.event_hooks.len() < MAX_EVENT_HOOKS
        {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: if next_method.is_empty() {
                    next_owner.clone()
                } else {
                    next_method.clone()
                },
                line: node.start_position().row + 1,
                reason: format!("event-related annotation: {}", annotation.trim()),
            });
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ast(child, source, path, package_name, &next_owner, &next_method, output);
    }
}

fn resolve_same_file_calls(output: &mut JavaAnalysis, method_start: usize, call_start: usize) {
    let methods = &output.methods[method_start..];
    for edge in &mut output.call_edges[call_start..] {
        if edge
            .receiver
            .as_deref()
            .is_some_and(|receiver| receiver != "this" && receiver != "super")
        {
            continue;
        }
        let mut candidates = methods.iter().filter(|method| {
            method.name == edge.callee_name
                && edge.argument_count == Some(method.parameter_types.len())
        });
        if let Some(target) = candidates.next() {
            if candidates.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", target.owner, target.name));
                edge.resolution =
                    "unique same-file method-name match; type checking not performed".to_string();
            }
        }
    }
}
pub fn resolve_project_calls(output: &mut JavaAnalysis) {
    for edge in &mut output.call_edges {
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
).next() == Some(owner_hint))
        });
        if let Some(method) = candidates.next() {
            if candidates.next().is_none() {
                callback.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                callback.resolution = "unique method-reference target by owner and name; overload/type compatibility not checked".to_string();
            }
        }
    }
    for edge in &mut output.call_edges {
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
) { end += 1; }
        if end == start { index += 1; continue; }
        let name = text[start..end].to_string();
        let mut cursor = end;
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
        if cursor >= bytes.len() || bytes[cursor] != b'(' { found.push((name, String::new())); index = end; continue; }
        let args_start = cursor + 1;
        cursor += 1;
        let mut depth = 1usize;
        let mut in_string = false;
        let mut escaped = false;
        while cursor < bytes.len() && depth > 0 {
            let ch = bytes[cursor];
            if in_string {
                if escaped { escaped = false; }
                else if ch == b'\\' { escaped = true; }
                else if ch == b'"' { in_string = false; }
            } else if ch == b'"' { in_string = true; }
            else if ch == b'(' { depth += 1; }
            else if ch == b')' { depth -= 1; }
            cursor += 1;
        }
        let args_end = cursor.saturating_sub(1);
        found.push((name, text[args_start..args_end].to_string()));
        index = end;
    }
    found
}

fn named_string_values(arguments: &str, key: &str) -> Vec<String> {
    let bytes = arguments.as_bytes();
    let mut values = Vec::new();
    let mut index = 0usize;
    while index + key.len() <= bytes.len() {
        if arguments[index..].starts_with(key) {
            let before_ok = index == 0 || !(bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_');
            let after = index + key.len();
            let after_ok = after == bytes.len() || !(bytes[after].is_ascii_alphanumeric() || bytes[after] == b'_');
            if before_ok && after_ok {
                let mut cursor = after;
                while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
                if cursor < bytes.len() && bytes[cursor] == b'=' {
                    cursor += 1;
                    while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() { cursor += 1; }
                    while cursor < bytes.len() && bytes[cursor] != b'"' && bytes[cursor] != b',' && bytes[cursor] != b'}' { cursor += 1; }
                    while cursor < bytes.len() && bytes[cursor] == b'"' {
                        cursor += 1;
                        let start = cursor;
                        let mut escaped = false;
                        while cursor < bytes.len() {
                            if escaped { escaped = false; }
                            else if bytes[cursor] == b'\\' { escaped = true; }
                            else if bytes[cursor] == b'"' { break; }
                            cursor += 1;
                        }
                        if cursor <= bytes.len() { values.push(arguments[start..cursor].to_string()); }
                        if cursor < bytes.len() { cursor += 1; }
                        while cursor < bytes.len() && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b',') { cursor += 1; }
                    }
                }
            }
        }
        index += 1;
    }
    values
}

fn class_literal_values(arguments: &str) -> Vec<String> {
    let mut values = Vec::new();
    for token in arguments.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '.' || ch == '(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| node_text(child, source))
}

fn annotation_hints(node: Node<'_>, source: &str) -> Vec<String> {
    let mut annotations = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            for token in node_text(child, source)
                .split_whitespace()
                .filter(|part| part.starts_with('@'))
            {
                let cleaned = token
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.');
                if !cleaned.is_empty() {
                    annotations.push(cleaned.to_string());
                }
            }
        }
    }
    annotations.sort();
    annotations.dedup();
    annotations
}

fn is_event_like(name: &str, expression: &str) -> bool {
    let lower = format!("{name} {expression}").to_ascii_lowercase();
    [
        "register",
        "listener",
        "subscribe",
        "event",
        "callback",
        "hook",
        "onclient",
        "onserver",
        "onrender",
        "onregister",
        "addlistener",
        "registerevent",
        "registerfor",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn first_syntax_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(error) = first_syntax_error(child) {
            return Some(error);
        }
    }
    None
}

fn record_syntax_error(path: &str, source: &str, error: Node<'_>, output: &mut JavaAnalysis) {
    if output.syntax_error_details.len() >= 2_000 {
        return;
    }
    let position = error.start_position();
    let excerpt = source
        .lines()
        .nth(position.row)
        .unwrap_or("")
        .trim()
        .chars()
        .take(240)
        .collect();
    output.syntax_error_details.push(SyntaxErrorDetail {
        source_file: path.to_string(),
        line: position.row + 1,
        column: position.column + 1,
        node_kind: error.kind().to_string(),
        excerpt,
    });
}

fn update_control_flow(kind: &str, summary: &mut ControlFlowSummary) {
    match kind {
        "if_statement" => summary.conditionals += 1,
        "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement" => {
            summary.loops += 1;
        }
        "switch_expression" => summary.switches += 1,
        "try_statement" | "try_with_resources_statement" | "catch_clause" => {
            summary.try_blocks += 1;
        }
        "lambda_expression" => summary.lambdas += 1,
        "field_declaration" => summary.field_declarations += 1,
        "object_creation_expression" => summary.object_creations += 1,
        "method_reference" => summary.method_references += 1,
        "assignment_expression" => summary.assignments += 1,
        "field_access" => summary.field_accesses += 1,
        "return_statement" => summary.return_statements += 1,
        "throw_statement" => summary.throw_statements += 1,
        "synchronized_statement" => summary.synchronized_blocks += 1,
        _ => {}
    }
}

fn walk_ast(
    node: Node<'_>,
    source: &str,
    path: &str,
    package_name: &str,
    owner: &str,
    method: &str,
    output: &mut JavaAnalysis,
) {
    let kind = node.kind();
    update_control_flow(kind, &mut output.control_flow);

    let mut next_owner = owner.to_string();
    let mut next_method = method.to_string();

    if matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    ) {
        if let Some(name) = field_text(node, "name", source) {
            let qualified = if owner.is_empty() {
                if package_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{package_name}.{name}")
                }
            } else {
                format!("{}${}", owner, name)
            };
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                if annotation.to_ascii_lowercase().contains("mixin")
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_class_annotation".to_string(),
                        symbol: qualified.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.classes.len() < MAX_DECLARATIONS_TOTAL {
                output.classes.push(ClassInfo {
                    source_file: path.to_string(),
                    package_name: package_name.to_string(),
                    qualified_name: qualified.clone(),
                    kind: kind.trim_end_matches("_declaration").to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                });
            }
            next_owner = qualified;
        }
    }

    if matches!(kind, "method_declaration" | "constructor_declaration") {
        if let Some(name) = field_text(node, "name", source) {
            next_method = format!("{next_owner}#{name}");
            let parameters = node.child_by_field_name("parameters");
            let parameter_types = parameters
                .map(|params| {
                    let mut values = Vec::new();
                    let mut cursor = params.walk();
                    for parameter in params.named_children(&mut cursor) {
                        if let Some(parameter_type) = parameter.child_by_field_name("type") {
                            values.push(node_text(parameter_type, source).trim().to_string());
                        }
                    }
                    values
                })
                .unwrap_or_default();
            let return_type = field_text(node, "type", source).map(|value| value.trim().to_string());
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                let lower = annotation.to_ascii_lowercase();
                if ["inject", "redirect", "modifyarg", "modifyvariable", "wrapoperation", "overwrite", "shadow", "accessor", "invoker"]
                    .iter()
                    .any(|needle| lower.contains(needle))
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_method_annotation".to_string(),
                        symbol: next_method.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.methods.len() < MAX_DECLARATIONS_TOTAL {
                output.methods.push(MethodInfo {
                    source_file: path.to_string(),
                    owner: next_owner.clone(),
                    name: name.to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                    parameter_types,
                    return_type,
                });
            }
        }
    }

    if kind == "package_declaration" || kind == "import_declaration" {
        let value = node_text(node, source)
            .trim()
            .trim_end_matches(';')
            .to_string();
        if kind == "package_declaration" && !output.packages.contains(&value) {
            output.packages.push(value);
        } else if kind == "import_declaration" && output.imports.len() < 50_000 {
            let import_text = value.trim_start_matches("import").trim();
            let is_static = import_text.starts_with("static ");
            let import_name = import_text.trim_start_matches("static ").trim().to_string();
            let is_wildcard = import_name.ends_with(".*");
            output.imports.push(value);
            if output.import_bindings.len() < 50_000 {
                output.import_bindings.push(ImportInfo {
                    source_file: path.to_string(),
                    import_name,
                    is_static,
                    is_wildcard,
                });
            }
        }
    }

    if kind == "method_invocation" && output.call_edges.len() < MAX_CALL_EDGES_TOTAL {
        let name = field_text(node, "name", source).unwrap_or("<unknown>");
        let expression = node_text(node, source).trim().to_string();
        let receiver = field_text(node, "object", source).map(str::to_string);
        let event_like = is_event_like(name, &expression);
        let line = node.start_position().row + 1;
        let caller = if next_method.is_empty() {
            format!("{next_owner}#<initializer>")
        } else {
            next_method.clone()
        };
        output.call_edges.push(CallEdge {
            source_file: path.to_string(),
            caller: caller.clone(),
            callee_name: name.to_string(),
            receiver,
            callee_expression: expression,
            argument_count: node
                .child_by_field_name("arguments")
                .map(|arguments| arguments.named_child_count()),
            resolved_target: None,
            resolution: "unresolved; expression-only static edge".to_string(),
            line,
            event_like,
        });
        if event_like && output.event_hooks.len() < MAX_EVENT_HOOKS {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: caller,
                line,
                reason: format!("method invocation resembles event/listener registration: {name}"),
            });
        }
    }

    if matches!(kind, "marker_annotation" | "annotation") {
        let annotation = node_text(node, source);
        let lower = annotation.to_ascii_lowercase();
        if (lower.contains("subscribe") || lower.contains("event") || lower.contains("callback"))
            && output.event_hooks.len() < MAX_EVENT_HOOKS
        {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: if next_method.is_empty() {
                    next_owner.clone()
                } else {
                    next_method.clone()
                },
                line: node.start_position().row + 1,
                reason: format!("event-related annotation: {}", annotation.trim()),
            });
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ast(child, source, path, package_name, &next_owner, &next_method, output);
    }
}

fn resolve_same_file_calls(output: &mut JavaAnalysis, method_start: usize, call_start: usize) {
    let methods = &output.methods[method_start..];
    for edge in &mut output.call_edges[call_start..] {
        if edge
            .receiver
            .as_deref()
            .is_some_and(|receiver| receiver != "this" && receiver != "super")
        {
            continue;
        }
        let mut candidates = methods.iter().filter(|method| {
            method.name == edge.callee_name
                && edge.argument_count == Some(method.parameter_types.len())
        });
        if let Some(target) = candidates.next() {
            if candidates.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", target.owner, target.name));
                edge.resolution =
                    "unique same-file method-name match; type checking not performed".to_string();
            }
        }
    }
}
pub fn resolve_project_calls(output: &mut JavaAnalysis) {
    for edge in &mut output.call_edges {
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
)) {
        if let Some(class_name) = token.strip_suffix(".class") {
            if !class_name.is_empty() { values.push(class_name.replace('.', "/")); }
        }
    }
    values.sort();
    values.dedup();
    values
}

fn numeric_argument(arguments: &str, key: &str) -> Option<i64> {
    arguments.split(|ch: char| ch == ',' || ch == ')')
        .find_map(|part| part.trim().strip_prefix(key).and_then(|v| v.trim().strip_prefix('='))?.trim().parse().ok())
}

fn boolean_argument(arguments: &str, key: &str) -> Option<bool> {
    arguments.split(|ch: char| ch == ',' || ch == ')')
        .find_map(|part| part.trim().strip_prefix(key).and_then(|v| v.trim().strip_prefix('='))?.trim().parse().ok())
}

fn build_mixin_evidence(path: &str, owner: &str, member: &str, raw_modifiers: &str, output: &mut JavaAnalysis) {
    for (annotation, arguments) in annotation_invocations(raw_modifiers) {
        let simple = annotation.rsplit('.').next().unwrap_or(&annotation);
        let lower = simple.to_ascii_lowercase();
        let is_mixin = lower == "mixin";
        let is_injector = ["inject", "redirect", "modifyarg", "modifyvariable", "modifyconstant", "modifyexpressionvalue", "modifyreceiver", "modifyreturnvalue", "wrapoperation", "wrapwithcondition", "overwrite", "shadow", "accessor", "invoker"].contains(&lower.as_str());
        if !is_mixin && !is_injector { continue; }
        let mut injection_points = Vec::new();
        let mut at_targets = Vec::new();
        let mut ordinal = None;
        let mut shift = None;
        for (nested_name, nested_args) in annotation_invocations(&arguments) {
            if nested_name.rsplit('.').next() == Some("At") {
                injection_points.extend(named_string_values(&nested_args, "value"));
                at_targets.extend(named_string_values(&nested_args, "target"));
                ordinal = ordinal.or_else(|| numeric_argument(&nested_args, "ordinal"));
                shift = shift.or_else(|| named_string_values(&nested_args, "shift").into_iter().next());
            }
        }
        let mut target_classes = named_string_values(&arguments, "targets");
        target_classes.extend(class_literal_values(&arguments));
        target_classes.sort();
        target_classes.dedup();
        if output.mixin_evidence.len() < MAX_DECLARATIONS_TOTAL {
            output.mixin_evidence.push(MixinEvidence {
                source_file: path.to_string(),
                owner: owner.to_string(),
                member: member.to_string(),
                annotation: simple.to_string(),
                raw_arguments: arguments.chars().take(2_000).collect(),
                target_classes,
                target_methods: named_string_values(&arguments, "method"),
                injection_points,
                at_targets,
                ordinal,
                shift,
                cancellable: boolean_argument(&arguments, "cancellable"),
            });
        }
    }
}

fn callback_expressions(node: Node<'_>, source: &str, output: &mut Vec<String>) {
    if matches!(node.kind(), "method_reference" | "lambda_expression") && output.len() < 64 {
        output.push(node_text(node, source).trim().chars().take(300).collect());
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) { callback_expressions(child, source, output); }
}

fn node_text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or("")
}

fn field_text<'a>(node: Node<'_>, field: &str, source: &'a str) -> Option<&'a str> {
    node.child_by_field_name(field)
        .map(|child| node_text(child, source))
}

fn annotation_hints(node: Node<'_>, source: &str) -> Vec<String> {
    let mut annotations = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" {
            for token in node_text(child, source)
                .split_whitespace()
                .filter(|part| part.starts_with('@'))
            {
                let cleaned = token
                    .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.');
                if !cleaned.is_empty() {
                    annotations.push(cleaned.to_string());
                }
            }
        }
    }
    annotations.sort();
    annotations.dedup();
    annotations
}

fn is_event_like(name: &str, expression: &str) -> bool {
    let lower = format!("{name} {expression}").to_ascii_lowercase();
    [
        "register",
        "listener",
        "subscribe",
        "event",
        "callback",
        "hook",
        "onclient",
        "onserver",
        "onrender",
        "onregister",
        "addlistener",
        "registerevent",
        "registerfor",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn first_syntax_error(node: Node<'_>) -> Option<Node<'_>> {
    if node.is_error() || node.is_missing() {
        return Some(node);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(error) = first_syntax_error(child) {
            return Some(error);
        }
    }
    None
}

fn record_syntax_error(path: &str, source: &str, error: Node<'_>, output: &mut JavaAnalysis) {
    if output.syntax_error_details.len() >= 2_000 {
        return;
    }
    let position = error.start_position();
    let excerpt = source
        .lines()
        .nth(position.row)
        .unwrap_or("")
        .trim()
        .chars()
        .take(240)
        .collect();
    output.syntax_error_details.push(SyntaxErrorDetail {
        source_file: path.to_string(),
        line: position.row + 1,
        column: position.column + 1,
        node_kind: error.kind().to_string(),
        excerpt,
    });
}

fn update_control_flow(kind: &str, summary: &mut ControlFlowSummary) {
    match kind {
        "if_statement" => summary.conditionals += 1,
        "for_statement" | "enhanced_for_statement" | "while_statement" | "do_statement" => {
            summary.loops += 1;
        }
        "switch_expression" => summary.switches += 1,
        "try_statement" | "try_with_resources_statement" | "catch_clause" => {
            summary.try_blocks += 1;
        }
        "lambda_expression" => summary.lambdas += 1,
        "field_declaration" => summary.field_declarations += 1,
        "object_creation_expression" => summary.object_creations += 1,
        "method_reference" => summary.method_references += 1,
        "assignment_expression" => summary.assignments += 1,
        "field_access" => summary.field_accesses += 1,
        "return_statement" => summary.return_statements += 1,
        "throw_statement" => summary.throw_statements += 1,
        "synchronized_statement" => summary.synchronized_blocks += 1,
        _ => {}
    }
}

fn walk_ast(
    node: Node<'_>,
    source: &str,
    path: &str,
    package_name: &str,
    owner: &str,
    method: &str,
    output: &mut JavaAnalysis,
) {
    let kind = node.kind();
    update_control_flow(kind, &mut output.control_flow);

    let mut next_owner = owner.to_string();
    let mut next_method = method.to_string();

    if matches!(
        kind,
        "class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "record_declaration"
            | "annotation_type_declaration"
    ) {
        if let Some(name) = field_text(node, "name", source) {
            let qualified = if owner.is_empty() {
                if package_name.is_empty() {
                    name.to_string()
                } else {
                    format!("{package_name}.{name}")
                }
            } else {
                format!("{}${}", owner, name)
            };
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                if annotation.to_ascii_lowercase().contains("mixin")
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_class_annotation".to_string(),
                        symbol: qualified.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.classes.len() < MAX_DECLARATIONS_TOTAL {
                output.classes.push(ClassInfo {
                    source_file: path.to_string(),
                    package_name: package_name.to_string(),
                    qualified_name: qualified.clone(),
                    kind: kind.trim_end_matches("_declaration").to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                });
            }
            next_owner = qualified;
        }
    }

    if matches!(kind, "method_declaration" | "constructor_declaration") {
        if let Some(name) = field_text(node, "name", source) {
            next_method = format!("{next_owner}#{name}");
            let parameters = node.child_by_field_name("parameters");
            let parameter_types = parameters
                .map(|params| {
                    let mut values = Vec::new();
                    let mut cursor = params.walk();
                    for parameter in params.named_children(&mut cursor) {
                        if let Some(parameter_type) = parameter.child_by_field_name("type") {
                            values.push(node_text(parameter_type, source).trim().to_string());
                        }
                    }
                    values
                })
                .unwrap_or_default();
            let return_type = field_text(node, "type", source).map(|value| value.trim().to_string());
            let annotations = annotation_hints(node, source);
            for annotation in &annotations {
                let lower = annotation.to_ascii_lowercase();
                if ["inject", "redirect", "modifyarg", "modifyvariable", "wrapoperation", "overwrite", "shadow", "accessor", "invoker"]
                    .iter()
                    .any(|needle| lower.contains(needle))
                    && output.integration_evidence.len() < MAX_DECLARATIONS_TOTAL
                {
                    output.integration_evidence.push(IntegrationEvidence {
                        source_file: path.to_string(),
                        kind: "mixin_method_annotation".to_string(),
                        symbol: next_method.clone(),
                        line: node.start_position().row + 1,
                        annotation: annotation.clone(),
                    });
                }
            }
            if output.methods.len() < MAX_DECLARATIONS_TOTAL {
                output.methods.push(MethodInfo {
                    source_file: path.to_string(),
                    owner: next_owner.clone(),
                    name: name.to_string(),
                    line: node.start_position().row + 1,
                    annotations,
                    parameter_types,
                    return_type,
                });
            }
        }
    }

    if kind == "package_declaration" || kind == "import_declaration" {
        let value = node_text(node, source)
            .trim()
            .trim_end_matches(';')
            .to_string();
        if kind == "package_declaration" && !output.packages.contains(&value) {
            output.packages.push(value);
        } else if kind == "import_declaration" && output.imports.len() < 50_000 {
            let import_text = value.trim_start_matches("import").trim();
            let is_static = import_text.starts_with("static ");
            let import_name = import_text.trim_start_matches("static ").trim().to_string();
            let is_wildcard = import_name.ends_with(".*");
            output.imports.push(value);
            if output.import_bindings.len() < 50_000 {
                output.import_bindings.push(ImportInfo {
                    source_file: path.to_string(),
                    import_name,
                    is_static,
                    is_wildcard,
                });
            }
        }
    }

    if kind == "method_invocation" && output.call_edges.len() < MAX_CALL_EDGES_TOTAL {
        let name = field_text(node, "name", source).unwrap_or("<unknown>");
        let expression = node_text(node, source).trim().to_string();
        let receiver = field_text(node, "object", source).map(str::to_string);
        let event_like = is_event_like(name, &expression);
        let line = node.start_position().row + 1;
        let caller = if next_method.is_empty() {
            format!("{next_owner}#<initializer>")
        } else {
            next_method.clone()
        };
        output.call_edges.push(CallEdge {
            source_file: path.to_string(),
            caller: caller.clone(),
            callee_name: name.to_string(),
            receiver,
            callee_expression: expression,
            argument_count: node
                .child_by_field_name("arguments")
                .map(|arguments| arguments.named_child_count()),
            resolved_target: None,
            resolution: "unresolved; expression-only static edge".to_string(),
            line,
            event_like,
        });
        if event_like && output.event_hooks.len() < MAX_EVENT_HOOKS {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: caller,
                line,
                reason: format!("method invocation resembles event/listener registration: {name}"),
            });
        }
    }

    if matches!(kind, "marker_annotation" | "annotation") {
        let annotation = node_text(node, source);
        let lower = annotation.to_ascii_lowercase();
        if (lower.contains("subscribe") || lower.contains("event") || lower.contains("callback"))
            && output.event_hooks.len() < MAX_EVENT_HOOKS
        {
            output.event_hooks.push(EventHook {
                source_file: path.to_string(),
                owner: next_owner.clone(),
                method: if next_method.is_empty() {
                    next_owner.clone()
                } else {
                    next_method.clone()
                },
                line: node.start_position().row + 1,
                reason: format!("event-related annotation: {}", annotation.trim()),
            });
        }
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_ast(child, source, path, package_name, &next_owner, &next_method, output);
    }
}

fn resolve_same_file_calls(output: &mut JavaAnalysis, method_start: usize, call_start: usize) {
    let methods = &output.methods[method_start..];
    for edge in &mut output.call_edges[call_start..] {
        if edge
            .receiver
            .as_deref()
            .is_some_and(|receiver| receiver != "this" && receiver != "super")
        {
            continue;
        }
        let mut candidates = methods.iter().filter(|method| {
            method.name == edge.callee_name
                && edge.argument_count == Some(method.parameter_types.len())
        });
        if let Some(target) = candidates.next() {
            if candidates.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", target.owner, target.name));
                edge.resolution =
                    "unique same-file method-name match; type checking not performed".to_string();
            }
        }
    }
}
pub fn resolve_project_calls(output: &mut JavaAnalysis) {
    for edge in &mut output.call_edges {
        if edge.resolved_target.is_some() {
            continue;
        }
        let Some(receiver) = edge.receiver.as_deref() else {
            continue;
        };
        let source_package = output
            .source_units
            .iter()
            .find(|unit| unit.source_file == edge.source_file)
            .map(|unit| unit.package_name.as_str())
            .unwrap_or("");
        let explicit_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && !item.is_static && !item.is_wildcard)
            .map(|item| item.import_name.as_str())
            .collect();
        let wildcard_imports: Vec<&str> = output
            .import_bindings
            .iter()
            .filter(|item| item.source_file == edge.source_file && item.is_wildcard)
            .map(|item| item.import_name.trim_end_matches(".*"))
            .collect();

        let mut classes = output.classes.iter().filter(|class| {
            let simple_name = class.qualified_name.rsplit(|ch| ch == '.' || ch == '$').next().unwrap_or(&class.qualified_name);
            class.qualified_name == receiver
                || (!source_package.is_empty()
                    && class.package_name == source_package
                    && simple_name == receiver)
                || explicit_imports.iter().any(|name| *name == class.qualified_name.as_str() && name.rsplit('.').next() == Some(receiver))
                || wildcard_imports.iter().any(|package| {
                    class.package_name == *package && simple_name == receiver
                })
        });
        let Some(class) = classes.next() else {
            continue;
        };
        if classes.next().is_some() {
            continue;
        }
        let owner = class.qualified_name.clone();
        let mut methods = output.methods.iter().filter(|method| {
            method.owner == owner
                && method.name == edge.callee_name
                && method.parameter_types.len() == edge.argument_count.unwrap_or(usize::MAX)
        });
        if let Some(method) = methods.next() {
            if methods.next().is_none() {
                edge.resolved_target = Some(format!("{}#{}", method.owner, method.name));
                edge.resolution =
                    "unique imported/same-package project class and argument-count match; parameter types are not type-checked"
                        .to_string();
            }
        }
    }

    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut unresolved = 0usize;
    for edge in &output.call_edges {
        if let Some(target) = &edge.resolved_target {
            if !nodes.contains(&edge.caller) {
                nodes.push(edge.caller.clone());
            }
            if !nodes.contains(target) {
                nodes.push(target.clone());
            }
            if edges.len() < MAX_CALL_EDGES_TOTAL {
                edges.push(DependencyEdge {
                    source_file: edge.source_file.clone(),
                    from: edge.caller.clone(),
                    to: target.clone(),
                    line: edge.line,
                    resolution: edge.resolution.clone(),
                });
            }
        } else {
            unresolved += 1;
        }
    }
    nodes.sort();
    nodes.dedup();
    output.dependency_graph = DependencyGraph {
        nodes,
        edges,
        unresolved_call_count: unresolved,
    };
}

fn feature_patterns() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        (
            "HUD / overlay rendering",
            &[
                "render",
                "overlay",
                "hud",
                "tooltip",
                "screen",
                "drawcontext",
            ],
        ),
        (
            "Block / world inspection",
            &[
                "blockstate",
                "blockentity",
                "level",
                "world",
                "blockpos",
                "raycast",
            ],
        ),
        (
            "Entity inspection",
            &["entity", "livingentity", "player", "mob", "attributes"],
        ),
        (
            "Item / inventory inspection",
            &["itemstack", "inventory", "container", "slot", "itemhandler"],
        ),
        (
            "Fluid / energy integrations",
            &["fluid", "energy", "capability", "storag"],
        ),
        (
            "Event-driven lifecycle",
            &["event", "callback", "listener", "register", "subscribe"],
        ),
        (
            "Networking / synchronization",
            &["packet", "payload", "network", "channel", "sync", "codec"],
        ),
        (
            "Configuration / preferences",
            &["config", "option", "setting", "keybinding"],
        ),
        (
            "Mixin / bytecode injection",
            &["mixin", "inject", "redirect", "modifyarg", "wrapoperation"],
        ),
        (
            "Registry / extension API",
            &["registry", "plugin", "provider", "extension", "register"],
        ),
        (
            "Server-side data access",
            &["serverlevel", "serverplayer", "serverside"],
        ),
        (
            "Commands / permissions",
            &["command", "permission", "argument", "dispatcher"],
        ),
    ]
}

fn collect_feature_evidence(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut counts: BTreeMap<&str, (usize, Vec<String>)> = BTreeMap::new();
    for (feature, patterns) in feature_patterns() {
        for (line_index, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if patterns.iter().any(|pattern| lower.contains(pattern)) {
                let entry = counts.entry(feature).or_insert((0, Vec::new()));
                entry.0 += 1;
                if entry.1.len() < 3 {
                    entry
                        .1
                        .push(format!("{path}:{}: {}", line_index + 1, line.trim()));
                }
            }
        }
    }
    for (feature, (evidence_count, examples)) in counts {
        if output.feature_evidence.len() >= MAX_FEATURE_EVIDENCE {
            break;
        }
        output.feature_evidence.push(FeatureEvidence {
            feature: feature.to_string(),
            evidence_count,
            examples,
        });
    }
}

pub fn analyze_java_source(path: &str, source: &str, output: &mut JavaAnalysis) {
    let mut parser = Parser::new();
    if parser
        .set_language(&tree_sitter_java::LANGUAGE.into())
        .is_err()
    {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    }
    let Some(tree) = parser.parse(source, None) else {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        return;
    };
    if tree.root_node().has_error() {
        output.syntax_error_files += 1;
        if output.syntax_error_paths.len() < 2_000 {
            output.syntax_error_paths.push(path.to_string());
        }
        if let Some(error) = first_syntax_error(tree.root_node()) {
            record_syntax_error(path, source, error, output);
        }
    }
    output.parsed_source_files += 1;

    let package_name = {
        let root = tree.root_node();
        let mut cursor = root.walk();
        root.children(&mut cursor)
            .find(|child| child.kind() == "package_declaration")
            .map(|node| {
                node_text(node, source)
                    .trim()
                    .strip_prefix("package")
                    .unwrap_or(node_text(node, source).trim())
                    .trim()
                    .trim_end_matches(';')
                    .trim()
                    .to_string()
            })
            .unwrap_or_default()
    };

    if output.source_units.len() < MAX_DECLARATIONS_TOTAL {
        output.source_units.push(SourceUnitInfo {
            source_file: path.to_string(),
            package_name: package_name.clone(),
        });
    }

    let method_start = output.methods.len();
    let call_start = output.call_edges.len();
    walk_ast(tree.root_node(), source, path, &package_name, "", "", output);
    resolve_same_file_calls(output, method_start, call_start);
    collect_feature_evidence(path, source, output);
}

#[cfg(test)]
mod tests {
    use super::{analyze_java_source, resolve_project_calls, JavaAnalysis};

    #[test]
    fn extracts_java_ast_declarations_and_calls() {
        let source = r#"
            package example;
            import net.fabricmc.fabric.api.event.Event;
            class Demo {
                @SubscribeEvent
                void register() {
                    Event.register(this::onTick);
                    refreshHud();
                }
                void onTick() {}
                void refreshHud() {}
            }
        "#;
        let mut report = JavaAnalysis::default();
        analyze_java_source("Demo.java", source, &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert!(report.classes.iter().any(|item| item.qualified_name == "example.Demo"));
        assert!(report.methods.iter().any(|item| item.name == "register"));
        assert!(report.call_edges.iter().any(|item| item.callee_expression.contains("Event.register")));
        assert!(report.call_edges.iter().any(|item| item.resolved_target.as_deref() == Some("example.Demo#refreshHud")));
        assert!(!report.event_hooks.is_empty());
        assert!(report.feature_evidence.iter().any(|item| item.feature == "HUD / overlay rendering"));
    }

    #[test]
    fn resolves_imported_cross_file_method_and_builds_dependency_graph() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("cross-file call edge");
        assert_eq!(edge.resolved_target.as_deref(), Some("app.util.Helper#tick"));
        assert_eq!(edge.argument_count, Some(1));
        assert_eq!(report.dependency_graph.edges.len(), 1);
        assert!(edge.resolution.contains("imported/same-package"));
    }

    #[test]
    fn keeps_overloads_with_same_arity_unresolved() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/app/Entry.java",
            "package app; import app.util.Helper; class Entry { void run() { Helper.tick(1); } }",
            &mut report,
        );
        analyze_java_source(
            "src/app/util/Helper.java",
            "package app.util; class Helper { static void tick(int value) {} static void tick(String value) {} }",
            &mut report,
        );
        resolve_project_calls(&mut report);
        let edge = report.call_edges.iter().find(|edge| edge.callee_name == "tick").expect("call edge");
        assert!(edge.resolved_target.is_none());
    }

    #[test]
    fn records_mixin_annotations_as_static_evidence() {
        let mut report = JavaAnalysis::default();
        analyze_java_source(
            "src/example/MixinHud.java",
            "package example; @Mixin(Target.class) class MixinHud { @Inject(method = \"render\", at = @At(\"HEAD\")) void inject() {} }",
            &mut report,
        );
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_class_annotation"));
        assert!(report.integration_evidence.iter().any(|item| item.kind == "mixin_method_annotation"));
    }

    #[test]
    fn reports_invalid_java_without_panicking() {
        let mut report = JavaAnalysis::default();
        analyze_java_source("Broken.java", "class { this is not Java", &mut report);
        assert_eq!(report.parsed_source_files, 1);
        assert_eq!(report.syntax_error_files, 1);
        assert_eq!(report.syntax_error_details.len(), 1);
        assert!(report.syntax_error_details[0].line > 0);
        assert!(!report.syntax_error_details[0].node_kind.is_empty());
    }
}
