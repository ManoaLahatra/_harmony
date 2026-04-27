# Harmony Agent Log

## Purpose
This file tracks implementation progress, completed changes, and queued work for the Harmony project.

## Project Brief
Harmony is a deterministic project generation ecosystem built around a Rust core engine, a Rust CLI, a Rust API, and a React web marketplace.

## Working Rules
- Keep all code, comments, and identifiers in English.
- Preserve deterministic output for identical template inputs.
- Keep the `core` crate free from network side effects.
- Require dry-run planning before file writes.
- Use Conventional Commits for every change set.
- Update this file whenever a change is made.

## Completed
- Created `AGENT.md` to track implementation progress.
- Added a Rust workspace with `core` and `cli` crates.
- Implemented deterministic dry-run planning in `harmony-core`.
- Implemented safe file application with overwrite protection.
- Added core tests for rendering, applying, and overwrite refusal.
- Added placeholder `api`, `web`, `templates`, and `docs` directories.
- Kept the first renderer implementation offline-friendly by supporting the `{{ variable }}` Tera-style interpolation subset in both file paths and file contents.

## In Progress
- Expanding template capabilities beyond basic interpolation.

## Queued
- Expand `template.json` typing beyond basic string validation.
- Add snapshot-style tests for generated outputs.
- Replace the temporary interpolation-only renderer with full Tera integration once dependency resolution is stable in the environment.
- Implement the backend API crate.
- Implement the web marketplace and builder UI.

## Notes
- The original project brief was provided in `Harmony.md`.
- `AGENT.md` did not exist initially, so this file is being introduced as the canonical progress log.
