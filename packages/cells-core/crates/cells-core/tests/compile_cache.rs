//! The compile cache (Doenet/DoenetML#3027): a second load of the same
//! bytes takes the first's compile, and gives the same document.

use cells_core::testing::test_utils::dast_binary;
use cells_core::{
    Document, LoadOptions, clear_compile_cache, compile_cache_len, set_compile_cache_capacity,
};

const SOURCE: &str = r#"<graph><point name="p">(1, 2)</point></graph>
<number name="n">$p.x + 1</number>
<repeatForSequence name="r" length="3" valueName="v"><math simplify>$v x + x</math></repeatForSequence>"#;

fn load(bytes: &[u8], options: LoadOptions) -> (Document, Vec<String>) {
    let (doc, timings) = Document::load_owned(bytes.to_vec(), options).unwrap();
    let spans = timings.spans.iter().map(|s| s.name.to_string()).collect();
    (doc, spans)
}

fn same(a: &Document, b: &Document) {
    assert_eq!(a.cells.len(), b.cells.len());
    for (i, (x, y)) in a.cells.iter().zip(&b.cells).enumerate() {
        assert!(
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan()),
            "cell {i}: {x} and {y}"
        );
    }
    assert_eq!(a.n_components(), b.n_components());
}

#[test]
fn a_second_load_takes_the_first_compile() {
    clear_compile_cache();
    let bytes = dast_binary(SOURCE);
    let (first, spans) = load(&bytes, LoadOptions::default());
    assert!(spans.iter().any(|s| s == "compile"));
    assert_eq!(compile_cache_len(), 1);
    let (second, spans) = load(&bytes, LoadOptions::default());
    assert!(spans.iter().any(|s| s == "compile cached"), "{spans:?}");
    assert!(
        !spans.iter().any(|s| s == "compile" || s == "deserialize"),
        "{spans:?}"
    );
    same(&first, &second);
    // Another seed is the same compile.
    let (_, spans) = load(
        &bytes,
        LoadOptions {
            seed: 7,
            ..LoadOptions::default()
        },
    );
    assert!(spans.iter().any(|s| s == "compile cached"));
    assert_eq!(compile_cache_len(), 1);
}

#[test]
fn options_that_shape_the_compile_and_other_sources_do_not_share_it() {
    clear_compile_cache();
    let bytes = dast_binary(SOURCE);
    load(&bytes, LoadOptions::default());
    let (_, spans) = load(
        &bytes,
        LoadOptions {
            prune: false,
            ..LoadOptions::default()
        },
    );
    assert!(spans.iter().any(|s| s == "compile"));
    let other = dast_binary(&SOURCE.replace("+ 1", "+ 2"));
    let (doc, spans) = load(&other, LoadOptions::default());
    assert!(spans.iter().any(|s| s == "compile"));
    let n = doc.resolve_path("n").unwrap();
    assert_eq!(
        doc.cells[doc.prop_cells(n, "value").unwrap()[0].index()],
        3.0
    );
    assert_eq!(compile_cache_len(), 3);
}

/// The host's settings are planned into the compile, so a load with
/// other ones compiles again: another `maxNumAttempts`, other words.
#[test]
fn host_settings_do_not_share_a_compile() {
    clear_compile_cache();
    let bytes = dast_binary(SOURCE);
    load(&bytes, LoadOptions::default());
    let (_, spans) = load(
        &bytes,
        LoadOptions {
            max_num_attempts: Some(2.0),
            ..LoadOptions::default()
        },
    );
    assert!(spans.iter().any(|s| s == "compile"), "{spans:?}");
    let (_, spans) = load(
        &bytes,
        LoadOptions {
            words: cells_core::Words::new([("x".to_string(), "y".to_string())]),
            ..LoadOptions::default()
        },
    );
    assert!(spans.iter().any(|s| s == "compile"), "{spans:?}");
    assert_eq!(compile_cache_len(), 3);
    // The same settings again share it.
    let (_, spans) = load(
        &bytes,
        LoadOptions {
            max_num_attempts: Some(2.0),
            ..LoadOptions::default()
        },
    );
    assert!(spans.iter().any(|s| s == "compile cached"), "{spans:?}");
}

#[test]
fn the_capacity_bounds_it_and_zero_turns_it_off() {
    clear_compile_cache();
    set_compile_cache_capacity(2);
    for k in 0..4 {
        load(
            &dast_binary(&SOURCE.replace("+ 1", &format!("+ {k}"))),
            LoadOptions::default(),
        );
    }
    assert_eq!(compile_cache_len(), 2);
    set_compile_cache_capacity(0);
    assert_eq!(compile_cache_len(), 0);
    let bytes = dast_binary(SOURCE);
    load(&bytes, LoadOptions::default());
    let (_, spans) = load(&bytes, LoadOptions::default());
    assert!(spans.iter().any(|s| s == "compile"));
    set_compile_cache_capacity(4);
}
