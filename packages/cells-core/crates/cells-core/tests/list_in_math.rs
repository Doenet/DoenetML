//! A list where a math reads one value is a blank with a warning; in
//! brackets, as an entry, it is its items (LISTS-1.7, LISTS-2.9). A
//! sequence and a `<list>` written in the math are lists too.

mod common;

use cells_core::testing::test_utils::{load, load_unpruned};

/// What `p` shows, and the codes of the document's diagnostics, in order.
fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let text = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    (text, codes)
}

#[test]
fn a_sequence_that_is_a_math_s_content_or_written_in_it_is_a_blank_with_a_warning() {
    let (text, codes) = shown(
        r#"<setup><sequence name="s" to="4"/></setup><p name="p"><math>$s</math>|<math>2<sequence to="4"/></math>|<math><sequence length="1"/> + 1</math></p>"#,
    );
    assert_eq!(text, "＿|2 ＿|＿ + 1");
    assert_eq!(codes, ["doenet-w0203"; 3]);
}

#[test]
fn a_list_tag_written_in_a_math_is_a_blank_outside_brackets_and_its_items_in_them() {
    let (text, codes) = shown(
        r#"<p name="p"><math><list>1 2</list></math>|<math>( <list>1 2</list> )</math>|<math>{<list>a b c</list>, d, <list>e f</list>}</math></p>"#,
    );
    assert_eq!(text, "＿|(1, 2)|{a, b, c, d, e, f}");
    assert_eq!(codes, ["doenet-w0203"]);
}

#[test]
fn a_list_beside_an_operator_in_brackets_is_a_blank_with_a_warning() {
    let (text, codes) = shown(
        r#"<setup><list name="l0"/><list name="l2">3 4</list></setup><p name="p"><math>($l0 + 1)</math>|<math>($l2 + 1)</math>|<math>($l2) + 1</math>|<math>{$l2, 7}</math></p>"#,
    );
    assert_eq!(text, "＿ + 1|＿ + 1|(3, 4) + 1|{3, 4, 7}");
    assert_eq!(codes, ["doenet-w0203"; 2]);
}

#[test]
fn an_empty_list_among_an_interval_s_endpoints_is_a_blank_with_an_info() {
    let (text, codes) = shown(
        r#"<setup><list name="l"/></setup><p name="p"><math>($l, 7]</math>|<math>[7, $l)</math></p>"#,
    );
    assert_eq!(text, "(＿, 7]|[7, ＿)");
    assert_eq!(codes, ["doenet-i0064"; 2]);
}

#[test]
fn an_empty_sequence_in_brackets_gives_an_info() {
    let (_, codes) = shown(
        r#"<setup><sequence name="s" length="0"/></setup><p name="p"><math>($s)</math>|<math>(<sequence length="0"/>)</math></p>"#,
    );
    assert_eq!(codes, ["doenet-i0064"; 2]);
}

#[test]
fn an_operator_on_one_value_reads_a_list_beside_its_values_as_a_blank_with_a_warning() {
    let (_, codes) = shown(r#"<list name="e">-1 2</list><p name="p"><abs>8 $e 0</abs></p>"#);
    assert_eq!(codes, ["doenet-w0203"]);
}

/// An index into a list holding a sequence names one of its entries, not
/// the sequence: no warning, and the cycle is found.
#[test]
fn an_index_into_a_list_holding_a_sequence_is_no_list() {
    let (text, codes) =
        shown(r#"<list name="a">1 <sequence length="$a[1]"/></list><p name="p">end</p>"#);
    assert_eq!(text, "end");
    assert_eq!(codes, ["doenet-e0005"]);
}

/// A collect named whole is the list of what it gathers: outside brackets
/// in a math a blank with a warning, in brackets its items (LISTS-1.2).
#[test]
fn a_collect_in_a_math_is_a_blank_outside_brackets_and_its_items_in_them() {
    let (text, codes) = shown(
        r#"<group name="g"><math>1</math><math>2</math></group><collect name="cm" componentType="math" from="$g"/><p name="p"><math>$cm + 1</math>|<math>($cm)</math>|<math>$cm[2] + 1</math></p>"#,
    );
    assert_eq!(text, "＿ + 1|(1, 2)|2 + 1");
    assert_eq!(codes, ["doenet-w0203"]);
}

/// A repeat, or a select of several, outside brackets in a math or a number
/// is a list there: a blank, with a warning at the reference (LISTS-1.7,
/// #3015). In brackets it is its items, and a function takes them.
#[test]
fn a_repeat_or_a_select_of_several_outside_brackets_is_a_blank() {
    for list in [
        r#"<repeat name="l" for="1 2" valueName="v"><number>$v</number></repeat>"#,
        r#"<select name="l" numToSelect="2"><option><math>1</math></option><option><math>1</math></option></select>"#,
    ] {
        for (math, shown) in [
            ("<math>$l</math>", "＿"),
            ("<math>$l + 1</math>", "＿ + 1"),
            ("<math>2$l</math>", "2 ＿"),
            ("<number>$l</number>", "＿"),
            ("<number>$l + 1</number>", "＿"),
            ("<integer>2$l</integer>", "＿"),
        ] {
            let (text, codes) = self::shown(&format!(r#"{list}<p name="p">{math}</p>"#));
            assert_eq!(text, shown, "{list} {math}");
            assert_eq!(codes, ["doenet-w0203"], "{list} {math}");
        }
        let (text, codes) = self::shown(&format!(
            r#"{list}<p name="p"><math>($l)</math> <math simplify>max($l)</math></p>"#
        ));
        assert!(codes.is_empty(), "{list} {codes:?}");
        assert!(text.starts_with("(1, "), "{list} {text}");
    }
}

/// A select of one pick is its component in a number, and one whose count
/// is a reference is a list, whatever it counts.
#[test]
fn a_select_of_one_is_its_value_in_a_number_and_one_of_an_unknown_count_a_list() {
    let (text, codes) = shown(
        r#"<select name="s"><option><number>4</number></option></select><p name="p"><number>$s</number> <number>$s + 1</number></p>"#,
    );
    assert_eq!(text, "4 5");
    assert!(codes.is_empty(), "{codes:?}");
    let (text, codes) = shown(
        r#"<number name="k">2</number><select name="s" numToSelect="$k"><option><number>4</number></option><option><number>4</number></option></select><p name="p"><number>$s</number> <number>$s + 1</number></p>"#,
    );
    assert_eq!(text, "＿ ＿");
    assert_eq!(codes, ["doenet-i0023", "doenet-w0203", "doenet-w0203"]);
}

/// What `p` shows of `body`, beside a sequence `l` of `$n` items, `s` of
/// one, `z` of none, an empty list `e` and a list `k` of two, and the codes
/// of its diagnostics.
fn live(body: &str) -> (String, Vec<String>) {
    shown(&format!(
        r#"<setup><number name="n">2</number><number name="o">1</number><number name="i">0</number>
             <sequence name="l" length="$n"/><sequence name="s" length="$o"/><sequence name="z" length="$i"/>
             <list name="e" type="math"/><list name="k" type="math">1 2</list></setup>
           <p name="p">{body}</p>"#
    ))
}

#[test]
fn a_live_list_beside_an_empty_one_is_all_the_brackets_hold() {
    let (text, codes) = live(
        r#"<math>($l, $e)</math>|<math>[$e, $l]</math>|<math>(($l, $e), 3)</math>|<math>f($l, $e)</math>|<math>($s, $e)</math>|<math>($z, $e)</math>"#,
    );
    assert_eq!(text, "(1, 2)|[1, 2]|((1, 2), 3)|f(1, 2)|1|＿");
    assert_eq!(codes, [""; 0]);
}

#[test]
fn a_live_list_is_an_interval_s_endpoint_when_it_has_one_item() {
    let (text, _) = live(r#"<math>[$s, 7)</math>|<math>[$l, 7)</math>|<math>($z, 7]</math>"#);
    assert_eq!(text, "[1, 7)|＿|(＿, 7]");
}

#[test]
fn a_live_list_among_a_point_s_coordinates_is_its_items_there() {
    let (text, codes) = live(
        r#"<point name="P">($l, 7)</point>|$P.numDimensions|<point>($s, 7)</point>|<point>($z, 7)</point>|<point>($l, $e)</point>|<math name="m">($l, 7)</math>|<point>$m</point>|<point>⟨$l, 7⟩</point>"#,
    );
    assert_eq!(
        text,
        "(1, 2, 7)|3|(1, 7)|7|(1, 2)|(1, 2, 7)|(1, 2, 7)|(1, 2, 7)"
    );
    assert_eq!(codes, [""; 0]);
}

/// Where as many coordinates or one number is read, a list whose count
/// follows a value is refused, never read as a number.
#[test]
fn a_live_list_where_its_count_is_fixed_is_refused() {
    for (body, code) in [
        (
            r#"<vector tail="(1, 1)">($l, 7)</vector>"#,
            "cells-unsupported",
        ),
        (
            r#"<math name="m">($l, 7)</math><vector tail="(1, 1)">$m</vector>"#,
            "cells-unsupported",
        ),
        (r#"<vector head="($l, 7)"/>"#, "cells-unsupported"),
        (r#"<vector head="($l)"/>"#, "cells-unsupported"),
        (r#"<point coords="($l, 7)"/>"#, "cells-unsupported"),
        (r#"<point coords="($l)"/>"#, "cells-unsupported"),
    ] {
        let (_, codes) = live(body);
        assert_eq!(codes, [code], "{body}");
    }
}

#[test]
fn a_list_in_the_brackets_of_a_math_list_s_item_is_its_items_there() {
    let (text, codes) =
        live(r#"<list type="math">($l) ($l,7)</list>|<list type="math">($k) ($k,7) {$k}</list>"#);
    assert_eq!(text, "(1, 2), (1, 2, 7)|(1, 2), (1, 2, 7), {1, 2}");
    assert_eq!(codes, [""; 0]);
}

/// A vector whose content has a list whose length follows a value has as
/// many coordinates as that gives, its tail the origin; so has one of a
/// math of such, and of a math input (#4315).
#[test]
fn a_vector_has_as_many_coordinates_as_a_live_list_gives() {
    let read = |n: u32, vector: &str| {
        let doc = load(&format!(
            r#"<number name="t">{n}</number><sequence name="l" length="$t"/><math name="m">($l, 7)</math>
            {vector}<p name="p">$v.head; $v.tail; $v.numDimensions</p>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                // A position read from an input is an info at load
                // (DIAGNOSTICS-2.9).
                .all(|d| d.kind == cells_core::DiagnosticKind::Accessibility
                    || d.code == "cells-position-from-input"),
            "{vector}"
        );
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    for vector in [
        r#"<vector name="v">($l, 7)</vector>"#,
        r#"<vector name="v">$m</vector>"#,
    ] {
        assert_eq!(read(0, vector), "7; 0; 1", "{vector}");
        assert_eq!(read(1, vector), "(1, 7); (0, 0); 2", "{vector}");
        assert_eq!(read(2, vector), "(1, 2, 7); (0, 0, 0); 3", "{vector}");
    }
    for (value, shown) in [
        ("7", "7; 0; 1"),
        ("(3,4)", "(3, 4); (0, 0); 2"),
        ("(1,2,3)", "(1, 2, 3); (0, 0, 0); 3"),
    ] {
        let input =
            format!(r#"<mathInput name="mi" prefill="{value}"/><vector name="v">$mi</vector>"#);
        assert_eq!(read(0, &input), shown, "{value}");
    }
}

/// Coordinates more than a point has whatever a live list among them
/// gives are an error, not blanks; and a live list beside a fixed one is
/// no request reaching its source twice (#4315).
#[test]
fn coordinates_past_a_points_most_are_refused_beside_a_live_list() {
    let codes = |body: &str| -> Vec<String> {
        let doc = load(&format!(
            r#"<number name="t">2</number><sequence name="l" length="$t"/><list name="k" type="math">1 2</list><list name="o" type="math">1</list>{body}"#
        ))
        .unwrap();
        doc.diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect()
    };
    for tag in ["point", "vector"] {
        // Five at least, past a point's four (#4315).
        for coords in ["(1, 2, 3, 4, 5, $l)", "($k, 3, 4, 5, $l)"] {
            let body = format!("<{tag}>{coords}</{tag}>");
            assert_eq!(codes(&body), ["cells-unsupported"], "{body}");
        }
        assert!(codes(&format!("<{tag}>($o, $l)</{tag}>")).is_empty());
        // One whose count a reader enters may give too many: an info.
        let entered = format!(
            r#"<mathInput name="n" prefill="2"><label>n</label></mathInput><sequence name="s" length="$n"/><{tag}>($s, 7)</{tag}>"#
        );
        assert_eq!(
            codes(&entered),
            ["cells-parameter-may-empty", "cells-unsupported"],
            "{tag}"
        );
    }
}

/// A number reads a list in brackets, or in a function's parentheses, as
/// its items there, fixed or live, and one outside them, whatever its
/// count, as the blank with a warning (LISTS-1.7, LISTS-2.9, #4315).
#[test]
fn a_number_reads_a_list_in_brackets_as_its_items() {
    let read = |body: &str| -> (String, Vec<String>) {
        let doc = load(&format!(
            r#"<number name="t">2</number><number name="z">0</number><list name="e"/><list name="one">5</list>
            <list name="k">1 2</list><list name="n" type="number">1 2</list>
            <sequence name="l" length="$t"/><sequence name="none" length="$z"/><p name="p">{body}</p>"#
        ))
        .unwrap();
        (
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            doc.diagnostics()
                .iter()
                .map(|d| d.code.to_string())
                .collect(),
        )
    };
    for (content, shown) in [
        ("($e, 7)", "7"),
        ("($none, 7)", "7"),
        ("($one)", "5"),
        ("3($e, 7)", "21"),
        ("($k, 7)", "NaN"),
        ("max($k)", "2"),
        ("max($n)", "2"),
        ("max($l)", "2"),
        ("max($l, 9)", "9"),
        ("sum($k)", "3"),
        ("sum($l) + 1", "4"),
        ("sum(3, 4)", "7"),
        ("max(3)", "3"),
    ] {
        let body = format!("<number>{content}</number>");
        assert_eq!(read(&body), (shown.into(), vec![]), "{body}");
    }
    for content in ["$one", "$k", "$l", "$e", "2$n + 1"] {
        let body = format!("<number>{content}</number>");
        let warned = vec!["doenet-w0203".to_string()];
        assert_eq!(read(&body), ("\u{ff3f}".into(), warned), "{body}");
    }
}

/// A list input in brackets is its items there, whatever it holds
/// (LISTS-2.9): it was one entry, a tuple of them, and its brackets were
/// lost.
#[test]
fn a_list_input_in_brackets_is_its_items_there() {
    for (value, shown) in [
        ("3, 4", "(3, 4, 7)|{3, 4}|[3, 4]|(3, 4)|4"),
        ("(3, 4)", "((3, 4), 7)|{(3, 4)}|(3, 4)|(3, 4)"),
        ("", "7|{}|\u{ff3f}|\u{ff3f}|\u{ff3f}"),
    ] {
        let doc = load(&format!(
            r#"<mathInput name="mi" list="true" prefill="{value}"/><p name="p"><math>($mi, 7)</math>|<math>{{$mi}}</math>|<math>[$mi]</math>|<math>($mi)</math>|<number>max($mi)</number></p>"#
        ))
        .unwrap();
        let text = doc.rendered_text(doc.resolve_path("p").unwrap());
        assert!(text.starts_with(shown), "{value}: {text}");
    }
}

/// Only a list that makes nothing is empty in brackets: not a sampler, a
/// selection or a list its attribute makes, though each holds nothing.
#[test]
fn a_list_made_with_no_content_is_not_empty() {
    let infos = |tag: &str, within: &str| {
        load(&format!(
            r#"<mathInput name="n" prefill="1"><label>n</label></mathInput><p><{within}>(<{tag}/>, <{tag}/>)</{within}></p>"#
        ))
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-i0064")
        .count()
    };
    for within in ["math", "point"] {
        for tag in [
            r#"sampleRandomNumbers from="-8" to="8""#,
            r#"sampleRandomNumbers numSamples="$n""#,
            "samplePrimeNumbers",
            "selectRandomNumbers",
            "selectPrimeNumbers",
            r#"selectFromSequence length="5""#,
            r#"sequence length="1""#,
            r#"indexOf target="3""#,
        ] {
            assert_eq!(infos(tag, within), 0, "{tag} in {within}");
        }
    }
    for tag in [
        r#"indexOf target="3 4""#,
        r#"tally categories="1 2""#,
        r#"binCounts bins="0 1 2""#,
    ] {
        assert_eq!(infos(tag, "math"), 0, "{tag}");
    }
    for tag in [
        "list",
        "tally",
        "cumulativeSum",
        r#"sequence length="0""#,
        r#"sampleRandomNumbers numSamples="0""#,
        r#"selectFromSequence numToSelect="0""#,
        r#"selectPrimeNumbers numToSelect="0""#,
    ] {
        assert_eq!(infos(tag, "math"), 2, "{tag}");
    }
}

/// A matrix input is built as a repeat over its rows, but its value is one
/// matrix: read in a math, a number, a boolean, a matrix or an answer with
/// no warning, and it follows what is typed.
#[test]
fn a_matrix_input_is_one_value() {
    let mut doc = load_unpruned(
        r#"<matrixInput name="m" numRows="1" numColumns="1"/>
        <p name="p"><math>$m</math>|<math>$m+1</math>|<math>2$m</math>|<math>$m.value</math></p>
        <p name="q"><math>$m+$m</math>|<boolean>$m=$m</boolean>|<number>$m+1</number></p>
        <answer name="a"><award><when>$m=$m</when></award></answer>
        <matrix name="A"><row>1 2</row><row>3 4</row></matrix><p name="r"><math>$A</math>|<math>$A+1</math></p>"#,
    )
    .unwrap();
    let codes: Vec<String> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert!(!codes.contains(&"doenet-w0203".into()), "{codes:?}");
    common::type_into(&mut doc, "m[1][1][1]", "x");
    let shown = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(shown("p"), "[[x]]|[[x]] + 1|2 [[x]]|[[x]]");
    assert_eq!(shown("q"), "[[x]] + [[x]]|true|NaN");
    assert_eq!(shown("r"), "[[1, 2], [3, 4]]|[[1, 2], [3, 4]] + 1");
}

/// A number whose text is math no cell holds, a relation or logic, is no
/// number, and no error, as in the current core. A logarithm of a base with
/// a symbol in it is none either (one of a number is: `log_2($n)`).
#[test]
fn a_number_of_a_relation_is_no_number() {
    for text in [
        "$n > 1",
        "($n > 1)",
        "not ($n = 1)",
        "$n = 2",
        "log_x($n)",
        "d$n/dx",
        "f($n, 3)",
    ] {
        let doc = load(&format!(
            r#"<number name="n">2</number><p name="p"><number>{text}</number></p>"#
        ))
        .unwrap();
        assert_eq!(
            doc.rendered_text(doc.resolve_path("p").unwrap()),
            "NaN",
            "{text}"
        );
        assert!(doc.diagnostics().is_empty(), "{text}");
    }
}

/// The iterates of a `<functionIterates>`, held as one math, are a list
/// too: named as a property or by the component (LISTS-1.7, #3311).
#[test]
fn iterates_in_a_math_or_a_number_are_a_blank_with_an_error() {
    for (content, want, errors) in [
        ("<math>$fi.iterates</math>", "＿", 1),
        ("<math>$fi</math>", "＿", 1),
        ("<number>$fi.iterates</number>", "＿", 1),
        ("<math>($fi.iterates)</math>", "(2, 4)", 0),
        ("<math>(1,$fi)</math>", "(1, 2, 4)", 0),
        ("<math>(1,$fi.iterates,x)</math>", "(1, 2, 4, x)", 0),
        ("<math>{$fi.iterates}</math>", "{2, 4}", 0),
        ("<math>$fi.iterates[2]</math>", "4", 0),
        ("<text>$fi.iterates</text>", "2, 4", 0),
        ("$fi.iterates", "2, 4", 0),
    ] {
        let doc = load(&format!(
            r#"<setup><function name="f">2x</function><functionIterates name="fi" function="$f" initialValue="1" numIterates="2"/></setup><p name="p">{content}</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), want, "{content}");
        let found: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(found, vec!["doenet-w0203"; errors], "{content}");
    }
}
