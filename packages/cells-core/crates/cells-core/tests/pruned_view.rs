//! What a reader sees doesn't change with what the load leaves out
//! ([`LoadOptions::prune`](cells_core::LoadOptions::prune)): the viewer
//! loads a document pruned, and the spec cases' runner loads it whole, so a
//! value the view shows and the pruned load drops is wrong for every reader
//! and in no case. Here the two views of each document are compared at load
//! (`testing::views_agree`):
//!
//! - every case of the spec (`docs/principles`, `docs/tags`) and every
//!   example of the documentation;
//! - every attribute of every tag, written as a reference to a boolean, a
//!   number and a text input, in the shortest of those documents that has
//!   the tag.
//!
//! The components' specs compare them after each step too (`testing/spec.rs`).

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};

use cells_core::testing::test_utils::{load, load_unpruned, repo_root};
use cells_core::testing::{par_map, views_agree};

/// The files under `dir` ending `ending`, sorted.
fn files(dir: &Path, ending: &str) -> Vec<PathBuf> {
    let (mut out, mut dirs) = (Vec::new(), vec![dir.to_path_buf()]);
    while let Some(d) = dirs.pop() {
        for entry in std::fs::read_dir(&d).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.to_string_lossy().ends_with(ending) {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// A document of a page: the line it starts at, its case's `name:` (empty
/// for an example), and its DoenetML.
type Document = (usize, String, String);

/// The DoenetML of the `yaml case` blocks of a spec page: each one's
/// `doenetML: |` text, or the one line written there.
fn cases(text: &str) -> Vec<Document> {
    let mut out: Vec<Document> = Vec::new();
    let mut lines = text.lines().enumerate().peekable();
    let mut in_case = false;
    // The name of the case being read, and how many documents came before it.
    let (mut case, mut before) = (String::new(), 0);
    while let Some((n, line)) = lines.next() {
        if line.starts_with("```") {
            in_case = line.starts_with("```yaml case");
            (case, before) = (String::new(), out.len());
        }
        if let Some(name) = line.strip_prefix("name:").filter(|_| in_case) {
            case = name.trim().trim_matches(['"', '\'']).to_string();
            // A case may give its name after its document.
            for held in &mut out[before..] {
                held.1.clone_from(&case);
            }
        }
        let Some(rest) = line.strip_prefix("doenetML:").filter(|_| in_case) else {
            continue;
        };
        if !rest.trim_start().starts_with('|') {
            // Quoted lines are few, and their escapes YAML's.
            if !rest.trim_start().starts_with(['"', '\'']) {
                out.push((n + 1, case.clone(), rest.trim().to_string()));
            }
            continue;
        }
        let mut body = Vec::new();
        while let Some((_, l)) = lines.next_if(|(_, l)| l.is_empty() || l.starts_with(' ')) {
            body.push(l);
        }
        let indent = |l: &&str| l.len() - l.trim_start().len();
        let by = body
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(indent)
            .min();
        let by = by.unwrap_or(0);
        let source: Vec<&str> = body.iter().map(|l| l.get(by..).unwrap_or("")).collect();
        out.push((n + 1, case.clone(), source.join("\n")));
    }
    out
}

/// The DoenetML of the documentation's examples in a page.
fn examples(text: &str) -> Vec<Document> {
    let mut out: Vec<Document> = Vec::new();
    let mut open = false;
    for (n, line) in text.lines().enumerate() {
        if open && line.trim_start().starts_with("```") {
            open = false;
        } else if open {
            let source = &mut out.last_mut().unwrap().2;
            source.push_str(line);
            source.push('\n');
        } else if line.starts_with("```doenet-") {
            open = true;
            out.push((n + 1, String::new(), String::new()));
        }
    }
    out
}

/// Every document: where it is, with its case's name (`file.md:12: name`),
/// and its source.
fn corpus() -> Vec<(String, String)> {
    let root = repo_root().join("../..");
    let mut out = Vec::new();
    type Read = fn(&str) -> Vec<Document>;
    for (dir, ending, read) in [
        ("docs/principles", ".md", cases as Read),
        ("docs/tags", ".md", cases),
        ("packages/docs-nextra/content", ".mdx", examples),
    ] {
        let before = out.len();
        for path in files(&root.join(dir), ending) {
            let text = std::fs::read_to_string(&path).unwrap();
            let name = path.strip_prefix(&root).unwrap().display().to_string();
            out.extend(read(&text).into_iter().map(|(n, case, source)| {
                let of_case = if case.is_empty() { "" } else { ": " };
                (format!("{name}:{n}{of_case}{case}"), source)
            }));
        }
        assert!(out.len() > before + 100, "few documents found in {dir}");
    }
    out
}

/// Documents whose load is known to panic, by how their names start, until
/// what makes them panic is fixed. One that no longer does is to be taken out.
const KNOWN_PANICS: &[&str] = &[
    // A `pointNumber` given by a reference on a named `<controlVectors>` (#5336).
    "<controlVectors pointNumber=",
];

/// Spec cases whose load is known to panic, by file and the case's `name:` (not
/// its line, which moves), until the core is fixed. One that no longer does, or
/// is no longer there, is to be taken out.
const KNOWN_CASE_PANICS: &[(&str, &str)] = &[
    // A bare `$a` of a choice answer, in a `<text>` (#5182).
    (
        "docs/principles/answers.md",
        "a bare $a of an answer with a choice input in it is the text of the choice submitted",
    ),
    // A list copied in what a button adds to a section that is extended (#5178).
    (
        "docs/tags/callAction.md",
        "a copy of a list added to a section an extend shows keeps its values when an action changes the list",
    ),
    // An empty group in a `<math>`'s `simplify` (#5716).
    (
        "docs/principles/attributes.md",
        "an empty group in an attribute of any kind is as if it were written empty, read as not written, with a warning at it",
    ),
];

/// Spec cases whose two views are known to differ, by file and the case's
/// `name:` (not its line, which moves), until the core is fixed. One that no
/// longer differs, or is no longer there, is to be taken out.
const KNOWN_DIFFERENCES: &[(&str, &str)] = &[
    // A property that is `NaN` is null in the pruned load (#5283).
    (
        "docs/tags/parabola.md",
        "too many points, the first three are used, or the vertex and the first, with a warning at through",
    ),
    // The third coordinate of a vector in a `<setup>` is null in the pruned
    // load (#5369).
    (
        "docs/tags/vector.md",
        "xs of a vector given by its displacement, its xs or in three dimensions, whose entries are numbered by an index alone",
    ),
    // A `<matrixInput>` whose description holds an input (#5389).
    (
        "docs/principles/references.md",
        "an input in a math input, a text input or a matrix input, a copy of one or one in a setup too, is an error at the inner input, and one in its description works",
    ),
    // What a `<setup>` holds is counted unless nothing uses it, when the pruned
    // load leaves it out (#5914).
    (
        "docs/principles/properties.md",
        "a figure in a setup takes no number",
    ),
    (
        "docs/principles/properties.md",
        "a table in a select, a repeat or a section in a setup takes no number",
    ),
    (
        "docs/principles/properties.md",
        "a table in a setup within a section takes no number",
    ),
];

/// Whether the document `name`, as `corpus` names it, is the case `case` of
/// `file`.
fn is_case(name: &str, (file, case): (&str, &str)) -> bool {
    (name.strip_prefix(file))
        .and_then(|rest| rest.strip_prefix(':')?.split_once(": "))
        .is_some_and(|(_, its_case)| its_case == case)
}

/// How the two views of each document differ, one line for each that does.
/// One that loads neither way shows nothing to compare; one whose load or
/// view panics is a line too. One known to differ or to panic is a line only
/// when it no longer does.
fn differences(documents: &[(String, String)]) -> Vec<String> {
    let known = |name: &str| KNOWN_PANICS.iter().any(|k| name.starts_with(k));
    let known_case = |name: &str| KNOWN_CASE_PANICS.iter().any(|&k| is_case(name, k));
    let known_to_differ = |name: &str| KNOWN_DIFFERENCES.iter().any(|&k| is_case(name, k));
    par_map(documents, |(name, source)| {
        let differs = catch_unwind(AssertUnwindSafe(|| {
            match (load_unpruned(source), load(source)) {
                (Ok(full), Ok(pruned)) => views_agree(&full, &pruned).err(),
                (Err(_), Err(_)) => None,
                (Ok(_), Err(e)) => Some(format!("loads only unpruned: {e}")),
                (Err(e), Ok(_)) => Some(format!("loads only pruned: {e}")),
            }
        }));
        let differs = match differs {
            // The assertion that panics is off in a release build.
            Ok(_) if cfg!(debug_assertions) && known(name) => {
                Some("no longer panics: take it out of KNOWN_PANICS".to_string())
            }
            Ok(_) if known_case(name) => {
                Some("no longer panics: take it out of KNOWN_CASE_PANICS".to_string())
            }
            Ok(None) if known_to_differ(name) => {
                Some("no longer differs: take it out of KNOWN_DIFFERENCES".to_string())
            }
            Ok(Some(_)) if known_to_differ(name) => None,
            Ok(differs) => differs,
            Err(_) if known(name) || known_case(name) => None,
            Err(panic) => {
                let said = (panic.downcast_ref::<String>().map(String::as_str))
                    .or_else(|| panic.downcast_ref::<&str>().copied());
                Some(format!("panics: {}", said.unwrap_or("no message")))
            }
        };
        differs.map(|d| format!("{name}: {d}"))
    })
    .into_iter()
    .flatten()
    .collect()
}

fn assert_none(differences: &[String]) {
    assert!(
        differences.is_empty(),
        "{} documents show a reader what their unpruned load doesn't:\n{}",
        differences.len(),
        differences.join("\n")
    );
}

#[test]
fn a_reader_sees_every_case_and_example_as_its_unpruned_load() {
    let corpus = corpus();
    for (list, cases) in [
        ("KNOWN_CASE_PANICS", KNOWN_CASE_PANICS),
        ("KNOWN_DIFFERENCES", KNOWN_DIFFERENCES),
    ] {
        for &known in cases {
            let found = corpus.iter().filter(|(name, _)| is_case(name, known));
            assert_eq!(found.count(), 1, "the cases {list} has as {known:?}");
        }
    }
    assert_none(&differences(&corpus));
}

/// Documents the two above have no case of, whose pruned load once failed or
/// showed another value.
#[test]
fn a_reader_sees_what_only_another_component_reads_as_its_unpruned_load() {
    let documents = [
        // A copy of what a select picks reads the select's `hide`.
        r#"<setup><select name="s"><option><text>3</text></option></select><select name="t" extend="$s"/></setup><p>$t</p>"#,
        r#"<setup><select name="s" hide="false"><option><text>3</text></option></select><select name="t" copy="$s"/></setup><p>$t</p>"#,
        // A drawn copy takes the style its source, not drawn, is given.
        r#"<mathInput name="w" prefill="3"/><setup><circle name="c" fixed lineWidth="$w"/></setup><graph><circle extend="$c"/></graph>"#,
        r#"<mathInput name="w" prefill="3"/><graph><lineSegment fixed endpoints="(1,2) (3,4)" lineWidth="$w"/></graph>"#,
        // A chart's description is held apart from its children, and a
        // copy's is its source's.
        r#"<textInput name="t" prefill="cat"/><setup><chart name="c" type="bar"><shortDescription>A $t here</shortDescription><number>1</number></chart></setup><chart extend="$c"/>"#,
        // A set's list, read by its name, is a math.
        r#"<periodicSet name="p" offsets="pi/4 3pi/4" period="pi" minIndex="0" maxIndex="1"/><p>$p.asList</p>"#,
    ];
    let documents: Vec<_> = (documents.iter())
        .map(|d| (d.to_string(), d.to_string()))
        .collect();
    for (_, source) in &documents {
        assert!(load(source).is_ok(), "{source} loads");
    }
    assert_none(&differences(&documents));
}

/// The tags opened in `source`.
fn tags(source: &str) -> BTreeSet<&str> {
    (source.split('<').skip(1))
        .map(|s| &s[..s.find(|c: char| !c.is_alphanumeric()).unwrap_or(s.len())])
        .filter(|t| !t.is_empty())
        .collect()
}

#[test]
fn a_reader_sees_every_attribute_given_by_a_reference_as_its_unpruned_load() {
    let corpus = corpus();
    let mut shortest: BTreeMap<&str, &str> = BTreeMap::new();
    for (_, source) in corpus.iter().filter(|(_, s)| s.len() <= 500) {
        for tag in tags(source) {
            let held = shortest.entry(tag).or_insert(source);
            if source.len() < held.len() {
                *held = source;
            }
        }
    }
    let path = repo_root().join("../static-assets/src/generated/doenet-schema.json");
    let schema: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut documents = Vec::new();
    for element in schema["elements"].as_array().unwrap() {
        let tag = element["name"].as_str().unwrap();
        let Some(source) = shortest.get(tag) else {
            continue;
        };
        let open = format!("<{tag}");
        let at = (source.match_indices(&open).map(|(i, _)| i + open.len()))
            .find(|&i| !source[i..].starts_with(|c: char| c.is_alphanumeric()))
            .expect("the tag, opened");
        let written = &source[at..at + source[at..].find('>').unwrap_or(0)];
        for attribute in element["attributes"].as_array().unwrap() {
            let name = attribute["name"].as_str().unwrap();
            if ["name", "extend", "copy"].contains(&name) || written.contains(name) {
                continue;
            }
            for input in ["zb", "zn", "zt"] {
                documents.push((
                    format!("<{tag} {name}=\"${input}\">"),
                    format!(
                        "<booleanInput name=\"zb\" prefill=\"true\"/>\
                         <mathInput name=\"zn\" prefill=\"3\"/>\
                         <textInput name=\"zt\" prefill=\"right\"/>{} {name}=\"${input}\"{}",
                        &source[..at],
                        &source[at..]
                    ),
                ));
            }
        }
    }
    assert!(documents.len() > 10_000, "few attributes found");
    assert_none(&differences(&documents));
}
