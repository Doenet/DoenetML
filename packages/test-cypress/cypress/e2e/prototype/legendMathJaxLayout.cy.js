/**
 * `DoenetViewer.legendMathJaxLayout.cy.tsx` (component), ported to the
 * prototype viewer on the cells core (#2934): the two guards on a legend's
 * layout across a MathJax load (#1751).
 *
 * A legend is laid out from its labels' widths, so one with latex is laid out
 * again once MathJax is up (`graph-legend.tsx`, which waits on
 * `MathJax.startup.promise`). The two cases check that reading the promise
 * off a MathJax that is only staged, a config object, leaves the document
 * standing, and that a pass held open for a graph whose limits have since
 * changed doesn't move the legend when it finally arrives.
 *
 * The second case holds however the stale pass is stopped: by the pass's
 * own guard (`live`), or because it lays out through a ref that by then
 * holds the current graph's layout. It fails only if a stale pass places the
 * legend from the limits it closed over.
 *
 * No real MathJax is fetched. Before the page loads, a stand-in is put where
 * `loadMathJax` (`@doenet/utils`) memoizes its engine
 * (`window.__doenetMathJaxPromise`) and on `window.MathJax`, so nothing
 * reaches a CDN. With the stand-in nothing is typeset: a label shows its latex
 * source, as a board drawn mid-load does.
 */
import { loadPrototype } from "./prototype";

/** Where `loadMathJax` memoizes its promise (`mathjax-loader.ts`). */
const MATHJAX_MEMO_KEY = "__doenetMathJaxPromise";

/** Long enough to be sure a layout that should not happen has not. */
const SETTLE = 500;

/**
 * A loaded MathJax engine, for the parts of it the viewer calls. `typeset` is
 * a no-op so that JSXGraph, which calls it on the global when it draws a latex
 * label, finds something to call. The ready promise (`startup.promise`) is
 * whatever each case gives it.
 */
function fakeEngine(ready) {
    return {
        startup: { promise: ready },
        typeset: () => {},
        typesetPromise: () => Promise.resolve(),
        typesetClear: () => {},
    };
}

/** A promise and the call that resolves it with `value`. */
function deferred(value) {
    let release;
    const promise = new Promise((resolve) => {
        release = () => resolve(value);
    });
    return { promise, release };
}

/**
 * The legend's label, as a fraction of the board's height measured from its
 * top. The legend is placed relative to the graph's limits, so this says which
 * limits it was placed from. Found by the plain word its label carries beside
 * the latex, since the board's axis ticks are `.JXGtext` too.
 */
function labelHeightFraction() {
    return cy.get(".jxgbox").then(($board) => {
        const board = $board[0].getBoundingClientRect();
        return cy.contains(".jxgbox .JXGtext", "curve").then(($label) => {
            const label = $label[0].getBoundingClientRect();
            return (label.top - board.top) / board.height;
        });
    });
}

/**
 * A boxed legend with a latex label, on a graph whose top edge a button raises
 * from 10 to 100.
 *
 * An upper legend sits at 95% of the way up whatever the graph's limits are,
 * so it stays put in pixels when they change, unless it is placed from limits
 * that are no longer current. Placed from `ymax="10"` on a graph now running
 * to 100, `legendY` of 9 lands 17% of the way up instead of 95%. Read down
 * from the board's top, as `labelHeightFraction` reads it, that is 0.80 rather
 * than the near-zero an upper legend gives.
 */
const LEGEND_DOC = `
<number name="top">10</number>
<updateValue name="grow" target="$top" newValue="100" type="number">
  <label>grow</label>
</updateValue>
<graph xMin="-10" xMax="10" yMin="-10" yMax="$top">
  <function name="f">x^2</function>
  <legend boxed>
    <label forObject="$f">curve <m>f(x)</m></label>
  </legend>
</graph>
`;

describe("legend layout across a MathJax load (#1751)", () => {
    it("draws a legend with latex while MathJax is still loading", () => {
        const engine = fakeEngine(Promise.resolve());
        const load = deferred(engine);
        cy.clearIndexedDB();
        cy.visit("/", {
            onBeforeLoad(win) {
                win[MATHJAX_MEMO_KEY] = load.promise;
                // What the loader stages on `window.MathJax` before the
                // engine's script runs: a plain config object, with no
                // `startup`. Reading `MathJax.startup.promise` off it throws,
                // which in `DoenetViewer` once took the whole document down.
                win.MathJax = { tex: { inlineMath: [["\\(", "\\)"]] } };
            },
        });
        loadPrototype(LEGEND_DOC);

        cy.get(".jxgbox").should("exist");
        cy.contains(".jxgbox .JXGtext", "curve").should("be.visible");
        // The document is still standing, and so is the legend: a renderer
        // that throws is replaced by an error box, though the objects it drew
        // on the board before it threw stay there.
        cy.get("button").contains("grow").should("be.visible");
        cy.contains("could not be shown").should("not.exist");

        cy.window().then((win) => {
            win.MathJax = engine;
            load.release();
        });
        // And the legend is laid out where an upper legend belongs.
        labelHeightFraction().should("be.lessThan", 0.4);
    });

    it("ignores a layout pass whose graph limits are no longer current", () => {
        const stale = deferred();
        const engine = fakeEngine(stale.promise);
        cy.clearIndexedDB();
        cy.visit("/", {
            onBeforeLoad(win) {
                win[MATHJAX_MEMO_KEY] = Promise.resolve(engine);
                win.MathJax = engine;
            },
        });
        loadPrototype(LEGEND_DOC);

        cy.get(".jxgbox").should("exist");
        cy.contains(".jxgbox .JXGtext", "curve").should("be.visible");

        // The first layout pass is held open on `stale`. Hand every later
        // pass a ready engine, so the one the raised graph schedules runs at
        // once and only the held pass is left waiting.
        cy.window().then(() => {
            engine.startup = { promise: Promise.resolve() };
        });

        cy.get("button").contains("grow").click();

        // Redrawn for the raised graph: still 95% of the way up it.
        labelHeightFraction().should("be.lessThan", 0.4);
        cy.contains("could not be shown").should("not.exist");

        // Now let the pass scheduled for the old graph arrive. Applied, it
        // would place the legend from limits running to 10 on a graph running
        // to 100, 80% of the way down the board.
        cy.window().then(() => stale.release());
        cy.wait(SETTLE);
        labelHeightFraction().should("be.lessThan", 0.4);
    });
});
