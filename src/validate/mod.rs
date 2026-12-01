pub mod mcp;
pub mod plugin;
pub mod skills;

use std::fs;
use std::path::Path;

use crate::report::{Diagnostic, Report};

/// Strip a leading UTF-8 byte-order mark.
///
/// Windows editors (Notepad, some IDEs) save JSON manifests with a BOM. The
/// BOM is not part of the document, so it must be removed before parsing;
/// otherwise the first character looks invalid and every field is reported as
/// malformed.
pub fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// Validate a plugin directory against Agent Plugins 1.0.
///
/// Returns `(report, skills_checked)`.
pub fn check_plugin_dir(root: &Path) -> (Report, usize) {
    let mut report = Report::new(root);

    if !root.is_dir() {
        report.push(Diagnostic::error(
            ".",
            format!("not a directory: {}", root.display()),
        ));
        return (report, 0);
    }

    // plugin.json is required.
    let plugin_path = root.join("plugin.json");
    let plugin_value = match fs::read_to_string(&plugin_path) {
        Ok(text) => match serde_json::from_str::<serde_json::Value>(strip_bom(&text)) {
            Ok(v) => Some(v),
            Err(err) => {
                report.push(Diagnostic::error(
                    "plugin.json",
                    format!("invalid JSON: {}", err),
                ));
                None
            }
        },
        Err(_) => {
            report.push(Diagnostic::error(
                "plugin.json",
                "file not found (a conformant plugin requires plugin.json)",
            ));
            None
        }
    };

    let plugin_version = plugin_value
        .as_ref()
        .and_then(|v| plugin::check_plugin_json(&mut report, v));

    // mcp.json is optional.
    let mcp_path = root.join("mcp.json");
    if !mcp_path.exists() {
        report.push(
            Diagnostic::info(
                "mcp.json",
                "not found (a plugin may declare zero MCP servers)",
            )
            .with_hint("add mcp.json if the plugin needs MCP servers"),
        );
    }
    if mcp_path.exists() {
        match fs::read_to_string(&mcp_path) {
            Ok(text) => match serde_json::from_str::<serde_json::Value>(strip_bom(&text)) {
                Ok(v) => mcp::check_mcp_json(&mut report, &v, plugin_version.as_deref()),
                Err(err) => {
                    report.push(Diagnostic::error(
                        "mcp.json",
                        format!("invalid JSON: {}", err),
                    ));
                }
            },
            Err(err) => {
                report.push(Diagnostic::error(
                    "mcp.json",
                    format!("cannot read file: {}", err),
                ));
            }
        }
    }

    let skills_checked = skills::check_skills(&mut report, root);

    (report, skills_checked)
}
