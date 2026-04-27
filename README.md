# Harmony

Harmony is a deterministic project generation ecosystem intended to replace older scaffolding tools with a Rust-based engine, a CLI, and a template marketplace.

## Status
The repository now contains a usable local scaffolding flow: deterministic generation in Rust, Tera-based templating, and a CLI that can resolve variables from interactive prompts, JSON config, or direct command-line overrides.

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
- Implemented `template.json` loading, typed variable validation, choice validation, path templating, content templating, and deterministic file planning.
- Implemented CLI `plan`, `apply`, `list`, and `vars` commands.
- Added tests covering planning, application, and overwrite protection.
- Added placeholder `api`, `web`, `templates`, and `docs` directories.
- Aligned the CLI binary name with the project name: `harmony`.
- Added variable resolution precedence across `--vars`, repeated `--set key=value`, and `--interactive`.
- Added local template lookup by template id.
- Added a `spring-boot-api` template with optional security, authentication, env, CORS, JPA, and PostgreSQL scaffolding.

## Queued
- Add snapshot-oriented generator tests.
- Add manifest-level conditional prompting for dependent variables.
- Add optional execution of post-generation scripts with user confirmation.
- Build the API crate.
- Build the web marketplace.

## Current CLI
The current CLI supports three ways to provide template variables.

```powershell
cargo run --offline -p harmony-cli -- list
cargo run --offline -p harmony-cli -- vars --template spring-boot-api
cargo run --offline -p harmony-cli -- plan --template spring-boot-api --output <target-dir> --vars <vars.json>
cargo run --offline -p harmony-cli -- plan --template spring-boot-api --output <target-dir> --set project_name=acme-api --set package_name=com.acme.demo --set package_path=com/acme/demo --set group_id=com.acme
cargo run --offline -p harmony-cli -- apply --template spring-boot-api --output <target-dir> --interactive
```

Resolution order is deterministic:
1. `--vars` loads a JSON object when provided.
2. Manifest defaults fill missing values.
3. Each `--set key=value` overrides the current value.
4. `--interactive` prompts for final values and can override previous ones.

## Templates
- `rust-cli`: minimal Rust CLI starter.
- `spring-boot-api`: Spring Boot REST API starter with toggles for security, authentication, `.env.example`, CORS, JPA, and PostgreSQL.
