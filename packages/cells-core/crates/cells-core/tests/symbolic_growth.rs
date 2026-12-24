//! The engine's growth over a long drag (ADR 0142). A math that reads a
//! dragged number, or a coordinate computed from one that is no number
//! (ADR 0139), is a new expression at each new value. The engine frees
//! those nothing holds once a tick ends, so a drag of any length keeps it
//! bounded. Under the stress build (`CELLS_RECLAIM_STRESS`) freed slots
//! are never reused, so these bounds are not checked there.

use cells_core::program::symbolic_handle;
use cells_core::sym::Handle;
use cells_core::testing::prop_value as value;
use cells_core::testing::request_prop as request;
use cells_core::testing::test_utils::load;

const STRESS: bool = option_env!("CELLS_RECLAIM_STRESS").is_some();

const SYMBOLIC: &str = r#"<number name="n">1</number>
<graph><vector name="v" tail="(a,1)">($n, 2)</vector></graph>"#;

fn head_x(doc: &cells_core::Document) -> String {
    let x = value(doc, "v.headX");
    let h = symbolic_handle(x).expect("the head is math");
    doc.math.engine.text(Handle::new(h))
}

/// The engine's length after `steps` values written to `path`, from the
/// length after the load.
fn growth(doc: &str, path: &str, steps: u32) -> (usize, usize, cells_core::Document) {
    let mut doc = load(doc).unwrap();
    let before = doc.math.engine.len();
    for k in 0..steps {
        request(&mut doc, path, 1.0 + f64::from(k) * 0.001);
    }
    (before, doc.math.engine.len(), doc)
}

#[test]
fn a_long_drag_over_the_same_values_does_not_grow_the_engine() {
    let mut doc = load(SYMBOLIC).unwrap();
    assert_eq!(head_x(&doc), "a + 1");
    let positions = [2.0, 3.0, 4.0, 5.0, 6.0];
    for &n in &positions {
        request(&mut doc, "n.value", n);
    }
    let after_one = doc.math.engine.len();
    for _ in 0..500 {
        for &n in &positions {
            request(&mut doc, "n.value", n);
        }
    }
    assert_eq!(head_x(&doc), "a + 6");
    if !STRESS {
        assert!(
            doc.math.engine.len() <= after_one + 4096,
            "2,500 steps over 5 values"
        );
    }
}

#[test]
fn a_drag_of_ten_thousand_values_keeps_the_engine_bounded() {
    let docs = [
        (SYMBOLIC, "n.value"),
        (
            r#"<graph><point name="P">(1,2)</point></graph><math name="m">$P.x + 1</math>"#,
            "P.x",
        ),
        (
            r#"<graph><point name="P">(1,2)</point></graph><math name="m">2x + $P.x</math>"#,
            "P.x",
        ),
        (
            r#"<graph><point name="P">(1,2)</point></graph><mathInput name="mi" bindValueTo="$P.x"/>"#,
            "P.x",
        ),
        (
            r#"<graph><point name="P">(1,2)</point><function name="f">$P.x x^2</function></graph>"#,
            "P.x",
        ),
    ];
    for (source, path) in docs {
        let (before, after, doc) = growth(source, path, 10_000);
        if !STRESS {
            // What the last reclaim kept and what was made since: at most
            // twice the live handles, and 4096, past the load's.
            assert!(
                after - before <= 3 * 4096,
                "{source}: grew by {}",
                after - before
            );
        }
        // What is held is still right: as a document that took the last
        // value at once shows it.
        let mut fresh = load(source).unwrap();
        request(&mut fresh, path, 1.0 + 9_999.0 * 0.001);
        let root = cells_core::CompIdx::new(0);
        assert_eq!(
            doc.rendered_text(root),
            fresh.rendered_text(root),
            "{source}"
        );
    }
}
