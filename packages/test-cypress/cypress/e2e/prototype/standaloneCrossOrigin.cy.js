/**
 * The prototype viewer's standalone bundle on another origin than the page, as
 * from a CDN (`public/prototype-cross-origin-page.html`). The editor's language
 * server and its viewer both load the cells core from beside the bundle, and
 * nothing asks the page's own origin, which has a `/doenetml-worker/` here, for
 * a worker or its WebAssembly.
 */
describe(
    "Prototype standalone bundle from another origin Tests",
    { tags: ["@group1"] },
    function () {
        it("draws a document and completes a reference in its editor", () => {
            /** The URL of every worker file requested. */
            const requested = [];
            cy.intercept(/\/doenetml-worker\//, (req) => {
                requested.push(req.url);
                req.continue();
            });
            // Says why, if the server isn't reached by the other name
            // (`preview.host` in `vite.config.ts`).
            cy.request(
                "http://127.0.0.1:4173/prototype-standalone/doenet-standalone.js",
            );
            cy.clearIndexedDB();
            cy.visit("/prototype-cross-origin-page.html");
            cy.window().should(
                "have.property",
                "renderDoenetEditorToContainer",
            );
            cy.window().then((win) => {
                win.renderDoenetEditorToContainer(
                    win.document.getElementById("editor"),
                    `<section name="s1"><p name="innerP">hello</p></section>\n`,
                );
            });
            cy.get("#editor .doenet-viewer").should("contain.text", "hello");

            // The members of a reference come from the core.
            cy.get("#editor .cm-content").click();
            cy.get("#editor .cm-activeLine").type("{ctrl+end}$s1.");
            cy.get("#editor .cm-activeLine").should("contain.text", "$s1.");
            cy.get("#editor .cm-activeLine").type("{ctrl} ");
            cy.get(".cm-tooltip-autocomplete").should("contain.text", "innerP");

            cy.location("origin").then((origin) => {
                expect(
                    requested.filter((url) =>
                        url.endsWith("/cells_wasm_bg.wasm"),
                    ),
                ).not.to.be.empty;
                expect(
                    requested.filter(
                        (url) =>
                            new URL(url).origin === origin ||
                            !/\/cells(-worker\.js|_wasm_bg\.wasm)$/.test(url),
                    ),
                ).to.deep.eq([]);
            });
        });
    },
);
