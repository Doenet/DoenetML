import type { AtRule, Plugin as PostcssPlugin } from "postcss";

/**
 * Each `@font-face` of the stylesheet with its WOFF2 and WOFF sources and
 * its `local()` names only. A library build inlines every font a
 * stylesheet names, and a browser fetches one: MathQuill's Symbola in
 * its EOT, TrueType and SVG forms as well is 2.1 MB of the bundle's
 * stylesheet that no browser this bundle runs in reads.
 */
export function modernFonts(): PostcssPlugin {
    const legacy = /format\(["'](?:truetype|svg|embedded-opentype)["']\)/;
    return {
        postcssPlugin: "modern-fonts",
        AtRule: {
            "font-face": (rule: AtRule) => {
                rule.walkDecls("src", (decl) => {
                    const kept = decl.value
                        .split(/,(?![^(]*\))/)
                        .map((s) => s.trim())
                        .filter(
                            (s) =>
                                /^local\(/.test(s) ||
                                (/format\(/.test(s) && !legacy.test(s)),
                        );
                    if (kept.some((s) => !/^local\(/.test(s)))
                        decl.value = kept.join(", ");
                    else decl.remove();
                });
            },
        },
    };
}
