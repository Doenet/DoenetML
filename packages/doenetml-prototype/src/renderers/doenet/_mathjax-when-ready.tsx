import React from "react";
import { MathJax, MathJaxBaseContext } from "better-react-mathjax";

/**
 * The page's MathJax contexts whose MathJax has started: math drawn under
 * one of these is typeset at once.
 */
const started = new WeakSet<object>();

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
}: {
    children: string;
    /** Called once MathJax has typeset it. */
    onTypeset?: () => void;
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
                "startup" in mathJax ? mathJax.startup.promise : undefined,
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

    if (!ready) {
        return <span style={{ display: "inline" }}>{children}</span>;
    }
    return (
        <MathJax inline dynamic onTypeset={onTypeset}>
            {children}
        </MathJax>
    );
}
