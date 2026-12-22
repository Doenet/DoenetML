import type { Plugin as PostcssPlugin, Rule } from "postcss";

/** The class the bundle gives every container it draws into
 * (`CONTAINER_CLASS` in standalone/index.tsx). */
const CONTAINER = ".doenet-standalone";

/**
 * Every rule of the stylesheet limited to the bundle's containers, so a host
 * page that loads it is not restyled: a selector of the page itself (`html`,
 * `body`, `:root`, `:host`) becomes the container, and any other is limited
 * to its descendants. `:where` adds no specificity, so the rules win and lose
 * against each other as before. Keyframes are left as they are.
 */
export function scopeToContainer(): PostcssPlugin {
    const scope = (selector: string) => {
        const page = /^(html|body|:root|:host)\b/;
        if (page.test(selector)) {
            const rest = selector.replace(page, "").trim();
            return rest ? `${CONTAINER} ${rest}` : CONTAINER;
        }
        return `:where(${CONTAINER}) ${selector}`;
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
                rule.selectors = rule.selectors.map(scope);
            });
        },
    };
}
