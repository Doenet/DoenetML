/**
 * `tagSpecific/list.cy.js`, ported whole to the prototype viewer on the
 * cells core (#2934, family 6 of `doenetml-prototype/docs/cypress-specs.md`).
 * The same documents, sent with `usePrototype`, and the same measurements.
 */
import { cesc } from "@doenet/utils";
import {
    verifyListItemMarkerOnFirstRow,
    verifyListItemMarkerSharesRowWith,
} from "../tagSpecific/utils/listItemNumberAlignment";
import { verifySideBySideColumnTopAlignment } from "../tagSpecific/utils/listItemAlignment";

/*
 * Fixed in #1668: a real `<ol>/<ul>` `<li>` whose first child is a labeled block
 * `<choiceInput>` rendered its "1." beside the first choice instead of beside
 * the question label.
 *
 * Two independent mechanisms, and this file keeps them apart because they failed
 * for different reasons:
 *
 *   1. The label renders in a `<div>`, never a `<legend>`. A `<legend>` gets
 *      special layout treatment that makes the browser align the marker with the
 *      content *after* it. This is the half that moves the marker, and it is
 *      unconditional — see `choiceInput.tsx`. It was originally gated on the
 *      core's list-item signal, which left the bug alive for every wrapper that
 *      does not forward that signal (`<li><p>`, `<li><span>`, `<li><em>`); the
 *      wrapper matrix below is what would catch that recurring.
 *   2. `<li>` publishes the list-item alignment signal `<problem>`-style
 *      sections publish, which suppresses the leading child's top margin
 *      (`margin-top: 0px`). Still positional, because a gap it misses costs
 *      spacing rather than a misplaced number.
 *
 * `verifyListItemMarkerSharesRowWith()` measures where the marker really landed;
 * see its doc comment for how a marker that is in no rect gets measured at all.
 */
describe("Prototype List Tag Tests", { tags: ["@group4"] }, function () {
    beforeEach(() => {
        cy.clearIndexedDB();
        cy.visit("/");
    });

    // The first item is byte-faithful to Doenet-Experiments/Alignment.doenet
    // (the file that reported the bug), with only `name` attributes added for
    // targeting; the second drops the `<answer>` wrapper.
    it("li marker aligns with a labeled choiceInput first child, inside <answer> and directly", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="li1">
        <answer name="ans1">
          <choiceInput selectMultiple shuffleOrder name="ci1">
            <label>Which of these are the variables in the problem?</label>
            <choice credit="1"><m>t</m></choice>
            <choice><m>g</m></choice>
            <choice><m>v_0</m></choice>
            <choice><m>x</m></choice>
            <choice><m>y</m></choice>
          </choiceInput>
        </answer>
      </li>
      <li name="li2">
        <choiceInput name="ci2">
          <label>Pick one</label>
          <choice credit="1">A</choice>
          <choice>B</choice>
        </choiceInput>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("li2")}`).should("be.visible");

        verifyListItemMarkerSharesRowWith("li1", `#${cesc("ci1")}-label`);
        cy.get(`#${cesc("ans1")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );
        cy.get(`#${cesc("ans1")} fieldset > legend`).should("not.exist");

        // Dropping the `<legend>` must move the marker's row and nothing else:
        // the label keeps the inline padding a UA stylesheet gives a `<legend>`,
        // so its text does not shift sideways.
        cy.get(`#${cesc("ci1")}-label`).should(
            "have.css",
            "padding-inline-start",
            "2px",
        );

        // A choiceInput directly inside `<li>` (no `<answer>` wrapper) is covered
        // by the same mechanism. Its own id is on the `<fieldset>` itself here.
        verifyListItemMarkerSharesRowWith("li2", `#${cesc("ci2")}-label`);
        cy.get(`#${cesc("ci2")}`).should("have.css", "margin-top", "0px");
        cy.get(`#${cesc("ci2")} > legend`).should("not.exist");
    });

    // The signal has to survive every component that forwards
    // `childrenToRenderInlineForListItem`: the pass-through wrappers
    // (`<div>`, `<blockQuote>`, `<stack>`, …) and `<sideBySide>`, which hands it
    // to its panels. Each of these reproduced the original bug at some point
    // during development, one level deeper than the last.
    //
    // What a break in that chain costs is asserted here as the top margin, not
    // as the marker's row: the marker moved because of the `<legend>`, and the
    // label is a `<div>` at every depth now, so a marker assertion alone would
    // pass on a chain that forwarded nothing. The marker assertions stay because
    // they are what the reader actually sees, but the `margin-top: 0px` beside
    // each one is what fails if a wrapper stops forwarding.
    it("suppresses the leading child's top margin through a wrapper and through a <sideBySide> panel", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="liDiv">
        <div>
          <answer name="ansDiv">
            <choiceInput name="ciDiv">
              <label>Label inside a div wrapper</label>
              <choice credit="1">A</choice>
              <choice>B</choice>
            </choiceInput>
          </answer>
        </div>
      </li>
      <li name="liQuote">
        <blockQuote>
          <choiceInput name="ciQuote">
            <label>Label inside a blockQuote</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </blockQuote>
      </li>
      <li name="liSbs">
        <sideBySide name="sbs">
          <div>
            <answer name="ansSbs">
              <choiceInput name="ciSbs">
                <label>Label in a sideBySide panel</label>
                <choice credit="1">A</choice>
                <choice>B</choice>
              </choiceInput>
            </answer>
          </div>
          <p>The other panel</p>
        </sideBySide>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("liSbs")}`).should("be.visible");

        verifyListItemMarkerSharesRowWith("liDiv", `#${cesc("ciDiv")}-label`);
        cy.get(`#${cesc("ansDiv")} fieldset > legend`).should("not.exist");
        // The `<div>` wrapper forwarded the signal to the `<answer>`, which
        // forwarded it to the `<choiceInput>` it holds.
        cy.get(`#${cesc("ansDiv")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );

        verifyListItemMarkerSharesRowWith(
            "liQuote",
            `#${cesc("ciQuote")}-label`,
        );
        cy.get(`#${cesc("ciQuote")} > legend`).should("not.exist");
        // A `<blockQuote>` forwards to the `<choiceInput>` directly.
        cy.get(`#${cesc("ciQuote")}`).should("have.css", "margin-top", "0px");

        verifyListItemMarkerSharesRowWith("liSbs", `#${cesc("ciSbs")}-label`);
        cy.get(`#${cesc("ansSbs")} fieldset > legend`).should("not.exist");
        // Three links deep: panel, `<div>`, `<answer>`.
        cy.get(`#${cesc("ansSbs")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );

        // A `<sideBySide>` leading a list item is the one consumer of the signal
        // that does more than suppress a top margin: it also lays its panels
        // out as top-aligned columns, and reports where the item's number goes
        // (`flex-start` here, because the leading panel's content is a block
        // `<choiceInput>` rather than a `<p>`). Same helper as the section-path
        // guard in `problem.cy.js`, so the two paths are pinned to one contract.
        verifySideBySideColumnTopAlignment({
            sideBySideId: "sbs",
            expectedAlignment: "flex-start",
        });
    });

    // A child that hides itself must not take the lead of its list item: the
    // renderer drops it, so the child behind it is the one whose spacing the item
    // has to fix up. `<li>` and a `<task>` section share one implementation of
    // this (`childRendersSomething()`), so both are checked.
    //
    // `margin-top: 0px` is the assertion that fails without the fix, in both
    // arms. The marker measurement beside it does not: with nothing rendered
    // ahead of the fieldset, the browser puts the marker on the label's row
    // whichever child the core called the lead. It is kept as the statement of
    // what the reader should see, next to the check that earns it.
    it("skips a first child that hides itself, in a list item and in a section", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="liHidden">
        <p name="hiddenP" hide>Hidden setup text</p>
        <answer name="ansHidden">
          <choiceInput name="ciHidden">
            <label>Label behind a hidden paragraph</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </li>
    </ol>
    <problem name="problem">
      <task name="taskHidden">
        <p name="hiddenP2" hide>Hidden setup text</p>
        <answer name="ansTask">
          <choiceInput name="ciTask">
            <label>Label behind a hidden paragraph</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </task>
    </problem>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("liHidden")}`).should("be.visible");
        cy.get(`#${cesc("hiddenP")}`).should("not.exist");

        // The marker lands on the label's row, not a row below it.
        verifyListItemMarkerSharesRowWith(
            "liHidden",
            `#${cesc("ciHidden")}-label`,
        );
        cy.get(`#${cesc("ansHidden")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );
        cy.get(`#${cesc("ansHidden")} fieldset > legend`).should("not.exist");

        // The section path agrees: the `<answer>` behind the hidden `<p>` is the
        // one whose top margin is suppressed.
        cy.get(`#${cesc("taskHidden")}`).should("be.visible");
        cy.get(`#${cesc("ansTask")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );
        cy.get(`#${cesc("ansTask")} fieldset > legend`).should("not.exist");
    });

    // Every other case here loads the document with the child already hidden,
    // but `hide` takes a boolean an author can drive from anything, so it changes
    // while the activity is open. The lead has to follow it: the spacing a reader
    // sees must not depend on which state the document started in. Both
    // directions, because a lead that moved once and then stuck would satisfy
    // half of that. `lists.test.ts` toggles the same document through the core;
    // this is the rendered outcome in a real build.
    it("moves a list item's lead when a first child's hide toggles", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <booleanInput name="b" />
    <ol>
      <li name="item">
        <p name="lead" hide="$b">Sometimes hidden</p>
        <choiceInput name="ci">
          <label>Label behind a sometimes-hidden paragraph</label>
          <choice credit="1">A</choice>
          <choice>B</choice>
        </choiceInput>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("item")}`).should("be.visible");

        // Shown: the `<p>` leads, so it is the one without a top margin and the
        // one the marker sits beside.
        cy.get(`#${cesc("lead")}`).should("have.css", "margin-top", "0px");
        cy.get(`#${cesc("ci")}`).should("have.css", "margin-top", "16px");
        verifyListItemMarkerSharesRowWith("item", `#${cesc("lead")}`);

        cy.get("#b_input").click({ force: true });

        // Hidden: the `<choiceInput>` takes over, and the marker is on its label.
        cy.get(`#${cesc("lead")}`).should("not.exist");
        cy.get(`#${cesc("ci")}`).should("have.css", "margin-top", "0px");
        verifyListItemMarkerSharesRowWith("item", `#${cesc("ci")}-label`);

        cy.get("#b_input").click({ force: true });

        // And back: revealing the paragraph returns the lead to it.
        cy.get(`#${cesc("lead")}`).should("have.css", "margin-top", "0px");
        cy.get(`#${cesc("ci")}`).should("have.css", "margin-top", "16px");
        verifyListItemMarkerSharesRowWith("item", `#${cesc("lead")}`);
    });

    // The lead is handed down a chain: the `<li>` picks its first visible child,
    // and a wrapper (`<div>` here, and equally a `<blockQuote>` or a
    // `<sideBySide>` panel — the components #1668 already routes the signal
    // through) forwards it to its own first visible child. Both links have to
    // apply the same visibility test; when only the outer one did, the `<p hide>`
    // one level in kept the forward and the `<answer>` behind it kept the top
    // margin the item wanted suppressed — again the `margin-top: 0px` below, not
    // the marker, is what notices.
    it("skips a child that hides itself inside a wrapper leading a list item", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="liWrapped">
        <div name="divWrapper">
          <p name="hiddenP" hide>Hidden setup text</p>
          <answer name="ansWrapped">
            <choiceInput name="ciWrapped">
              <label>Label behind a hidden paragraph</label>
              <choice credit="1">A</choice>
              <choice>B</choice>
            </choiceInput>
          </answer>
        </div>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("liWrapped")}`).should("be.visible");
        cy.get(`#${cesc("hiddenP")}`).should("not.exist");

        verifyListItemMarkerSharesRowWith(
            "liWrapped",
            `#${cesc("ciWrapped")}-label`,
        );
        cy.get(`#${cesc("ansWrapped")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );
        cy.get(`#${cesc("ansWrapped")} fieldset > legend`).should("not.exist");
    });

    // A `<sideBySide>` leading a list item takes its top-or-baseline alignment
    // from one panel — `baseline` for a paragraph, so the number lines up with
    // the text, `flex-start` for anything else. That panel has to be one that is
    // shown: a hidden panel keeps its column but puts no text in it, so a
    // `baseline` read off it lands the row's baseline on whatever the next panel
    // happens to draw. This is only visible in a browser, since where the number
    // lands is decided by CSS on the rendered item.
    it("takes a leading sideBySide's alignment from its first panel that is shown", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="liHiddenPanel">
        <sideBySide name="sbsHiddenPanel">
          <p name="hiddenPanel" hide>Hidden panel</p>
          <graph name="graphPanel" size="small"><point>(1,2)</point></graph>
        </sideBySide>
      </li>
      <li name="liShownPanel">
        <sideBySide name="sbsShownPanel">
          <p name="shownPanel">Shown panel</p>
          <graph size="small"><point>(1,2)</point></graph>
        </sideBySide>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("liShownPanel")}`).should("be.visible");
        cy.get(`#${cesc("hiddenPanel")}`).should("not.exist");

        // The hidden paragraph is skipped, so the `<graph>` decides: top-align,
        // and the panels' top edges agree.
        verifySideBySideColumnTopAlignment({
            sideBySideId: "sbsHiddenPanel",
            expectedAlignment: "flex-start",
        });

        // The control: shown, the same paragraph still reports its baseline.
        // The panels stay top-aligned all the same: the paragraph is not pushed
        // down to the bottom of the graph beside it.
        verifySideBySideColumnTopAlignment({
            sideBySideId: "sbsShownPanel",
            expectedAlignment: "baseline",
        });
        cy.get(`#${cesc("shownPanel")}`).should(($p) => {
            const graphTop = $p[0]
                .closest("li")
                .querySelector(".jxgbox")
                .getBoundingClientRect().top;
            expect(
                Math.abs($p[0].getBoundingClientRect().top - graphTop),
            ).to.be.lessThan(2.5);
        });
    });

    // Default-sized graphs (425px wide) in a `<sideBySide>` leading a list item
    // have to shrink to their panels, as they do outside a list. When the
    // panels were row flexboxes, a graph kept its natural width (a flex item's
    // `min-width: auto`) and ran into the next panel and past the right margin.
    it("shrinks default-sized graphs to fit sideBySide panels in a list item", () => {
        cy.viewport(800, 900);
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="li1">
        <sideBySide name="sbsGraphs">
          <graph name="g1" />
          <graph name="g2" />
        </sideBySide>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("g2")}`).should("be.visible");

        verifySideBySideColumnTopAlignment({
            sideBySideId: "sbsGraphs",
            expectedAlignment: "flex-start",
        });

        cy.get(`#${cesc("sbsGraphs")}`).should(($sbs) => {
            const sbsRight = $sbs[0].getBoundingClientRect().right;
            const graphs = [...$sbs[0].querySelectorAll(".jxgbox")].map((g) =>
                g.getBoundingClientRect(),
            );
            expect(graphs).to.have.length(2);
            // A bordered graph is 4px wider than its panel wherever it is
            // (its 2px border is added to a 100% width), in or out of a list;
            // the overflow this guards against was over 100px.
            const tolerancePx = 5;
            expect(graphs[0].right).to.be.at.most(graphs[1].left + tolerancePx);
            expect(graphs[1].right).to.be.at.most(sbsRight + tolerancePx);
        });
    });

    // A panel's content is stretched to the panel's width, as outside a list, so
    // a graph narrower than its panel is placed by its `horizontalAlign`
    // (centered by default). When the panels were row flexboxes, such a graph
    // sat at the panel's left edge whatever its `horizontalAlign`.
    it("places a narrow graph by its horizontalAlign in a sideBySide panel in a list item", () => {
        cy.viewport(800, 900);
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li>
        <sideBySide name="sbsAligned">
          <graph name="gCenter" width="100px" aspectRatio="1" />
          <graph name="gRight" width="100px" aspectRatio="1" horizontalAlign="right" />
        </sideBySide>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("gRight")}`).should("be.visible");

        cy.get(`#${cesc("sbsAligned")}`).should(($sbs) => {
            const [centerPanel, rightPanel] = [...$sbs[0].children].map((el) =>
                el.getBoundingClientRect(),
            );
            const center = $sbs[0]
                .querySelector(`#${cesc("gCenter")}`)
                .getBoundingClientRect();
            const right = $sbs[0]
                .querySelector(`#${cesc("gRight")}`)
                .getBoundingClientRect();
            // Both graphs are well inside their panels, so a graph left at the
            // panel's left edge is far from either expected position.
            expect(center.width).to.be.lessThan(centerPanel.width / 2);
            expect(
                Math.abs(
                    (center.left + center.right) / 2 -
                        (centerPanel.left + centerPanel.right) / 2,
                ),
                "default horizontalAlign centers the graph",
            ).to.be.lessThan(3);
            expect(
                Math.abs(right.right - rightPanel.right),
                "horizontalAlign right puts the graph at the panel's right edge",
            ).to.be.lessThan(5);
        });
    });

    // Publishing the list-item signal from a plain `<li>` for the first time
    // reaches every renderer that consumes `renderInlineForListItem`, not just
    // `<choiceInput>`. This mirrors the section path's coverage in
    // `problem.cy.js` ("untitled unboxed list items align numbering with block
    // first children") for the types where the suppression is observable.
    //
    // Each `in`/`out` pair is a real assertion: the same component outside a list
    // item keeps its default top margin, so the `0px` inside one cannot pass by
    // accident. `<div>` and `<stack>` are deliberately absent — they carry no
    // default top margin of their own, so there is nothing to assert.
    it("suppresses the first child's top margin for every block first-child type", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="liP"><p name="pIn">Paragraph first child</p></li>
      <li name="liPre"><pre name="preIn">x+y</pre></li>
      <li name="liQuote"><blockQuote name="quoteIn"><p>Quoted</p></blockQuote></li>
      <li name="liGraph"><graph name="graphIn" size="small"><point>(1,2)</point></graph></li>
      <li name="liNested"><ol name="nested"><li name="nestedLi">Nested item</li></ol></li>
    </ol>
    <p name="pOut">Paragraph outside a list</p>
    <pre name="preOut">x+y</pre>
    <blockQuote name="quoteOut"><p>Quoted</p></blockQuote>
    <graph name="graphOut" size="small"><point>(1,2)</point></graph>
    `,
                },
                "*",
            );
        });

        // A nested list as the first child renders its own markers and is not
        // disturbed by the signal (list.tsx ignores `renderInlineForListItem`).
        cy.get(`#${cesc("nestedLi")}`).should("be.visible");

        [
            ["pIn", "pOut", "16px"],
            ["preIn", "preOut", "12px"],
            ["quoteIn", "quoteOut", "16px"],
            ["graphIn", "graphOut", "12px"],
        ].forEach(([inId, outId, outsideMargin]) => {
            cy.get(`#${cesc(inId)}`).should("have.css", "margin-top", "0px");
            cy.get(`#${cesc(outId)}`).should(
                "have.css",
                "margin-top",
                outsideMargin,
            );
        });
    });

    // A non-inline `<choiceInput>` renders its label in a `<div>` wherever it
    // sits — outside any list item, in a `<problem asList>` section, and inside
    // an `<li>` but behind a leading `<p>`. The label is never a `<legend>`,
    // because deciding that per position is what left `<li><p>`, `<li><span>`
    // and `<li><em>` misaligned: those wrappers forward no signal, and the set
    // of things an author can wrap an input in has no end.
    //
    // Margin suppression is still positional, and these arms pin that: only the
    // one leading a list item loses its top margin. A gap there costs spacing,
    // not a misplaced number, which is why it is safe to leave positional.
    it("renders the label in a <div> wherever the input sits, and suppresses the top margin only for a list item's lead", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <p>
      <answer name="ansPlain">
        <choiceInput name="ciPlain">
          <label>Pick one</label>
          <choice credit="1">A</choice>
          <choice>B</choice>
        </choiceInput>
      </answer>
    </p>
    <problem>
      <task name="task1">
        <answer name="ansTask">
          <choiceInput name="ciTask">
            <label>Pick one</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </task>
    </problem>
    <ol>
      <li name="liLate">
        <p>Some intro text</p>
        <answer name="ansLate">
          <choiceInput name="ciLate">
            <label>Pick one</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("liLate")}`).should("be.visible");

        // No `<legend>` anywhere, and every label carries the same inset. The
        // 2px is what a browser's UA stylesheet gives a `<legend>`, kept so that
        // dropping the element moved no label; no spec can measure it on a real
        // `<legend>` any more, because none is rendered.
        ["ansPlain", "ansTask", "ansLate"].forEach((answerName) => {
            cy.get(`#${cesc(answerName)} fieldset > legend`).should(
                "not.exist",
            );
        });
        ["ciPlain", "ciTask", "ciLate"].forEach((inputName) => {
            cy.get(`#${cesc(inputName)}-label`)
                .should(($label) => {
                    expect($label[0].tagName, `${inputName} label`).to.equal(
                        "DIV",
                    );
                })
                .and("have.css", "padding-inline-start", "2px");
        });

        // Not a list item's lead: top margin kept.
        cy.get(`#${cesc("ansPlain")} fieldset`).should(
            "have.css",
            "margin-top",
            "16px",
        );

        // Leads a `<problem asList>` section, which suppresses it for its own
        // `::before`/grid numbering.
        cy.get(`#${cesc("ansTask")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );

        // Inside a real `<li>` but behind a leading `<p>`, so it is not the lead.
        cy.get(`#${cesc("ansLate")} fieldset`).should(
            "have.css",
            "margin-top",
            "16px",
        );
    });

    // The question this file exists to keep asking: for a labeled block
    // `<choiceInput>` leading a list item, does the marker sit on the label's
    // row — whatever the author wrapped the input in?
    //
    // A matrix over *markup shapes*, not over internal forwarding rules. Six
    // review cycles pinned the five rules the core knew about and still shipped
    // `<li><p>`, `<li><span>` and `<li><em>` broken, because a matrix over rules
    // cannot notice a missing rule. These shapes are author-visible, so a new
    // wrapper that breaks alignment shows up here as a failing row rather than as
    // a bug report.
    const WRAPPERS = [
        { name: "bare", open: "", close: "" },
        { name: "p", open: "<p>", close: "</p>" },
        { name: "span", open: "<span>", close: "</span>" },
        { name: "em", open: "<em>", close: "</em>" },
        { name: "div", open: "<div>", close: "</div>" },
        { name: "blockQuote", open: "<blockQuote>", close: "</blockQuote>" },
        { name: "stack", open: "<stack>", close: "</stack>" },
        { name: "nested p in span", open: "<span><p>", close: "</p></span>" },
        {
            name: "answer in p",
            open: "<p><answer>",
            close: "</answer></p>",
        },
    ];

    WRAPPERS.forEach(({ name, open, close }) => {
        it(`marker stays on the label's row with the input wrapped in ${name}`, () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <ol>
      <li name="item">
        ${open}<choiceInput name="input"><label>hello</label>
          <choice>1</choice>
          <choice>2</choice>
        </choiceInput>${close}
      </li>
    </ol>
    `,
                    },
                    "*",
                );
            });

            cy.get(`#${cesc("item")}`).should("be.visible");
            verifyListItemMarkerSharesRowWith(
                "item",
                `#${cesc("input")}-label`,
            );
        });
    });

    /*
     * Every assertion in this section is measured from the top of the item, and an
     * item whose leading block has not arrived yet is a one-line item whose marker
     * is at its own top however the anchor is set — so all of them pass on a page
     * that is simply not finished rendering. Not hypothetical: the `<spreadsheet>`
     * test below passed with the anchor removed until this gate went in, because a
     * spreadsheet's renderer arrives in a lazily loaded chunk and `should` retries
     * settled on the empty box standing in for it.
     *
     * Being taller than a line of text is what says the lead has arrived. Every
     * lead in this section is at least 60px tall once it is on the page.
     */
    function waitForBlockLeadToRender(liId) {
        cy.get(`#${cesc(liId)}`).should(($li) => {
            expect(
                $li[0].getBoundingClientRect().height,
                `${liId}'s leading block has rendered`,
            ).to.be.greaterThan(40);
        });
    }

    /*
     * #1673: a leading box that offers the browser no line box — a `<graph>`, an
     * `<image>`, a `<video>`, a `<tabular>` — left the item's native marker with
     * nowhere to go, and the browser drew it after all of the item's content: the
     * number for a graph landed at the *bottom* of the graph, 250px from where a
     * reader looks for it. (A leading `<spreadsheet>` is the same missing line box
     * taking its other shape; see the test after this matrix.)
     *
     * Again a matrix over author-visible markup rather than over the internal
     * rules, for the reason the wrapper matrix above gives. Each fixture carries a
     * plain-text item whose number is the reference row — see
     * `verifyListItemMarkerOnFirstRow()` for why the assertion is stated against a
     * sibling item rather than as a tolerance.
     */
    const BLOCK_LEADS = [
        {
            name: "graph",
            markup: `<graph name="lead" size="small"><point>(1,2)</point></graph>`,
            outsideMargin: "12px",
        },
        {
            name: "image",
            markup: `<image name="lead" source="./Doenet_Logo_Frontpage.png" width="200px" aspectRatio="1" decorative />`,
        },
        {
            name: "video",
            markup: `<video name="lead" youtube="tJnwPSaeuUk" width="320px"><shortDescription>A video</shortDescription></video>`,
        },
        {
            name: "tabular with a paragraph in its first cell",
            markup: `<tabular name="lead"><row><cell><p>a cell</p></cell></row></tabular>`,
        },
        {
            name: "figure",
            markup: `<figure name="lead"><graph size="small"><point>(1,2)</point></graph><caption>A graph</caption></figure>`,
            outsideMargin: "12px",
        },
        {
            name: "figure whose caption is written before its content",
            markup: `<figure name="lead"><caption>A graph</caption><graph size="small"><point>(1,2)</point></graph></figure>`,
            outsideMargin: "12px",
        },
        {
            name: "graph inside a wrapper",
            markup: `<div><graph name="lead" size="small"><point>(1,2)</point></graph></div>`,
            outsideMargin: "12px",
        },
        {
            name: "graph in a sideBySide panel",
            markup: `<sideBySide><graph name="lead" size="small"><point>(1,2)</point></graph><p>Beside it</p></sideBySide>`,
            outsideMargin: "12px",
        },
    ];

    BLOCK_LEADS.forEach(({ name, markup, outsideMargin }) => {
        it(`marker sits on the item's first row with a leading ${name}`, () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <ol>
      <li name="textItem">Plain text item</li>
      <li name="item">${markup}</li>
    </ol>
    ${outsideMargin ? markup.replace('name="lead"', 'name="outside"') : ""}
    `,
                    },
                    "*",
                );
            });

            waitForBlockLeadToRender("item");
            verifyListItemMarkerOnFirstRow("item", "textItem");

            // The number can only sit on the content's row if the content still
            // starts at the top of the item, so the lead's top margin has to be
            // suppressed as well; the copy outside the list keeps its margin, so
            // the `0px` cannot pass by accident. Asserted only on the rows whose
            // margin sits on the element the name resolves to: an `<image>`, a
            // `<video>` and a `<tabular>` carry theirs on a container div the
            // renderer owns instead, so there is nothing here to name it by.
            if (outsideMargin) {
                cy.get(`#${cesc("lead")}`).should(
                    "have.css",
                    "margin-top",
                    "0px",
                );
                cy.get(`#${cesc("outside")}`).should(
                    "have.css",
                    "margin-top",
                    outsideMargin,
                );
            }
        });
    });

    // The other shape a leading box with no line box of its own takes: instead of
    // falling through to the end of the item, the browser reserves a blank line at
    // the top of the item for the marker — which is what it does above a leading
    // `<spreadsheet>`. The number is already on the item's first row there, so the
    // matrix above would pass either way; what the anchor removes is the empty line
    // the browser had put between that number and the content (measured: 17px).
    it("removes the blank line the browser reserves above a leading spreadsheet", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="textItem">Plain text item</li>
      <li name="item"><spreadsheet name="lead" minNumRows="2" minNumColumns="2" /></li>
    </ol>
    `,
                },
                "*",
            );
        });

        waitForBlockLeadToRender("item");
        verifyListItemMarkerOnFirstRow("item", "textItem");

        cy.get(`#${cesc("lead")}`).should(($lead) => {
            const li = $lead[0].closest("li");
            const gap =
                $lead[0].getBoundingClientRect().top -
                li.getBoundingClientRect().top;
            expect(
                gap,
                "the spreadsheet starts at the top of its item, with no line reserved above it",
            ).to.be.closeTo(0, 1);
        });
    });

    // Content pulled in by a composite leads its item the same way content
    // written there does — the shape that has needed its own coverage at every
    // step of this work (#1671), because the replacements arrive as a nested
    // array and the renderer wraps them in a `<span>` of their own.
    it("marker sits on the item's first row when a composite pulls in the leading graph", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <setup><graph name="g" size="small" decorative><point>(1,2)</point></graph></setup>
    <ol>
      <li name="textItem">Plain text item</li>
      <li name="item">$g</li>
    </ol>
    `,
                },
                "*",
            );
        });

        waitForBlockLeadToRender("item");
        verifyListItemMarkerOnFirstRow("item", "textItem");
    });

    // The other half of the contract, and the half that says the fix is not an
    // unconditional "put the number at the top": a lead that *does* offer a first
    // line keeps the browser's own placement. A `<matrixInput>` is the sharp case
    // — its label sits on the matrix's last row, a whole row below the top of the
    // item — so anchoring every item's marker to its top edge fails here while
    // passing every row of the matrix above.
    it("keeps the browser's placement for a lead that offers a first line", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="textItem">Plain text item</li>
      <li name="item"><matrixInput name="mi"><label>Matrix</label></matrixInput></li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("item")}`).should("be.visible");
        verifyListItemMarkerSharesRowWith("item", `#${cesc("mi")}-label`);

        // …and that row is not the item's first one, which is what makes the
        // assertion above discriminating.
        cy.get(`#${cesc("mi")}-label`).should(($label) => {
            const li = $label[0].closest("li");
            const gap =
                $label[0].getBoundingClientRect().top -
                li.getBoundingClientRect().top;
            expect(
                gap,
                "the label is below the item's first row",
            ).to.be.greaterThan(8);
        });
    });

    // A displayed equation of several rows is a table MathJax centers on the
    // math axis, which put the item's number beside its middle row. The number
    // belongs beside the first row, as it is beside a paragraph's first line.
    // With three rows the middle one is a whole row away from the first, so the
    // marker's center cannot land in the first row by accident. The labeled
    // `<mdn>` and an `<me>` that is just an `array` are two other ways to write
    // such a table.
    [
        {
            name: "md",
            markup: `<md><mrow>a &= b</mrow><mrow>c &= d</mrow><mrow>e &= f</mrow></md>`,
        },
        {
            name: "mdn",
            markup: `<mdn><mrow>a &= b</mrow><mrow>c &= d</mrow><mrow>e &= f</mrow></mdn>`,
        },
        {
            name: "me holding an array",
            markup: `<me>\\begin{array}{c} a \\\\ b \\\\ c \\end{array}</me>`,
        },
    ].forEach(({ name, markup }) => {
        it(`marker sits beside the first row of a leading ${name}`, () => {
            cy.window().then(async (win) => {
                win.postMessage(
                    {
                        usePrototype: true,
                        doenetML: `
    <ol>
      <li name="textItem">Plain text item</li>
      <li name="item">${markup}</li>
    </ol>
    `,
                    },
                    "*",
                );
            });

            verifyListItemMarkerSharesRowWith(
                "item",
                `#${cesc("item")} mjx-itable > :first-child`,
            );
        });
    });

    // Aligning a several-row display on its first row applies to the display's
    // own table only. A matrix inside one of its rows stays centered between
    // its parentheses.
    it("a matrix in a row of a leading md stays between its parentheses", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="item"><md>
        <mrow>f(x) &= \\begin{pmatrix} a \\\\ b \\\\ c \\end{pmatrix}</mrow>
        <mrow>g &= h</mrow>
      </md></li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("item")} mjx-mtd mjx-table > mjx-itable`).should(
            ($matrix) => {
                const matrixBox = $matrix[0].getBoundingClientRect();
                const parenBoxes = [
                    ...$matrix[0].closest("mjx-mtd").querySelectorAll("mjx-mo"),
                ]
                    .map((mo) => mo.getBoundingClientRect())
                    .filter((box) => box.height > matrixBox.height / 2);
                expect(parenBoxes, "the matrix's parentheses").to.have.length(
                    2,
                );
                for (const parenBox of parenBoxes) {
                    const matrixCenter = (matrixBox.top + matrixBox.bottom) / 2;
                    const parenCenter = (parenBox.top + parenBox.bottom) / 2;
                    expect(
                        matrixCenter,
                        "matrix centered between its parentheses",
                    ).to.be.closeTo(parenCenter, 2);
                }
            },
        );
    });

    // Only a table that is the whole equation is aligned on its first row.
    // Beside other math, as in `x = \begin{array}…`, the `x =` stays beside
    // the array's middle row.
    it("math beside a leading array stays beside its middle row", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="item"><me>x = \\begin{array}{c} a \\\\ b \\\\ c \\end{array}</me></li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("item")} mjx-math > mjx-mi`).should(($x) => {
            const rows = [
                ...$x[0].parentElement.querySelector("mjx-itable").children,
            ];
            expect(rows, "the array's rows").to.have.length(3);
            const xBox = $x[0].getBoundingClientRect();
            const middleBox = rows[1].getBoundingClientRect();
            expect(
                (xBox.top + xBox.bottom) / 2,
                "x beside the array's middle row",
            ).to.be.closeTo((middleBox.top + middleBox.bottom) / 2, 2);
        });
    });

    // `<ul>` and `<ol>` share one `Li` class, so this is a guard against that
    // ever stopping being true rather than a second implementation.
    //
    // The `margin-top: 0px` is the load-bearing assertion, for the reason the
    // wrapper test above spells out: the label is a `<div>` unconditionally, so
    // the marker lands on its row whether or not this `<li>` published the
    // list-item signal at all. Measured — with the signal's effect removed the
    // marker assertion here still passes and only the margin fails.
    it("<ul> gets the same first-child alignment as <ol>", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ul>
      <li name="li1">
        <answer name="ans1">
          <choiceInput name="ci1">
            <label>Pick one</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </li>
    </ul>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("li1")}`).should("be.visible");
        verifyListItemMarkerSharesRowWith("li1", `#${cesc("ci1")}-label`);
        cy.get(`#${cesc("ans1")} fieldset`).should(
            "have.css",
            "margin-top",
            "0px",
        );
        cy.get(`#${cesc("ans1")} fieldset > legend`).should("not.exist");
    });

    // Confirms the accessible name actually resolves in the browser now that no
    // `<legend>` is rendered, not just that a `<div>` with the right id exists.
    // `aria-labelledby` outranks a `<legend>` in the accessible-name
    // computation, so this is the name a screen reader announced before the
    // `<legend>` went away too; `accessibility/basicTests.cy.js` runs axe over
    // the same shape.
    it("aria-labelledby resolves to the label <div> and its text matches the label", () => {
        cy.window().then(async (win) => {
            win.postMessage(
                {
                    usePrototype: true,
                    doenetML: `
    <ol>
      <li name="li1">
        <answer name="ans1">
          <choiceInput name="ci1">
            <label>Which of these are the variables in the problem?</label>
            <choice credit="1">A</choice>
            <choice>B</choice>
          </choiceInput>
        </answer>
      </li>
    </ol>
    `,
                },
                "*",
            );
        });

        cy.get(`#${cesc("li1")}`).should("be.visible");
        cy.get(`#${cesc("ans1")} fieldset`).should(($fieldset) => {
            const fieldset = $fieldset[0];
            const labelledBy = fieldset.getAttribute("aria-labelledby");
            expect(labelledBy, "aria-labelledby is set").to.be.a("string").and
                .not.be.empty;

            const labelIds = labelledBy.split(/\s+/);
            const labelEl = fieldset.ownerDocument.getElementById(labelIds[0]);
            expect(labelEl, "labelled element exists").to.exist;
            expect(labelEl.tagName, "labelled element is a div").to.equal(
                "DIV",
            );
            expect(labelEl.textContent).to.contain(
                "Which of these are the variables in the problem?",
            );
        });
    });
});
