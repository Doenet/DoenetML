//! A copy of a parabola's coefficient (`$q.a`) is a number, though the
//! coefficient's cell is the constant its vertex has too (both NaN on a
//! parabola it can't make): the view tells the copy by the prop it reads,
//! not by the cell, so a pruned load shows what the unpruned does.

use cells_core::testing::test_utils::{load, load_unpruned};

#[test]
fn a_coefficient_sharing_the_vertexs_constant_is_a_number() {
    let src = r#"<graph><parabola name="q" through="(0,0) (1,1) (2,4) (3,0)"/><parabola name="r" vertex="(0,0)" through="(1,2) (5,5)"/></graph><p name="p">$q.a $q.b $q.c; $r.a $r.b $r.c</p>"#;
    let full = load_unpruned(src).unwrap();
    let pruned = load(src).unwrap();
    assert_eq!(cells_core::testing::views_agree(&full, &pruned), Ok(()));
}
