# Decisions

- The requested `prompt.md` was absent, so `prompt.txt` is treated as the authoritative brief.
- Milestone 1 uses a single binary crate named `assetprompt`, with the installed binary named `ap`.
- `ap init` initializes the current directory. Project discovery for later commands searches upward for `.ap/config.yaml`.
- Configuration validation is strict for the v1 values explicitly defined by the brief; unknown YAML fields will be rejected as the schemas are expanded.
- `--force` only fills missing initialization files and directories. Existing files are preserved.
- Initialization does not prompt because it creates only project scaffolding and `--yes` is accepted for a stable non-interactive command interface.
- Spec output directories are persisted as resolved paths, which avoids later config changes silently moving an existing spec; Windows paths therefore use the platform's native separators.
