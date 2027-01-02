//! An answer whose content is a list, whatever tag makes it, adds an input
//! that takes a list (ANSWERS-1.8, #3668): written in it, in an award, in a
//! group, or named.
mod common;
use cells_core::testing::test_utils::load;
use cells_core::{Child, CompIdx, Document, Request};

fn input(doc: &Document, answer: &str) -> CompIdx {
    let a = doc.resolve_path(answer).unwrap();
    doc.children(a)
        .find_map(|k| match k {
            Child::Component(k) => Some(k),
            _ => None,
        })
        .unwrap()
}

/// Type `typed` in answer `a`'s one input and submit it: its credit.
fn credit(src: &str, typed: &str) -> Option<f64> {
    let mut doc = load(src).unwrap();
    let mi = input(&doc, "a");
    let value = doc.parse_math_for(mi, typed).unwrap();
    let cell = doc.prop_cells(mi, "expr").unwrap()[0];
    doc.request(&[Request { cell, value }]);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    doc.value("a", "creditAchieved")
}

const LISTS: [(&str, &str, &str); 16] = [
    ("<sort", ">3 1 2</sort>", "1,2,3"),
    ("<shuffle", ">2 2</shuffle>", "2,2"),
    ("<cumulativeSum", ">1 2 3</cumulativeSum>", "1,3,6"),
    ("<cumulativeProduct", ">1 2 3</cumulativeProduct>", "1,2,6"),
    ("<cumulativeMax", ">1 3 2</cumulativeMax>", "1,3,3"),
    ("<cumulativeMin", ">3 1 2</cumulativeMin>", "3,1,1"),
    ("<differences", ">1 3 6</differences>", "2,3"),
    ("<sortIndices", ">3 1 2</sortIndices>", "2,3,1"),
    ("<tally", ">1 2 2</tally>", "1,2"),
    (
        "<binCounts",
        r#" bins="0 1 2">0.5 1.5 1.6</binCounts>"#,
        "1,2",
    ),
    ("<indexOf", r#" target="5 2">2 4 5</indexOf>"#, "3,1"),
    ("<indexOf", r#" target="$two">2 4 5</indexOf>"#, "3,1"),
    ("<repeat", r#" for="1 2" valueName="v">$v</repeat>"#, "1,2"),
    (
        "<repeat",
        r#" for="1 2" valueName="v"><math>$v x</math></repeat>"#,
        "x,2x",
    ),
    (
        "<repeatForSequence",
        r#" length="$n" indexName="i">$i</repeatForSequence>"#,
        "1,2",
    ),
    (
        "<functionIterates",
        r#" function="$f" initialValue="1" numIterates="2"/>"#,
        "2,3",
    ),
];

#[test]
fn whatever_makes_the_list() {
    let given = r#"<setup><function name="f">x+1</function><list name="two">5 2</list><number name="n">2</number></setup>"#;
    for (tag, rest, typed) in LISTS {
        let list = format!("{tag}{rest}");
        let named = format!("{tag} name=\"q\"{rest}");
        for src in [
            format!(r#"{given}<answer name="a">{list}</answer>"#),
            format!(r#"{given}<answer name="a"><award>{list}</award></answer>"#),
            format!(r#"{given}<answer name="a"><group>{list}</group></answer>"#),
            format!(r#"{given}<setup>{named}</setup><answer name="a">$q</answer>"#),
        ] {
            assert_eq!(credit(&src, typed), Some(1.0), "{src}");
        }
    }
}

/// One that gives one value takes one.
#[test]
fn one_value_is_no_list() {
    for content in [
        r#"<indexOf target="5">2 4 5</indexOf>"#,
        r#"<selectPrimeNumbers from="3" to="3"/>"#,
    ] {
        let src = format!(r#"<answer name="a">{content}</answer>"#);
        assert_eq!(credit(&src, "3"), Some(1.0), "{src}");
        let doc = load(&src).unwrap();
        assert!(!doc.takes_list(input(&doc, "a")), "{src}");
    }
}

/// Content in a group is compared with, not drawn, as out of one.
#[test]
fn a_group_of_a_value_is_the_value() {
    for content in ["<math>x</math>", "x", "$m", "<group><math>x</math></group>"] {
        for (open, close) in [("", ""), ("<award>", "</award>")] {
            let src = format!(
                r#"<setup><math name="m">x</math></setup><answer name="a">{open}<group>{content}</group>{close}</answer>"#
            );
            assert_eq!(credit(&src, "x"), Some(1.0), "{src}");
            let doc = load(&src).unwrap();
            let a = doc.resolve_path("a").unwrap();
            let drawn = doc.children(a).filter(|k| match k {
                Child::Component(k) => doc.component_type(*k).tag() != "award",
                _ => true,
            });
            assert_eq!(drawn.count(), 1, "{src}");
        }
    }
}
