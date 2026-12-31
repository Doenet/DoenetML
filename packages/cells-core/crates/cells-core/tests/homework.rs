//! The tags a homework page uses beyond answers themselves: a
//! `<selectFromSequence>` across seeds. Its hints, feedback, answers and
//! points are their specs.

mod common;

use common::v;

#[test]
fn select_from_sequence_picks_one_number_per_seed() {
    let src = r#"<selectFromSequence name="a" from="2" to="5"/><math name="m">$a x + $a^2</math><number name="n">$a</number>"#;
    let mut seen = std::collections::HashSet::new();
    for seed in 0..40u64 {
        let doc = cells_core::testing::test_utils::load_with_seed(src, seed).unwrap();
        let a = v(&doc, "a", "value");
        assert!([2.0, 3.0, 4.0, 5.0].contains(&a), "seed {seed} picked {a}");
        assert_eq!(v(&doc, "n", "value"), a);
        seen.insert(a as i64);
    }
    assert!(seen.len() >= 3, "40 seeds picked only {seen:?}");
    // The same seed picks the same number.
    let a = cells_core::testing::test_utils::load_with_seed(src, 7).unwrap();
    let b = cells_core::testing::test_utils::load_with_seed(src, 7).unwrap();
    assert_eq!(v(&a, "a", "value"), v(&b, "a", "value"));
}
