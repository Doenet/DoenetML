//! A flag a container hands down (`fixed`, `fixLocation`, `disabled`)
//! follows a write to the container's own, until something changes the
//! element's (INHERITANCE-1.5, #4819).

use cells_core::testing::test_utils::{load, load_unpruned};

/// The flag `name` of each of `of` after each write of `writes` (a target
/// and what it gets), pruned or not.
fn after(source: &str, name: &str, writes: &[(&str, bool)], of: &[&str]) -> Vec<bool> {
    let acts: String = (writes.iter().enumerate())
        .map(|(i, (target, value))| {
            format!("<updateValue name=\"u{i}\" target=\"${target}.{name}\" newValue=\"{value}\"/>")
        })
        .collect();
    let shown: String = (of.iter().enumerate())
        .map(|(i, c)| format!("<boolean name=\"of{i}\">${c}.{name}</boolean>"))
        .collect();
    let source = format!("{source}{acts}{shown}");
    let [pruned, whole] = [load(&source), load_unpruned(&source)].map(|doc| {
        let mut doc = doc.unwrap();
        for i in 0..writes.len() {
            let act = doc.resolve_path(&format!("u{i}")).unwrap();
            doc.act(act, "updateValue", &[]);
        }
        (0..of.len())
            .map(|i| doc.value(&format!("of{i}"), "value") == Some(1.0))
            .collect::<Vec<_>>()
    });
    assert_eq!(pruned, whole, "{source}");
    pruned
}

/// A holder with one element that writes no flag and one that does.
fn held(name: &str, written: &str) -> String {
    format!(
        "<section name=\"g\"{written}><mathInput name=\"c\"/>\
         <mathInput name=\"d\" {name}=\"true\"/></section>"
    )
}

const FLAGS: [&str; 3] = ["fixed", "fixLocation", "disabled"];

#[test]
fn what_is_inside_follows_a_write_to_the_containers() {
    for name in FLAGS {
        let source = held(name, &format!(" {name}"));
        assert_eq!(
            after(&source, name, &[("g", false)], &["g", "c", "d"]),
            [false, false, true],
            "{name}"
        );
        let source = held(name, "");
        assert_eq!(
            after(&source, name, &[("g", true)], &["g", "c", "d"]),
            [true, true, true],
            "{name}"
        );
    }
}

#[test]
fn a_change_to_an_elements_own_stays_its_own() {
    for name in FLAGS {
        let source = held(name, &format!(" {name}"));
        let writes = [("c", false), ("g", false), ("g", true)];
        assert_eq!(
            after(&source, name, &writes, &["g", "c"]),
            [true, false],
            "{name}"
        );
    }
    // The container's reference isn't written.
    let source = "<boolean name=\"n\">true</boolean>\
                  <graph name=\"g\" fixed=\"$n\"><point name=\"c\"/></graph>";
    assert_eq!(
        after(source, "fixed", &[("c", false)], &["g", "c"]),
        [true, false]
    );
}

#[test]
fn an_extend_and_its_source_share_a_written_flag() {
    for name in FLAGS {
        let source = format!(
            "<section name=\"g\" {name}><mathInput name=\"c\"/></section>\
             <section name=\"h\" extend=\"$g\"/>"
        );
        for target in ["g", "h"] {
            assert_eq!(
                after(&source, name, &[(target, false)], &["g", "c", "h", "h.c"]),
                [false; 4],
                "{name} of {target}"
            );
        }
    }
}
