/**
 * The prototype's single-file build (`doenetml-inline-worker.js`), whose
 * cells worker and WASM come inlined in its script, for a host that cannot
 * serve `/doenetml-worker/` (the VS Code extension's preview). The page
 * (`prototype-inline-worker.html`) draws what the test posts; the document
 * must load and run without a request for any worker file.
 */
describe(
    "Prototype single-file build Tests",
    { tags: ["@group1"] },
    function () {
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.intercept("**/doenetml-worker/**").as("workerFile");
            cy.visit("/prototype-inline-worker.html");
            cy.get("#waiting").should("exist");
        });

        it("runs a document on its inlined cells worker", () => {
            cy.window().then((win) => {
                win.postMessage(
                    {
                        doenetML: `
<p>Sum: <sum name="s">2 3 5</sum></p>
<textInput name="ti" />
<p>You typed: <text name="echo">$ti</text></p>`,
                    },
                    "*",
                );
            });
            cy.get(".doenet-document").should("contain.text", "Sum: 10");

            // The document runs: an edit goes through the core and back.
            cy.get(".doenet-document input.text-input").type("hello{enter}");
            cy.get(".doenet-document").should(
                "contain.text",
                "You typed: hello",
            );

            // The cells worker was a blob, not a file of the server's.
            cy.window().then((win) => {
                expect(win.doenetGlobalConfig.doenetCellsWorkerUrl).to.match(
                    /^blob:/,
                );
                // Nothing starts the JavaScript core's worker.
                expect(win.doenetGlobalConfig.doenetWorkerUrl).to.eq(undefined);
            });
            cy.get("@workerFile.all").should("have.length", 0);
        });
    },
);
