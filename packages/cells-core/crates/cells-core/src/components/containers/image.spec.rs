//! `<image>`: its size, width, alignment and rotation (`image.test.ts`),
//! and the texts of its settings (ADR 0078).

use crate::spec;

spec! {
    image;

    case "a width in pixels or percent is the nearest preset's" {
        doenet r#"<image name="i"><shortDescription>i</shortDescription></image>
                  <image name="tiny" size="tiny" decorative />
                  <image name="w500" width="500" decorative />
                  <image name="p30" width="30%" decorative />
                  <image name="big" width="10000" decorative />"#;
        expect {
            "i.width" = "425px", "tiny.width" = "70px", "w500.width" = "425px",
            "p30.width" = "255px", "big.width" = "850px", "tiny.decorative" = 1,
        }
    }

    case "an invalid setting is its default, with a warning" {
        doenet r#"<image name="i" size="huge" horizontalAlign="up" decorative />"#;
        expect { "i.width" = "425px" }
        diagnostics["cells-bad-keyword", "cells-bad-keyword"]
    }

    case "its rotation follows a value" {
        doenet r#"<mathInput name="r" prefill="1"><label>r</label></mathInput>
                  <image name="i" rotate="$r" decorative />"#;
        expect { "i.rotate" = 1 }
        request { "r.value" = 2 }
        expect { "i.rotate" = 2 }
    }

    // #4555: not written, its aspectRatio is a blank an input bound to it
    // sets and clears.
    case "its aspectRatio not written is a blank an input sets" {
        doenet r#"<image name="i" decorative /><image name="j" aspectRatio="2" decorative />
                  <mathInput name="mi" bindValueTo="$i.aspectRatio"><label>a</label></mathInput>"#;
        expect { "j.aspectRatio" = 2 }
        request { "mi.value" = 0.5 }
        expect { "i.aspectRatio" = 0.5 }
    }

    // ADR 0078: the texts of its settings, settled from its literal
    // attributes.
    case "its size is its preset or the nearest to its width" {
        doenet r#"<image name="i" decorative />
                  <image name="tiny" size="Tiny" decorative />
                  <image name="w600" width="600" decorative />
                  <image name="p90" width="90%" decorative />"#;
        expect {
            "i.size" = "medium", "tiny.size" = "tiny", "w600.size" = "large", "p90.size" = "full",
        }
    }

    case "an invalid size or width is medium" {
        doenet r#"<image name="invalid" size="invalid" decorative />
                  <image name="bad" width="bad" decorative />"#;
        expect { "invalid.size" = "medium", "bad.size" = "medium" }
        diagnostics["cells-bad-keyword", "cells-bad-size"]
    }

    case "a width that is no size warns, as an invalid size does" {
        doenet r#"<image name="bad" width="bad" decorative />
                  <image name="small" size="small" width="1.2.3" decorative />"#;
        expect { "bad.size" = "medium", "bad.width" = "425px", "small.size" = "small" }
        diagnostics["cells-bad-size", "cells-bad-size"]
    }

    case "alignment and display take their defaults when invalid" {
        doenet r#"<image name="i" decorative />
                  <image name="left" horizontalAlign="left" displayMode="inline" decorative />
                  <image name="invalid" horizontalAlign="up" displayMode="sideways" decorative />"#;
        expect {
            "i.horizontalAlign" = "center", "i.displayMode" = "block",
            "left.horizontalAlign" = "left", "left.displayMode" = "inline",
            "invalid.horizontalAlign" = "center", "invalid.displayMode" = "block",
        }
        diagnostics["cells-bad-keyword", "cells-bad-keyword"]
    }

    // Settings typed as choices (ADR 0089): a reference to text is read
    // as a literal is.
    case "its alignment may follow a text" {
        doenet r#"<textInput name="t" prefill="left"><label>t</label></textInput>
                  <image name="i" horizontalAlign="$t" decorative />"#;
        diagnostics["cells-setting-default"]
        expect { "i.horizontalAlign" = "left" }
        request { "t.value" = "right" }
        expect { "i.horizontalAlign" = "right" }
        request { "t.value" = "up" }
        expect { "i.horizontalAlign" = "center" }
    }

    // ATTRIBUTES-1.2, 1.3 (#3010): text beside a reference too. In a graph
    // it is as wide as is written, elsewhere as wide as the nearest preset.
    case "its size and width follow references" {
        doenet r#"<mathInput name="w" prefill="40"><label>w</label></mathInput>
                  <textInput name="t" prefill="small"><label>t</label></textInput>
                  <setup><componentSize name="c">30%</componentSize></setup>
                  <image name="i" width="$w%" decorative /><image name="s" size="$t" decorative />
                  <graph decorative><image name="g" width="$w%" decorative /><image name="u" width="$w" decorative />
                  <image name="h" size="$t" decorative /><image name="d" decorative /><image name="k" width="$c" decorative /></graph>"#;
        expect {
            "i.width" = "255px", "i.size" = "small", "s.width" = "255px",
            "g.width" = "40%", "u.width" = "40px", "h.width" = "30%", "d.width" = "50%", "k.width" = "30%",
        }
        diagnostics ["cells-setting-default", "cells-setting-default", "cells-setting-default", "cells-setting-default", "cells-setting-default"]
        request { "w.value" = 100, "t.value" = "full" }
        expect {
            "i.width" = "850px", "s.width" = "850px",
            "g.width" = "100%", "u.width" = "100px", "h.width" = "100%",
        }
        request { "t.value" = "wide" }
        expect { "s.width" = "425px", "h.width" = "50%" }
    }

    // Its source may be a reference, which it follows (CORE-REQUESTS 24).
    case "its source may follow a text" {
        doenet r#"<textInput name="ti" prefill="a.png"><label>t</label></textInput>
                  <image name="i" source="$ti" decorative />
                  <image name="j" source=" b.png " decorative />"#;
        expect { "i.source" = "a.png", "j.source" = "b.png" }
        request { "ti.value" = "c.png" }
        expect { "i.source" = "c.png" }
    }

    // Its licenses' names and URLs, side by side, as `Image.js` derives
    // them: of the codes, else of `licenseName` (#2866).
    case "its licenseNames and licenseUrls" {
        doenet r#"<image decorative name="a" source="x.png" licenseCodes="cc-by mit" licenseVersion="3.0" asFileName="f.png" mimeType="image/png"/>
                  <image decorative name="b" source="y.png" licenseName="Mine"/>
                  <text name="t">$a.licenseNames|$a.licenseUrls|$b.licenseNames|[$b.licenseUrls]|$a.asFileName</text>"#;
        expect { "t.value" = "Creative Commons Attribution, MIT License|https://creativecommons.org/licenses/by/3.0/, https://opensource.org/license/mit|Mine|[]|f.png" }
        diagnostics []
    }

    // A code that is no license's: an error at `licenseCodes`, read as
    // not written (#3002).
    case "a code that is no license is an error, and the image has none" {
        doenet r#"<image name="i" source="a.png" licenseCodes="CC-BY bogus"><shortDescription>d</shortDescription></image>
                  <text name="t">[$i.licenseNames]</text>"#;
        expect { "t.value" = "[]" }
        diagnostics ["cells-bad-keyword"]
    }
}
