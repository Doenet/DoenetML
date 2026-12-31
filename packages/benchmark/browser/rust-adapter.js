// Installed into the prototype viewer's page (rust-viewer/) after it loads,
// on the Rust core or, as the bench's `cells-prototype` core, the cells core
// behind its bridge (`?core=cells`): the same `window.__bench` protocol as
// js.html, over the page's `window.__rust` hook. Actions go through the
// viewer's store, as its renderers send them, under the prototype's action
// names (a point's `move`, a text input's `updateImmediateValue`, a math
// input's `updateValue`); the Rust core has no math input and no answer, so
// typing into one or submitting one is a gap there.
(() => {
    function nextPaint() {
        return new Promise((ok) =>
            requestAnimationFrame(() => setTimeout(ok, 0)),
        );
    }
    function nextFrame() {
        return new Promise((ok) =>
            requestAnimationFrame(() => ok(performance.now())),
        );
    }
    function board() {
        return Object.values(window.JXG?.boards ?? {})[0] ?? null;
    }
    /** The visible JSXGraph point drawn nearest user coordinates `xy` on
     * board `b`, to the pixel; at one place the largest, the marker the
     * reader sees rather than a polygon's or segment's vertex under it, and
     * among those the later, drawn on top and grabbed by the pointer. As
     * js.html's. */
    function nearestDrawnPoint(b, xy) {
        const c = new window.JXG.Coords(window.JXG.COORDS_BY_USER, xy, b)
            .scrCoords;
        let best = null;
        let bestD = Infinity;
        let bestSize = -1;
        for (const o of b.objectsList) {
            if (
                o.elType !== "point" ||
                o.visProp.fillopacity === 0 ||
                !o.visProp.visible ||
                !o.rendNode
            )
                continue;
            const d = Math.round(
                Math.hypot(
                    o.coords.scrCoords[1] - c[1],
                    o.coords.scrCoords[2] - c[2],
                ),
            );
            const size = Number(o.visProp.size) || 0;
            if (d < bestD || (d === bestD && size >= bestSize)) {
                best = o;
                bestD = d;
                bestSize = size;
            }
        }
        return best;
    }
    /** Whether the page runs the cells core; read once the page's hook is
     * there, which may be after this adapter is installed. */
    function cells() {
        return window.__rust?.coreType === "cells";
    }
    window.__bench = {
        ready: false,
        get core() {
            return cells() ? "cells-prototype" : "rust";
        },
        /** Text to first render: the core's first flat DAST, then the board or the document on the page. */
        async load(text, waitFor = {}) {
            while (!window.__rust)
                await new Promise((ok) => setTimeout(ok, 20));
            const t0 = (this.loadStart = performance.now());
            await window.__rust.loadSource(text);
            // On the cells core the elements have their name paths as ids,
            // as in the JS viewer, so it waits for the same element; the
            // Rust core's do not, so a fixture without a board waits there
            // for the rendered document.
            const present = () =>
                waitFor.board || waitFor.inGraph
                    ? (board()?.objectsList?.length ?? 0) > 0
                    : cells() && waitFor.id
                      ? document.getElementById(waitFor.id) !== null
                      : document.querySelector("#root .doenet-document") !==
                        null;
            while (!present()) {
                if (window.__rust.renderError)
                    throw new Error(
                        "viewer error: " + window.__rust.renderError,
                    );
                await nextPaint();
            }
            await nextPaint();
            this.ready = true;
            return performance.now() - t0;
        },
        /**
         * Client coordinates of a named point as drawn: the centre of the
         * SVG node of the visible JSXGraph point at the coordinates the
         * core gives it when it is located, read each frame. The JS
         * viewer's adapter reads its point the same way, so a drag's
         * latency is, in both, the frame the dragged point is drawn at its
         * new place, whether JSXGraph or the core's answer put it there.
         * Each located point is kept by name for `position`.
         */
        async locate(name) {
            const b = board();
            if (!b) return null;
            const idx = await window.__rust.resolve(name);
            const xy = idx === -1 ? null : window.__rust.pointCoords(idx);
            if (!xy) return null;
            const el = nearestDrawnPoint(b, xy);
            if (!el) return null;
            (this._pts ??= new Map()).set(name, { board: b, el });
            return this.position(name);
        },
        position(name) {
            const p = this._pts?.get(name);
            if (!p?.el?.rendNode) return null;
            p.board.containerObj.scrollIntoView({ block: "center" });
            const r = p.el.rendNode.getBoundingClientRect();
            return [r.left + r.width / 2, r.top + r.height / 2];
        },
        async act(step) {
            const componentIdx = await window.__rust.resolve(step.target);
            if (componentIdx === -1)
                throw new Error(`target ${step.target} did not resolve`);
            const component = window.__rust.componentType(componentIdx);
            const call = (actionName, args) =>
                window.__rust.dispatch({
                    component,
                    actionName,
                    componentIdx,
                    ...(args ? { args } : {}),
                });
            switch (step.action) {
                case "movePoint":
                    return call("move", { x: step.x, y: step.y });
                case "updateValue":
                    if (component === "textInput") {
                        await call("updateImmediateValue", {
                            text: step.value,
                        });
                        return call("updateValue");
                    }
                    if (cells() && component === "mathInput")
                        return call("updateValue", { text: step.value });
                    throw new Error(
                        `unsupported: typing into a ${component} (the Rust core has no mathInput)`,
                    );
                case "submitAnswer":
                    if (cells()) return call("submitAnswer");
                    throw new Error("unsupported: the Rust core has no answer");
                case "triggerActions":
                    // A button's click, as the prototype's button sends it.
                    if (cells()) return call("triggerActions", {});
                    throw new Error(
                        "unsupported: the Rust core has no triggerActions",
                    );
                default:
                    throw new Error(
                        `unsupported action ${step.action} in the ${this.core} core`,
                    );
            }
        },
        /** Where the load's time went in the worker (the cells core
         * only), else null. */
        loadBreakdown() {
            return cells() ? window.__rust.loadTimings() : null;
        },
        /** Each tick since the last call, split into core, bridge, worker
         * hop, React and redraw (the cells core only). */
        breakdown() {
            return cells() ? window.__rust.tickSamples() : [];
        },
        async clearSamples() {
            if (cells()) await window.__rust.tickSamples();
        },
        nextFrame,
        nextPaint,
    };
})();
