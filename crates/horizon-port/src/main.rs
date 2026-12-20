use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs::File, io::Read, path::PathBuf, time::Duration};

const MAX_ARCHIVE_ENTRIES: usize = 100_000;
const MAX_METADATA_BYTES: u64 = 64 * 1024;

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
    /// Search Modrinth projects.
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
    /// Inspect a downloaded JAR as an archive; never executes its contents.
    Inspect {
        #[arg(long)]
        jar: PathBuf,
        #[arg(long)]
        output: Option<PathBuf>,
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
struct Inspection {
    input_file: String,
    archive_entry_count: usize,
    archive_entries: Vec<String>,
    metadata: Vec<MetadataFile>,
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

fn collect_metadata_hints(
    value: &Value,
    path: &str,
    licenses: &mut Vec<String>,
    dependencies: &mut Vec<String>,
    entrypoints: &mut Vec<String>,
) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let next = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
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
                } else if lower.contains("entrypoint") || lower == "main" || lower == "initializer" {
                    push_hint(entrypoints, &next, child);
                } else {
                    collect_metadata_hints(child, &next, licenses, dependencies, entrypoints);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_metadata_hints(item, path, licenses, dependencies, entrypoints);
            }
        }
        _ => {}
    }
}

fn extract_hints(path: &str, content: &str) -> (Vec<String>, Vec<String>) {
    let mut licenses = Vec::new();
    let mut dependencies = Vec::new();
    let mut entrypoints = Vec::new();

    if path.ends_with(".json") {
        if let Ok(value) = serde_json::from_str::<Value>(content) {
            collect_metadata_hints(&value, "", &mut licenses, &mut dependencies, &mut entrypoints);
        }
    }

    for line in content.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if lower.starts_with("license") || lower.starts_with("\\"license\\"") {
            licenses.push(trimmed.to_string());
        }
        if [
            "depends", "depends_on", "dependencies", "requires", "suggests",
            "recommends", "breaks", "conflicts", "modid",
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
    (licenses, dependencies)
}

fn search(query: String, limit: u8, project_type: String, output: Option<PathBuf>) -> Result<()> {
    if query.trim().is_empty() {
        bail!("query must not be empty");
    }
    if !["mod", "modpack", "resourcepack", "shader"].contains(&project_type.as_str()) {
        bail!("unsupported project type: {project_type}");
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent("horizon-rust-mod-port/0.3 (mod discovery)")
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

    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name().to_string();

        let lower_name = name.to_ascii_lowercase();\n        if lower_name.ends_with(".java") && java_source_files.len() < 20_000 {\n            java_source_files.push(name.clone());\n        }\n        if lower_name.ends_with(".class") && compiled_class_files.len() < 50_000 {\n            compiled_class_files.push(name.clone());\n        }\n        if lower_name.ends_with("/license") || lower_name.ends_with("/license.txt")\n            || lower_name == "license" || lower_name == "license.txt"\n            || lower_name.ends_with("/copying") || lower_name == "copying"\n            || lower_name.ends_with("/notice") || lower_name == "notice" {\n            bundled_license_files.push(name.clone());\n        }\n\n        if is_mod_metadata(&name) {
            let mut bytes = Vec::with_capacity(entry.size().min(MAX_METADATA_BYTES) as usize);
            entry
                .by_ref()
                .take(MAX_METADATA_BYTES)
                .read_to_end(&mut bytes)
                .with_context(|| format!("read metadata entry {name}"))?;
            let content = String::from_utf8_lossy(&bytes).into_owned();
            let (license_hints, dependency_hints) = extract_hints(&name, &content);
            let mut entrypoint_hints = Vec::new();
            if name.ends_with(".json") {
                if let Ok(value) = serde_json::from_str::<Value>(&content) {
                    collect_metadata_hints(&value, "", &mut Vec::new(), &mut Vec::new(), &mut entrypoint_hints);
                }
            }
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

    let has_license = metadata.iter().any(|item| !item.license_hints.is_empty());
    let report = Inspection {
        input_file: jar.display().to_string(),
        archive_entry_count: entries.len(),
        archive_entries: entries,
        metadata,
        license_status: if has_license {
            "license metadata found; verify the actual license text and permissions".into()
        } else {
            "no license declaration found in recognized metadata; do not assume permission to port"
                .into()
        },
        porting_warning: "Metadata hints are not a complete dependency or license audit. Inspect the source repository, full license text, and transitive dependencies before porting.".into(),
        note: "Static archive inspection only. Java bytecode and build scripts were not executed. Metadata is capped at 64 KiB per file; source and class inventories are bounded. This report is not a Rust port or a validated .hmod package.".into(),\n        java_source_files,\n        compiled_class_files,\n        bundled_license_files,
    };
    write_json(&report, output)
}

fn scaffold(name: String, kind: String, output_dir: PathBuf) -> Result<()> {
    if name.trim().is_empty()
        || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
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
        .context("could not launch cargo horizon-mod; install the official cargo-horizon-mod tool first")?;
    if !status.success() {
        bail!("cargo horizon-mod new failed with status {status}");
    }
    println!(
        "Created official Horizon {kind} scaffold at {}",
        output_dir.join(&name).display()
    );
    println!("Next: inspect the generated manifest and pinned SDK before implementing ported features.");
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
        Command::Inspect { jar, output } => inspect(jar, output),\n        Command::Scaffold { name, kind, output_dir } => scaffold(name, kind, output_dir),
    }
}

#[cfg(test)]
mod tests {
    use super::{extract_hints, is_mod_metadata};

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
    fn extracts_license_and_dependency_hints() {
        let (licenses, dependencies) = extract_hints(
            "fabric.mod.json",
            r#"{"license":"MIT","depends":{"fabricloader":">=0.15"}}"#,
        );
        assert!(licenses.iter().any(|item| item.contains("license")));
        // JSON dependency maps are retained in the raw metadata for manual review.
        assert!(dependencies.is_empty());
    }

    #[test]
    fn extracts_toml_style_hints() {
        let (licenses, dependencies) = extract_hints(
            "META-INF/mods.toml",
            "license=\"MIT\"\n[[dependencies.example]]\nmodId=\"forge\"",
        );
        assert!(!licenses.is_empty());
        assert!(!dependencies.is_empty());
    }
}
