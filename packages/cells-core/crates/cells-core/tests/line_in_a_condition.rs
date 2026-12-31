//! A bare reference to a line in a condition is its equation, as in a
//! math (REFERENCES-2.2, #4166): `$l = $m` compares the two lines, however
//! each is written, and the answer is no error box.

use cells_core::testing::test_utils::load;

#[test]
fn two_lines_compared_in_a_when_are_equal_where_their_equations_are() {
    for (through, credit) in [
        ("(0,0) (1,1)", 0.0),
        ("(5,6) (7,8)", 1.0),
        ("(0,1) (1,2)", 1.0),
    ] {
        let mut doc = load(&format!(
            r#"<graph><shortDescription>g</shortDescription><line name="l" through="(1,2) (3,4)"/><line name="m" through="{through}"/></graph>
            <answer name="a"><award><when>$l = $m</when></award></answer>"#
        ))
        .unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| d.kind != cells_core::DiagnosticKind::Error),
            "{through}: {:?}",
            doc.diagnostics()
        );
        let a = doc.resolve_path("a").unwrap();
        doc.submit(a);
        assert_eq!(doc.value("a", "creditAchieved"), Some(credit), "{through}");
    }
}
