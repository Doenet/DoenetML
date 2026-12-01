use cells_core::testing::test_utils::load;
#[test]
fn probe() {
    for src in [
        r#"<math name="m" fixed>(6,3)</math><graph><point name="P">(3,4) + 2(1,-1)</point><point name="Q">2$m - 3$P</point></graph>"#,
        r#"<math name="m" fixed>(-3,2)</math><graph><point name="P">(2,1)</point><polygon vertices="2(2,-3)+(3,4) 3$P $P+2$m" name="pg" /></graph>"#,
    ] {
        match load(src) {
            Ok(doc) => {
                for d in doc.diagnostics() {
                    if !d.code.starts_with("doenet-a") {
                        eprintln!("DIAG {} {}", d.code, d.message);
                    }
                }
            }
            Err(e) => eprintln!("ERR {e}"),
        }
    }
}
