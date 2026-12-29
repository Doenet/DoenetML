/**
 * `DocViewer/offscreenUpdates.cy.js` on the prototype viewer and the cells
 * core (#2934): what a reader sees of content far from the screen. Whatever
 * they type, content far away is current by the time it is scrolled to, and
 * a math far away is typeset with the newest value.
 *
 * The same documents. Ported: "content typed into from far above is current
 * when scrolled to"; "a solution hidden and shown again still counts as on
 * screen" and "updates after the math on screen, nearest first, and without
 * being scrolled to", each without its checks on the order of updates.
 *
 * Not ported, as they check how `DoenetViewer` schedules its updates, not
 * what a reader sees:
 * - The order checks: "a keystroke updates what is on screen before what is
 *   far away", and the on-screen-first and nearest-first moments of the two
 *   cases above. The JS core sends updates for content far from the screen
 *   only once it is idle; the cells core answers an action with every
 *   update at once.
 * - "typesets only the newest value in math that waited": a check of the
 *   JS viewer's queue of waiting typesets.
 * - "updates without being scrolled to once the viewer is rebuilt": it
 *   drops the JS worker's `dispatchActionJavascript` messages, which the
 *   cells worker doesn't use.
 */
import { loadPrototype } from "./prototype";

describe("Prototype offscreen updates", { tags: ["@group5"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    it("content typed into from far above is current when scrolled to", () => {
        loadPrototype(`
<section name="top">
  <textInput name="ti" />
  <p name="near">Near: <text name="nearEcho">$ti.immediateValue</text></p>
</section>
<section name="spacer">
  <repeatForSequence from="1" to="80">
    <p>Filler paragraph to push the next section well below the fold.</p>
  </repeatForSequence>
</section>
<section name="bottom">
  <p name="far">Far: <text name="farEcho">$ti.immediateValue</text></p>
</section>
`);

        cy.get("#nearEcho").should("have.text", "");

        cy.get("#ti_input").type("hello");
        cy.get("#nearEcho").should("have.text", "hello");

        cy.get("#far").scrollIntoView();
        cy.get("#farEcho").should("have.text", "hello");

        cy.get("#top").scrollIntoView();
        cy.get("#ti_input").type(" world");
        cy.get("#nearEcho").should("have.text", "hello world");

        cy.get("#far").scrollIntoView();
        cy.get("#farEcho").should("have.text", "hello world");
    });

    it("a solution hidden and shown again still counts as on screen", () => {
        loadPrototype(`
<section name="far">
  <p><text name="farEcho">$ti.immediateValue</text></p>
  <repeatForSequence from="1" to="400" valueName="v">
    <p><text>$v $ti.immediateValue</text></p>
  </repeatForSequence>
  <p><text name="farEchoLast">$ti.immediateValue</text></p>
</section>
<section name="spacer">
  <repeatForSequence from="1" to="80">
    <p>Filler paragraph to push the next section well below the fold.</p>
  </repeatForSequence>
</section>
<section name="controls">
  <booleanInput name="hideSol" />
  <textInput name="ti" />
</section>
<solution name="sol" hide="$hideSol">
  Echo: <text name="echo">$ti.immediateValue</text>
</solution>
`);
        cy.get("#sol_button", { timeout: 15000 }).click();
        cy.get("#echo").should("have.text", "");
        cy.get("#sol").scrollIntoView();

        cy.get("#ti_input").type("a");
        cy.get("#echo").should("have.text", "a");

        cy.get("#hideSol").click();
        cy.get("#echo").should("not.exist");
        cy.get("#hideSol").click();
        cy.get("#echo").should("have.text", "a");

        cy.get("#ti_input").type("b");
        cy.get("#echo").should("have.text", "ab");

        cy.get("#far").scrollIntoView();
        cy.get("#farEcho").should("have.text", "ab");
        cy.get("#farEchoLast").should("have.text", "ab");
    });

    it("math far from the screen is typeset with the newest value, without being scrolled to", () => {
        loadPrototype(`
<section name="far">
  <p>Far: <math name="farMath">$mi.immediateValue</math></p>
  <repeatForSequence from="1" to="60" valueName="v">
    <p><math>$v + $mi.immediateValue</math></p>
  </repeatForSequence>
  <p>Near: <math name="nearAbove">$mi.immediateValue</math></p>
</section>
<section name="spacer">
  <repeatForSequence from="1" to="80">
    <p>Filler paragraph to push the input well below the fold.</p>
  </repeatForSequence>
</section>
<p>Input: <mathInput name="mi" prefill="x" /></p>
<p name="echoP">Echo: <math name="echo">$mi.immediateValue</math></p>
<section name="spacer2">
  <repeatForSequence from="1" to="80">
    <p>Filler paragraph to push the next section well below the fold.</p>
  </repeatForSequence>
</section>
<section name="below">
  <p>Near: <math name="nearBelow">$mi.immediateValue</math></p>
  <repeatForSequence from="1" to="60" valueName="v">
    <p><math>$v - $mi.immediateValue</math></p>
  </repeatForSequence>
  <p>Far: <math name="farBelow">$mi.immediateValue</math></p>
</section>
`);
        // The italic a and b that MathJax draws for "a" and "b".
        const typesetA = "\u{1D44E}";
        const typesetB = "\u{1D44F}";

        cy.get("#farBelow mjx-container", { timeout: 15000 }).should("exist");
        cy.get("#echoP").scrollIntoView();
        cy.get("#mi textarea").type("a", { force: true });
        cy.get("#echo").should("contain.text", typesetA);

        // Not scrolled to: both ends of both sections.
        for (const id of ["nearAbove", "nearBelow", "farMath", "farBelow"]) {
            cy.get(`#${id}`, { timeout: 15000 }).should(
                "contain.text",
                typesetA,
            );
        }

        cy.get("#mi textarea").type("b", { force: true });
        cy.get("#echo").should("contain.text", typesetB);
        for (const id of ["farMath", "farBelow"]) {
            cy.get(`#${id}`, { timeout: 15000 }).should(
                "contain.text",
                typesetB,
            );
        }
    });
});
