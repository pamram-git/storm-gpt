//! Records the Git commit the engine is built from, shown next to the version (UI footer, CLI).
//! Outside a Git checkout (or without git), the commit reads "unknown".
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let commit = git(&["rev-parse", "--short=7", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let dirty = git(&["status", "--porcelain", "--untracked-files=no", "--", ":/", ":(exclude,top)Cargo.lock", ":(exclude,top)app/ui/package-lock.json"]).is_some_and(|s| !s.is_empty());
    let date = git(&["log", "-1", "--format=%cs"]).unwrap_or_default();
    println!("cargo:rustc-env=STORM_COMMIT={commit}{}", if dirty { "+modif" } else { "" });
    println!("cargo:rustc-env=STORM_COMMIT_DATE={date}");
    if let Some(dir) = git(&["rev-parse", "--git-dir"]) {
        let dir = std::path::Path::new(&dir);
        let dir = if dir.is_absolute() { dir.to_path_buf() } else { std::env::current_dir().unwrap().join(dir) };
        for f in ["HEAD", "index"] { println!("cargo:rerun-if-changed={}", dir.join(f).display()); }
        if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) { println!("cargo:rerun-if-changed={}", dir.join(r).display()); }
    }
}
