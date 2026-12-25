//! What is given to a function in math or by `$$f(…)`: a select of several
//! gives its picks; a group of several, and an iteration of several, is a
//! blank with a warning (LISTS-1.7, LISTS-2.5, #4534).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

const F: &str = r#"<setup><function name="f" variables="x y">x+10y</function><function name="q">x^2</function><group name="g"><math>2</math><math>3</math></group><group name="o"><math>2</math></group><select name="s" numToSelect="2" withReplacement>4</select><list name="l">3 1</list><repeatForSequence name="r" length="2" valueName="v"><math name="m">$v+1</math></repeatForSequence><repeatForSequence name="r2" length="2"><math>1</math><math>2</math></repeatForSequence></setup>"#;

fn shows(body: &str, expected: &str, mixes: usize) {
    let src = format!(r#"{F}<p name="z">{body}</p>"#);
    for doc in [load(&src).unwrap(), load_unpruned(&src).unwrap()] {
        assert_eq!(text(&doc, "z"), expected, "{body}");
        let warned = doc.diagnostics().iter();
        assert_eq!(
            warned.filter(|d| d.code == "doenet-w0203").count(),
            mixes,
            "{body}"
        );
    }
}

#[test]
fn a_select_of_several_gives_its_picks() {
    shows(
        r#"$$f($s)|<evaluate function="$f" input="$s"/>"#,
        "44|44",
        0,
    );
    // Beside an operator it is a list where one value is read.
    shows("$$f(2$s, 3)", "2 ＿ + 10 * 3", 1);
}

#[test]
fn a_group_of_several_is_a_blank_with_a_warning() {
    shows("$$f($g)", "＿", 1);
    shows(
        "<math>sum($g)</math>|<math>mean(5, $g)</math>|<math simplify>max($g)</math>",
        "sum(＿)|mean(5, ＿)|max(＿)",
        3,
    );
    // Its content elsewhere, and a group of one its component.
    shows(
        "<math>$g+1</math>|<math>sum($g+1)</math>|<math>sum($o, 1)</math>|<math>sqrt($g)</math>|<math>f($g)</math>",
        "2 * 3 + 1|sum(2 * 3 + 1)|sum(2, 1)|sqrt(2 * 3)|f(2 * 3)",
        0,
    );
}

#[test]
fn an_iteration_of_several_is_a_blank_and_one_of_one_its_value() {
    shows(
        r#"$$q($r2[1])|<evaluate function="$q" input="$r2[1]"/>"#,
        "＿²|＿²",
        2,
    );
    shows(
        "$$q($r[2])|$$q($r[2].m)|<math>sum($r[1], 1)</math>",
        "9|9|sum(1 + 1, 1)",
        0,
    );
}
