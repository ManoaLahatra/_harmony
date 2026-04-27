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
- Added manifest-level conditional prompting through `when` rules so dependent variables are skipped automatically.
- Refactored the CLI and core into smaller modules so implementation files stay below the 150-line guideline.
- Added interactive template selection when `--interactive` is used without `--template`.
- Added optional Spring Initializr upstream fetching before template application.
- Added upstream metadata in the Spring Boot template so Harmony can fetch a Spring starter and then overlay project-specific files.
- Replaced the Spring-specific bootstrap wiring with a generic bootstrap provider model.
- Added a `command` bootstrap provider for external generators such as Vite-based React apps.
- Added a `react-vite` template that bootstraps via Vite and then applies a Harmony overlay.
- Hardened Windows command bootstrap execution so `npm` and other shell-wrapped commands run through `cmd.exe` when needed.
- Removed Spring-specific bootstrap structs from `core` so the manifest model stays provider-agnostic.
- Added generic manifest-driven overlay strategies in the CLI for `skip`, `preserve-existing`, and `java-properties-merge`.
- Fixed Spring Boot bootstrapped overlays so `pom.xml` is preserved, `application.properties` is merged, and the duplicate Harmony `Application.java` is skipped.
- Added overlay tests for preserve, skip, and Java properties merge behavior.

## In Progress
- Finalizing bootstrap provider ergonomics and richer merge behavior across generated bases.

## Queued
- Implement the backend API crate (Axum + PostgreSQL).
- Implement the web marketplace and builder UI (React + Vite).
- Add automated execution for post-scaffold scripts in CLI (with user confirmation).
- Add snapshot-style tests for generated outputs.
- Compile `core` to WebAssembly (WASM) for browser-side rendering.
- Add richer patch/merge behavior for upstream-generated files so overlays can avoid full-file replacement for `pom.xml` and `application.properties`.
- Add bootstrap provider tests that cover command rendering and provider planning without relying only on end-to-end manual checks.
- Add richer structural merge strategies for XML, JSON, and package manifests beyond the current preserve-or-properties merge set.

## Notes
- The CLI now supports three input modes for template variables: JSON config, direct command-line overrides, and interactive prompting.
- The CLI can also select a local template interactively and optionally bootstrap a base project through a provider before applying a Harmony overlay.
- The `core` manifest model is now generic again: provider-specific bootstrap parsing and overlay execution live in the CLI layer.
- Post-scaffold scripts are defined in the manifest but not yet executed automatically by the CLI.
