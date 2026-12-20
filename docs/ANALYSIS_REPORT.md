# Static analysis report contract

The `horizon-port inspect` command reads a JAR as a ZIP archive. It never loads Java classes, runs embedded scripts, invokes Gradle/Maven, or executes code from the downloaded artifact.

## Current report fields

- `input_file`: inspected local artifact path.
- `archive_entry_count` and `archive_entries`: archive inventory, bounded by the entry-count safety limit.
- `metadata`: recognized loader metadata (Fabric, Quilt, Forge, NeoForge and legacy Forge), including bounded raw text.
- `license_hints`: declarations visible in recognized metadata. These are hints only, not proof of licensing rights.
- `dependency_hints`: dependency declarations visible in recognized metadata. Transitive dependencies and loader-specific semantics still require review.
- `license_status` and `porting_warning`: explicit warnings against treating missing or partial metadata as permission to port.

Each recognized metadata file is capped at 64 KiB. A truncated file must be reviewed from the original source repository before migration.

## Next analyzer milestones

1. Parse each loader's metadata schema into normalized IDs, version constraints, entrypoints, dependencies, and license identifiers.
2. Resolve dependency IDs against the selected source platform without downloading or executing dependencies automatically.
3. Inspect source repository license files and preserve copyright notices.
4. Inventory assets and data separately from executable Java behavior.
5. Produce a feature inventory with a status for each feature: reusable content, Rust API mapping available, manual implementation required, or unsupported.
6. Generate a Rust scaffold only after the target Horizon build and SDK have been selected.

## Important limitation

The current dependency and license fields are best-effort hints from metadata. They are not a complete legal review, a complete dependency graph, or a Java-to-Rust converter.
