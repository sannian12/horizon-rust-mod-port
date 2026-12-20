use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::PathBuf, time::Duration};

const MAX_ARCHIVE_ENTRIES: usize = 100_000;
const MAX_METADATA_BYTES: u64 = 64 * 1024;

#[derive(Parser)]
#[command(name = "horizon-port", version, about = "Discover and inspect Java mod artifacts for a Rust port")]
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
}

#[derive(Debug, Serialize)]
struct Inspection {
    input_file: String,
    archive_entry_count: usize,
    archive_entries: Vec<String>,
    metadata: Vec<MetadataFile>,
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

fn search(query: String, limit: u8, project_type: String, output: Option<PathBuf>) -> Result<()> {
    if query.trim().is_empty() {
        bail!("query must not be empty");
    }
    if !["mod", "modpack", "resourcepack", "shader"].contains(&project_type.as_str()) {
        bail!("unsupported project type: {project_type}");
    }

    let client = reqwest::blocking::Client::builder()
        .user_agent("horizon-rust-mod-port/0.2 (mod discovery)")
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

        if is_mod_metadata(&name) {
            let read_limit = entry.size().min(MAX_METADATA_BYTES);
            let mut bytes = Vec::with_capacity(read_limit as usize);
            entry
                .by_ref()
                .take(MAX_METADATA_BYTES)
                .read_to_end(&mut bytes)
                .with_context(|| format!("read metadata entry {name}"))?;
            metadata.push(MetadataFile {
                path: name.clone(),
                content: String::from_utf8_lossy(&bytes).into_owned(),
                truncated: entry.size() > MAX_METADATA_BYTES,
            });
        }

        entries.push(name);
    }

    let report = Inspection {
        input_file: jar.display().to_string(),
        archive_entry_count: entries.len(),
        archive_entries: entries,
        metadata,
        note: "Static archive inspection only. Java bytecode and build scripts were not executed. Metadata is capped at 64 KiB per file; this report is not a Rust port or a validated .hmod package.".into(),
    };
    write_json(&report, output)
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
    }
}

#[cfg(test)]
mod tests {
    use super::is_mod_metadata;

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
}
