import React from "react";
import { EditableMathField } from "@doenet/ui-components/mathquill";
// The stylesheet as `mathInput.tsx` imports it: its `@font-face` names the
// Symbola fonts by urls relative to the file (`fonts/Symbola.woff2`, ...),
// which must resolve wherever the package puts it.
import "@doenet/ui-components/mathquill.css";

// MathQuill draws a math input's symbols in Symbola, the font its stylesheet
// ships. When the stylesheet moved to `@doenet/ui-components` (#3357), the
// risk was that its font urls stopped resolving: the field still works, but
// falls back to another font and draws some symbols as boxes. This mounts a
// field with the stylesheet, types into it, and checks that a Symbola font
// face loads and that the field uses it.

describe("MathQuill's font", () => {
    it("loads Symbola from the stylesheet's urls, and the field uses it", () => {
        cy.mount(<EditableMathField latex="" />);
        cy.get(".mq-editable-field").click();
        cy.get(".mq-editable-field textarea").type("x^2+\\alpha ", {
            force: true,
        });
        cy.get(".mq-root-block").should("contain.text", "α");

        cy.document().then(async (doc) => {
            // Ask for the face, then wait for every pending load.
            await doc.fonts.load("1em Symbola", "α");
            await doc.fonts.ready;
            const statuses = [...doc.fonts]
                .filter(
                    (face) => face.family.replace(/["']/g, "") === "Symbola",
                )
                .map((face) => face.status);
            expect(statuses, "Symbola font faces").to.include("loaded");
            expect(statuses, "Symbola font faces").not.to.include("error");
        });

        cy.get(".mq-root-block").then(($block) => {
            const family = getComputedStyle($block[0]).fontFamily;
            expect(family.replace(/["']/g, "")).to.match(/^Symbola\b/);
        });
    });
});
