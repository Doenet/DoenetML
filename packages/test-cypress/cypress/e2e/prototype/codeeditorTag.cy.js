/**
 * `tagSpecific/codeeditor.cy.js`, ported to the prototype viewer on the cells core
 * (#2934). Elements are found by author name (#3352). What the original read
 * from the editor's state variables is shown by the page (`$editor.value`), and
 * what it read from the results viewer's core is checked on what the viewer
 * draws (`#editor::p1`).
 *
 * Not ported: the two cases skipped in the original, and "keeps every key when
 * core replies before the renderer update", which holds back DoenetViewer's
 * Comlink messages; the cells worker doesn't use them.
 */
import { cesc } from "@doenet/utils";
import { knownFailure } from "./prototype";

describe("Prototype Code Editor Tag Tests", { tags: ["@group3"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("code editor with no arguments", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor name="editor" />

    <p name="p1">$editor.immediateValue</p>
    <p name="p2">$editor.value</p>
    `,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", "");
        cy.get("#p2").should("have.text", "");

        cy.log("type text in editor");
        cy.get("#editor" + " .cm-activeLine").invoke("text", "Hello!");

        cy.get("#p1").should("have.text", "Hello!");
        cy.get("#p2").should("have.text", "");

        cy.log("wait for debounce to update value");
        cy.wait(1500);
        cy.get("#p1").should("have.text", "Hello!");
        cy.get("#p2").should("have.text", "Hello!");

        cy.log("type more in editor");
        cy.get("#editor" + " .cm-activeLine").type("{enter}");
        cy.get("#editor" + " .cm-activeLine").invoke("text", "More here.");

        cy.get("#p1").should("have.text", "Hello!\nMore here.");
        cy.get("#p2").should("have.text", "Hello!");

        cy.log("blur to update value");
        cy.get("#editor" + " .cm-content").blur();

        cy.get("#p1").should("have.text", "Hello!\nMore here.");
        cy.get("#p2").should("have.text", "Hello!\nMore here.");
    });

    it("code editor with show results", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor showResults name="editor" />

    <p name="p1">$editor.immediateValue</p>
    <p name="p2">$editor.value</p>
    `,
                },
                "*",
            );
        });

        cy.get(cesc(`#editor::_id_0`)).should("exist");

        cy.get("#p1").should("have.text", "");
        cy.get("#p2").should("have.text", "");

        // the results show an empty document

        cy.get(cesc("#editor::p1")).should("not.exist");

        cy.log("type text in editor");
        cy.get("#editor" + " .cm-content").focus();
        cy.get("#editor" + " .cm-activeLine").invoke(
            "text",
            '<p name="p1">Hello!</p>',
        );

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get("#p2").should("have.text", "");
        cy.get(cesc(`#editor::_id_0`)).should("exist");
        cy.get(cesc(`#editor::p1`)).should("not.exist");

        // the results show an empty document

        cy.get(cesc("#editor::p1")).should("not.exist");

        cy.log("blur updates value but not content");
        cy.get("#editor" + " .cm-content").blur();

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc(`#editor::_id_0`)).should("exist");
        cy.get(cesc(`#editor::p1`)).should("not.exist");

        // the results show an empty document

        cy.get(cesc("#editor::p1")).should("not.exist");

        cy.log("click to update content");
        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get(cesc(`#editor::p1`)).should("have.text", "Hello!");
        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');

        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

        cy.log("type more content");

        cy.get("#editor" + " .cm-activeLine").type("{ctrl+end}{enter}");
        cy.get("#editor" + " .cm-activeLine").invoke(
            "text",
            '<p name="p2"><math simplify>1+1</math></p>',
        );

        cy.get("#p1").should(
            "have.text",
            '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
        );
        cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');

        cy.get(cesc(`#editor::p1`)).should("have.text", "Hello!");
        cy.get(cesc(`#editor::p2`)).should("not.exist");

        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

        cy.get(cesc("#editor::p2")).should("not.exist");

        cy.log("Wait for value to be updated");
        cy.get("#p2").should(
            "have.text",
            '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
        );
        cy.get("#p1").should(
            "have.text",
            '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
        );

        cy.get(cesc(`#editor::p1`)).should("have.text", "Hello!");
        cy.get(cesc(`#editor::p2`)).should("not.exist");

        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

        cy.get(cesc("#editor::p2")).should("not.exist");

        cy.log("click to update content");
        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get(cesc(`#editor::p2`)).should("contain.text", "2");

        cy.get("#p1").should(
            "have.text",
            '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
        );
        cy.get("#p2").should(
            "have.text",
            '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
        );

        cy.get(cesc(`#editor::p1`)).should("have.text", "Hello!");
        cy.get(cesc(`#editor::p2`)).should("have.text", "2");

        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");
    });

    // TODO: if we can find a way to communicate with the rendered DoenetML again,
    // we should revive these next two tests
    it("include blank string children", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor showResults prefill="<text>hello</text> <text>there</text>" name="editor" />

    `,
                },
                "*",
            );
        });

        cy.get(cesc(`#editor::_id_0`)).should("contain.text", "hello there");
    });

    it("set value from immediateValue on reload", () => {
        let doenetML = `
    <p><codeEditor name="ce" /></p>

    <p name="pv">value: $ce</p>
    <p name="piv">immediate value: $ce.immediateValue</p>
    `;

        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#ce" + " .cm-activeLine").invoke("text", "hello");

        cy.get("#piv").should("have.text", "immediate value: hello");
        cy.get("#pv").should("have.text", "value: ");

        cy.wait(1500); // wait for debounce

        cy.reload();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#pv").should("have.text", "value: hello");
        cy.get("#piv").should("have.text", "immediate value: hello");
    });

    it("undo prompts save", () => {
        let doenetML = `
    <codeEditor showResults name="editor" />

    <p name="p1">$editor.value</p>
    `;

        cy.get("#testRunner_toggleControls").click();
        cy.get("#testRunner_allowLocalState").click();
        cy.wait(100);
        cy.get("#testRunner_toggleControls").click();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", "");

        cy.log("type text in editor");
        cy.get("#editor" + " .cm-activeLine").invoke(
            "text",
            '<p name="p1">Hello!</p>',
        );

        cy.wait(500);

        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

        cy.wait(1500); // wait for 1 second debounce

        cy.reload();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

        cy.log("Overwrite text");

        cy.get("#editor" + " .cm-activeLine").invoke(
            "text",
            '<alert name="alert">Overwritten!</alert>',
        );

        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get("#p1").should(
            "have.text",
            '<alert name="alert">Overwritten!</alert>',
        );
        cy.get(cesc("#editor::p1")).should("not.exist");
        cy.get(cesc("#editor::alert")).should("have.text", "Overwritten!");

        cy.wait(1500); // wait for 1 second debounce

        if (Cypress.platform === "darwin") {
            cy.get(".cm-content").type("{command}{z}");
        } else {
            cy.get(".cm-content").type("{control}{z}");
        }
        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");
        cy.get(cesc("#editor::alert")).should("not.exist");

        cy.wait(1500); // wait for 1 second debounce

        cy.reload();

        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");
        cy.get(cesc("#editor::alert")).should("not.exist");
    });

    knownFailure(
        "#2934",
        'a text that refers to itself shows "Error: error", where the JS core names a circular dependency (CORE-REQUESTS row 80)',
        "recover from invalid doenetML",
        () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
        <codeEditor showResults name="editor" />
    
        <p name="p1">$editor.value</p>
        `,
                    },
                    "*",
                );
            });

            cy.get("#p1").should("have.text", "");

            cy.log("type text in editor");
            cy.get("#editor" + " .cm-activeLine").invoke(
                "text",
                '<p name="p1">Hello!</p>',
            );

            cy.get("#editor" + " .cm-content").type("{end}{enter}");

            cy.wait(500);

            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>\n');
            cy.get(cesc("#editor::p1")).should("have.text", "Hello!");

            cy.get("#editor" + " .cm-activeLine").type("{ctrl+end}");

            cy.get("#editor" + " .cm-activeLine").invoke(
                "text",
                "<text name='ti'>$ti</text>",
            );

            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#p1").should(
                "have.text",
                "<p name=\"p1\">Hello!</p>\n<text name='ti'>$ti</text>",
            );

            cy.get("#editor-viewer").should(
                "contain.text",
                "Circular dependency",
            );

            cy.get("#editor" + " .cm-activeLine").invoke(
                "text",
                "<text name='ti'>Bye</text>",
            );

            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#p1").should(
                "have.text",
                "<p name=\"p1\">Hello!</p>\n<text name='ti'>Bye</text>",
            );
            cy.get(cesc("#editor::p1")).should("have.text", "Hello!");
            cy.get(cesc("#editor::ti")).should("have.text", "Bye");
        },
    );

    it("Multiple code editors", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
        <text name="a">a</text>
        <codeEditor showResults name="editor1" />

        <p name="p1">$editor1.value</p>

        <codeEditor showResults name="editor2" />

        <p name="p2">$editor2.value</p>

        <codeEditor showResults name="editor3" />

        <p name="p3">$editor3.value</p>
        `,
                },
                "*",
            );
        });

        cy.get("#a").should("contain.text", "a");

        cy.log("type text in editor 1");
        cy.get("#editor1" + " .cm-activeLine").invoke(
            "text",
            "<p name='p1'>Apple</p>",
        );
        cy.get("#editor1" + " .cm-content").type("{end}{enter}");

        cy.wait(500);

        cy.get(
            "#editor1-viewer-controls" + ` [data-test="Viewer Update Button"]`,
        ).click();

        cy.get("#p1").should("have.text", "<p name='p1'>Apple</p>\n");
        cy.get(cesc("#editor1::p1")).should("contain.text", "Apple");

        cy.log("type text in editor 2");
        cy.get("#editor2" + " .cm-activeLine").invoke(
            "text",
            "<p name='p1'>Banana</p>",
        );
        cy.get("#editor2" + " .cm-content").type("{end}{enter}");
        cy.get(
            "#editor2-viewer-controls" + ` [data-test="Viewer Update Button"]`,
        ).click();

        cy.get("#p2").should("have.text", "<p name='p1'>Banana</p>\n");
        cy.get(cesc("#editor2::p1")).should("contain.text", "Banana");

        cy.log("type text in editor 3");
        cy.get("#editor3" + " .cm-activeLine").invoke(
            "text",
            "<p name='p1'>Cherry</p>",
        );
        cy.get("#editor3" + " .cm-content").type("{end}{enter}");
        cy.get(
            "#editor3-viewer-controls" + ` [data-test="Viewer Update Button"]`,
        ).click();

        cy.get("#p3").should("have.text", "<p name='p1'>Cherry</p>\n");
        cy.get(cesc("#editor3::p1")).should("contain.text", "Cherry");
    });

    it("initialOpenTab attribute controls which panel/tab is open at load", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor name="editor1" showResults initialOpenTab="none">
      <text>Hello</text>
    </codeEditor>
    
    <codeEditor name="editor2" showResults initialOpenTab="first">
      <text>World</text>
    </codeEditor>
    
    <codeEditor name="editor3" showResults initialOpenTab="errors">
      <text>Test</text>
    </codeEditor>
    
    <codeEditor name="editor4" showResults initialOpenTab="responses">
      <text>Responses</text>
    </codeEditor>
    `,
                },
                "*",
            );
        });

        cy.log('initialOpenTab="none" leaves the diagnostics panel closed');
        cy.get("#editor1").should("exist");
        cy.get("#editor1 .diagnostics-response-tabs-container").should(
            "not.have.class",
            "is-open",
        );

        cy.log(
            'initialOpenTab="first" opens the panel on the first available tab (help)',
        );
        cy.get("#editor2 .diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get("#editor2 [data-test='footer-tab-help']").should(
            "have.attr",
            "aria-selected",
            "true",
        );

        cy.log('initialOpenTab="errors" opens the panel on the errors tab');
        cy.get("#editor3 .diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get("#editor3 [data-test='footer-tab-errors']").should(
            "have.attr",
            "aria-selected",
            "true",
        );

        cy.log(
            'initialOpenTab="responses" opens the responses tab when results are shown',
        );
        cy.get("#editor4 .diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get("#editor4 [data-test='footer-tab-responses']").should(
            "have.attr",
            "aria-selected",
            "true",
        );
    });

    it('initialOpenTab="responses" falls back to the first tab when results are hidden', () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor name="editor1" initialOpenTab="responses">
      <text>Hello</text>
    </codeEditor>
    `,
                },
                "*",
            );
        });

        cy.log("Without showResults, the responses tab is not rendered");
        cy.get("#editor1").should("exist");
        cy.get("#editor1 [data-test='footer-tab-responses']").should(
            "not.exist",
        );

        cy.log(
            "The panel falls back to the first available tab (help) instead",
        );
        cy.get("#editor1 .diagnostics-response-tabs-container").should(
            "have.class",
            "is-open",
        );
        cy.get("#editor1 [data-test='footer-tab-help']").should(
            "have.attr",
            "aria-selected",
            "true",
        );
    });

    it("responses tab only records submissions from its code editor", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <codeEditor name="editor1" showResults initialOpenTab="responses">
      <p>First: <mathInput name="mi1" />
        <answer name="ans1">
          <award>
            <when><math isResponse extend="$mi1" /> = <math>1</math></when>
          </award>
        </answer>
      </p>
    </codeEditor>

    <codeEditor name="editor2" showResults initialOpenTab="responses">
      <p>Second: <mathInput name="mi2" />
        <answer name="ans2">
          <award>
            <when><math isResponse extend="$mi2" /> = <math>2</math></when>
          </award>
        </answer>
      </p>
    </codeEditor>
    `,
                },
                "*",
            );
        });

        cy.get(`${cesc("#editor1::mi1")} textarea`).type("1", {
            force: true,
        });
        cy.get(cesc("#editor1::ans1_button")).click();
        cy.get(cesc("#editor1::ans1_button")).should("contain.text", "Correct");

        cy.get("#editor1 .diagnostics-response-tabs-container table tbody tr")
            .should("have.length", 1)
            .and("contain.text", "ans1")
            .and("contain.text", "100%");
        cy.get("#editor2 .diagnostics-response-tabs-container").should(
            "contain.text",
            "No submitted responses yet",
        );
        cy.get(
            "#editor2 .diagnostics-response-tabs-container table tbody tr",
        ).should("not.exist");
    });
});
