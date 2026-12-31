/**
 * `@doenet/standalone` on a host page, which loads the bundle by its URL and
 * draws real docs examples (`docs-nextra/content/reference/sum.mdx`) with
 * `renderDoenetViewerToContainer` and `renderDoenetEditorToContainer`; the
 * host's own elements keep the browser's styles. The editor is in a chunk
 * loaded when one is drawn, and its handle's calls reach it.
 */

/** The DoenetML of each `doenet-*` example in an MDX page. */
function examplesOf(mdx) {
    return [...mdx.matchAll(/```doenet-[a-z-]*\n([\s\S]*?)```/g)].map((m) =>
        m[1].trim(),
    );
}

/** The chunk with the editor, by its name in `dist/chunks/`. */
const EDITOR_CHUNK = /\/doenet-editor-[^/]*\.js$/;

describe("Standalone bundle Tests", { tags: ["@group1"] }, function () {
    let examples;
    before(() => {
        cy.readFile("../docs-nextra/content/reference/sum.mdx").then((mdx) => {
            examples = examplesOf(mdx);
        });
    });

    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/standalone-page.html");
    });

    it("draws the docs' examples in a host page without restyling it", () => {
        cy.window().then((win) => {
            expect(examples[0]).to.contain("<sum>0 2.5 1 4.1 3</sum>");
            expect(examples[1]).to.contain("$numList");
            win.renderDoenetViewerToContainer(
                win.document.getElementById("viewer"),
                examples[0],
            );
        });
        cy.get("#viewer .doenet-viewer").should("contain.text", "10.6");

        // The text is in Open Sans, which the bundle brings: a face the
        // page uses is fetched from beside the stylesheet (#5910).
        cy.document().then(async (doc) => {
            const faces = await doc.fonts.load('16px "Open Sans"');
            expect(faces.map((face) => face.status)).to.eql(["loaded"]);
        });

        // The host page's own elements keep the browser's styles.
        cy.get("#host-heading").should(($h) => {
            expect(getComputedStyle($h[0]).fontSize).to.eq("32px");
        });
        cy.get("#host-paragraph").should(($p) => {
            expect(getComputedStyle($p[0]).marginTop).to.eq("16px");
        });

        // A repeat call draws in place.
        cy.window().then((win) => {
            win.renderDoenetViewerToContainer(
                win.document.getElementById("viewer"),
                examples[1],
            );
        });
        cy.get("#viewer .doenet-viewer").should("contain.text", "Sum = 28.4");
        cy.get("#viewer .doenet-viewer").should("have.length", 1);

        // A page that only shows documents loads no editor.
        cy.window().then((win) => {
            const loaded = win.performance
                .getEntriesByType("resource")
                .map((e) => e.name);
            expect(loaded.filter((url) => EDITOR_CHUNK.test(url))).to.deep.eq(
                [],
            );
        });
    });

    it("sizes math to its text's font, though the font arrives after MathJax", () => {
        // Held until MathJax has loaded, and then a little longer, but
        // for less than math waits for its font (`text-font.ts`).
        let mathJaxLoaded = () => {};
        const held = new Promise((resolve) => {
            mathJaxLoaded = () => setTimeout(resolve, 400);
        });
        cy.intercept("**/fonts/files/open-sans-*.woff2", async (req) => {
            await held;
            req.continue();
        }).as("font");

        const source = `<section><title>About <m>t^2</m></title>
<p>text <m>x^2</m> <alert>bold <m>b^2</m></alert></p></section>`;
        const draw = (id) =>
            cy.window().then((win) => {
                const container = win.document.createElement("div");
                container.id = id;
                win.document.body.append(container);
                win.renderDoenetViewerToContainer(container, source, id);
            });
        const mathSizes = (id) =>
            cy
                .get(`#${id} mjx-container`)
                .should("have.length", 3)
                .then(($math) =>
                    [...$math].map((m) => getComputedStyle(m).fontSize),
                );

        draw("early");
        cy.window()
            .should((win) => {
                expect(win.MathJax?.typesetPromise).to.be.a("function");
            })
            .then(() => mathJaxLoaded());
        cy.wait("@font");
        mathSizes("early").then((early) => {
            cy.document().then((doc) => doc.fonts.ready);
            // Drawn again with the fonts there: the sizes that are right.
            draw("late");
            mathSizes("late").then((late) => {
                expect(early).to.eql(late);
            });
        });
    });

    it("draws a docs example in the editor, with its viewer beside it", () => {
        cy.window().then((win) => {
            win.renderDoenetEditorToContainer(
                win.document.getElementById("editor"),
                examples[1],
            );
        });
        cy.get("#editor .doenet-viewer").should("contain.text", "Sum = 28.4");
        cy.get("#editor .cm-content").should("contain.text", "numList");
        cy.get("#editor .diagnostics-response-tabs-container").should("exist");
        // The chunk that the test of a page without an editor looks for.
        cy.window().then((win) => {
            expect(
                win.performance
                    .getEntriesByType("resource")
                    .filter((e) => EDITOR_CHUNK.test(e.name)),
            ).not.to.be.empty;
        });
    });

    // The stylesheet holds the editor's rules, for every button among them,
    // after the viewer's.
    it("draws the responses button in the editor as in the viewer", () => {
        cy.window().then((win) => {
            for (const [render, id] of [
                ["renderDoenetViewerToContainer", "viewer"],
                ["renderDoenetEditorToContainer", "editor"],
            ]) {
                win[render](
                    win.document.getElementById(id),
                    "<answer>7</answer>",
                    { showAnswerResponseButton: true, darkMode: "light" },
                );
            }
        });
        for (const id of ["viewer", "editor"]) {
            cy.get(`#${id} .answer-response-button`)
                .should("have.css", "background-color", "rgb(227, 227, 227)")
                .and("have.css", "color", "rgb(0, 0, 0)")
                .and("have.css", "padding", "0px");
        }
    });

    it("hands back the editor's handle, whose calls wait for the editor", () => {
        cy.window().then((win) => {
            const container = win.document.getElementById("editor");
            const handle = win.renderDoenetEditorToContainer(
                container,
                examples[1],
            );
            // Before the editor's chunk has loaded.
            handle.openDiagnosticsTab("accessibility");
            // A repeat call draws in place, with the same handle.
            expect(
                win.renderDoenetEditorToContainer(container, examples[1]),
            ).to.eq(handle);
            cy.wrap(handle).as("handle");
        });
        cy.get("#editor .diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get('#editor [id="accessibility"][role="tab"]').should(
            "have.attr",
            "aria-selected",
            "true",
        );
        cy.get("@handle").then((handle) => handle.closeDiagnosticsPanel());
        cy.get("#editor .diagnostics-response-tabs-container").should(
            "not.have.class",
            "is-open",
        );
        cy.get("#editor .doenet-viewer").should("have.length", 1);
    });

    it("styles the keyboard tray, drawn outside the container", () => {
        cy.window().then((win) => {
            win.renderDoenetViewerToContainer(
                win.document.getElementById("viewer"),
                `<mathInput name="mi" />`,
            );
        });
        cy.get("#viewer .doenet-viewer .mq-editable-field").should("exist");
        // The tray is drawn into a root of its own in the page's body,
        // which the bundle's stylesheet reaches as it reaches the
        // container: closed, it is fixed to the bottom of the window
        // and slid below it, not in the page's flow under the document.
        cy.get("body > #virtual-keyboard-tray").should(($tray) => {
            const style = getComputedStyle($tray[0]);
            expect(style.position).to.eq("fixed");
            // at the window's left edge, though the host's body has a
            // margin
            expect($tray[0].getBoundingClientRect().left).to.eq(0);
            expect($tray[0].getBoundingClientRect().top).to.be.at.least(
                $tray[0].ownerDocument.defaultView.innerHeight - 60,
            );
        });
    });
});
