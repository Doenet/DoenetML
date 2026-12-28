//! A value shown keeps its source's number display settings: of a point or a
//! vector given by a reference (#4419), through a property held by a tag
//! (#4450), and a math input's own 10 digits (INHERITANCE-1.8, PROPERTIES-1.1,
//! VALUES-2.1). What each shows is the current core's.

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::text;

fn shows(src: &str, want: &str) {
    for doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "p"), want, "{src}");
        assert_eq!(reference::check(&doc), None);
    }
}

#[test]
fn a_setting_given_by_a_value_is_the_points() {
    shows(
        r#"<number name="k">4</number><setup><point name="P" displayDigits="$k">(1.23456,2.34567)</point><point name="D" displayDecimals="$k">(1.23456,2.34567)</point><vector name="v" displayDigits="$k">(1.23456,2.34567)</vector><point name="Q" extend="$P"/><point name="R" extend="$P" displayDigits="5"/></setup><p name="p">$P | $P.x | $D | $v | $v.x | $Q | $R.x | $P.x.value</p>"#,
        "(1.235, 2.346) | 1.235 | (1.2346, 2.3457) | (1.235, 2.346) | 1.235 | (1.235, 2.346) | 1.2346 | 1.235",
    );
    // Of each iteration, by its own.
    shows(
        r#"<p name="p"><repeat for="2 5" valueName="n"><setup><point name="P" displayDigits="$n">(1.23456,2.34567)</point></setup>$P.x </repeat></p>"#,
        "1.2, 1.2346",
    );
}

/// It follows the value, drawn or not.
#[test]
fn a_points_digits_follow_the_value_that_gives_them() {
    let mut doc = load(
        r#"<slider name="k" from="1" to="5" initialValue="4"/><setup><point name="P" displayDigits="$k">(1.23456,2.34567)</point></setup><p name="p">$P <math>$P.x</math></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(1.235, 2.346) 1.235");
    let k = doc.resolve_path("k").unwrap();
    let cell = doc.prop_cells(k, "value").unwrap()[0];
    doc.request(&[cells_core::Request { cell, value: 2.0 }]);
    assert_eq!(text(&doc, "p"), "(1.2, 2.3) 1.2");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_tag_holding_a_property_shows_it_as_its_owner_says() {
    shows(
        r#"<setup><number name="n" displayDigits="5">1.23456789</number><math name="m" displayDigits="5">1.23456789 x</math><group name="g"><number name="k" displayDigits="5">1.23456789</number></group></setup><p name="p"><math>$n.value</math>|<number>$n.value</number>|<text>$n.value</text>|<math>$m.value</math>|<text>$m.value</text>|<math>$g.k</math>|<number>$g.k</number>|<math displayDigits="2">$n.value</math>|<math>$n.value+1</math></p>"#,
        "1.2346|1.2346|1.2346|1.2346 x|1.2346 x|1.2346|1.2346|1.2|1.23 + 1",
    );
    shows(
        r#"<setup><line name="l" displayDigits="5" through="(0,1.23456789) (1.123456789,2)"/><circle name="c" displayDecimals="4" radius="1.23456789"/><polygon name="q" displayDigits="5" vertices="(1.23456789,2) (3,4) (5,1)"/></setup><p name="p"><math>$l.slope</math>|<number>$c.radius</number>|<math>$q.vertices[1]</math>|<number>$q.vertices[1].x</number>|<number>$q.area</number></p>"#,
        "0.68132|1.2346|(1.2346, 2)|1.2346|4.6481",
    );
    // A count is shown whole, and a setting read as a property as it is.
    shows(
        r#"<setup><list name="l" displayDigits="1">1 2 3 4 5 6 7 8 9 10 11 12</list><number name="n" displayDigits="1">3</number></setup><p name="p"><number>$l.numItems</number>|<number>$n.displayDigits</number></p>"#,
        "12|1",
    );
}

/// An input's own 10 digits, and no small number as zero, are what its value
/// brings; a function holding one takes only what the input writes.
#[test]
fn a_math_inputs_own_digits_travel_but_not_into_a_function() {
    shows(
        r#"<setup><mathInput name="i" prefill="1.23456789"/><mathInput name="s" prefill="0.00000000000000001"/><mathInput name="x" prefill="1.23456789x"/><function name="f">$x</function></setup><p name="p"><math>$i</math>|<number>$i</number>|<math>$i.value</math>|<text>$i.value</text>|<math>$s</math>|<math>$x</math>|<math>$f</math>|$$f(1)</p>"#,
        "1.23456789|1.23456789|1.23456789|1.23456789|1 * 10⁻¹⁷|1.23456789 x|1.23 x|1.23",
    );
}
