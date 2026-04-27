# Harmony

Harmony is a deterministic project generation ecosystem intended to replace older scaffolding tools with a Rust-based engine, a CLI, and a template marketplace.

## Status
The repository now contains the first working vertical slice: a Rust workspace with a deterministic generation core and a CLI that supports dry-run planning and file application.

## Planned Structure
```text
harmony/
├── core/
├── cli/
├── api/
├── web/
├── templates/
└── docs/
```

## Done
- Added `AGENT.md` as the project progress log.
- Added this `README.md` with the project summary and delivery queue.
- Added a Cargo workspace with `harmony-core` and `harmony-cli`.
- Implemented `template.json` loading, required-variable checks, regex validation, path templating, content templating, and deterministic file planning.
- Implemented CLI `plan` and `apply` commands.
- Added tests covering planning, application, and overwrite protection.
- Added placeholder `api`, `web`, `templates`, and `docs` directories.
- Aligned the CLI binary name with the project name: `harmony`.

## Queued
- Expand template schema support and validation.
- Add snapshot-oriented generator tests.
- Replace the current interpolation-only renderer with full Tera integration.
- Build the API crate.
- Build the web marketplace.

## Current CLI
The first CLI slice is available through the `harmony` binary.

```powershell
cargo run --offline -p harmony-cli -- plan --template <template-dir> --output <target-dir> --vars <vars.json>
cargo run --offline -p harmony-cli -- apply --template <template-dir> --output <target-dir> --vars <vars.json>
```

The current renderer supports the Tera-style `{{ variable }}` interpolation subset for both file names and file contents.
