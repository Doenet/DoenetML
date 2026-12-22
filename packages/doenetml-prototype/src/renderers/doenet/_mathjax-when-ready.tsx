import React from "react";
import { MathJax, MathJaxBaseContext } from "better-react-mathjax";

/**
 * The page's MathJax contexts whose MathJax has started: math drawn under
 * one of these is typeset at once.
 */
const started = new WeakSet<object>();

/** The parts of a started MathJax 3/4 an `immediate` typeset uses. */
type StartedMathJax = {
    typeset(nodes: HTMLElement[]): void;
    typesetPromise(nodes: HTMLElement[]): Promise<void>;
    typesetClear(nodes: HTMLElement[]): void;
};

/** Each started context's MathJax, so an `immediate` typeset need not wait. */
const startedMathJax = new WeakMap<object, StartedMathJax>();

/**
 * How long an `immediate` typeset may take (ms) before the math is typeset
 * asynchronously for the rest of the edit, as `DoenetViewer`'s
 * `DynamicMath`: about a frame.
 */
const IMMEDIATE_BUDGET_MS = 12;

/**
 * better-react-mathjax's `<MathJax inline dynamic>`, drawn once the page's
 * MathJax has started. Until then, the same span with the LaTeX as text,
 * which is what `<MathJax>` shows before it typesets; with no MathJax
 * context at all, always that.
 *
 * `<MathJax>` typesets its element when MathJax's startup promise settles.
 * If the element is taken away before that (a host draws a second document
 * in place while MathJax is still loading), the library typesets `null`
 * and throws an uncaught "Typesetting failed". Math drawn after startup is
 * typeset within the same task, so it cannot be taken away first.
 */
export function MathJaxWhenReady({
    children,
    onTypeset,
    immediate = false,
}: {
    children: string;
    /** Called once MathJax has typeset it. */
    onTypeset?: () => void;
    /**
     * For an expression with an input being edited in it, as
     * `DoenetViewer`'s `DynamicMath`: typeset synchronously in the layout
     * phase, so the new output is drawn in the same frame as the keystroke.
     * One that takes longer than a frame goes back to the asynchronous
     * typeset until `immediate` is withdrawn.
     */
    immediate?: boolean;
}) {
    const context = React.useContext(MathJaxBaseContext);
    // Without a MathJax context (no page MathJax) the LaTeX stays text:
    // `<MathJax>` would throw.
    const [ready, setReady] = React.useState(
        () => !!context && started.has(context),
    );
    React.useEffect(() => {
        if (ready || !context) return;
        let live = true;
        context.promise
            .then((mathJax) =>
                "startup" in mathJax
                    ? mathJax.startup.promise.then(() => {
                          if ("typeset" in mathJax) {
                              startedMathJax.set(
                                  context,
                                  mathJax as unknown as StartedMathJax,
                              );
                          }
                      })
                    : undefined,
            )
            .then(() => {
                started.add(context);
                if (live) setReady(true);
            })
            // A MathJax that fails to load leaves the LaTeX as text.
            .catch(() => {});
        return () => {
            live = false;
        };
    }, [context, ready]);

    // Too slow once this edit: asynchronous until the edit ends.
    const [overBudget, setOverBudget] = React.useState(false);
    if (!immediate && overBudget) {
        setOverBudget(false);
    }
    const mathJax = context ? startedMathJax.get(context) : undefined;

    if (!ready) {
        return <span style={{ display: "inline" }}>{children}</span>;
    }
    // Too slow, it stays the same span, typeset asynchronously: handing
    // it to `<MathJax>` in the commit that typeset it synchronously left
    // the library's typeset with no effect, the LaTeX shown as text.
    if (immediate && mathJax) {
        return (
            <ImmediateMath
                mathJax={mathJax}
                onTypeset={onTypeset}
                deferred={overBudget}
                onOverBudget={() => setOverBudget(true)}
            >
                {children}
            </ImmediateMath>
        );
    }
    return (
        <MathJax inline dynamic onTypeset={onTypeset}>
            {children}
        </MathJax>
    );
}

/**
 * The math typeset synchronously, in the layout phase, each time it
 * changes, or, `deferred`, asynchronously. Its span's content is MathJax's
 * alone: React draws it empty and this puts the LaTeX in and typesets it.
 */
function ImmediateMath({
    children,
    mathJax,
    onTypeset,
    deferred,
    onOverBudget,
}: {
    children: string;
    mathJax: StartedMathJax;
    onTypeset?: () => void;
    deferred: boolean;
    onOverBudget: () => void;
}) {
    const ref = React.useRef<HTMLSpanElement>(null);
    const onTypesetRef = React.useRef(onTypeset);
    onTypesetRef.current = onTypeset;
    const onOverBudgetRef = React.useRef(onOverBudget);
    onOverBudgetRef.current = onOverBudget;
    React.useLayoutEffect(() => {
        const element = ref.current;
        if (!element) return;
        if (deferred) {
            // As `DoenetViewer`'s `DynamicMath`: the new LaTeX is typeset in
            // a hidden buffer on the page, and what it showed stays until
            // the output is moved in. MathJax's record of the buffer's math
            // is dropped while the output is still in it.
            let live = true;
            const buffer = document.createElement("span");
            buffer.setAttribute("aria-hidden", "true");
            Object.assign(buffer.style, {
                position: "absolute",
                visibility: "hidden",
                left: "-9999px",
                top: "0",
            });
            buffer.textContent = children;
            document.body.appendChild(buffer);
            mathJax
                .typesetPromise([buffer])
                .then(() => {
                    mathJax.typesetClear([buffer]);
                    if (live) {
                        mathJax.typesetClear([element]);
                        element.replaceChildren(...buffer.childNodes);
                        onTypesetRef.current?.();
                    }
                })
                .catch(() => {})
                .finally(() => buffer.remove());
            return () => {
                live = false;
            };
        }
        const start = performance.now();
        try {
            mathJax.typesetClear([element]);
            element.textContent = children;
            mathJax.typeset([element]);
        } catch {
            // MathJax can't typeset synchronously (a font or an extension
            // still loading): the asynchronous typeset takes over.
            onOverBudgetRef.current();
            return;
        }
        onTypesetRef.current?.();
        if (performance.now() - start > IMMEDIATE_BUDGET_MS) {
            onOverBudgetRef.current();
        }
    }, [children, mathJax, deferred]);
    React.useLayoutEffect(() => {
        const element = ref.current;
        return () => {
            if (element) mathJax.typesetClear([element]);
        };
    }, [mathJax]);
    return <span ref={ref} style={{ display: "inline" }} />;
}
