#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use serde_json::json;

    use crate::{WriteAction, apply_plan, plan_generation};

    #[test]
    fn plan_renders_paths_and_contents_deterministically() {
        let template = TestDir::new("plan_template");
        let output = TestDir::new("plan_output");
        fs::create_dir_all(template.path().join("files/src")).expect("template files");
        fs::write(template.path().join("template.json"), manifest_with_required_var()).expect("manifest");
        fs::write(template.path().join("files/src/{{ project_name }}.rs"), template_source()).expect("template file");

        let plan = plan_generation(template.path(), output.path(), json!({ "project_name": "demo-lib" }), false)
            .expect("plan");

        assert_eq!(plan.files.len(), 1);
        assert_eq!(plan.files[0].relative_output, PathBuf::from("src/demo-lib.rs"));
        assert_eq!(plan.files[0].contents, "pub const NAME: &str = \"demo-lib\";\n");
        assert_eq!(plan.files[0].action, WriteAction::Create);
    }

    #[test]
    fn apply_writes_the_planned_files() {
        let template = TestDir::new("apply_template");
        let output = TestDir::new("apply_output");
        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(template.path().join("template.json"), simple_manifest()).expect("manifest");
        fs::write(template.path().join("files/README.md"), "# Hello\n").expect("template file");

        let plan = plan_generation(template.path(), output.path(), json!({}), false).expect("plan");
        apply_plan(&plan).expect("apply");
        let written = fs::read_to_string(output.path().join("README.md")).expect("written file");
        assert_eq!(written, "# Hello\n");
    }

    #[test]
    fn overwrite_requires_force() {
        let template = TestDir::new("overwrite_template");
        let output = TestDir::new("overwrite_output");
        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(template.path().join("template.json"), simple_manifest()).expect("manifest");
        fs::write(template.path().join("files/file.txt"), "content").expect("template file");
        fs::write(output.path().join("file.txt"), "existing").expect("existing file");
        assert!(plan_generation(template.path(), output.path(), json!({}), false).is_err());
    }

    #[test]
    fn empty_rendered_files_are_skipped() {
        let template = TestDir::new("skip_empty_template");
        let output = TestDir::new("skip_empty_output");
        fs::create_dir_all(template.path().join("files")).expect("template files");
        fs::write(template.path().join("template.json"), conditional_manifest()).expect("manifest");
        fs::write(template.path().join("files/feature.txt"), "{% if enabled %}feature on{% endif %}")
            .expect("template file");
        let plan = plan_generation(template.path(), output.path(), json!({ "enabled": false }), false).expect("plan");
        assert!(plan.files.is_empty());
    }

    fn simple_manifest() -> &'static str {
        r#"{ "id": "simple", "name": "Simple", "variables": [] }"#
    }

    fn conditional_manifest() -> &'static str {
        r#"{ "id": "conditional", "name": "Conditional", "variables": [{ "name": "enabled", "type": "boolean", "required": true }] }"#
    }

    fn manifest_with_required_var() -> &'static str {
        r#"{ "id": "rust-lib", "name": "Rust Library", "description": "test", "variables": [{ "name": "project_name", "type": "string", "required": true, "regex": "^[a-z-]+$" }] }"#
    }

    fn template_source() -> &'static str {
        "pub const NAME: &str = \"{{ project_name }}\";\n"
    }

    struct TestDir {
        path: PathBuf,
    }

    impl TestDir {
        fn new(label: &str) -> Self {
            let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("system time").as_nanos();
            let path = std::env::temp_dir().join(format!("harmony_{label}_{nanos}"));
            fs::create_dir_all(&path).expect("create test directory");
            Self { path }
        }

        fn path(&self) -> &PathBuf {
            &self.path
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
