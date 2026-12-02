// SPDX-License-Identifier: MPL-2.0
//! Embeds the git commit (and whether the tree was dirty) so benchmark results
//! name the exact source they were measured from. Falls back to "unknown"
//! when git is unavailable (for example a source tarball).
use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).unwrap_or_else(|| "unknown".into());
    let dirty = git(&["status", "--porcelain", "--untracked-files=no"])
        .map(|s| if s.is_empty() { "false" } else { "true" })
        .unwrap_or("unknown");
    println!("cargo:rustc-env=EVERFRAME_GIT_COMMIT={commit}");
    println!("cargo:rustc-env=EVERFRAME_GIT_DIRTY={dirty}");
    for p in ["../../.git/HEAD", "../../.git/index", "../../crates", "src"] {
        println!("cargo:rerun-if-changed={p}");
    }
}
