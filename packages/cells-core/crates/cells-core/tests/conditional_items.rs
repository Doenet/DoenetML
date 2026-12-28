//! What a conditional among the items of a list, or of a tag that reads its
//! children as one, shows are its items there (#4273, LISTS-2.4, LISTS-2.5,
//! CHOICES-1.8): one value, a list's entries, or none.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

const BEFORE: &str =
    r#"<setup><list name="nl" type="number">8 9</list><number name="a">7</number></setup>"#;

fn doc(body: &str) -> Document {
    load(&format!(
        r#"<mathInput name="n" prefill="1"/>{BEFORE}<p name="p">{body}</p>"#
    ))
    .unwrap()
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// `body` with no error, as it shows for each `n` of 1, 2 and 1 again.
fn follows(body: &str, first: &str, second: &str) {
    let mut doc = doc(body);
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors, [""; 0], "{body}");
    assert_eq!(shown(&doc), first, "{body}");
    common::type_into(&mut doc, "n", "2");
    assert_eq!(shown(&doc), second, "{body}");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc), first, "{body}");
}

fn cases(one: &str, other: Option<&str>) -> String {
    let other = other.map_or(String::new(), |o| format!("<else>{o}</else>"));
    format!(
        r#"<conditionalContent><case condition="$n=1">{one}</case>{other}</conditionalContent>"#
    )
}

/// A list of `what` and 5, its sum, its largest and its count.
fn read(what: &str, first: [&str; 4], second: [&str; 4]) {
    for (k, (open, close)) in [
        ("<list type=\"number\">", "</list>"),
        ("<sum>", "</sum>"),
        ("<max>", "</max>"),
        ("<count>", "</count>"),
    ]
    .into_iter()
    .enumerate()
    {
        for five in ["<number>5</number>", " 5"] {
            follows(&format!("{open}{what}{five}{close}"), first[k], second[k]);
        }
    }
}

#[test]
fn one_value_in_each_case_is_one_item() {
    for one in ["<number>1</number>", "<math>1</math>"] {
        read(
            &cases(one, Some(&one.replace('1', "20"))),
            ["1, 5", "6", "5", "2"],
            ["20, 5", "25", "20", "2"],
        );
    }
    read(
        &cases("$a", Some("<number>1</number>")),
        ["7, 5", "12", "7", "2"],
        ["1, 5", "6", "5", "2"],
    );
    follows(
        &format!("<list type=\"text\">p {} d</list>", cases("c", Some("e"))),
        "p, c, d",
        "p, e, d",
    );
}

#[test]
fn one_that_shows_nothing_is_no_item() {
    for one in ["<number>7</number>", "$a"] {
        read(
            &cases(one, None),
            ["7, 5", "12", "7", "2"],
            ["5", "5", "5", "1"],
        );
    }
    follows(
        &format!("<list name=\"l\">{}</list>|$l.numItems", cases("$a", None)),
        "7|1",
        "|0",
    );
}

#[test]
fn a_list_in_a_case_is_its_entries() {
    for one in [
        "$nl",
        "<list type=\"number\">8 9</list>",
        "<list extend=\"$nl\"/>",
    ] {
        read(
            &cases(one, None),
            ["8, 9, 5", "22", "9", "3"],
            ["5", "5", "5", "1"],
        );
        for other in ["<number>2</number>", "<list type=\"number\">2</list>"] {
            read(
                &cases(one, Some(other)),
                ["8, 9, 5", "22", "9", "3"],
                ["2, 5", "7", "5", "2"],
            );
        }
    }
    follows(
        &format!(
            "<list name=\"l\">{}</list>|$l.numItems|$l[2]",
            cases("<list type=\"number\">2</list>", Some("$nl"))
        ),
        "2|1|＿",
        "8, 9|2|9",
    );
}

#[test]
fn lists_of_other_lengths_join_where_they_stand() {
    let a = cases("$nl", Some("<number>2</number>"));
    let b = cases("<number>3</number>", None);
    follows(
        &format!("<list type=\"number\">0 {a} 4 {b} 6</list>"),
        "0, 8, 9, 4, 3, 6",
        "0, 2, 4, 6",
    );
}

#[test]
fn a_case_of_several_is_an_error_at_the_conditional() {
    for (list, several, want) in [
        ("number", "2 3", "1, ＿, 4"),
        ("text", "<text>a</text><text>b</text>", "1, ＿, 4"),
    ] {
        let what = cases(several, None);
        let doc = doc(&format!("<list type=\"{list}\">1 {what} 4</list>"));
        assert_eq!(shown(&doc), want);
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, ["cells-list-of-lists"]);
    }
}

#[test]
fn an_empty_group_is_no_item() {
    read("<group/>", ["5", "5", "5", "1"], ["5", "5", "5", "1"]);
    follows("<list type=\"math\"><group/></list>", "", "");
}

/// Named, and shown elsewhere too: each reader has what it shows.
#[test]
fn a_named_conditional_is_its_items_where_it_is_named() {
    for (case, joined, sum, count, alone) in [
        ("$nl", "8, 9, 5", "22", "3", "8, 9"),
        ("<list extend=\"$nl\"/>", "8, 9, 5", "22", "3", "8, 9"),
        ("$a", "7, 5", "12", "2", "7"),
        ("<number>3</number>", "3, 5", "8", "2", "3"),
    ] {
        let cc = |body: &str| {
            format!(
                r#"<setup><conditionalContent name="cc"><case condition="$n=1">{case}</case></conditionalContent></setup>{body}"#
            )
        };
        follows(
            &cc("<list>$cc 5</list>|<sum>$cc 5</sum>|<count>$cc 5</count>|<list>$cc</list>|$cc"),
            &format!("{joined}|{sum}|{count}|{alone}|{alone}"),
            "5|5|1||",
        );
    }
}

/// A copy of a list in a case is as long as its referent, in a document
/// that shows the referent nowhere (`Stamp::size_choice_lists`).
#[test]
fn a_copy_of_a_list_in_a_case_is_read_whole() {
    let cc = |name: &str, of: &str| {
        format!(
            r#"<conditionalContent name="{name}"><case condition="$n=1"><list name="x" extend="{of}"/></case></conditionalContent>"#
        )
    };
    follows(
        &format!(
            r#"<list type="number">{} 5</list>|<sum>$cc 1</sum>"#,
            cc("cc", "$nl")
        ),
        "8, 9, 5|18",
        "5|1",
    );
}

#[test]
fn a_count_of_a_conditional_counts_what_it_shows() {
    let point = "<point>(1,2)</point>";
    follows(
        &format!("<count>{} {point}</count>", cases(point, None)),
        "2",
        "1",
    );
    // Several in a case are refused, not counted as one.
    let doc = doc(&format!("<count>{} 5</count>", cases("3 4", None)));
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(codes, ["cells-unsupported"]);
}
