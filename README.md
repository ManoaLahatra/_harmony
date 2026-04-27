# Harmony

Harmony is a deterministic project generation ecosystem intended to replace older scaffolding tools with a Rust-based engine, a CLI, and a template marketplace.

## Status
The repository now contains a usable local scaffolding flow: deterministic generation in Rust, Tera-based templating, conditional prompting, interactive template selection, and a CLI that can resolve variables from prompts, JSON config, or direct command-line overrides. Templates can also declare a bootstrap provider so Harmony can prepare a base project before applying its overlay.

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
- Added manifest-level conditional prompting via `when`.
- Added interactive template selection when no template is specified in `--interactive` mode.
- Added a generic bootstrap provider model for templates.
- Added Spring Initializr bootstrap support.
- Added command-based bootstrap support for generators such as Vite.
- Split the CLI and core into smaller modules so the main implementation files stay within the line-length guideline.
- Added a `react-vite` template that bootstraps through Vite and then applies a Harmony overlay.
- Removed provider-specific bootstrap structs from the `core` manifest model so the `core` stays generic.
- Added manifest-driven overlay strategies to avoid blunt overwrites on bootstrapped bases.

## Queued
- Add snapshot-oriented generator tests.
- Add optional execution of post-generation scripts with user confirmation.
- Build the API crate.
- Build the web marketplace.
- Add merge/patch strategies for upstream-generated files to reduce full-file overwrites.
- Add bootstrap provider tests beyond the current end-to-end checks.
- Add richer structural merge strategies for XML, JSON, and package manifests.

## Current CLI
The current CLI supports three ways to provide template variables.

```powershell
cargo run --offline -p harmony-cli -- list
cargo run --offline -p harmony-cli -- vars --template spring-boot-api
cargo run --offline -p harmony-cli -- plan --template spring-boot-api --output <target-dir> --vars <vars.json>
cargo run --offline -p harmony-cli -- plan --template spring-boot-api --output <target-dir> --set project_name=acme-api --set package_name=com.acme.demo --set package_path=com/acme/demo --set group_id=com.acme
cargo run --offline -p harmony-cli -- apply --template spring-boot-api --output <target-dir> --interactive
cargo run --offline -p harmony-cli -- apply --template spring-boot-api --output <target-dir> --bootstrap-base --force --set project_name=acme-api --set artifact_id=acme-api --set group_id=com.acme --set package_name=com.acme.demo --set package_path=com/acme/demo
cargo run --offline -p harmony-cli -- apply --template react-vite --output <target-dir> --bootstrap-base --force --set project_name=acme-web --set package_name=acme-web --set vite_template=react-ts
```

Resolution order is deterministic:
1. `--vars` loads a JSON object when provided.
2. Manifest defaults fill missing values.
3. Each `--set key=value` overrides the current value.
4. `--interactive` prompts for final values and can override previous ones.

When `--interactive` is used without `--template`, Harmony first lets you choose one of the local templates. Variables with a manifest `when` condition are only prompted when their parent option is enabled.

Templates may also declare a bootstrap provider:
- `spring-initializr`: download and extract a Spring starter zip before overlay.
- `command`: run an external generator such as `npm create vite@latest` before overlay.

Templates may also declare overlay rules for the bootstrapped base:
- `skip`: do not project a Harmony file when the base generator already owns that concern.
- `preserve-existing`: keep the bootstrapped file and suppress the Harmony overwrite.
- `java-properties-merge`: merge generated properties into an existing `application.properties` style file.

## Templates
- `rust-cli`: minimal Rust CLI starter.
- `react-vite`: React starter bootstrapped through Vite and then enriched by Harmony files.
- `spring-boot-api`: Spring Boot REST API starter with toggles for security, authentication, `.env.example`, CORS, JPA, and PostgreSQL. It can also bootstrap a base project from Spring Initializr through `--bootstrap-base`.
