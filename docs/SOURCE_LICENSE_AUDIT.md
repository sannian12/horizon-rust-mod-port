# Source and license audit

Run **Audit source license and Java inventory** with the exact Modrinth project ID. The workflow records the project-declared license and source URL, then checks a public GitHub source tree when one is linked.

The report inventories common license/notice filenames and Java source paths. It does not decide whether a port is legally permitted. Review the full license text, attribution, non-commercial/share-alike clauses, source provenance, and all bundled/transitive dependencies before reusing code or assets.

If the source is not a public GitHub repository, the workflow records that manual review is required. It does not download or execute build scripts or source code.
