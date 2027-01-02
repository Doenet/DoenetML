//! Counts of what the compile has had too much of, each with a limit that
//! only goes down (ARCHITECTURE.md, "One place for each question").
//!
//! Over a limit: don't raise it. First look for the place that answers the
//! question already, and say what a type is in its definition (ADR 0038).
//! Raising a limit is the maintainer's decision. Well under one: lower it
//! here to what is counted.

use std::path::{Path, PathBuf};

use cells_core::components::ComponentType;

fn src() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

fn read(file: &str) -> String {
    std::fs::read_to_string(src().join(file)).unwrap()
}

/// Every source file of `dir` that is no test or spec.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        if path.is_dir() {
            sources(&path, out);
        } else if name.ends_with(".rs")
            && !name.ends_with(".spec.rs")
            && !name.ends_with(".test.rs")
            && name != "tests.rs"
        {
            out.push(path);
        }
    }
}

/// The lines of item `head` of `file`, between its braces.
fn body(file: &str, head: &str) -> Vec<String> {
    let text = read(file);
    let mut lines = text.lines().skip_while(|l| !l.contains(head));
    assert!(lines.next().is_some(), "`{head}` is in {file}");
    lines
        .take_while(|l| *l != "}")
        .map(|l| l.trim().to_string())
        .filter(|l| !l.starts_with("//"))
        .collect()
}

/// `n` is at most `limit`, and no more than `slack` below it.
fn held(what: &str, n: usize, limit: usize, slack: usize) {
    assert!(
        n <= limit,
        "{what}: {n}, over the limit of {limit}. Don't raise it: use what \
         is there, or replace it (see the top of this file)."
    );
    assert!(
        n + slack >= limit,
        "{what}: {n}, well under the limit of {limit}. Lower it to {n}."
    );
}

/// The fields of struct `head` of `file`.
fn fields(file: &str, head: &str) -> usize {
    (body(file, head).iter())
        .filter(|l| l.starts_with("pub") && l.contains(": "))
        .count()
}

/// Lines outside `components/` that compare a tag with a string. What the
/// core needs of a type is in its definition (ADR 0038).
#[test]
fn lines_that_compare_a_tag() {
    let quoted: Vec<String> = (ComponentType::ALL.iter())
        .map(|ty| format!("\"{}\"", ty.tag()))
        .collect();
    let asks = [".tag()", ".str(", "written_tag(", "is_tag(", "is_in("];
    let mut files = Vec::new();
    sources(&src(), &mut files);
    files.retain(|p| {
        !p.starts_with(src().join("components")) && !p.starts_with(src().join("testing"))
    });
    let n: usize = (files.iter())
        .map(|p| {
            let text = std::fs::read_to_string(p).unwrap();
            let code = text.split("\n#[cfg(test)]\nmod tests {").next().unwrap();
            (code.lines())
                .filter(|l| !l.trim_start().starts_with("//"))
                .filter(|l| asks.iter().any(|a| l.contains(a)))
                .filter(|l| quoted.iter().any(|q| l.contains(q)))
                .count()
        })
        .sum();
    held("lines that compare a tag", n, TAGS, 40);
}

/// Tables outlining leaves, and those planning adds to. A question of one
/// construct is a case of a table there is.
#[test]
fn tables_of_the_compile() {
    let settled = fields("compile/ir/settled.rs", "struct Settled {");
    held("fields of `Settled`", settled, SETTLED, 3);
    let arenas = fields("compile/read/reader.rs", "struct Arenas {");
    held("fields of `Arenas`", arenas, ARENAS, 3);
}

/// Passes that rewrite the author's source before anything reads it.
#[test]
fn passes_over_the_source() {
    let n = (body("compile/mod.rs", "fn write_as_compiled(").iter())
        .filter(|l| l.contains("dast.") || l.contains("(dast)"))
        .count();
    held("passes over the source", n, REWRITES, 0);
}

/// Passes that change the list of messages once it is made.
#[test]
fn passes_over_the_messages() {
    let n = (body("compile/mod.rs", "fn compile_listing(").iter())
        .filter(|l| l.contains("&mut list") || l.contains("list.retain"))
        .count();
    held("passes over the messages", n, MESSAGES, 0);
}

const TAGS: usize = 810;
const SETTLED: usize = 79;
const ARENAS: usize = 52;
const REWRITES: usize = 14;
const MESSAGES: usize = 21;
