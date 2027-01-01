//! The schema the cells core exports (`components::schema`, #2956), against
//! the core and against the current core's schema
//! (`packages/static-assets/src/generated/doenet-schema.json`).
//!
//! - What the export says an element accepts is what the core accepts:
//!   each attribute the export names, or the current core's schema names,
//!   is loaded as `<tag attr="1"/>`, and it is accepted exactly when the
//!   export names it. A tag that is refused written bare
//!   can't be judged this way, and is skipped.
//! - Every tag, attribute and property of the current core's schema that
//!   the export lacks is listed in `schema-gaps.txt`, each line citing the
//!   issue that tracks it; a listed one the export now has fails too, so
//!   the list only shrinks (#2876).

use std::collections::{BTreeSet, HashMap};

use cells_core::components::{ComponentType, schema};
use cells_core::testing::dast::{Node, build, document, el, load};
use cells_core::testing::test_utils::repo_root;
use serde_json::Value;

/// The current core's schema.
fn js_schema() -> Value {
    let path = repo_root().join("../static-assets/src/generated/doenet-schema.json");
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// The names a schema's elements list under `key`, by element name.
fn names(schema: &Value, key: &str) -> HashMap<String, Vec<String>> {
    schema["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let list = e[key]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a["name"].as_str().unwrap().to_string())
                .collect();
            (e["name"].as_str().unwrap().to_string(), list)
        })
        .collect()
}

/// A document holding `<tag>` with `attr` written: for `<document>`, the
/// root itself, since one written inside another is a container that
/// reads none of the root's attributes (CORE-REQUESTS 54). For an
/// `<option>`, one in a `<select>`, which reads how often it picks it
/// (`selectWeight`): written where no select is, nothing reads that. For an
/// `<answer>`'s video, one of the type that reads it.
fn with_attr(tag: &str, attr: &str) -> cells_core::dast::Dast {
    if tag == "document" {
        build([Node::Element(el(tag).attr(attr, "1"))])
    } else if tag == "option" {
        document([el("select").child(el(tag).attr(attr, "1"))])
    } else if tag == "answer" && attr.starts_with("video") {
        document([el(tag).attr("type", "videoWatched").attr(attr, "1")])
    } else {
        document([el(tag).attr(attr, "1")])
    }
}

/// Whether the element `<tag>` is refused written bare, with nothing in it,
/// or left out there, as only its owner uses it (`doenet-w0107`): what it
/// accepts is not seen.
fn refused_bare(tag: &str) -> bool {
    match load(document([el(tag)])) {
        Ok(doc) => doc
            .diagnostics()
            .iter()
            .any(|d| d.kind == cells_core::DiagnosticKind::Error || d.code == "doenet-w0107"),
        Err(_) => true,
    }
}

#[test]
fn the_export_says_what_the_core_accepts() {
    let ours = schema();
    let exported = names(&ours, "attributes");
    let theirs = names(&js_schema(), "attributes");
    let mut pairs: Vec<(String, String, bool)> = Vec::new();
    for (tag, attrs) in &exported {
        if refused_bare(tag) {
            continue;
        }
        let mut candidates: BTreeSet<&String> = attrs.iter().collect();
        candidates.extend(theirs.get(tag).into_iter().flatten());
        for attr in candidates {
            let named = attrs.iter().any(|a| a.eq_ignore_ascii_case(attr));
            pairs.push((tag.clone(), attr.clone(), named));
        }
    }
    let wrong: Vec<String> = cells_core::testing::par_map(&pairs, |(tag, attr, named)| {
        let doc = load(with_attr(tag, attr)).ok()?;
        // Not made yet, or no attribute of the language though the current
        // core's schema lists it (a group's `rendered`, #5406).
        let refused = doc.diagnostics().iter().any(|d| {
            d.code == "cells-unsupported-attribute" && d.message.contains(&format!("'{attr}'"))
                || d.code == "doenet-e0004" && d.message.contains(attr.as_str())
        });
        match (named, refused) {
            (true, true) => Some(format!("<{tag}> refuses `{attr}`, which the export names")),
            (false, false) => Some(format!(
                "<{tag}> accepts `{attr}`, which the export does not name (`accepted_attributes`)"
            )),
            _ => None,
        }
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// One line of `schema-gaps.txt`: what is missing, and its issue.
struct Listed {
    entry: String,
    line: usize,
}

/// The allowlist's entries, each with the line it is on; a line names one
/// gap (`<tag>`, `tag@attribute`, `tag.property`, `*` for any tag) and
/// then the issue tracking it (`#1234`), and `#` starts a comment.
fn listed() -> (Vec<Listed>, Vec<String>) {
    let path = repo_root().join("schema-gaps.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = Vec::new();
    let mut bad = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line_no = i + 1;
        let body = line.trim();
        if body.is_empty() || body.starts_with('#') {
            continue;
        }
        let mut words = body.split_whitespace();
        let entry = words.next().unwrap().to_string();
        let cites = words.any(|w| {
            w.strip_prefix('#')
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
        });
        if !cites {
            bad.push(format!(
                "schema-gaps.txt:{line_no}: `{entry}` names no issue (#1234)"
            ));
        }
        out.push(Listed {
            entry,
            line: line_no,
        });
    }
    (out, bad)
}

/// What the current core's schema has that the export lacks: tags, then
/// attributes, then properties.
fn gaps() -> Vec<String> {
    let ours = schema();
    let theirs = js_schema();
    let our_attrs = names(&ours, "attributes");
    let our_props = names(&ours, "properties");
    let mut out = Vec::new();
    for e in theirs["elements"].as_array().unwrap() {
        let tag = e["name"].as_str().unwrap();
        let (Some(attrs), Some(props)) = (our_attrs.get(tag), our_props.get(tag)) else {
            out.push(format!("<{tag}>"));
            continue;
        };
        for a in e["attributes"].as_array().unwrap() {
            let name = a["name"].as_str().unwrap();
            if !attrs.iter().any(|x| x.eq_ignore_ascii_case(name)) {
                out.push(format!("{tag}@{name}"));
            }
        }
        for p in e["properties"].as_array().unwrap() {
            let name = p["name"].as_str().unwrap();
            if !props.iter().any(|x| x == name) {
                out.push(format!("{tag}.{name}"));
            }
        }
    }
    out
}

/// Whether allowlist entry `entry` covers gap `gap`: the same, or a `*`
/// for its tag.
fn covers(entry: &str, gap: &str) -> bool {
    if entry == gap {
        return true;
    }
    match (entry.strip_prefix('*'), gap.find(['@', '.'])) {
        (Some(rest), Some(at)) => &gap[at..] == rest,
        _ => false,
    }
}

#[test]
fn every_gap_from_the_current_core_is_listed() {
    let gaps = gaps();
    if let Ok(path) = std::env::var("SCHEMA_GAPS_OUT") {
        std::fs::write(path, gaps.join("\n")).unwrap();
    }
    let (listed, mut problems) = listed();
    for gap in &gaps {
        if !listed.iter().any(|l| covers(&l.entry, gap)) {
            problems.push(format!(
                "`{gap}`: the current core's schema has it and the cells core's export does not. Add it to the cells core, or list it in schema-gaps.txt with the issue tracking it"
            ));
        }
    }
    let stale: Vec<&Listed> = listed
        .iter()
        .filter(|l| !gaps.iter().any(|g| covers(&l.entry, g)))
        .collect();
    if std::env::var_os("SCHEMA_GAPS_PRUNE").is_some() {
        // Drop the lines that are no gap any more, and keep every other.
        let path = repo_root().join("schema-gaps.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let kept: String = text
            .lines()
            .enumerate()
            .filter(|(i, _)| !stale.iter().any(|l| l.line == i + 1))
            .map(|(_, line)| format!("{line}\n"))
            .collect();
        std::fs::write(path, kept).unwrap();
    } else {
        for l in &stale {
            problems.push(format!(
                "schema-gaps.txt:{}: `{}` is no gap any more: remove the line",
                l.line, l.entry
            ));
        }
        if !stale.is_empty() {
            problems.push(PRUNE_HINT.to_string());
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// How to drop every line that is no gap any more in one step.
const PRUNE_HINT: &str = "To remove every line that is no gap any more, run \
    `SCHEMA_GAPS_PRUNE=1 cargo test -p cells-core --features testing --test schema` \
    in packages/cells-core and commit schema-gaps.txt.";

#[test]
fn every_tag_an_author_writes_is_an_element() {
    let ours = schema();
    let exported: BTreeSet<&str> = ours["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["name"].as_str().unwrap())
        .collect();
    for &t in ComponentType::ALL {
        if t.def().flags.internal {
            continue;
        }
        for tag in t.def().tags {
            assert!(exported.contains(tag), "<{tag}> is not in the export");
        }
    }
}
