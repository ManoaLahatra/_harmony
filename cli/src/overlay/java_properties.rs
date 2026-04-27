use std::{collections::BTreeMap, fs, path::Path};

use anyhow::Result;

pub fn merge(target: &Path, overlay: &str) -> Result<()> {
    let merged = if target.exists() {
        merge_contents(&fs::read_to_string(target)?, overlay)
    } else {
        overlay.to_string()
    };

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(target, merged)?;
    Ok(())
}

fn merge_contents(base: &str, overlay: &str) -> String {
    let mut values = parse_properties(base);
    for (key, value) in parse_properties(overlay) {
        values.insert(key, value);
    }

    let mut lines = Vec::new();
    for line in base.lines() {
        if let Some((key, _)) = split_property(line) {
            if let Some(value) = values.remove(key) {
                lines.push(format!("{key}={value}"));
            }
        } else {
            lines.push(line.to_string());
        }
    }

    for (key, value) in values {
        if !lines.is_empty() && !lines.last().is_some_and(|line| line.is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("{key}={value}"));
    }

    if base.ends_with('\n') || overlay.ends_with('\n') {
        format!("{}\n", lines.join("\n"))
    } else {
        lines.join("\n")
    }
}

fn parse_properties(contents: &str) -> BTreeMap<String, String> {
    contents
        .lines()
        .filter_map(split_property)
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

fn split_property(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
        return None;
    }

    let (key, value) = trimmed.split_once('=')?;
    Some((key.trim(), value.trim()))
}

#[cfg(test)]
mod tests {
    use super::merge_contents;

    #[test]
    fn merge_updates_existing_keys_and_appends_missing_ones() {
        let base = "spring.application.name=demo\nserver.port=8080\n";
        let overlay = "server.port=9090\nmanagement.endpoints.web.exposure.include=health,info\n";

        let merged = merge_contents(base, overlay);

        assert!(merged.contains("spring.application.name=demo"));
        assert!(merged.contains("server.port=9090"));
        assert!(merged.contains("management.endpoints.web.exposure.include=health,info"));
    }
}
