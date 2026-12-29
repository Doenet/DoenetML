//! A piecewiseFunction made from another that writes its own `domain` has
//! the other's pieces, cut to its own domain (piecewiseFunction.domain,
//! REFERENCES-1.5, #5209).

use cells_core::testing::test_utils::load;

#[test]
fn an_extend_with_its_own_domain_has_the_pieces_cut_there() {
    let doc = load(
        r#"<graph><piecewiseFunction name="f" domain="(-5,5]"><function domain="(-infinity,0)">-3</function><function domain="[1,infinity)">x</function></piecewiseFunction>
           <piecewiseFunction name="g" extend="$f" domain="(-2,3)"/></graph>
           <p name="p">$$f(-4) $$f(5)|$$g(-1) $$g(2) $$g(4) $$g(-3)</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "-3 5|-3 2 NaN NaN"
    );
    let g = doc.resolve_path("g").unwrap();
    let cell = |prop: &str| doc.cells[doc.prop_cells(g, prop).unwrap()[0].index()];
    assert_eq!((cell("xmin"), cell("xmax")), (-2.0, 3.0));
    assert_eq!(cell("curve"), 1.0);
}
