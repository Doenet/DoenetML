//! `<list type="vector">`: a static sequence of vectors, each entry a row
//! (CORE-REQUESTS row 70, #3445).

use crate::spec;

spec! {
    vector_list;

    case "pieces of text are the displacements, each a vector from the origin" {
        doenet r#"<graph><list type="vector" name="vl">(1,2) ⟨3,4⟩</list></graph>"#;
        expect {
            "vl.numVectors" = 2, "vl.vectors" = [1, 2, 3, 4],
            "vl[2].displacement" = (3, 4), "vl[2].head" = (3, 4), "vl[2].tail" = (0, 0),
        }
    }

    case "an authored vector is its own entry, with its tail" {
        doenet r#"<point name="P">(9,10)</point>
                  <graph><list type="vector" name="vl"><vector name="v" tail="(1,1)" head="(4,5)"/> $P</list></graph>"#;
        expect { "vl.vectors" = [3, 4, 9, 10], "vl[1].tail" = (1, 1), "vl[1].head" = (4, 5) }
    }

    case "an array is no coordinates: a blank entry, with doenet-i0053" {
        doenet r#"<list type="vector" name="vl">(1,2) [5,6]</list>"#;
        expect { "vl.numVectors" = 2, "vl.x1" = 1 }
        diagnostics["doenet-i0053"]
    }
}
