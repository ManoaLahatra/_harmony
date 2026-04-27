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
- Implemented variable validation with Regex, type checking, and allowed-choice checking in `template.json`.
- Enhanced CLI with `list` and `vars` subcommands.
- Improved CLI output with the `colored` crate and better formatting.
- Added a functional `rust-cli` template in `templates/`.
- Added `scripts` field to `template.json` for post-scaffold hook tracking.
- Added manifest defaults, prompts, and choices for richer CLI input handling.
- Added CLI variable resolution from `--vars`, repeated `--set key=value`, and interactive prompts with deterministic precedence.
- Added local template resolution by path or template id.
- Added conditional file skipping when a rendered template file resolves to empty content.
- Added a `spring-boot-api` template covering env, application properties, CORS, security, authentication, JPA, and PostgreSQL scaffolding.

## In Progress
- Finalizing CLI polish and template ergonomics.

## Queued
- Implement the backend API crate (Axum + PostgreSQL).
- Implement the web marketplace and builder UI (React + Vite).
- Add automated execution for post-scaffold scripts in CLI (with user confirmation).
- Add snapshot-style tests for generated outputs.
- Add manifest-level conditional prompting so dependent variables are skipped automatically when a parent option is disabled.
- Compile `core` to WebAssembly (WASM) for browser-side rendering.

## Notes
- The CLI now supports three input modes for template variables: JSON config, direct command-line overrides, and interactive prompting.
- Post-scaffold scripts are defined in the manifest but not yet executed automatically by the CLI.
