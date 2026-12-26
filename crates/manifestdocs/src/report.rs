//! Renders findings as `path:line: severity: message` lines and a summary, and writes output.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::iter;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use manifestdocs_core::check::Report;
use manifestdocs_core::finding::{Finding, Problem, Severity};

// A reader such as `head` that closes the pipe early isn't an error.
pub fn write_stdout(text: &str) -> Result<()> {
    match io::stdout().lock().write_all(text.as_bytes()) {
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            Err(error).context("can't write the output")
        }
        _ => Ok(()),
    }
}

/// `text` from GitHub, such as an issue title, with each control character replaced by
/// U+FFFD for text output, since an escape sequence could clear the screen or rewrite the
/// terminal's title. JSON output escapes them itself.
pub fn printable(text: &str) -> String {
    let replace = |c: char| match c.is_control() {
        true => char::REPLACEMENT_CHARACTER,
        false => c,
    };
    text.chars().map(replace).collect()
}

pub fn render(report: &Report, tree_root: &Path, cwd: &Path) -> String {
    let mut out = String::new();
    for finding in &report.findings {
        let _ = writeln!(out, "{}", finding_line(finding, tree_root, cwd));
    }
    if !report.findings.is_empty() {
        out.push('\n');
    }
    let _ = writeln!(out, "{}", summary(report));
    out
}

/// `path` relative to `base`, the way a shell in `base` would name it.
pub fn relative(path: &Path, base: &Path) -> String {
    let path: Vec<Component> = path.components().collect();
    let base: Vec<Component> = base.components().collect();
    let shared = path.iter().zip(&base).take_while(|(a, b)| a == b).count();
    let ups = iter::repeat_n(Component::ParentDir, base.len() - shared);
    let relative: PathBuf = ups.chain(path[shared..].iter().copied()).collect();
    if relative.as_os_str().is_empty() {
        return ".".to_owned();
    }
    relative.display().to_string()
}

pub fn finding_line(finding: &Finding, tree_root: &Path, cwd: &Path) -> String {
    let path = finding_path(finding, tree_root, cwd);
    let place = match finding.line {
        Some(line) => format!("{path}:{line}"),
        None => path,
    };
    let problem = &finding.problem;
    format!("{place}: {}: {problem}", problem.severity())
}

/// The finding's file from the current folder, with a `/` when it names a folder.
pub fn finding_path(finding: &Finding, tree_root: &Path, cwd: &Path) -> String {
    let mut path = relative(&tree_root.join(finding.file.as_str()), cwd);
    if finding.problem == Problem::NestedTreeSkipped {
        path.push('/');
    }
    path
}

fn summary(report: &Report) -> String {
    let count = |severity| {
        let findings = report.findings.iter();
        findings
            .filter(|f| f.problem.severity() == severity)
            .count()
    };
    let counts: Vec<String> = [
        (count(Severity::Error), "error"),
        (count(Severity::Warning), "warning"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, word)| plural(n, word))
    .collect();
    let problems = if counts.is_empty() {
        "no problems".to_owned()
    } else {
        counts.join(", ")
    };
    format!("{}: {problems}", plural(report.nodes, "node"))
}

pub fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}
