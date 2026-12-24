import type { AtRule, Plugin as PostcssPlugin } from "postcss";

/**
 * Each `@font-face` of the stylesheet with its WOFF2 source (its WOFF
 * where it has no WOFF2) and its `local()` names only. A library build
 * inlines every font a stylesheet names, and a browser fetches one:
 * MathQuill's Symbola in its EOT, TrueType and SVG forms as well is 2.1 MB
 * of the bundle's stylesheet that no browser this bundle runs in reads, and
 * its WOFF another 272 KB beside the WOFF2 every one of them reads, in the
 * stylesheet that holds up the bundle until it has loaded.
 */
export function modernFonts(): PostcssPlugin {
    const legacy = /format\(["'](?:truetype|svg|embedded-opentype)["']\)/;
    const woff2 = /format\(["']woff2["']\)/;
    const woff = /format\(["']woff["']\)/;
    return {
        postcssPlugin: "modern-fonts",
        AtRule: {
            "font-face": (rule: AtRule) => {
                rule.walkDecls("src", (decl) => {
                    let kept = decl.value
                        .split(/,(?![^(]*\))/)
                        .map((s) => s.trim())
                        .filter(
                            (s) =>
                                /^local\(/.test(s) ||
                                (/format\(/.test(s) && !legacy.test(s)),
                        );
                    if (kept.some((s) => woff2.test(s)))
                        kept = kept.filter((s) => !woff.test(s));
                    if (kept.some((s) => !/^local\(/.test(s)))
                        decl.value = kept.join(", ");
                    else decl.remove();
                });
            },
        },
    };
}
