// SPDX-License-Identifier: MIT OR Apache-2.0
//! The findings output names each claim it set aside (a reader of the output could not tell which one the header's
//! `set aside N` counted): file, line, id and why, as comment lines in the header; `counts` stays text-free.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_analysant")
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("analysant-setaside-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch directory");
        Self(dir)
    }
}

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

fn run(dir: &Path, args: &[&str]) -> String {
    let o: Output = Command::new(bin())
        .current_dir(dir)
        .env("GIT_CEILING_DIRECTORIES", dir.parent().expect("a parent"))
        .args(args)
        .output()
        .expect("the binary runs");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    String::from_utf8(o.stdout).expect("utf-8")
}

const PLAN: &str = "# Plan\n\n- Ship the exporter.\n";
const NOTES: &str =
    "# Notes\n\n- Retry failed uploads with backoff.\n- The cache is flushed on exit.\n";

fn repo(name: &str, notes: &str) -> Scratch {
    let s = Scratch::new(name);
    git(&s.0, &["init", "-q"]);
    fs::write(s.0.join("PLAN.md"), PLAN).unwrap();
    fs::write(s.0.join("NOTES.md"), notes).unwrap();
    git(&s.0, &["add", "-A"]);
    s
}

#[test]
fn a_set_aside_claim_is_named_with_its_file_line_id_and_kind() {
    let s = repo("named", NOTES);
    let out = run(
        &s.0,
        &["findings", ".", "--plan", "PLAN.md", "--project", "demo"],
    );
    assert!(out.contains("set aside 1,"), "{out}");
    let line = out
        .lines()
        .find(|l| l.starts_with("# set aside: "))
        .unwrap_or_else(|| panic!("no set-aside line:\n{out}"));
    assert!(line.starts_with("# set aside: NOTES.md:4 f-"), "{line}");
    assert!(
        line.ends_with(" kind=description: The cache is flushed on exit."),
        "{line}"
    );
    assert_eq!(
        out.lines()
            .filter(|l| l.starts_with("# set aside: "))
            .count(),
        1
    );
    // The set-aside claim is not also a finding row; the directive is.
    assert!(
        !out.lines()
            .any(|l| !l.starts_with('#') && l.contains("The cache is flushed"))
    );
    assert!(
        out.lines()
            .any(|l| !l.starts_with('#') && l.contains("Retry failed uploads"))
    );
    // The set-aside lines sit in the header, before the column line.
    let at = |needle: &str| out.lines().position(|l| l.starts_with(needle)).unwrap();
    assert!(at("# lens untasked") < at("# set aside: ") && at("# set aside: ") < at("# columns:"));
}

#[test]
fn nothing_set_aside_means_no_set_aside_line() {
    let s = repo(
        "none",
        "# Notes\n\n- Retry failed uploads with backoff.\n- Wire up the exporter queue.\n",
    );
    let out = run(
        &s.0,
        &["findings", ".", "--plan", "PLAN.md", "--project", "demo"],
    );
    assert!(out.contains("set aside 0,"), "{out}");
    assert!(!out.contains("# set aside: "), "{out}");
}

#[test]
fn counts_names_no_claim() {
    let s = repo("counts", NOTES);
    let out = run(
        &s.0,
        &["counts", ".", "--plan", "PLAN.md", "--project", "demo"],
    );
    assert!(out.contains("set aside 1,"), "{out}");
    assert!(!out.contains("# set aside: "), "{out}");
    assert!(!out.contains("cache"), "counts leaked text:\n{out}");
}

#[test]
fn jsonl_header_lists_the_set_aside_claims() {
    let s = repo("jsonl", NOTES);
    let out = run(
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
    let header: serde_json::Value = serde_json::from_str(out.lines().next().unwrap()).unwrap();
    let list = header["set_aside"].as_array().expect("a set_aside array");
    assert_eq!(list.len(), 1, "{header}");
    assert_eq!(list[0]["file"], "NOTES.md");
    assert_eq!(list[0]["line"], 4);
    assert_eq!(list[0]["kind"], "description");
    assert_eq!(list[0]["text"], "The cache is flushed on exit.");
    assert!(list[0]["id"].as_str().unwrap().starts_with("f-"));
}
