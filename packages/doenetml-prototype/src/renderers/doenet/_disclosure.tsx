import React from "react";
import { useT } from "../../i18n";

/**
 * The control that opens and closes a disclosure (a collapsible section or
 * aside, a hint, a solution), drawn as `DoenetViewer`'s `DisclosureButton`:
 * a native `<button type="button">`, so Enter and Space fire its `click`
 * and it is a tab stop of its own (`tabIndex` 0, for Safari). Its state is
 * `aria-expanded`; `aria-controls` names `contentId` only while the content
 * is drawn. MathJax makes each expression it typesets a tab stop, which
 * inside a button would be a second stop on the same control, so typeset
 * math in it is kept out of the tab order (#2927).
 */
export function DisclosureButton({
    open,
    contentId,
    children,
    ...rest
}: {
    open: boolean;
    contentId: string | undefined;
    children: React.ReactNode;
} & Omit<
    React.ButtonHTMLAttributes<HTMLButtonElement>,
    "type" | "aria-expanded" | "aria-controls"
> &
    Record<`data-${string}`, string>) {
    const ref = React.useRef<HTMLButtonElement>(null);
    React.useEffect(() => {
        const root = ref.current;
        if (!root) return;
        const untab = () =>
            root
                .querySelectorAll('[tabindex]:not([tabindex="-1"])')
                .forEach((node) => {
                    if (node.tagName.startsWith("MJX-")) {
                        node.setAttribute("tabindex", "-1");
                    }
                });
        untab();
        const observer = new MutationObserver(untab);
        observer.observe(root, {
            childList: true,
            subtree: true,
            attributes: true,
            attributeFilter: ["tabindex"],
        });
        return () => observer.disconnect();
    }, []);
    return (
        <button
            ref={ref}
            type="button"
            tabIndex={0}
            aria-expanded={open}
            aria-controls={open ? contentId : undefined}
            {...rest}
        >
            {children}
        </button>
    );
}

/**
 * The words after a disclosure's heading, "(click to open)" or "(click to
 * close)", as `DoenetViewer`'s `clickToToggleLabel`. They are hidden from
 * the button's name, which its `aria-expanded` already gives, unless
 * `inName` (a heading with no other text).
 */
export function ClickToToggle({
    open,
    inName = false,
}: {
    open: boolean;
    inName?: boolean;
}) {
    const t = useT();
    return (
        <span aria-hidden={inName ? undefined : "true"}>
            {open
                ? t("collapsible-click-to-close", undefined, "(click to close)")
                : t("collapsible-click-to-open", undefined, "(click to open)")}
        </span>
    );
}
