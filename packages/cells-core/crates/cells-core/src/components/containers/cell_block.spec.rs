//! `<cellBlock>`: a block of a spreadsheet's rows, placed at `rowNum`
//! and `colNum` (presentation); its rows' values compute as anywhere else.

use crate::spec;

spec! {
    cell_block;

    case "a value in a cell block's cell follows its source" {
        doenet r#"<numberInput name="k" value="2"><label>k</label></numberInput>
                  <spreadsheet>
                    <cellBlock rowNum="2" colNum="B">
                      <row><cell><number name="a">$k</number></cell><cell><number name="b">3$k</number></cell></row>
                    </cellBlock>
                  </spreadsheet>"#;
        expect { "a.value" = 2, "b.value" = 6 }
        request { "k.value" = 4 }
        expect { "a.value" = 4, "b.value" = 12 }
    }
}
