/**
 * `tagSpecific/clickTarget.cy.js`, ported whole to the prototype viewer on the cells
 * core (#2934): the same cases, each load sent to the prototype. Elements are
 * found by author name (#3352). A case that fails for a recorded reason is a
 * known failure naming its issue (`knownFailure` in `./prototype.js`).
 */
describe("Prototype Click target tests", { tags: ["@group4"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("click a text in a paragraph with the mouse and the keyboard", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><updateValue name="before" target="$m" newValue="$m+1"><label>Before</label></updateValue> <number name="m">0</number></p>
    <p>Click <text name="t">here</text> or <text name="t2">there</text>.</p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" hide />
    `,
                },
                "*",
            );
        });

        cy.get("#t")
            .parent()
            .should("match", '.doenet-click-target[role="button"]')
            .and("have.attr", "tabindex", "0");
        cy.get("#t2").parent().should("not.match", '[role="button"]');

        cy.get("#t").click();
        cy.get("#n").should("have.text", "1");

        cy.log("Tab from the button before it lands on the text");
        cy.get("#before_button").focus().tab();
        cy.focused()
            .should("match", '.doenet-click-target[role="button"]')
            .find("#t")
            .should("exist");

        cy.focused().type("{enter}");
        cy.get("#n").should("have.text", "2");

        cy.log("Space activates the text and does not scroll the page");
        cy.window().then((win) => {
            win.addEventListener("keydown", (e) => {
                if (e.key === " ") {
                    win.spaceDefaultPrevented = e.defaultPrevented;
                }
            });
        });
        cy.focused().type(" ");
        cy.get("#n").should("have.text", "3");
        cy.window().its("spaceDefaultPrevented").should("eq", true);

        cy.log("Clicking the other text does nothing");
        cy.get("#t2").click();
        cy.get("#n").should("have.text", "3");
    });

    it("no button for a fixed target or a text without a listener", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><text name="fixedT" fixed>fixed</text> <text name="plain">plain</text> <text name="other">other</text></p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$fixedT" triggerWith="$plain" hide />
    `,
                },
                "*",
            );
        });

        cy.get("#n").should("have.text", "0");
        cy.get("#fixedT").parent().should("not.match", '[role="button"]');
        cy.get("#plain").parent().should("not.match", '[role="button"]');
        cy.get("#other").parent().should("not.match", '[role="button"]');
        cy.get(".doenet-click-target").should("not.exist");
    });

    it("a click target inside another control stays plain", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
<p><updateValue name="uv" target="$m" newValue="$m+10"><label><text name="inButton">ten</text></label></updateValue></p>
<p><ref name="r" to="https://www.doenet.org"><text name="inRef">link</text></ref></p>
<choiceInput name="ci">
  <choice><text name="inChoice">cat</text></choice>
  <choice>dog</choice>
</choiceInput>
<p>Count: <number name="n">0</number>, <number name="m">0</number></p>
<updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$inButton $inRef $inChoice" hide />
`,
                },
                "*",
            );
        });

        cy.get("#inButton").should("have.text", "ten");
        cy.get("#inRef").should("have.text", "link");
        cy.get("#inChoice").should("have.text", "cat");
        cy.get(".doenet-click-target").should("not.exist");

        cy.log("The button and the choice keep working");
        cy.get("#uv_button").click();
        cy.get("#m").should("have.text", "10");

        cy.get("#inChoice").click();
        cy.get("#ci_choice1_input").should("be.checked");
        cy.get("#n").should("have.text", "0");
    });

    it("a label holding a control, and blank text, stay plain", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p><label name="lab">see <ref name="r" to="#n">this</ref> here</label></p>
    <p>x<text name="empty"></text>y <text name="blank">  </text>z</p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$lab $empty $blank" hide />
    `,
                },
                "*",
            );
        });

        // (an input may not be written in a label, doenet-e0100, so the
        // control the label holds is a link)
        cy.get("#r").should("have.attr", "href");
        cy.get("#lab").closest('[role="button"]').should("not.exist");
        cy.get(".doenet-click-target").should("not.exist");

        cy.log("The link in the label works and fires nothing");
        cy.get("#r").click();
        cy.get("#lab").should("contain.text", "this");
        cy.get("#n").should("have.text", "0");
    });

    it("number, label, image, and a reference to a text", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <setup><text name="t">copied</text></setup>
    <p><number name="num">5</number> <label name="lab">a <m>x^2</m> label</label> <span name="s">$t</span></p>
    <image name="img" source="./Doenet_Logo_Frontpage.png" width="100px"><shortDescription>The Doenet logo</shortDescription><description><p>A large D.</p></description></image>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$num $lab $img $t" hide />
    `,
                },
                "*",
            );
        });

        cy.get("#num")
            .parent()
            .should("match", '.doenet-click-target[role="button"]');
        cy.get("#num").click();
        cy.get("#n").should("have.text", "1");

        cy.get("#lab")
            .parent()
            .should("match", '.doenet-click-target[role="button"]');
        cy.log("Math in the label is underlined too");
        cy.get("#lab mjx-container").should(
            "have.css",
            "border-bottom-style",
            "dotted",
        );
        cy.get("#lab").click();
        cy.get("#n").should("have.text", "2");

        cy.get("#img")
            .parent()
            .should("match", '.doenet-click-target[role="button"]')
            .and("have.class", "doenet-click-target--block");
        cy.log(
            "The button, whose content is presentational, carries the description",
        );
        cy.get("#img").then(($img) => {
            const descriptionId = $img.attr("aria-details");
            expect(descriptionId).to.be.a("string").and.not.empty;
            cy.get("#img")
                .parent()
                .should("have.attr", "aria-details", descriptionId);
            cy.get(`#${descriptionId}`).should("contain.text", "A large D.");
        });
        cy.get("#img").click();
        cy.get("#n").should("have.text", "3");

        cy.get("#s .doenet-click-target").should("have.text", "copied");
        cy.get("#s .doenet-click-target").click();
        cy.get("#n").should("have.text", "4");
    });

    it("a long clickable phrase wraps with the text around it", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p name="p">Start <text name="t">a long clickable phrase that has to wrap across more than one line</text> end.</p>
    <number name="n">0</number>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t" hide />
    `,
                },
                "*",
            );
        });

        cy.get("#p").invoke("css", "width", "150px");
        cy.get("#t")
            .parent()
            .should("match", '.doenet-click-target[role="button"]')
            .then(($button) => {
                const rects = $button[0].getClientRects();
                expect(rects.length).greaterThan(1);
                // The phrase starts on the same line as "Start".
                const pRect = $button[0].parentElement.getBoundingClientRect();
                expect(rects[0].left).greaterThan(pRect.left + 10);
            });
    });

    it("click targets pass accessibility checks", () => {
        cy.injectAxe();
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p>Click <text name="t">here</text>, <number name="num">5</number>, or the image.</p>
    <image name="img" source="./Doenet_Logo_Frontpage.png" width="100px"><shortDescription>The Doenet logo</shortDescription></image>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t $num $img" hide />
    `,
                },
                "*",
            );
        });

        cy.get("#t")
            .parent()
            .should("match", '.doenet-click-target[role="button"]');
        cy.get("#img").should("be.visible");

        cy.checkAccessibility([".doenet-document"], {
            onlyWarnImpacts: ["moderate", "minor"],
        });
    });

    // #2927: as DoenetViewer's, a focused graph object takes Enter for its
    // click, and arrow keys move it. JSXGraph keeps the objects out of the
    // tab order (tabindex -1), so the keys go to the object's drawing.
    it("a focused graph object is moved by arrow keys and clicked by Enter", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <text name="ready">ready</text>
    <graph name="g"><point name="A">(1,2)</point></graph>
    <p>A: <math name="Ashown" extend="$A" /></p>
    <p>Count: <number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$A" hide />
    `,
                },
                "*",
            );
        });
        cy.get("#ready").should("have.text", "ready");

        /** Press `key` on the point's drawing, as the browser sends it. */
        function press(key, keyCode) {
            cy.get("#g ellipse[tabindex]").then(($points) => {
                const point = [...$points].find(
                    (e) => e.getAttribute("display") !== "none",
                );
                point.focus();
                point.dispatchEvent(
                    new KeyboardEvent("keydown", {
                        key,
                        keyCode,
                        which: keyCode,
                        bubbles: true,
                    }),
                );
            });
        }

        press("ArrowRight", 39);
        press("ArrowUp", 38);
        cy.get("#Ashown").should("contain.text", "(1.47,2.47)");
        cy.get("#n").should("have.text", "0");

        press("Enter", 13);
        cy.get("#n").should("have.text", "1");
        cy.get("#Ashown").should("contain.text", "(1.47,2.47)");
    });
});
