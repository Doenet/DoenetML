import React from "react";

/** Elements an explicit `tabindex` puts in the tab order. */
const TAB_STOP_SELECTOR = '[tabindex]:not([tabindex="-1"])';

/** MathJax's own elements' tag names, all `mjx-…`. */
const MATHJAX_TAG_PREFIX = "MJX-";

/** MathJax's tab stops under `root` made focusable but not tabbable. */
function untabMathJax(root: Element) {
    root.querySelectorAll(TAB_STOP_SELECTOR).forEach((node) => {
        if (node.tagName.startsWith(MATHJAX_TAG_PREFIX)) {
            node.setAttribute("tabindex", "-1");
        }
    });
}

/**
 * MathJax's output under `ref` kept out of the tab order, as
 * `DoenetViewer`'s graph keeps it: MathJax's explorer gives each
 * expression `tabindex="0"`, but math on a board (a label) is part of a
 * picture the graph as a whole names, and a decorative graph is hidden
 * from screen readers, so a tab stop there lands on nothing a keyboard
 * user can act on. Only MathJax's elements are changed: JSXGraph's and an
 * input's own stops stay. Math typeset later (a label JSXGraph re-texts,
 * the explorer putting its stop back) is caught by an observer, which
 * settles after one pass since `-1` is no longer a stop.
 */
export function useMathJaxOutOfTabOrder(ref: React.RefObject<Element | null>) {
    React.useEffect(() => {
        const root = ref.current;
        if (!root) return;
        untabMathJax(root);
        const observer = new MutationObserver(() => untabMathJax(root));
        observer.observe(root, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ["tabindex"],
        });
        return () => observer.disconnect();
    }, [ref]);
}
