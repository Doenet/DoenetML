//! An index a value gives, past the entries a math or an item of a list is
//! written with, is a warning where the load fixes that value; a literal one
//! into an item a reader types is an info (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9,
//! #5214).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn told(src: &str) -> Vec<(DiagnosticKind, &'static str)> {
    let mut told: Vec<_> = (load(src).unwrap().diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.kind, d.code))
        .collect();
    told.dedup();
    told
}

const WARNED: (DiagnosticKind, &str) = (DiagnosticKind::Warning, "cells-no-entry");

#[test]
fn past_what_is_written_it_is_a_warning() {
    for read in ["$l[1][$n]", "$v[1][$n]", "$v[$n]", "$w[$n]"] {
        for (n, expected) in [(3, vec![WARNED]), (2, vec![])] {
            let src = format!(
                r#"<setup><number name="n">{n}</number><math name="w">(1,2)</math><math name="v">((1,2),(3,4))</math><list name="l" type="math">(1,2) 2</list></setup><p>{read}</p>"#
            );
            assert_eq!(told(&src), expected, "{read} at {n}");
        }
    }
}

#[test]
fn a_target_has_it_and_a_math_something_changes_has_none() {
    let of = |rest: &str| {
        told(&format!(
            r#"<setup><number name="n">3</number><math name="w">(1,2)</math><list name="l" type="math">(1,2) 2</list></setup>{rest}"#
        ))
    };
    assert_eq!(
        of(r#"<updateValue target="$l[1][$n]" newValue="7"/>"#),
        [WARNED]
    );
    assert_eq!(
        of(r#"<updateValue target="$w" newValue="(1,2,3)"/><p>$w[$n]</p>"#),
        []
    );
}

#[test]
fn an_entry_of_an_item_a_reader_types_is_an_info() {
    let info = (DiagnosticKind::Info, "doenet-i0054");
    for (list, k, expected) in [
        ("$m 2", 1, vec![info]),
        ("3 $m", 2, vec![info]),
        ("$q $m", 2, vec![info]),
    ] {
        let src = format!(
            r#"<math name="q">7</math><mathInput name="m"/><list name="k" type="math">{list}</list><p>$k[{k}][5]</p>"#
        );
        assert_eq!(told(&src), expected, "{list}");
    }
}
