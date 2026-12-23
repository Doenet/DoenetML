use cells_core::testing::test_utils::load;
#[test]
fn probe() {
    for src in [
      r#"<point name="P">(1,2)</point><list name="l">1 2</list><p>$P.xs[x] $l[x]</p>"#,
    ] {
      match load(src) { Ok(d) => println!("OK {:?}", d.diagnostics().iter().filter(|x| !x.code.starts_with("doenet-a")).map(|x| format!("{} {}", x.code, x.message)).collect::<Vec<_>>()), Err(e) => println!("ERR {e:?}") }
    }
}
