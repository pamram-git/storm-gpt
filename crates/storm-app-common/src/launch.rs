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

/// The macOS application bundle (`….app`) that holds `exe` in its `Contents/MacOS`, if any.
fn bundle_of(exe: &std::path::Path) -> Option<&std::path::Path> {
    let macos = exe.parent()?;
    let contents = macos.parent()?;
    let app = contents.parent()?;
    (macos.file_name()? == "MacOS" && contents.file_name()? == "Contents"
        && app.extension().is_some_and(|e| e == "app")).then_some(app)
}

/// Where STORM may be, in order, for STORM Editor's executable `editor_exe` (macOS version, lot
/// P18.8): an editor inside `STORM Editor.app` looks for `STORM.app` next to its own bundle (the
/// disk image puts both side by side, as in /Applications), then in /Applications and in
/// ~/Applications; then, in every case, STORM's executable beside the editor's (Windows
/// installer, developer build). In a bundle the executable is `storm-app`, or the product's name.
pub fn storm_exe_candidates(editor_exe: &std::path::Path, home: &std::path::Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(app) = bundle_of(editor_exe) {
        let mut dirs: Vec<PathBuf> = app.parent().map(|d| vec![d.to_path_buf()]).unwrap_or_default();
        for d in [PathBuf::from("/Applications"), home.join("Applications")] { if !dirs.contains(&d) { dirs.push(d); } }
        for d in dirs {
            let m = d.join("STORM.app").join("Contents").join("MacOS");
            v.push(m.join("storm-app"));
            v.push(m.join("STORM"));
        }
    }
    v.push(storm_exe_beside(editor_exe));
    v
}

/// STORM's executable for STORM Editor's `editor_exe`: the first of `storm_exe_candidates` that
/// exists, else the one beside the editor (named in the error shown to the player).
pub fn storm_exe_for(editor_exe: &std::path::Path, home: &std::path::Path) -> PathBuf {
    let v = storm_exe_candidates(editor_exe, home);
    v.iter().find(|p| p.is_file()).cloned().unwrap_or_else(|| storm_exe_beside(editor_exe))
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
    fn storm_next_to_the_editor_bundle_on_macos() {
        let home = std::path::Path::new("/Users/p");
        let exe = std::path::Path::new("/Volumes/STORM/STORM Editor.app/Contents/MacOS/storm-editor");
        let v = storm_exe_candidates(exe, home);
        assert_eq!(v[0], PathBuf::from("/Volumes/STORM/STORM.app/Contents/MacOS/storm-app"));
        assert_eq!(v[1], PathBuf::from("/Volumes/STORM/STORM.app/Contents/MacOS/STORM"));
        assert_eq!(v[2], PathBuf::from("/Applications/STORM.app/Contents/MacOS/storm-app"));
        assert_eq!(v[4], PathBuf::from("/Users/p/Applications/STORM.app/Contents/MacOS/storm-app"));
        assert_eq!(v.last(), Some(&storm_exe_beside(exe)));
        // Installed in /Applications: that folder is not looked at twice.
        let v = storm_exe_candidates(std::path::Path::new("/Applications/STORM Editor.app/Contents/MacOS/storm-editor"), home);
        assert_eq!(v.len(), 5);
        // Outside a bundle (Windows, developer build): beside the editor only.
        let exe = std::path::Path::new("/opt/storm/storm-editor");
        assert_eq!(storm_exe_candidates(exe, home), vec![storm_exe_beside(exe)]);
        assert_eq!(storm_exe_for(exe, home), storm_exe_beside(exe));
    }

    #[test]
    fn storm_beside_the_editor() {
        let p = storm_exe_beside(std::path::Path::new("/opt/storm/storm-editor"));
        assert_eq!(p.parent(), Some(std::path::Path::new("/opt/storm")));
        assert!(p.file_name().unwrap().to_string_lossy().starts_with("storm-app"));
    }
}
