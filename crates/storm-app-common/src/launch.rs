//! Command line of the applications (lot P18.6): STORM opens a scenario file given at launch
//! (`storm-app --scenario <file>`), which is how STORM Editor's « Play in STORM » starts it.

use std::path::PathBuf;

/// The scenario file given on the command line: `--scenario <file>` or `--scenario=<file>`,
/// a relative path being taken from the folder the program was started from. The first argument
/// (the program) is skipped. None when absent or empty.
pub fn scenario_arg<I: IntoIterator<Item = String>>(args: I) -> Option<PathBuf> {
    let mut it = args.into_iter().skip(1);
    let abs = |p: String| std::path::absolute(&p).unwrap_or_else(|_| PathBuf::from(p));
    while let Some(a) = it.next() {
        if a == "--scenario" { return it.next().filter(|p| !p.trim().is_empty()).map(abs); }
        if let Some(p) = a.strip_prefix("--scenario=") { return Some(p.to_string()).filter(|p| !p.trim().is_empty()).map(abs); }
    }
    None
}

/// STORM's executable beside STORM Editor's (same folder, as the installer puts them).
pub fn storm_exe_beside(editor_exe: &std::path::Path) -> PathBuf {
    let name = if cfg!(windows) { "storm-app.exe" } else { "storm-app" };
    editor_exe.parent().map(|d| d.join(name)).unwrap_or_else(|| PathBuf::from(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn scenario_given_at_launch() {
        let full = if cfg!(windows) { "C:/x/a b.toml" } else { "/x/a b.toml" };
        assert_eq!(scenario_arg(args(&["storm-app", "--scenario", full])), Some(PathBuf::from(full)));
        let tmp = std::env::temp_dir().join("s.toml");
        assert_eq!(scenario_arg(vec!["storm-app".into(), "--packs".into(), format!("--scenario={}", tmp.display())]), Some(tmp));
        // A relative path is taken from the folder the program was started from (registry 39.2:
        // `storm-editor data\scenarios\x.toml`, then « Play in STORM » starting STORM elsewhere).
        let rel = scenario_arg(args(&["storm-app", "--scenario", "data/scenarios/x.toml"])).unwrap();
        assert!(rel.is_absolute() && rel.ends_with("data/scenarios/x.toml"), "{rel:?}");
        assert_eq!(rel, std::env::current_dir().unwrap().join("data/scenarios/x.toml"));
        assert_eq!(scenario_arg(args(&["storm-app"])), None);
        assert_eq!(scenario_arg(args(&["storm-app", "--scenario"])), None);
        assert_eq!(scenario_arg(args(&["storm-app", "--scenario="])), None);
        // The program name itself is never taken for the option.
        assert_eq!(scenario_arg(args(&["--scenario", "x.toml"])), None);
    }

    #[test]
    fn storm_beside_the_editor() {
        let p = storm_exe_beside(std::path::Path::new("/opt/storm/storm-editor"));
        assert_eq!(p.parent(), Some(std::path::Path::new("/opt/storm")));
        assert!(p.file_name().unwrap().to_string_lossy().starts_with("storm-app"));
    }
}
