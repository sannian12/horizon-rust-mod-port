use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs::File, io::Read, path::PathBuf, time::Duration};

mod java_analysis;
use java_analysis::{analyze_java_source, resolve_project_calls, JavaAnalysis};

const MAX_ARCHIVE_ENTRIES: usize = 100_000;
const MAX_METADATA_BYTES: u64 = 64 * 1024;
const MAX_INVENTORY_ITEMS: usize = 20_000;
const MAX_SOURCE_FILE_BYTES: u64 = 1024 * 1024;
const MAX_TOTAL_SOURCE_BYTES: usize = 32 * 1024 * 1024;
const MAX_INTEGRATION_RESOURCE_BYTES: u64 = 1024 * 1024;
const MAX_INTEGRATION_EVIDENCE_ITEMS: usize = 5_000;

#[derive(Parser)]
#[command(
    name = "horizon-port",
    version,
    about = "Discover and inspect Java mod artifacts for a Rust port"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Search {
        #[arg(long)]
        query: String,
        #[arg(long, default_value_t = 20)]
        limit: u8,
        #[arg(long, default_value = "mod")]
        project_type: String,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    Inspect {
        #[arg(long)]
        jar: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Generate a project by invoking the official cargo-horizon-mod tool.
    Scaffold {
        #[arg(long)]
        name: String,
        #[arg(long, value_parser = ["native", "wasm"])]
        kind: String,
        #[arg(long, default_value = ".")]
        output_dir: PathBuf,
    },
}

#[derive(Debug, Deserialize, Serialize)]
struct SearchResponse {
    hits: Vec<ProjectHit>,
    total_hits: u32,
}

#[derive(Debug, Deserialize, Serialize)]
struct ProjectHit {
    project_id: String,
    slug: String,
    title: String,
    description: String,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    versions: Vec<String>,
    #[serde(default)]
    downloads: u64,
}

#[derive(Debug, Serialize)]
struct MetadataFile {
    path: String,
    content: String,
    truncated: bool,
    license_hints: Vec<String>,
    dependency_hints: Vec<String>,
    entrypoint_hints: Vec<String>,
}

#[derive(Debug, Serialize)]
struct IntegrationResourceEvidence {
    path: String,
    kind: String,
    entries: Vec<String>,
}

#[derive(Debug, Serialize)]
struct RustFeaturePlan {
    feature: String,
    evidence_count: usize,
    rust_module: String,
    status: String,
    implementation_note: String,
}

#[derive(Debug, Serialize)]
struct Inspection {
    input_file: String,
    archive_entry_count: usize,
    archive_entries: Vec<String>,
    metadata: Vec<MetadataFile>,
    java_source_files: Vec<String>,
    compiled_class_files: Vec<String>,
    java_analysis: JavaAnalysis,
    integration_resources: Vec<IntegrationResourceEvidence>,
    rust_feature_plan: Vec<RustFeaturePlan>,
    bundled_license_files: Vec<String>,
    license_status: String,
    porting_warning: String,
    note: String,
}

fn write_json<T: Serialize>(value: &T, output: Option<PathBuf>) -> Result<()> {
    let json = serde_json::to_string_pretty(value)?;
    if let Some(path) = output {
        std::fs::write(&path, json).with_context(|| format!("write {}", path.display()))?;
    } else {
        println!("{json}");
    }
    Ok(())
}

fn is_mod_metadata(path: &str) -> bool {
    [
        "fabric.mod.json",
        "quilt.mod.json",
        "mods.toml",
        "mcmod.info",
        "neoforge.mods.toml",
    ]
    .iter()
    .any(|suffix| path.ends_with(suffix))
}

fn push_hint(output: &mut Vec<String>, key: &str, value: &Value) {
    match value {
        Value::String(text) if !text.trim().is_empty() => {
            output.push(format!("{key}: {}", text.trim()));
        }
        Value::Number(number) => output.push(format!("{key}: {number}")),
        Value::Bool(flag) => output.push(format!("{key}: {flag}")),
        Value::Array(items) => {
            for item in items {
                push_hint(output, key, item);
            }
        }
        Value::Object(map) => {
            for (child_key, child) in map {
                push_hint(output, &format!("{key}.{child_key}"), child);
            }
        }
        _ => {}
    }
}

fn collect_hints(
    value: &Value,
    path: &str,
    licenses: &mut Vec<String>,
    dependencies: &mut Vec<String>,
    entrypoints: &mut Vec<String>,
) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                let lower = key.to_ascii_lowercase();
                if lower.contains("license") {
                    push_hint(licenses, &next, child);
                } else if lower.contains("depend")
                    || lower.contains("requir")
                    || lower.contains("suggest")
                    || lower.contains("recommend")
                    || lower.contains("break")
                    || lower.contains("conflict")
                {
                    push_hint(dependencies, &next, child);
                } else if lower.contains("entrypoint") || lower == "main" || lower == "initializer"
                {
                    push_hint(entrypoints, &next, child);
                } else {
                    collect_hints(child, &next, licenses, dependencies, entrypoints);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_hints(item, path, licenses, dependencies, entrypoints);
            }
        }
        _ => {}
    }
}

fn extract_hints(path: &str, content: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut licenses = Vec::new();
    let mut dependencies = Vec::new();
    let mut entrypoints = Vec::new();

    if path.ends_with(".json") {
        if let Ok(value) = serde_json::from_str::<Value>(content) {
            collect_hints(
                &value,
                "",
                &mut licenses,
                &mut dependencies,
                &mut entrypoints,
            );
        }
    }

    for line in content.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if lower.starts_with("license") || lower.starts_with("\"license\"") {
            licenses.push(trimmed.to_string());
        }
        if [
            "depends",
            "depends_on",
            "dependencies",
            "requires",
            "suggests",
            "recommends",
            "breaks",
            "conflicts",
            "modid",
        ]
        .iter()
        .any(|key| lower.starts_with(key))
        {
            dependencies.push(trimmed.to_string());
        }
        if lower.starts_with("entrypoints") || lower.starts_with("modid") {
            entrypoints.push(trimmed.to_string());
        }
    }

    for list in [&mut licenses, &mut dependencies, &mut entrypoints] {
        list.sort();
        list.dedup();
    }
    (licenses, dependencies, entrypoints)
}

fn search(query: String, limit: u8, project_type: String, output: Option<PathBuf>) -> Result<()> {
    if query.trim().is_empty() {
        bail!("query must not be empty");
    }
    if !["mod", "modpack", "resourcepack", "shader"].contains(&project_type.as_str()) {
        bail!("unsupported project type: {project_type}");
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent("horizon-rust-mod-port/0.4 (mod discovery)")
        .timeout(Duration::from_secs(30))
        .build()?;
    let facets = format!("[[\"project_type:{}\"]]", project_type);
    let response = client
        .get("https://api.modrinth.com/v2/search")
        .query(&[
            ("query", query),
            ("limit", limit.clamp(1, 100).to_string()),
            ("facets", facets),
        ])
        .send()?
        .error_for_status()?
        .json::<SearchResponse>()?;
    write_json(&response, output)
}

fn is_license_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let base = lower.rsplit('/').next().unwrap_or(&lower);
    base == "license"
        || base.starts_with("license.")
        || base == "copying"
        || base.starts_with("copying.")
        || base == "notice"
        || base.starts_with("notice.")
}

fn parse_integration_resource(path: &str, content: &str) -> IntegrationResourceEvidence {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".classtweaker") {
        let entries = content
            .lines()
            .map(str::trim)
            .filter(|line| {
                !line.is_empty()
                    && !line.starts_with('#')
                    && !line.to_ascii_lowercase().starts_with("classtweaker ")
            })
            .take(MAX_INTEGRATION_EVIDENCE_ITEMS)
            .map(str::to_string)
            .collect();
        return IntegrationResourceEvidence {
            path: path.to_string(),
            kind: "class_tweaker".to_string(),
            entries,
        };
    }
    if lower.ends_with(".accesswidener") || lower.ends_with(".aw") {
        let entries = content
            .lines()
            .map(str::trim)
            .filter(|line| {
                !line.is_empty() && !line.starts_with('#') && !line.starts_with("accessWidener ")
            })
            .take(MAX_INTEGRATION_EVIDENCE_ITEMS)
            .map(str::to_string)
            .collect();
        return IntegrationResourceEvidence {
            path: path.to_string(),
            kind: "access_widener".to_string(),
            entries,
        };
    }

    let mut entries = Vec::new();
    if let Ok(value) = serde_json::from_str::<Value>(content) {
        let package = value.get("package").and_then(Value::as_str).unwrap_or("");
        for key in ["mixins", "client", "server"] {
            if let Some(items) = value.get(key).and_then(Value::as_array) {
                for item in items.iter().take(MAX_INTEGRATION_EVIDENCE_ITEMS) {
                    if let Some(name) = item.as_str() {
                        let qualified = if package.is_empty() || name.contains('.') {
                            name.to_string()
                        } else {
                            format!("{package}.{name}")
                        };
                        entries.push(format!("{key}:{qualified}"));
                    }
                }
            }
        }
    }
    IntegrationResourceEvidence {
        path: path.to_string(),
        kind: "mixin_config".to_string(),
        entries,
    }
}

fn build_rust_feature_plan(analysis: &JavaAnalysis) -> Vec<RustFeaturePlan> {
    let mappings = [
        ("HUD / overlay rendering", "hud.rs", "Reimplement rendering through verified Horizon UI/render APIs; do not copy Minecraft client calls."),
        ("Block / world inspection", "world.rs", "Map block and world queries to documented Horizon world APIs; validate client/server availability."),
        ("Entity inspection", "entities.rs", "Map entity reads and lifecycle to supported Horizon entity APIs."),
        ("Item / inventory inspection", "items.rs", "Map item stacks, slots and inventories only where Horizon exposes equivalent data."),
        ("Fluid / energy integrations", "integrations.rs", "Review each external capability API and its license before implementing an adapter."),
        ("Event-driven lifecycle", "lifecycle.rs", "Replace Fabric/Forge callbacks with verified Horizon lifecycle and event hooks."),
        ("Networking / synchronization", "networking.rs", "Design explicit message schemas and authority checks using verified Horizon networking APIs."),
        ("Configuration / preferences", "config.rs", "Define portable configuration schema and persistence without assuming Java config libraries."),
        ("Mixin / bytecode injection", "compatibility_hooks.rs", "Manually redesign each injection as a supported extension point; no automatic Mixin translation."),
        ("Registry / extension API", "registries.rs", "Map registries and provider APIs only after confirming Horizon extension points."),
        ("Server-side data access", "server.rs", "Keep server-authoritative logic separate and verify server API availability."),
        ("Commands / permissions", "commands.rs", "Recreate commands and permission checks using the documented Horizon command model."),
    ];
    mappings
        .iter()
        .filter_map(|(feature, module, note)| {
            analysis
                .feature_evidence
                .iter()
                .find(|item| item.feature == *feature)
                .map(|item| RustFeaturePlan {
                    feature: (*feature).to_string(),
                    evidence_count: item.evidence_count,
                    rust_module: (*module).to_string(),
                    status: "analysis_only_requires_manual_api_mapping".to_string(),
                    implementation_note: (*note).to_string(),
                })
        })
        .collect()
}

fn inspect(jar: PathBuf, output: Option<PathBuf>) -> Result<()> {
    let file = File::open(&jar).with_context(|| format!("open {}", jar.display()))?;
    let mut archive =
        zip::ZipArchive::new(file).context("input is not a readable ZIP/JAR archive")?;

    if archive.len() > MAX_ARCHIVE_ENTRIES {
        bail!(
            "archive contains {} entries; safety limit is {}",
            archive.len(),
            MAX_ARCHIVE_ENTRIES
        );
    }

    let mut entries = Vec::with_capacity(archive.len());
    let mut metadata = Vec::new();
    let mut java_source_files = Vec::new();
    let mut compiled_class_files = Vec::new();
    let mut java_analysis = JavaAnalysis::default();
    let mut integration_resources = Vec::new();
    let mut total_source_bytes = 0usize;
    let mut bundled_license_files = Vec::new();

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name().to_string();
        let lower = name.to_ascii_lowercase();

        if lower.ends_with(".java") {
            if java_source_files.len() < MAX_INVENTORY_ITEMS {
                java_source_files.push(name.clone());
            }
            let source_size = entry.size();
            if source_size <= MAX_SOURCE_FILE_BYTES
                && total_source_bytes.saturating_add(source_size as usize) <= MAX_TOTAL_SOURCE_BYTES
            {
                let mut bytes = Vec::with_capacity(source_size as usize);
                entry
                    .by_ref()
                    .take(MAX_SOURCE_FILE_BYTES + 1)
                    .read_to_end(&mut bytes)
                    .with_context(|| format!("read Java source entry {name}"))?;
                if bytes.len() as u64 <= MAX_SOURCE_FILE_BYTES {
                    total_source_bytes += bytes.len();
                    let source = String::from_utf8_lossy(&bytes);
                    analyze_java_source(&name, &source, &mut java_analysis);
                } else {
                    java_analysis.skipped_oversize_files += 1;
                }
            } else {
                java_analysis.skipped_oversize_files += 1;
            }
        }
        if lower.ends_with(".class") && compiled_class_files.len() < MAX_INVENTORY_ITEMS {
            compiled_class_files.push(name.clone());
        }
        if is_license_filename(&name) && bundled_license_files.len() < 256 {
            bundled_license_files.push(name.clone());
        }

        if (lower.ends_with(".mixins.json")
            || lower.ends_with(".accesswidener")
            || lower.ends_with(".aw")
            || lower.ends_with(".classtweaker"))
            && entry.size() <= MAX_INTEGRATION_RESOURCE_BYTES
            && integration_resources.len() < MAX_INTEGRATION_EVIDENCE_ITEMS
        {
            let mut bytes = Vec::with_capacity(entry.size() as usize);
            entry
                .by_ref()
                .take(MAX_INTEGRATION_RESOURCE_BYTES + 1)
                .read_to_end(&mut bytes)
                .with_context(|| format!("read integration resource {name}"))?;
            if bytes.len() as u64 <= MAX_INTEGRATION_RESOURCE_BYTES {
                let content = String::from_utf8_lossy(&bytes);
                integration_resources.push(parse_integration_resource(&name, &content));
            }
        }

        if is_mod_metadata(&name) {
            let mut bytes = Vec::with_capacity(entry.size().min(MAX_METADATA_BYTES) as usize);
            entry
                .by_ref()
                .take(MAX_METADATA_BYTES)
                .read_to_end(&mut bytes)
                .with_context(|| format!("read metadata entry {name}"))?;
            let content = String::from_utf8_lossy(&bytes).into_owned();
            if content.contains("\"mixins\"")
                && integration_resources.len() < MAX_INTEGRATION_EVIDENCE_ITEMS
            {
                integration_resources.push(parse_integration_resource(&name, &content));
            }
            let (license_hints, dependency_hints, entrypoint_hints) =
                extract_hints(&name, &content);
            metadata.push(MetadataFile {
                path: name.clone(),
                content,
                truncated: entry.size() > MAX_METADATA_BYTES,
                license_hints,
                dependency_hints,
                entrypoint_hints,
            });
        }

        entries.push(name);
    }

    resolve_project_calls(&mut java_analysis);
    java_analysis.limitations = vec![
        "Tree-sitter parses syntax; it does not perform Java compiler type checking.".into(),
        "Call targets use same-file and explicit/wildcard import or same-package evidence plus argument-count matching; parameter types, generic inference, inheritance, and dynamic dispatch are not type-checked.".into(),
        "Event and feature classifications are heuristic evidence and require manual review.".into(),
        "Mixin annotations/configs and Access Widener entries are inventory evidence only; target remapping, injection-point validation, reflection, and runtime lifecycle semantics are not resolved.".into(),
    ];

    let has_license = metadata.iter().any(|item| !item.license_hints.is_empty())
        || !bundled_license_files.is_empty();
    let rust_feature_plan = build_rust_feature_plan(&java_analysis);
    let report = Inspection {
        input_file: jar.display().to_string(),
        archive_entry_count: entries.len(),
        archive_entries: entries,
        metadata,
        java_source_files,
        compiled_class_files,
        java_analysis,
        integration_resources,
        rust_feature_plan,
        bundled_license_files,
        license_status: if has_license {
            "license-related metadata or bundled license filename found; inspect the full license text and source repository".into()
        } else {
            "no license declaration found in recognized metadata or common bundled license filenames; do not assume permission to port".into()
        },
        porting_warning: "This is a static archive inventory, not a complete source, dependency, or legal audit. Inspect the original source repository and transitive dependencies before porting.".into(),
        note: "Java bytecode and build scripts were not executed. Java source is parsed with Tree-sitter under per-file and total size limits. Integration resources and Rust feature mappings are evidence-led planning aids, not compiler-grade symbol resolution, runtime proof, or an implemented port. This report is not a validated .hmod package.".into(),
    };
    write_json(&report, output)
}

fn scaffold(name: String, kind: String, output_dir: PathBuf) -> Result<()> {
    if name.trim().is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        bail!("name must contain only ASCII letters, numbers, '_' or '-'");
    }
    if !["native", "wasm"].contains(&kind.as_str()) {
        bail!("kind must be native or wasm");
    }

    std::fs::create_dir_all(&output_dir)
        .with_context(|| format!("create {}", output_dir.display()))?;
    let status = std::process::Command::new("cargo")
        .arg("horizon-mod")
        .arg("new")
        .arg(&name)
        .arg("--template")
        .arg(&kind)
        .current_dir(&output_dir)
        .status()
        .context(
            "could not launch cargo horizon-mod; install the official cargo-horizon-mod tool first",
        )?;
    if !status.success() {
        bail!("cargo horizon-mod new failed with status {status}");
    }
    println!(
        "Created official Horizon {kind} scaffold at {}",
        output_dir.join(&name).display()
    );
    println!("Review the generated manifest and pinned SDK before implementing ported features.");
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Search {
            query,
            limit,
            project_type,
            output,
        } => search(query, limit, project_type, output),
        Command::Inspect { jar, output } => inspect(jar, output),
        Command::Scaffold {
            name,
            kind,
            output_dir,
        } => scaffold(name, kind, output_dir),
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_hints, is_license_filename, is_mod_metadata};

    #[test]
    fn recognizes_common_loader_metadata() {
        assert!(is_mod_metadata("fabric.mod.json"));
        assert!(is_mod_metadata("META-INF/mods.toml"));
        assert!(is_mod_metadata("META-INF/neoforge.mods.toml"));
        assert!(is_mod_metadata("quilt.mod.json"));
        assert!(is_mod_metadata("mcmod.info"));
    }

    #[test]
    fn ignores_unrelated_files_and_class_files() {
        assert!(!is_mod_metadata("com/example/Main.class"));
        assert!(!is_mod_metadata("assets/example/lang/en_us.json"));
        assert!(!is_mod_metadata("README.md"));
    }

    #[test]
    fn extracts_nested_json_license_dependencies_and_entrypoints() {
        let (licenses, dependencies, entrypoints) = extract_hints(
            "fabric.mod.json",
            r#"{"license":"MIT","depends":{"fabricloader":">=0.15"},"entrypoints":{"main":["example.Main"]}}"#,
        );
        assert!(licenses.iter().any(|item| item.contains("MIT")));
        assert!(dependencies
            .iter()
            .any(|item| item.contains("fabricloader")));
        assert!(entrypoints.iter().any(|item| item.contains("example.Main")));
    }

    #[test]
    fn extracts_toml_style_hints() {
        let (licenses, dependencies, _) = extract_hints(
            "META-INF/mods.toml",
            "license=\"MIT\"\n[[dependencies.example]]\nmodId=\"forge\"",
        );
        assert!(!licenses.is_empty());
        assert!(!dependencies.is_empty());
    }

    #[test]
    fn parses_mixin_config_and_access_widener_resources() {
        let mixins = super::parse_integration_resource(
            "example.mixins.json",
            r#"{"package":"example.mixin","mixins":["HudMixin"],"client":["ClientMixin"],"server":["ServerMixin"]}"#,
        );
        assert_eq!(mixins.kind, "mixin_config");
        assert!(mixins
            .entries
            .iter()
            .any(|item| item == "mixins:example.mixin.HudMixin"));
        assert!(mixins
            .entries
            .iter()
            .any(|item| item == "client:example.mixin.ClientMixin"));

        let access = super::parse_integration_resource(
            "example.accesswidener",
            "accessWidener v2 named\n# comment\naccessible class net/minecraft/Example",
        );
        assert_eq!(access.kind, "access_widener");
        assert_eq!(access.entries.len(), 1);
        assert!(access.entries[0].starts_with("accessible class"));

        let tweaker = super::parse_integration_resource(
            "jade.classtweaker",
            "classTweaker v1 official\\naccessible field net/minecraft/Foo bar I\\nextendable method net/minecraft/Foo tick ()V\\n",
        );
        assert_eq!(tweaker.kind, "class_tweaker");
        assert_eq!(tweaker.entries.len(), 2);
    }

    #[test]
    fn builds_evidence_linked_rust_feature_plan() {
        let mut analysis = crate::java_analysis::JavaAnalysis::default();
        analysis
            .feature_evidence
            .push(crate::java_analysis::FeatureEvidence {
                feature: "HUD / overlay rendering".to_string(),
                evidence_count: 4,
                examples: vec!["Hud.java:10".to_string()],
            });
        let plan = super::build_rust_feature_plan(&analysis);
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].rust_module, "hud.rs");
        assert_eq!(plan[0].status, "analysis_only_requires_manual_api_mapping");
    }

    #[test]
    fn recognizes_common_license_files() {
        assert!(is_license_filename("LICENSE"));
        assert!(is_license_filename("META-INF/NOTICE.txt"));
        assert!(is_license_filename("COPYING"));
        assert!(!is_license_filename("assets/license_plate.png"));
    }
}
