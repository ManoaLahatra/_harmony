use std::{fs, path::PathBuf, time::{SystemTime, UNIX_EPOCH}};

use harmony_core::{GenerationPlan, PlannedFile, WriteAction, model::{TemplateManifest, TemplateOverlay}};

use super::{apply_overlays, filter_plan};

#[test]
fn preserve_existing_removes_direct_write_for_overlaid_file() {
    let root = temp_dir("overlay_preserve");
    fs::create_dir_all(&root).expect("root");
    fs::write(root.join("pom.xml"), "<project/>").expect("pom");

    let plan = test_plan(root.join("pom.xml"), PathBuf::from("pom.xml"), "<overlay/>", WriteAction::Overwrite);
    let overlay = TemplateOverlay { path: "pom.xml".into(), strategy: "preserve-existing".into(), source: None };

    let filtered = filter_plan(std::slice::from_ref(&overlay), &plan);
    assert!(filtered.files.is_empty());

    apply_overlays(std::slice::from_ref(&overlay), &plan, &root).expect("overlay");
    assert_eq!(fs::read_to_string(root.join("pom.xml")).expect("pom"), "<project/>");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn skip_strategy_removes_direct_write_without_touching_disk() {
    let root = temp_dir("overlay_skip");
    fs::create_dir_all(&root).expect("root");
    let plan = test_plan(root.join("src/App.java"), PathBuf::from("src/App.java"), "class App {}", WriteAction::Create);
    let overlay = TemplateOverlay { path: "src/App.java".into(), strategy: "skip".into(), source: None };
    let filtered = filter_plan(std::slice::from_ref(&overlay), &plan);
    assert!(filtered.files.is_empty());
    let _ = fs::remove_dir_all(root);
}

fn test_plan(absolute_output: PathBuf, relative_output: PathBuf, contents: &str, action: WriteAction) -> GenerationPlan {
    GenerationPlan {
        manifest: TemplateManifest {
            id: "test".into(),
            name: "test".into(),
            description: String::new(),
            variables: vec![],
            scripts: vec![],
            bootstrap: None,
            overlays: vec![],
        },
        files: vec![PlannedFile {
            source: relative_output.clone(),
            relative_output,
            absolute_output,
            contents: contents.into(),
            action,
        }],
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).expect("time").as_nanos();
    std::env::temp_dir().join(format!("harmony_{label}_{nanos}"))
}
