# AssetPrompt design

AssetPrompt is a single offline Rust binary. Commands are thin adapters around core project, config, spec, registry, collection, manifest, and validator modules.

## Data flow

1. Project discovery searches upward for the .ap/config.yaml file.
2. Specs are loaded from the assets folder and parsed as YAML frontmatter plus Markdown.
3. Registry records pair each spec with a status derived from the output and manifest checksum.
4. Collection scans a source, performs deterministic matching, validates its plan, stages files, renames atomically, and writes the manifest.
5. The check command validates config, registrations, destinations, and file contents without modifying the project.

## Matching rules

Matching priority is exact output filename, then registered Alias values. Ambiguous matches fail instead of guessing. Partial downloads are ignored. Unmatched source files are never changed.

## Safety

Collection copies to a temporary file in the destination directory, verifies its SHA-256, then renames it. Move mode removes a source only after the destination checksum matches. Existing destinations require an explicit overwrite policy.

## Variants

Variants are reserved. A future registry loading phase will resolve extends, apply overrides, assign an output filename based on name-variant.ext, and flatten each child into an ordinary asset record. The collector and validators will remain unchanged. Duplicate variant output paths will be rejected by the check command.
