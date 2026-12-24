import type * as JSG from "jsxgraph";

type PageMathJax = {
    startup?: { promise?: Promise<unknown> };
    typesetPromise?: (nodes: HTMLElement[]) => Promise<unknown>;
};

/** How often (ms), and for how long, to look for the page's MathJax. */
const LOOK_EVERY_MS = 100;
const LOOK_FOR_MS = 60_000;

let started: Promise<PageMathJax | undefined> | null = null;

/**
 * The page's MathJax once it has started. Until its script has run,
 * `window.MathJax` is the configuration the page set (`loader`, `tex`,
 * `output`), with no startup to wait for. The script replaces it with
 * MathJax itself, whose `startup.promise` settles once it can typeset; an
 * early one, from before its typesetting is defined, may never settle.
 * Undefined if no MathJax starts within a minute.
 */
function pageMathJaxStarted(): Promise<PageMathJax | undefined> {
    started ??= new Promise<PageMathJax | undefined>((resolve) => {
        const since = Date.now();
        const look = () => {
            const mathJax = (globalThis as { MathJax?: PageMathJax }).MathJax;
            // Its typesetting is defined once its startup has loaded it;
            // its startup promise is replaced as startup goes on, so the
            // one to wait for is the one it has then.
            if (mathJax?.typesetPromise && mathJax.startup?.promise) {
                mathJax.startup.promise.then(
                    () => resolve(mathJax),
                    () => resolve(undefined),
                );
            } else if (Date.now() - since > LOOK_FOR_MS) {
                resolve(undefined);
            } else {
                setTimeout(look, LOOK_EVERY_MS);
            }
        };
        look();
    }).then((mathJax) => {
        // None started: look again for the next text.
        if (!mathJax) started = null;
        return mathJax;
    });
    return started;
}

/** The texts' elements already observed for a change of size. */
const observed = new WeakSet<HTMLElement>();

type DrawnText = JSG.Text & {
    rendNode?: HTMLElement;
    size: number[];
    needsUpdate: boolean;
    updateRenderer(): unknown;
};

/**
 * Typeset a board text that holds math, then measure it again, so it is
 * placed by its anchor, and caught by a pointer, at its typeset size.
 *
 * JSXGraph typesets a `useMathJax` text with MathJax's synchronous
 * `typeset` as it draws it, and measures it a tick later. With the page's
 * MathJax 4 that measures the raw TeX (`\(t_{b}\)`, 39px for an 11px
 * label); when MathJax has not started yet, on a fast load, it typesets
 * nothing, and the text is typeset later by MathJax's own first pass
 * over the page, still at the raw TeX's size. A centred label then
 * spreads its hit area over what is next to it, so a drag that starts on
 * a point beside it moves nothing.
 *
 * Here the text is typeset once MathJax has started, and measured again
 * whenever it is drawn at another size. A text already typeset has
 * nothing left to typeset.
 */
export function typesetBoardText(text: JSG.Text | null | undefined) {
    const drawn = text as DrawnText | null | undefined;
    const node = drawn?.rendNode;
    if (!drawn || !node) {
        return;
    }
    const measure = () => {
        const size = [node.offsetWidth, node.offsetHeight];
        if (size[0] === drawn.size[0] && size[1] === drawn.size[1]) {
            return;
        }
        drawn.size = size;
        drawn.needsUpdate = true;
        drawn.updateRenderer();
    };
    // Measured again whenever it is drawn at another size: typeset by
    // MathJax's own first pass over the page (a second before its startup
    // settles, on a cold load), or by the typeset below, or once its fonts
    // load. One text is observed once.
    if (typeof ResizeObserver === "function" && !observed.has(node)) {
        const observer = new ResizeObserver(() => {
            if (!node.isConnected) {
                observer.disconnect();
                observed.delete(node);
                return;
            }
            measure();
        });
        observer.observe(node);
        observed.add(node);
    }
    pageMathJaxStarted()
        .then((mathJax) => {
            if (!node.isConnected || !mathJax?.typesetPromise) {
                return;
            }
            return mathJax.typesetPromise([node]).then(() => {
                if (node.isConnected) {
                    measure();
                }
            });
        })
        .catch(() => {});
}
