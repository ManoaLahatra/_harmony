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

## In Progress
- Bootstrapping the repository structure and initial implementation.

## Queued
- Create a Rust workspace with `core` and `cli` crates.
- Implement deterministic dry-run planning and safe file generation.
- Add test coverage for core planning and rendering logic.
- Add placeholder `api`, `web`, `templates`, and `docs` directories.
- Document the project in `README.md`.

## Notes
- The original project brief was provided in `Harmony.md`.
- `AGENT.md` did not exist initially, so this file is being introduced as the canonical progress log.
