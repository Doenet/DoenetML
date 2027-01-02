//! An index after what holds one component reads into that component
//! (LISTS-2.4, CHOICES-1.8), through groups, modules, selects of one
//! option and iterations in any order.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

const WRAPPERS: [(&str, &str); 4] = [
    ("<group NAME>", "</group>"),
    ("<module NAME>", "</module>"),
    (
        r#"<group NAME><setup><number>9</number></setup>"#,
        "</group>",
    ),
    ("<select NAME><option>", "</option></select>"),
];

/// Each of the wrappers in each, in each, around a list: the second entry
/// of the outermost is the list's.
#[test]
fn through_any_three_of_them() {
    for (a, a_end) in WRAPPERS {
        for (b, b_end) in WRAPPERS {
            for (c, c_end) in WRAPPERS {
                let open = [a, b, c].concat().replacen("NAME", r#"name="w""#, 1);
                let open = open.replace(" NAME", "");
                let src = format!(
                    r#"{open}<numberList>4 5 6</numberList>{c_end}{b_end}{a_end}<number name="n">$w[2]</number>"#
                );
                let doc = load(&src).unwrap();
                let errors: Vec<_> = (doc.diagnostics().iter())
                    .filter(|d| d.kind == DiagnosticKind::Error)
                    .collect();
                assert!(errors.is_empty(), "{src}: {errors:?}");
                assert_eq!(doc.value("n", "value"), Some(5.0), "{src}");
            }
        }
    }
}

/// So is what an iteration holds.
#[test]
fn through_an_iteration_in_them() {
    let src = r#"<group name="w"><select><option><repeat for="1 2"><numberList>4 5 6</numberList></repeat></option></select></group><number name="n">$w[1][2]</number>"#;
    let doc = load(src).unwrap();
    assert_eq!(doc.value("n", "value"), Some(5.0));
}
