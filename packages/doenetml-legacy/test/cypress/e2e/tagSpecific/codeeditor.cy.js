import { cesc } from "@doenet/utils";
import { controlCoreMessages } from "../../../../../test-cypress/cypress/support/coreMessages";
describe("Code Editor Tag Tests", { tags: ["@group4"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("code editor with no arguments", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("");
        });

        cy.log("type text in editor");
        cy.get("#editor" + " .cm-activeLine").invoke("text", "Hello!");

        cy.get("#p1").should("have.text", "Hello!");
        cy.get("#p2").should("have.text", "");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("Hello!");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("");
        });

        cy.log("wait for debounce to update value");
        cy.wait(1500);
        cy.get("#p1").should("have.text", "Hello!");
        cy.get("#p2").should("have.text", "Hello!");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("Hello!");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("Hello!");
        });

        cy.log("type more in editor");
        cy.get("#editor" + " .cm-activeLine").type("{enter}");
        cy.get("#editor" + " .cm-activeLine").invoke("text", "More here.");

        cy.get("#p1").should("have.text", "Hello!\nMore here.");
        cy.get("#p2").should("have.text", "Hello!");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("Hello!\nMore here.");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("Hello!");
        });

        cy.log("blur to update value");
        cy.get("#editor" + " .cm-content").blur();

        cy.get("#p1").should("have.text", "Hello!\nMore here.");
        cy.get("#p2").should("have.text", "Hello!\nMore here.");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("Hello!\nMore here.");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("Hello!\nMore here.");
        });
    });

    it("code editor with show results", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq("");
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("");

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(Object.keys(stateVariablesEditor).length).eq(1);
        });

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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq('<p name="p1">Hello!</p>');
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq("");

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(Object.keys(stateVariablesEditor).length).eq(1);
        });

        cy.log("blur updates value but not content");
        cy.get("#editor" + " .cm-content").blur();

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc(`#editor::_id_0`)).should("exist");
        cy.get(cesc(`#editor::p1`)).should("not.exist");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq('<p name="p1">Hello!</p>');
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq('<p name="p1">Hello!</p>');

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(Object.keys(stateVariablesEditor).length).eq(1);
        });

        cy.log("click to update content");
        cy.get(`[data-test="Viewer Update Button"]`).click();

        cy.get(cesc(`#editor::p1`)).should("have.text", "Hello!");
        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq('<p name="p1">Hello!</p>');
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq('<p name="p1">Hello!</p>');

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(
                stateVariablesEditor[await win.resolvePatheditor("p1")]
                    .activeChildren[0],
            ).eq("Hello!");
        });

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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq(
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq('<p name="p1">Hello!</p>');

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(
                stateVariablesEditor[await win.resolvePatheditor("p1")]
                    .activeChildren[0],
            ).eq("Hello!");
            expect(stateVariablesEditor[await win.resolvePatheditor("p2")]).be
                .undefined;
        });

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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq(
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq(
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(
                stateVariablesEditor[await win.resolvePatheditor("p1")]
                    .activeChildren[0],
            ).eq("Hello!");
            expect(stateVariablesEditor[await win.resolvePatheditor("p2")]).be
                .undefined;
        });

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

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .immediateValue,
            ).eq(
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            expect(
                stateVariables[await win.resolvePath1("editor")].stateValues
                    .value,
            ).eq(
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );

            let stateVariablesEditor =
                await win.returnAllStateVariableseditor();
            expect(
                stateVariablesEditor[await win.resolvePatheditor("p1")]
                    .activeChildren[0],
            ).eq("Hello!");
            // We could add a name to the DoenetML to resolve this
            // expect(stateVariablesEditor["/_math1"].stateValues.value).eq(2);
        });
    });

    // TODO: if we can find a way to communicate with the rendered DoenetML again,
    // we should revive these next two tests
    it.skip("code editor with renderedName", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text>a</text>
    <codeEditor showResults renderedName="result" />

    <p>$editor.immediateValue</p>
    <p>$editor.value</p>

    <p>The value of the entered math is $(/result/_math1.value{assignNames="m1"})</p>
    `,
                },
                "*",
            );
        });

        cy.get("#text1").should("contain.text", "a");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();

            let viewerIdx =
                stateVariables[await win.resolvePath1("editor")]
                    .activeChildren[0].componentIdx;
            let contentAnchor = "#_id_" + cesc(viewerIdx) + "_content";

            cy.get("#p1").should("have.text", "");
            cy.get("#p2").should("have.text", "");
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq("");
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq("");
                expect(stateVariables[viewerIdx].activeChildren.length).eq(0);
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("type text in editor");
            cy.get("#editor" + " .cm-content").type('<p name="p1">Hello!</p>', {
                delay: 10,
            });

            cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p2").should("have.text", "");
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq('<p name="p1">Hello!</p>');
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq("");
                expect(stateVariables[viewerIdx].activeChildren.length).eq(0);
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("blur updates value but not content");
            cy.get("#editor" + " .cm-content").blur();

            cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq('<p name="p1">Hello!</p>');
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq('<p name="p1">Hello!</p>');
                expect(stateVariables[viewerIdx].activeChildren.length).eq(0);
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("click to update content");
            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "Hello!");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq('<p name="p1">Hello!</p>');
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq('<p name="p1">Hello!</p>');
                expect(stateVariables[viewerIdx].activeChildren.length).eq(1);
                expect(
                    stateVariables[viewerIdx].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Hello!");
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("type more content");
            cy.get("#editor" + " .cm-content").type(
                '{ctrl+end}{enter}<p name="p2"><math simplify>1+1</math></p>',
                { delay: 10 },
            );

            cy.get("#p1").should(
                "have.text",
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            cy.get("#p2").should("have.text", '<p name="p1">Hello!</p>');
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "Hello!");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq(
                    '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
                );
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq('<p name="p1">Hello!</p>');
                expect(stateVariables[viewerIdx].activeChildren.length).eq(1);
                expect(
                    stateVariables[viewerIdx].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Hello!");
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("Wait for value to be updated");
            cy.get("#p2").should(
                "have.text",
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            cy.get("#p1").should(
                "have.text",
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            cy.get("#p3").should(
                "have.text",
                "The value of the entered math is ",
            );
            cy.get(contentAnchor).should("have.text", "Hello!");
            cy.get("#m1").should("not.exist");

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq(
                    '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
                );
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq(
                    '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
                );
                expect(stateVariables[viewerIdx].activeChildren.length).eq(1);
                expect(
                    stateVariables[viewerIdx].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Hello!");
                expect(stateVariables[await win.resolvePath1("2")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("1")]).eq(
                    undefined,
                );
            });

            cy.log("click to update content");
            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#p1").should(
                "have.text",
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            cy.get("#p2").should(
                "have.text",
                '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
            );
            cy.get("#p3").should(
                "contain.text",
                "The value of the entered math is 2",
            );
            cy.get(contentAnchor).should("contain.text", "Hello!\n2");
            cy.get(contentAnchor + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("2");
                });
            cy.get("#m1" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("2");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq(
                    '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
                );
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq(
                    '<p name="p1">Hello!</p>\n<p name="p2"><math simplify>1+1</math></p>',
                );
                expect(stateVariables[viewerIdx].activeChildren.length).eq(3);
                expect(
                    stateVariables[viewerIdx].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Hello!");
                expect(stateVariables[viewerIdx].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerIdx].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("2");
                expect(
                    stateVariables[await win.resolvePath1("2")].activeChildren
                        .length,
                ).eq(1);
                expect(
                    stateVariables[await win.resolvePath1("2")]
                        .activeChildren[0].componentIdx,
                ).eq("/result/_math1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .value,
                ).eq(2);
            });
        });
    });

    it.skip("code editor with renderedName and staticName", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    doenetML: `
    <text>a</text>
    <codeEditor showResults renderedName="result" staticName="static" />

    <p name="px">The value of the dynamic math is $(/result/x.value{assignNames="x"})</p>
    <p name="psx">The value of the static math is $(/static/x.value{assignNames="sx"})</p>
    <p name="pP">The coords of the dynamic point are $(/result/P.coords{assignNames="P"})</p>
    <p name="psP">The coords of the static point are $(/static/P.coords{assignNames="sP"})</p>
    `,
                },
                "*",
            );
        });

        cy.get("#text1").should("contain.text", "a");

        cy.window().then(async (win) => {
            let stateVariables = await win.returnAllStateVariables1();

            let viewerName =
                stateVariables[await win.resolvePath1("editor")]
                    .activeChildren[0].componentIdx;

            cy.get("#px").should(
                "have.text",
                "The value of the dynamic math is ",
            );
            cy.get("#psx").should(
                "have.text",
                "The value of the static math is ",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );
            cy.get("#psP").should(
                "have.text",
                "The coords of the static point are ",
            );

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq("");
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq("");
                expect(stateVariables[viewerName].activeChildren.length).eq(0);
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(0);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(0);
            });

            cy.log("type text in editor");
            cy.get("#editor" + " .cm-content").type(
                "<p>Enter value <mathInput name='mi' prefill='y' /></p>{enter}",
            );
            cy.get("#editor" + " .cm-content").type(
                "<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>{enter}",
            );

            cy.get("#px").should(
                "have.text",
                "The value of the dynamic math is ",
            );
            cy.get("#psx").should(
                "have.text",
                "The value of the static math is ",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );
            cy.get("#psP").should(
                "have.text",
                "The coords of the static point are ",
            );

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq(
                    "<p>Enter value <mathInput name='mi' prefill='y' /></p>\n<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>\n",
                );
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq("");
                expect(stateVariables[viewerName].activeChildren.length).eq(0);
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(0);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(0);
            });

            cy.log("blur updates static but not dynamic");
            cy.get("#editor" + " .cm-content").blur();

            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#px").should(
                "have.text",
                "The value of the dynamic math is ",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );
            cy.get("#psP").should(
                "have.text",
                "The coords of the static point are ",
            );

            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .immediateValue,
                ).eq(
                    "<p>Enter value <mathInput name='mi' prefill='y' /></p>\n<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>\n",
                );
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq(
                    "<p>Enter value <mathInput name='mi' prefill='y' /></p>\n<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>\n",
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("x")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );

                expect(stateVariables[viewerName].activeChildren.length).eq(0);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(0);

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
            });

            cy.log("click to update dynamic content");
            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#px").should(
                "contain.text",
                "The value of the dynamic math is y",
            );
            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );
            cy.get("#psP").should(
                "have.text",
                "The coords of the static point are ",
            );

            cy.get("#x" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq(
                    "<p>Enter value <mathInput name='mi' prefill='y' /></p>\n<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>\n",
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );

                expect(stateVariables[viewerName].activeChildren.length).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[viewerName].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(stateVariables[viewerName].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
            });

            cy.log("Enter new value in dynamic results");
            cy.get(cesc("#result\\/mi") + " textarea").type(
                "{end}{backspace}x{enter}",
                { force: true },
            );

            cy.get("#px").should(
                "contain.text",
                "The value of the dynamic math is x",
            );
            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );
            cy.get("#psP").should(
                "have.text",
                "The coords of the static point are ",
            );

            cy.get("#x" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("x");
                });
            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("editor")].stateValues
                        .value,
                ).eq(
                    "<p>Enter value <mathInput name='mi' prefill='y' /></p>\n<p>The value is <copy prop='value' target='$mi' assignNames='x' /></p>\n",
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );

                expect(stateVariables[viewerName].activeChildren.length).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[viewerName].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value x");
                expect(stateVariables[viewerName].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is x");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
            });

            cy.log("type text in editor");
            cy.get("#editor" + " .cm-content")
                .type(
                    "{ctrl+end}<graph><point name='P'>(3,4)</point></graph>{enter}",
                )
                .blur();

            cy.get("#psP").should(
                "contain.text",
                "The coords of the static point are (3,4)",
            );
            cy.get("#px").should(
                "contain.text",
                "The value of the dynamic math is x",
            );
            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#pP").should(
                "have.text",
                "The coords of the dynamic point are ",
            );

            cy.get("#x" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("x");
                });
            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#sP" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("(3,4)");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues
                        .vector,
                ).eqls([3, 4]);
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(stateVariables[await win.resolvePath1("P")]).eq(
                    undefined,
                );
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);

                expect(stateVariables[viewerName].activeChildren.length).eq(3);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(3);
                expect(
                    stateVariables[viewerName].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value x");
                expect(stateVariables[viewerName].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is x");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("x");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("x");

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(5);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[3],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[4]
                        .componentIdx,
                ).eq("/static/_graph1");

                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);
            });

            cy.log("click to update dynamic content");
            cy.get(`[data-test="Viewer Update Button"]`).click();

            cy.get("#pP").should(
                "contain.text",
                "The coords of the dynamic point are (3,4)",
            );
            cy.get("#px").should(
                "contain.text",
                "The value of the dynamic math is y",
            );
            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#psP").should(
                "contain.text",
                "The coords of the static point are (3,4)",
            );

            cy.get("#x" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#P" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("(3,4)");
                });
            cy.get("#sP" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("(3,4)");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues
                        .vector,
                ).eqls([3, 4]);
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues
                        .vector,
                ).eqls([3, 4]);
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);

                expect(stateVariables[viewerName].activeChildren.length).eq(5);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(5);
                expect(
                    stateVariables[viewerName].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(stateVariables[viewerName].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(stateVariables[viewerName].activeChildren[3]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[4].componentIdx,
                ).eq("/result/_graph1");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(5);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[3],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[4]
                        .componentIdx,
                ).eq("/static/_graph1");

                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);
            });

            cy.log("Change values in dynamic results");

            cy.window().then(async (win) => {
                await win.callAction1({
                    actionName: "movePoint",
                    componentIdx: "/result/P",
                    args: { x: 5, y: 7 },
                });
            });

            cy.get("#pP").should(
                "contain.text",
                "The coords of the dynamic point are (5,7)",
            );
            cy.get("#px").should(
                "contain.text",
                "The value of the dynamic math is y",
            );
            cy.get("#psx").should(
                "contain.text",
                "The value of the static math is y",
            );
            cy.get("#psP").should(
                "contain.text",
                "The coords of the static point are (3,4)",
            );

            cy.get("#x" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#sx" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("y");
                });
            cy.get("#P" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("(5,7)");
                });
            cy.get("#sP" + " .mjx-mrow")
                .eq(0)
                .invoke("text")
                .then((text) => {
                    expect(text).eq("(3,4)");
                });

            cy.window().then(async (win) => {
                let stateVariables = await win.returnAllStateVariables1();
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues
                        .vector,
                ).eqls([5, 7]);
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues
                        .vector,
                ).eqls([3, 4]);
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([5, 7]);
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);

                expect(stateVariables[viewerName].activeChildren.length).eq(5);
                expect(
                    stateVariables[await win.resolvePath1("t")].replacements
                        .length,
                ).eq(5);
                expect(
                    stateVariables[viewerName].activeChildren[0].componentIdx,
                ).eq("/result/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(stateVariables[viewerName].activeChildren[1]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[2].componentIdx,
                ).eq("/result/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(stateVariables[viewerName].activeChildren[3]).eq("\n");
                expect(
                    stateVariables[viewerName].activeChildren[4].componentIdx,
                ).eq("/result/_graph1");
                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([5, 7]);

                expect(
                    stateVariables[await win.resolvePath1("c")].replacements
                        .length,
                ).eq(5);
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[0]
                        .componentIdx,
                ).eq("/static/p1");
                expect(
                    stateVariables[await win.resolvePath1("1")].stateValues
                        .text,
                ).eq("Enter value y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[1],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[2]
                        .componentIdx,
                ).eq("/static/_p2");
                expect(
                    stateVariables[await win.resolvePath1("2")].stateValues
                        .text,
                ).eq("The value is y");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[3],
                ).eq("\n");
                expect(
                    stateVariables[await win.resolvePath1("c")].replacements[4]
                        .componentIdx,
                ).eq("/static/_graph1");

                expect(
                    stateVariables[await win.resolvePath1("i")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("x")].stateValues
                        .value,
                ).eq("y");
                expect(
                    stateVariables[await win.resolvePath1("P")].stateValues.xs,
                ).eqls([3, 4]);
            });
        });
    });

    it("include blank string children", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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
                    doenetML,
                },
                "*",
            );
        });

        cy.get("#p1").should("have.text", '<p name="p1">Hello!</p>');
        cy.get(cesc("#editor::p1")).should("have.text", "Hello!");
        cy.get(cesc("#editor::alert")).should("not.exist");
    });

    it("recover from invalid doenetML", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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

        cy.get("#editor-viewer").should("contain.text", "Circular dependency");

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
    });

    it("Multiple code editors", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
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
    it("keeps every key when core replies before the renderer update", () => {
        // As in textinput.cy.js: core's replies to the first two keys reach
        // the viewer before their renderer updates, and the first key's late
        // update must not put "9" back in the editor.
        let control;
        cy.window().then((win) => {
            control = controlCoreMessages(win);
            win.postMessage(
                {
                    doenetML: `<codeEditor name="editor" />
<p name="iv">$editor.immediateValue</p>`,
                },
                "*",
            );
        });

        cy.get("#editor .cm-content").should("exist");
        cy.get("#editor .cm-content").focus();
        cy.window().then(() => {
            control.hold = true;
        });
        cy.get("#editor .cm-content").type("90");

        cy.window().should(() => {
            expect(control.allActionsAnswered()).eq(true);
            expect(
                control.held.filter(
                    (u) => u.actionName === "updateImmediateValue",
                ),
            ).to.have.length(2);
        });

        cy.window().then(() => {
            const firstKey = control.held.findIndex(
                (u) => u.actionName === "updateImmediateValue",
            );
            control.release(firstKey + 1);
        });

        // The paragraph shows that the first key's update has been drawn; the
        // editor must still hold what was typed. CodeMirror holds back a value
        // given to it while the reader is typing, until the last key is 200
        // ticks old (`@uiw/react-codemirror`'s typing latch, ticked by a 1 ms
        // interval that the browser stretches to 4 ms or more), so a stale
        // value lands late: wait past that, then check once, as something can
        // put the typed text back later and a retried check would wait for
        // that.
        cy.get("#iv").should("have.text", "9");
        cy.wait(1500);
        cy.get("#editor .cm-content").then(($e) => {
            expect($e.text()).eq("90");
        });

        cy.get("#editor .cm-content").type("8");
        cy.window().then(() => {
            control.hold = false;
            control.release();
        });

        cy.get("#iv").should("have.text", "908");
        cy.wait(1500);
        cy.get("#editor .cm-content").then(($e) => {
            expect($e.text()).eq("908");
        });
    });
});
