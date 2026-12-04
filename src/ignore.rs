//! Entries that are never considered part of a plugin package.
//!
//! `pack`, `watch` and `new --template` must agree on which files and
//! directories belong to a plugin. Keeping one predicate here prevents the
//! three call sites from drifting apart again (a stray log file used to
//! retrigger `watch`, and templates copied `node_modules` verbatim).

/// Is this file or directory name excluded from plugin packages?
///
/// `.git`, `target` and `node_modules` hold VCS or build state that never
/// ships with a plugin, and `*.log` files are transient output.
pub fn is_ignored(name: &str) -> bool {
    name == ".git" || name == "target" || name == "node_modules" || name.ends_with(".log")
}

#[cfg(test)]
mod tests {
    use super::is_ignored;

    #[test]
    fn ignores_vcs_build_and_log_entries() {
        for name in [".git", "target", "node_modules", "build.log", "plugin.log"] {
            assert!(is_ignored(name), "{name:?} should be ignored");
        }
    }

    #[test]
    fn keeps_plugin_content() {
        for name in [
            "plugin.json",
            "mcp.json",
            "skills",
            "README.md",
            "catalog.log.md",
            "logs",
        ] {
            assert!(!is_ignored(name), "{name:?} should be kept");
        }
    }
}
