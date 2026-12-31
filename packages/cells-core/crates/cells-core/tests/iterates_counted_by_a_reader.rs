//! A `<functionIterates>` whose count a reader types, a repeat drawing a
//! point for each iterate (#3576): each iteration reads its iterate by a
//! written index, which reads that one iteration, not all of them, so a
//! count of 10,000 rebuilds in linear time.

mod common;

use cells_core::testing::test_utils::load;
use common::{text, type_into};

const DOC: &str = r#"<function name="f" variables="a b">(b, 1.001 a)</function>
<math name="x0">(1, 2)</math>
<mathInput name="n" prefill="4"/>
<functionIterates name="it" function="$f" initialValue="$x0" numIterates="$n"/>
<graph name="g"><repeat name="r" for="$it.iterates" valueName="t"><point>$t</point></repeat></graph>
<p name="p">$it.numItems $it.finalIterate</p>
<p name="q">$r[2] $r[3].t</p>"#;

#[test]
fn a_count_of_ten_thousand_typed_rebuilds_quickly() {
    let mut d = load(DOC).unwrap();
    assert_eq!(text(&d, "p"), "4 (1, 2)");
    assert_eq!(text(&d, "q"), "(1, 2) (2, 1)");
    for (typed, shown) in [
        ("10000", "10000 (148.04, 296.09)"),
        ("9999", "9999 (295.79, 148.04)"),
    ] {
        let started = std::time::Instant::now();
        type_into(&mut d, "n", typed);
        // Quadratic, it took about 2 s natively.
        if !cfg!(debug_assertions) {
            assert!(
                started.elapsed().as_millis() < 1000,
                "{typed}: {:?}",
                started.elapsed()
            );
        }
        assert_eq!(text(&d, "p"), shown);
    }
    type_into(&mut d, "n", "2");
    assert_eq!(text(&d, "q"), "(1, 2) ＿");
}

/// More than the 10,000 it makes: `finalIterate` is the last one made, not
/// a blank, at load and once a reader asks for them.
#[test]
fn the_final_iterate_past_the_most_made_is_the_last_made() {
    let mut d = load(
        r#"<function name="f">x+1</function><mathInput name="n" prefill="4"/>
<functionIterates name="a" function="$f" initialValue="0" numIterates="20000"/>
<functionIterates name="b" function="$f" initialValue="0" numIterates="$n"/>
<p name="p">$a.numItems $a.finalIterate</p><p name="q">$b.numItems $b.finalIterate</p>"#,
    )
    .unwrap();
    assert_eq!(text(&d, "p"), "10000 10000");
    assert_eq!(text(&d, "q"), "4 4");
    type_into(&mut d, "n", "20000");
    assert_eq!(text(&d, "q"), "10000 10000");
}
