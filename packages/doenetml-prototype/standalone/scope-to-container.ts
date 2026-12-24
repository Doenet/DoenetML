import type { Plugin as PostcssPlugin, Rule } from "postcss";

/** The class the bundle gives every container it draws into
 * (`CONTAINER_CLASS` in standalone/index.tsx). */
const CONTAINER = ".doenet-standalone";

/** What the viewer draws into `document.body` itself, outside any
 * container: the virtual keyboard's tray (`virtual-keyboard`'s
 * keyboard-tray.tsx portals it there), one for every viewer on the page.
 * The stylesheet reaches it as it reaches a container. */
export const PORTAL_ROOTS = ["#virtual-keyboard-tray"];

/** The rules that reach into a portal root as well as a container: those
 * naming the keyboard's own classes, and the icons on its keys. Only these,
 * since every other rule of the stylesheet would carry the roots' longer
 * scope for nothing. */
const IN_PORTAL = /keyboard|svg-inline--fa/;

/**
 * Every rule of the stylesheet limited to the bundle's containers, so a host
 * page that loads it is not restyled: a selector of the page itself (`html`,
 * `body`, `:root`, `:host`) becomes the container, and any other is limited
 * to its descendants. The keyboard tray, drawn into the page's body
 * (`PORTAL_ROOTS`), is reached as a container is: its own rules are left as
 * they are, and the keyboard's other rules reach into it. `:where` adds no specificity, so the rules win and lose
 * against each other as before. Keyframes are left as they are.
 */
export function scopeToContainer(): PostcssPlugin {
    const roots = [CONTAINER, ...PORTAL_ROOTS].join(", ");
    const portals = PORTAL_ROOTS.join(", ");
    // A selector that starts at a portal root: the root is the bundle's own
    // element, so the rule is left as it is.
    const atPortal = (selector: string) =>
        PORTAL_ROOTS.some(
            (root) =>
                selector.startsWith(root) &&
                !/[\w-]/.test(selector.charAt(root.length)),
        );
    const scope = (selector: string): string[] => {
        const page = /^(html|body|:root|:host)\b/;
        if (page.test(selector)) {
            const rest = selector.replace(page, "").trim();
            // The page itself (the theme's variables, the base font) reaches
            // a portal root too, with no specificity, so its own rules win
            // over what the page's give it.
            return rest
                ? [`${CONTAINER} ${rest}`]
                : [CONTAINER, `:where(${portals})`];
        }
        if (atPortal(selector)) return [selector];
        return [
            `:where(${IN_PORTAL.test(selector) ? roots : CONTAINER}) ${selector}`,
        ];
    };
    return {
        postcssPlugin: "scope-to-container",
        OnceExit(root) {
            root.walkRules((rule: Rule) => {
                const parent = rule.parent;
                if (
                    parent?.type === "atrule" &&
                    /keyframes$/.test((parent as any).name)
                ) {
                    return;
                }
                rule.selectors = rule.selectors.flatMap(scope);
            });
        },
    };
}
