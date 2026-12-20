use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Read, path::PathBuf};

#[derive(Parser)]
#[command(name = "horizon-port", version, about = "Discover and inspect Java mod artifacts for a Rust port")]
struct Cli { #[command(subcommand)] command: Command }

#[derive(Subcommand)]
enum Command {
    /// Search Modrinth projects.
    Search {
        #[arg(long)] query: String,
        #[arg(long, default_value_t = 20)] limit: u8,
        #[arg(long, default_value = "mod")] project_type: String,
        #[arg(long)] output: Option<PathBuf>,
    },
    /// Inspect a downloaded JAR as an archive; never executes its contents.
    Inspect { #[arg(long)] jar: PathBuf, #[arg(long)] output: Option<PathBuf> },
}

#[derive(Deserialize, Serialize)]
struct SearchResponse { hits: Vec<ProjectHit>, total_hits: u32 }

#[derive(Deserialize, Serialize)]
struct ProjectHit {
    project_id: String, slug: String, title: String, description: String,
    #[serde(default)] categories: Vec<String>,
    #[serde(default)] versions: Vec<String>,
    #[serde(default)] downloads: u64,
}

#[derive(Serialize)]
struct Inspection {
    input_file: String,
    archive_entries: Vec<String>,
    metadata_files: Vec<String>,
    note: String,
}

fn write_json<T: Serialize>(value: &T, output: Option<PathBuf>) -> Result<()> {
    let json = serde_json::to_string_pretty(value)?;
    if let Some(path) = output {
        std::fs::write(&path, json).with_context(|| format!("write {}", path.display()))?;
    } else { println!("{json}"); }
    Ok(())
}

fn search(query: String, limit: u8, project_type: String, output: Option<PathBuf>) -> Result<()> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("horizon-rust-mod-port/0.1 (mod discovery)").build()?;
    let facets = format!("[[\"project_type:{}\"]]", project_type);
    let response = client.get("https://api.modrinth.com/v2/search")
        .query(&[("query", query), ("limit", limit.clamp(1, 100).to_string()), ("facets", facets)])
        .send()?.error_for_status()?.json::<SearchResponse>()?;
    write_json(&response, output)
}

fn inspect(jar: PathBuf, output: Option<PathBuf>) -> Result<()> {
    let file = File::open(&jar).with_context(|| format!("open {}", jar.display()))?;
    let mut archive = zip::ZipArchive::new(file).context("input is not a readable ZIP/JAR archive")?;
    let mut entries = Vec::new();
    let mut metadata = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        let name = entry.name().to_string();
        if ["fabric.mod.json", "quilt.mod.json", "mods.toml", "mcmod.info", "neoforge.mods.toml"]
            .iter().any(|suffix| name.ends_with(suffix)) {
            metadata.push(name.clone());
            let mut prefix = vec![0; entry.size().min(16 * 1024) as usize];
            let _ = entry.read(&mut prefix);
        }
        entries.push(name);
    }
    write_json(&Inspection {
        input_file: jar.display().to_string(), archive_entries: entries,
        metadata_files: metadata,
        note: "Static archive inspection only. Java bytecode and build scripts were not executed; this is not a Rust port or a validated .hmod package.".into(),
    }, output)
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Search { query, limit, project_type, output } => search(query, limit, project_type, output),
        Command::Inspect { jar, output } => inspect(jar, output),
    }
}
