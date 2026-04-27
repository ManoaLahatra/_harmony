# Project Harmony

## 🧠 Project Vision
**Harmony** is a high-performance project generation ecosystem. It replaces legacy tools like Yeoman or Poja by providing a deterministic Rust-based engine, a modern CLI, and a centralized template marketplace.

* **Core Goal:** Deterministic, fast, and developer-friendly scaffolding.
* **Target:** Dev-teams looking for standardized project starters with advanced logic.

## 🏗️ System Architecture
```text
harmony/
├── core/      # Generation Engine (Rust + Tera) - The Single Source of Truth
├── cli/       # Developer Interface (Rust + Clap)
├── api/       # Marketplace Backend (Rust + Axum + PostgreSQL)
├── web/       # Marketplace & Builder UI (React + TS + Tailwind)
├── templates/ # Local development templates
└── docs/      # Technical documentation
```

## 🛠️ Technical Stack
* **Language:** Rust (Core, CLI, API), TypeScript (Web).
* **Engine:** Tera (Templating), Serde (Serialization), Walkdir.
* **API:** Axum, SQLx, PostgreSQL.
* **Web:** React, Vite, TailwindCSS, shadcn/ui.

---

## 📏 Development & Code Quality Rules

### 1. General Principles
* **Language:** All code, variable names, and comments **MUST** be in English.
* **Determinism:** Given the same inputs (template + variables), the output **MUST** always be identical.
* **Pure Core:** The `core` crate must not have side effects like network calls. It only handles logic and filesystem I/O through a controlled interface.
* **Dry-run First:** Every destructive action (file writing) must be preceded by a virtual "plan" (dry-run).

### 2. Rust Coding Standards
* **Error Handling:** Use `thiserror` for library crates (core) and `anyhow` for binaries (cli, api). **Never** use `.unwrap()` or `.expect()` in production code.
* **Performance:** Avoid unnecessary cloning. Use references and lifetimes where appropriate.
* **Typing:** Leverage the Newtype pattern for sensitive data (e.g., `TemplateId(String)`).

### 3. Frontend Standards
* **Components:** Functional components only. Use `lucide-react` for icons.
* **State:** Use `TanStack Query` (React Query) for server state.
* **Safety:** Strict TypeScript mode enabled. No `any`.

### 4. Lifecycle & Git
* **Commits:** Follow Conventional Commits (`feat:`, `fix:`, `refactor:`, `docs:`).
* **Branching:** `main` (stable), `develop` (integration), `feature/*` (development).
* **Testing:** * **Core:** 100% logic coverage with Snapshot testing for generated files.
    * **API:** Integration tests using `testcontainers` or equivalent.

---

## 🧩 AI Agent Instructions
As an AI for Harmony, you must:
1.  Verify that any new template logic remains compatible with the **Tera** syntax.
2.  Ensure that `template.json` is always updated when new variables are introduced.
3.  Prioritize safety: refuse to generate code that might overwrite existing files without a `--force` flag.
4.  Maintain the **DRY (Don't Repeat Yourself)** principle across the modular crates.

---

## 🔍 Critical Analysis & Recommended Improvements

While the project structure is clean, I have identified a few weaknesses and potential bottlenecks:

### 1. The "Post-Scaffold" Hook Gap
* **Weakness:** Your "MUST NOT" rule says "no hidden IO". However, most users want `create-react-app` alternatives to run `npm install` or `git init` automatically.
* **Fix:** Add an explicit `scripts` section in `template.json`. These must be declared and the CLI should ask for permission before executing them (e.g., `Allow this template to run 'cargo build'? [y/N]`).

### 2. File Path Templating
* **Weakness:** Tera handles file *content*, but you need a strategy for *file names*. 
* **Fix:** Ensure the `core` engine runs the Tera engine on the file paths themselves before creating the file. 
    * *Current:* `files/{{entityName}}Controller.rs`
    * *Action:* The engine must explicitly parse the string `{{entityName}}` within the filename.

### 3. Template Versioning & API
* **Weakness:** If the Marketplace is immutable, a "broken" version stays forever.
* **Fix:** Implement a "Yanking" system (similar to Crates.io). You can't delete a version, but you can mark it as "Yanked" so new projects can't use it.

### 4. Binary Size (CLI)
* **Weakness:** Using a heavy core inside the CLI is fine, but if the API also needs to "preview" templates for the Web UI, you might have code duplication.
* **Fix:** Compile the `core` logic to **WebAssembly (WASM)**. This allows the Frontend (Web) to run the exact same generation logic as the CLI without hitting the backend API.

### 5. Variable Validation
* **Weakness:** Simple types (`string`, `boolean`) might not be enough.
* **Fix:** Add **Regex validation** for variables in `template.json` (e.g., `entityName` must be PascalCase).