//! What an author writes that does nothing has a warning at it
//! (DIAGNOSTICS-2.1, DIAGNOSTICS-2.8), and an index a list always has an
//! entry for has none (DIAGNOSTICS-2.9).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// Each diagnostic, but those of accessibility: its kind, its code and the
/// attribute it is at.
fn told(src: &str) -> Vec<(DiagnosticKind, &'static str, String)> {
    let doc = load(src).unwrap();
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.kind, d.code, d.attribute.clone().unwrap_or_default()))
        .collect()
}

#[test]
fn an_attribute_or_content_not_used_is_a_warning_at_it() {
    for (src, want) in [
        // #5483
        (
            r#"<angle radians="2">1</angle>"#,
            vec![("cells-not-used", "")],
        ),
        (r#"<angle radians="2"/><angle>1</angle>"#, vec![]),
        // #5651
        (
            r#"<graph renderer="prefigure"><graph renderer="doenet"><point>(1,2)</point></graph></graph>"#,
            vec![("cells-attribute-ignored", "renderer")],
        ),
        // #5843
        (
            r#"<graph><polygon rigid preserveSimilarity="false" vertices="(0,0) (2,0) (1,3)"/></graph>"#,
            vec![("cells-attribute-ignored", "preserveSimilarity")],
        ),
        (
            r#"<graph><polygon rigid preserveSimilarity allowDilation="false" vertices="(0,0) (2,0) (1,3)"/></graph>"#,
            vec![],
        ),
        // #5875
        (
            r#"<image decorative source="a.png" licenseCodes="MIT" licenseVersion="3.0"/>"#,
            vec![("cells-not-used", "licenseVersion")],
        ),
        (
            r#"<image decorative source="a.png" licenseCodes="MIT CC-BY" licenseVersion="3.0"/>"#,
            vec![],
        ),
        (
            r#"<image decorative source="a.png" licenseUrl="https://example.org"/>"#,
            vec![("cells-not-used", "licenseUrl")],
        ),
        // #5855
        (
            r#"<p><sort sortByProp="unordered"><math>4</math><number>3</number></sort></p>"#,
            vec![("doenet-w0198", "sortByProp")],
        ),
    ] {
        let want: Vec<_> = (want.into_iter())
            .map(|(code, at)| (DiagnosticKind::Warning, code, at.to_string()))
            .collect();
        assert_eq!(told(src), want, "{src}");
    }
}

#[test]
fn an_index_a_list_always_has_an_entry_for_has_no_info() {
    let info = vec![(DiagnosticKind::Info, "doenet-i0054", String::new())];
    for (index, want) in [
        (r#"<slider name="i" from="1" to="3" step="1"/>"#, vec![]),
        (
            r#"<slider name="i" from="0" to="3" step="1"/>"#,
            info.clone(),
        ),
        (
            r#"<slider name="i" from="1" to="3" step="0.5"/>"#,
            info.clone(),
        ),
        (
            r#"<number name="i">1</number><updateValue target="$i" newValue="3"/>"#,
            vec![],
        ),
        (
            r#"<number name="i">1</number><updateValue target="$i" newValue="$i+1"/>"#,
            info,
        ),
    ] {
        let src = format!(r#"<list name="l">10 20 30</list>{index}<p>$l[$i]</p>"#);
        assert_eq!(told(&src), want, "{src}");
    }
}

#[test]
fn an_index_into_a_list_a_copy_holds_loads() {
    let src = r#"<setup><module name="c"><moduleAttributes><integer name="k">1</integer></moduleAttributes><list name="ns" type="number">2 3</list><p><select name="s" numToSelect="$ns[$k]" type="number">0 1 2 3 4</select></p></module></setup><module name="c1" copy="$c"/><module copyWithState="$c1" k="2"/>"#;
    assert!(load(src).is_ok());
}

#[test]
fn a_repeat_shown_twice_has_its_error_once() {
    let src = r#"<list name="tl" type="text">a b</list><setup><boolean name="k">true</boolean></setup><repeat name="x" for="$k $tl" valueName="v"><math>$v</math></repeat><repeat extend="$x"/><p>$x</p>"#;
    assert_eq!(
        told(src),
        [(DiagnosticKind::Error, "doenet-e0081", "for".to_string())]
    );
}
