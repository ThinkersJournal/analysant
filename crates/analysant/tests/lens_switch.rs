// SPDX-License-Identifier: MIT OR Apache-2.0
//! The retired contradiction lens can be switched off: `[contradiction] enabled = false` in `.analysant/project.toml`.
//! Off, the header says `not analysed` and why, no contradiction row is produced, and the untasked check is
//! untouched. On (the default, and `enabled = true`), nothing changes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_analysant")
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_CEILING_DIRECTORIES", dir.parent().expect("a parent"))
        .args(args)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git {args:?}");
}

const PLAN: &str = "# Plan\n\n1. **Cache layer**: build the cache layer for tiles.\n";
const ARCH: &str = "# Architecture\n\n## Caching\n\n- Build the cache layer for tiles.\n- Add a retry queue for failed uploads.\n- Support streaming ingestion.\n";
const LIMITS: &str = "# Limits\n\n- Streaming ingestion is not supported.\n";

/// A staged repository with one contradicting pair, and `project_toml` under `.analysant/` when given.
fn repo(name: &str, project_toml: Option<&str>) -> Scratch {
    let dir = std::env::temp_dir().join(format!("analysant-lens-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("docs")).expect("scratch");
    let s = Scratch(dir);
    git(&s.0, &["init", "-q"]);
    fs::write(s.0.join("PLAN.md"), PLAN).unwrap();
    fs::write(s.0.join("docs/arch.md"), ARCH).unwrap();
    fs::write(s.0.join("docs/limits.md"), LIMITS).unwrap();
    if let Some(t) = project_toml {
        fs::create_dir_all(s.0.join(".analysant")).unwrap();
        fs::write(s.0.join(".analysant/project.toml"), t).unwrap();
    }
    git(&s.0, &["add", "-A"]);
    s
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .current_dir(dir)
        .env("GIT_CEILING_DIRECTORIES", dir.parent().expect("a parent"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn findings(dir: &Path) -> String {
    let o = run(
        dir,
        &["findings", ".", "--plan", "PLAN.md", "--project", "demo"],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).expect("utf-8")
}

fn contradiction_rows(out: &str) -> usize {
    out.lines()
        .filter(|l| !l.starts_with('#') && l.contains("\tcontradiction\tcontradiction\t"))
        .count()
}

fn untasked_rows(out: &str) -> usize {
    out.lines()
        .filter(|l| !l.starts_with('#') && l.contains("\tuntasked\tuntasked\t"))
        .count()
}

#[test]
fn the_lens_runs_by_default_and_when_enabled_is_true() {
    for toml in [None, Some("[contradiction]\nenabled = true\n")] {
        let s = repo("on", toml);
        let out = findings(&s.0);
        assert!(
            out.contains("# lens contradiction: analysed (pairs 1, suppressed 0)"),
            "{out}"
        );
        assert_eq!(contradiction_rows(&out), 1, "{out}");
    }
}

#[test]
fn switched_off_the_lens_says_so_and_produces_no_row() {
    let on = findings(&repo("cmp", None).0);
    let s = repo("off", Some("[contradiction]\nenabled = false\n"));
    let out = findings(&s.0);
    let line = out
        .lines()
        .find(|l| l.starts_with("# lens contradiction: "))
        .unwrap_or_else(|| panic!("no contradiction header line:\n{out}"));
    assert!(
        line.starts_with("# lens contradiction: not analysed ("),
        "{line}"
    );
    assert!(line.contains("enabled = false"), "{line}");
    assert_eq!(contradiction_rows(&out), 0, "{out}");
    // The untasked check is untouched: same rows as with the lens on.
    assert_eq!(untasked_rows(&out), untasked_rows(&on), "{out}");
    assert!(
        untasked_rows(&out) > 0,
        "a control that the check ran: {out}"
    );
}

#[test]
fn switched_off_counts_and_the_json_header_do_not_claim_the_lens_ran() {
    let s = repo("json", Some("[contradiction]\nenabled = false\n"));
    let o = run(
        &s.0,
        &[
            "findings",
            ".",
            "--plan",
            "PLAN.md",
            "--project",
            "demo",
            "--format",
            "jsonl",
        ],
    );
    assert!(o.status.success());
    let out = String::from_utf8(o.stdout).unwrap();
    let header: serde_json::Value =
        serde_json::from_str(out.lines().next().expect("a header line")).expect("json");
    assert_eq!(
        header["lenses"]["contradiction"]["analysed"], false,
        "{header}"
    );
    let o = run(&s.0, &["counts", ".", "--project", "demo"]);
    let counts = String::from_utf8(o.stdout).unwrap();
    assert!(
        !counts.contains("contradiction\tcontradiction\t1"),
        "{counts}"
    );
}

#[test]
fn a_switch_that_is_not_true_or_false_is_refused_by_name() {
    let s = repo("bad", Some("[contradiction]\nenabled = \"no\"\n"));
    let o = run(
        &s.0,
        &["findings", ".", "--plan", "PLAN.md", "--project", "demo"],
    );
    assert!(!o.status.success());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("`enabled` in [contradiction] must be true or false"),
        "{err}"
    );
}

/// The README quotes the switched-off header between double backticks; the binary prints exactly that line.
#[test]
fn the_header_the_readme_quotes_is_the_header_the_binary_prints() {
    let readme = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"),
    )
    .unwrap()
    .replace("\r\n", "\n");
    let start = readme
        .find("The header then reads ``")
        .expect("the README quotes the switched-off header")
        + "The header then reads ``".len();
    let quoted = &readme[start..start + readme[start..].find("``").expect("a closing span")];
    let s = repo("quote", Some("[contradiction]\nenabled = false\n"));
    let out = findings(&s.0);
    assert!(
        out.lines().any(|l| l == quoted),
        "README quotes {quoted:?}; the binary printed:\n{out}"
    );
}

/// The header is output only: running `findings` writes no ledger file (the README says the ledger never holds it).
#[test]
fn findings_writes_no_ledger_file() {
    let s = repo("noledger", Some("[contradiction]\nenabled = false\n"));
    let _ = findings(&s.0);
    assert!(
        !s.0.join(".analysant/ledger.jsonl").exists(),
        "findings wrote a ledger file"
    );
}
