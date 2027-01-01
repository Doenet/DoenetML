//! An info at a retired `<textList>`, which the parser makes a `<list>`,
//! names it as the author wrote it (DIAGNOSTICS-2.3, #4653).

use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, HostSource, LoadOptions};
use std::sync::Arc;

fn told(source: &'static str) -> String {
    let src = r#"<p><list type="text"><text>x,y</text> z</list></p>"#;
    let options = LoadOptions {
        written: Some(HostSource(Arc::new(move |_| Some(source.into())))),
        ..LoadOptions::default()
    };
    let (doc, _) = Document::load(dast_json(src).as_bytes(), options).unwrap();
    let found = doc.diagnostics().iter().find(|d| d.code == "doenet-i0065");
    found.unwrap().message.clone()
}

#[test]
fn a_comma_s_info_names_the_tag_written() {
    assert!(told("<textList><text>x,y</text> z</textList>").contains("this `<textList>`"));
    assert!(told(r#"<list type="text"><text>x,y</text> z</list>"#).contains("this `<list>`"));
}
