/**
 * The keystroke races of `tagSpecific/textinput.cy.js`,
 * `tagSpecific/mathinput.cy.js` and `tagSpecific/codeeditor.cy.js`, ported to
 * the prototype viewer on the cells core (#2934): what a reader sees when the
 * core answers late. No key typed is lost, and a late answer doesn't put an
 * older value back in the box.
 *
 * The originals hold `DoenetViewer`'s core messages, whose replies to an
 * action and renderer updates come apart. The cells core answers each action
 * with one reply that carries its changes, so here those replies are held
 * (`holdCoreReplies`) and let through one at a time, in order.
 */
import { loadPrototype } from "./prototype";
import { holdCoreReplies } from "./holdCoreReplies";

/** Hold the core's replies from now on. */
function hold(control) {
    cy.window().then(() => {
        control.hold = true;
    });
}

/** Whether a held message is the core's reply to a key that left the
 * input holding `value`: the reply carries the value it reached. */
const repliesWith = (m, value) => JSON.stringify(m.data).includes(`"${value}"`);

/**
 * Wait until the reply to the key that left the input holding `value` is
 * held. Count by what each key promises (its reply carries what was typed),
 * not by how many messages are held: a reply to something else still on its
 * way when the hold began (a load's or a focus's) is held too, as Comlink
 * gives each request one reply of its own.
 */
function heldReplyTo(control, value) {
    cy.window().should(() => {
        expect(
            control.held.some((m) => repliesWith(m, value)),
            `a held reply carrying "${value}"`,
        ).to.be.true;
    });
}

/** Deliver the held messages in order, up to and including the reply that
 * carries `value`. */
function releaseThrough(control, value) {
    cy.window().then(() => {
        const i = control.held.findIndex((m) => repliesWith(m, value));
        expect(i, `a held reply carrying "${value}"`).to.be.at.least(0);
        control.release(i + 1);
    });
}

/** Stop holding, and let every held reply through. */
function releaseAll(control) {
    cy.window().then(() => {
        control.hold = false;
        control.release();
    });
}

describe(
    "Prototype: the core answers late",
    { tags: ["@group2"] },
    function () {
        let control;
        beforeEach(() => {
            cy.clearIndexedDB();
            cy.visit("/");
            cy.window().then((win) => {
                control = holdCoreReplies(win);
            });
        });

        it("a text input keeps every key when the core's replies come late", () => {
            loadPrototype(`<p><textInput name="ti" /></p>
<p><text name="iv">$ti.immediateValue</text></p>`);

            cy.get("#ti_input").should("exist");
            hold(control);
            cy.get("#ti_input").type("90");
            heldReplyTo(control, "90");

            // The first key's reply is drawn; the box must still read what was
            // typed.
            releaseThrough(control, "9");
            cy.get("#iv").should("have.text", "9");
            cy.get("#ti_input").should("have.value", "90");

            cy.get("#ti_input").type("8");
            releaseAll(control);

            cy.get("#ti_input").should("have.value", "908");
            cy.get("#iv").should("have.text", "908");
        });

        it("a text input shows a change another input made while an Enter that changes nothing was in flight", () => {
            loadPrototype(`<p><textInput name="ti" /></p>
<p><textInput name="ti2" bindValueTo="$ti" /></p>
<p><text name="v">$ti</text></p>`);

            cy.get("#ti_input").should("exist");
            hold(control);
            cy.get("#ti2_input").type("5{enter}");
            cy.get("#ti_input").focus();
            cy.window().should(() => {
                expect(control.held.length).to.be.greaterThan(0);
            });
            // none of it has reached the screen yet
            cy.get("#ti_input").should("have.value", "");

            cy.get("#ti_input").type("{enter}");
            releaseAll(control);

            cy.get("#v").should("have.text", "5");
            cy.get("#ti_input").should("have.value", "5");
        });

        it("a reply due from a replaced core does not hold back the new one's", () => {
            const doenetML = `<p><textInput name="ti" /></p>
<p><textInput name="ti2" bindValueTo="$ti" /></p>
<p><text name="v">$ti</text></p>`;
            loadPrototype(doenetML);

            cy.get("#ti_input").should("exist");
            hold(control);
            cy.get("#ti_input").type("9");
            cy.window().should(() => {
                expect(control.held.length).to.be.greaterThan(0);
            });

            // The document is rebuilt (a new attempt), and the old core's reply
            // is never delivered.
            cy.window().then((win) => {
                control.hold = false;
                control.held.splice(0);
                win.postMessage(
                    { doenetML, usePrototype: true, attemptNumber: 2 },
                    "*",
                );
            });
            // the new attempt starts empty
            cy.get("#ti_input").should("have.value", "");

            cy.get("#ti2_input").type("abc{enter}");
            cy.get("#v").should("have.text", "abc");
            cy.get("#ti_input").should("have.value", "abc");
        });

        /** MathQuill puts a zero-width space in the field for the cursor. */
        function mathBoxShows(text) {
            cy.get("#mi .mq-root-block").should(($el) => {
                expect($el.text().replace(/\u200b/g, "")).eq(text);
            });
        }

        function typeMathWhileRepliesComeLate() {
            cy.get("#mi textarea").should("exist");
            hold(control);
            cy.get("#mi textarea").type("90", { force: true });
            heldReplyTo(control, "90");

            releaseThrough(control, "9");
            cy.get("#iv").should("have.text", "9");
            mathBoxShows("90");

            cy.get("#mi textarea").type("8", { force: true });
            releaseAll(control);

            mathBoxShows("908");
            cy.get("#iv").should("have.text", "908");
        }

        it("a math input keeps every key when the core's replies come late", () => {
            loadPrototype(`<p><mathInput name="mi" /></p>
<p><text name="iv">$mi.immediateValue</text></p>`);
            typeMathWhileRepliesComeLate();
        });

        it("a math input in an answer keeps every key when the core's replies come late", () => {
            loadPrototype(`<p><answer name="ans">
  <mathInput name="mi" />
  <award><when>$mi = 908</when></award>
</answer></p>
<p><text name="iv">$mi.immediateValue</text></p>`);
            typeMathWhileRepliesComeLate();

            cy.get("#mi textarea").type("{enter}", { force: true });
            cy.get("#ans button.check-work").should(
                "have.class",
                "check-work-correct",
            );
        });

        it("a code editor keeps every key when the core's replies come late", () => {
            loadPrototype(`<codeEditor name="editor" />
<p name="iv">$editor.immediateValue</p>`);

            cy.get("#editor .cm-content").should("exist");
            cy.get("#editor .cm-content").focus();
            hold(control);
            cy.get("#editor .cm-content").type("90");
            heldReplyTo(control, "90");

            releaseThrough(control, "9");
            // CodeMirror holds back a value given to it while the reader types
            // until the last key is some ticks old, so a stale value lands late:
            // wait past that, then check once, as in the original.
            cy.get("#iv").should("have.text", "9");
            cy.wait(1500);
            cy.get("#editor .cm-content").then(($e) => {
                expect($e.text()).eq("90");
            });

            cy.get("#editor .cm-content").type("8");
            releaseAll(control);

            cy.get("#iv").should("have.text", "908");
            cy.wait(1500);
            cy.get("#editor .cm-content").then(($e) => {
                expect($e.text()).eq("908");
            });
        });
    },
);
