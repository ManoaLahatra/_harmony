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
- Replaced basic interpolation renderer with full **Tera** integration.
- Implemented file path templating (paths are rendered via Tera).
- Implemented variable validation with Regex in `template.json`.
- Enhanced CLI with `list` and `vars` subcommands.
- Improved CLI output with the `colored` crate and better formatting.
- Added a functional `rust-cli` template in `templates/`.
- **Implemented Interactive Post-Scaffold Script Execution**:
    - Added a `confirm` prompt for user safety.
    - Integrated with `shlex` for robust command parsing.
    - Added platform-aware command building (handling `cmd.exe` on Windows).
- **Implemented Remote Template Support**:
    - Templates can now be fetched directly from Git URLs (HTTPS/SSH).
    - Added `tempfile` integration for clean temporary storage of remote templates.
- (External) Implemented Interactive and Config-driven generation.
- (External) Implemented Spring Initializr bootstrap provider.
- (External) Implemented Template Overlay system (Merge/Skip strategies).

## In Progress
- Finalizing CLI polish and core stability.

## Queued
- Implement the backend API crate (Axum + PostgreSQL).
- Implement the web marketplace and builder UI (React + Vite).
- Add snapshot-style tests for generated outputs.
- Compile `core` to WebAssembly (WASM) for browser-side rendering.

## Notes
- Harmony is now a mature CLI tool capable of interactive, deterministic, and safe project generation.
- Users can now share templates via Git without requiring them to be part of the local `templates/` folder.
