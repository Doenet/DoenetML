/**
 * An image's author and license attribution, a copy of the current
 * viewer's (`Viewer/renderers/image.tsx`: `renderImageAttribution` and
 * its helpers), drawn at the bottom of the image's description. Its words
 * are `@doenet/i18n`'s `image-attribution-*` messages, in English the
 * current viewer's.
 */
import React from "react";
import type { Translator } from "../../i18n";
import {
    getMediaLicenseDisplay,
    type MediaLicenseKind,
    type CreativeCommonsVersion,
    toNumberOrNaN,
} from "@doenet/utils";
import { asArray } from "./_view-values";

/** A license resolved into the pieces the attribution sentence needs. */
type AttributionLicense = {
    /** Phrasing kind; `"generic"` covers the preliminary `licenseName` fallback. */
    kind: MediaLicenseKind | "generic";
    /** Display label (the linked text), including the CC version where relevant. */
    label: string;
    /** License URL, or `null` when none is known. */
    url: string | null;
};

/**
 * Whether `url` is safe to place in an `href`. Authors supply the attribution
 * URLs (`originalUrl`, `authorUrl`, and the fallback `licenseUrl`), so guard
 * against script-bearing schemes (`javascript:`, `data:`, `vbscript:`, …) that
 * could run on click. Whitespace and ASCII control characters are stripped
 * first so obfuscated schemes (e.g. `java\tscript:`) cannot slip through. A URL
 * with no scheme (relative or protocol-relative) is treated as safe.
 */
function isSafeHref(url: string): boolean {
    const stripped = url.replace(/[\u0000-\u001f\u007f\s]/g, "").toLowerCase();
    const schemeMatch = stripped.match(/^([a-z][a-z0-9+.-]*):/);
    if (!schemeMatch) {
        return true;
    }
    const scheme = schemeMatch[1];
    return scheme === "http" || scheme === "https" || scheme === "mailto";
}

/**
 * Render `text` as an external link when `url` is given and safe, otherwise as
 * a plain `<span>`. Shared by the attribution's subject, author, and license
 * nodes so the link-or-span branching lives in one place. `key` is for use in
 * lists.
 */
function maybeLink(
    text: React.ReactNode,
    url: string | null | undefined,
    key?: number,
): React.ReactNode {
    return url && isSafeHref(url) ? (
        <a key={key} href={url} target="_blank" rel="noopener noreferrer">
            {text}
        </a>
    ) : (
        <span key={key}>{text}</span>
    );
}

/**
 * Render the author/license attribution shown at the bottom of the image's
 * description content (so it appears in the same info popover/`<details>` UI as
 * an authored `<description>`), or `null` when there is nothing to attribute.
 *
 * The text follows Creative Commons' recommended practice of a single
 * self-describing credit sentence (rather than a `label: value` line or a
 * separate heading). Following the TASL convention (Title, Author, Source,
 * License), the subject is the quoted `imageName` when supplied, otherwise the
 * generic word "Image"; it links to the source (`originalUrl`), and the author
 * name links to `authorUrl` (e.g. the author's profile). The two links are
 * independent — each name carries its own URL — so there is no contention when
 * both are supplied. The license clause is phrased by kind so each reads
 * naturally:
 *   - Creative Commons: "is licensed under a <name> <version> license"
 *   - other licenses (MIT, Apache, GFDL, …): "is licensed under the <name>"
 *     (their names already contain the word "License"/"Licence")
 *   - public domain (CC0, PDM): "is in the public domain (<name>)"
 * Dual licensing (two codes) joins the licenses with "or" since the reuser may
 * choose either. License info is resolved from `licenseCodes` + `licenseVersion`
 * via `@doenet/utils`; when no codes are given, the `licenseNames`/`licenseUrls`
 * fallback is shown with generic phrasing.
 */
/** Where a node goes in a translated string: a private-use mark the
 * translator passes through, split back out by `fill`. */
const OPEN = "\uE000";
const CLOSE = "\uE001";

/** The marker that stands for placeable `name` in a message. */
function mark(name: string): string {
    return OPEN + name + CLOSE;
}

/** Markers for each of these placeables, as a message's arguments. */
function marks(...names: string[]): Record<string, string> {
    return Object.fromEntries(names.map((name) => [name, mark(name)]));
}

/** A translated message with its markers replaced by these nodes. */
function fill(
    text: string,
    nodes: Record<string, React.ReactNode>,
): React.ReactNode {
    const parts = text.split(new RegExp(`${OPEN}(\\w+)${CLOSE}`));
    return parts.map((part, i) => (
        <React.Fragment key={i}>
            {i % 2 === 0 ? part : nodes[part]}
        </React.Fragment>
    ));
}

export function renderImageAttribution({
    t,
    idPrefix,
    imageName,
    authorName,
    authorUrl,
    originalUrl,
    licenseCodes,
    licenseVersion,
    licenseNames,
    licenseUrls,
}: {
    t: Translator;
    idPrefix: string;
    imageName?: string | null;
    authorName?: string | null;
    authorUrl?: string | null;
    originalUrl?: string | null;
    licenseCodes?: string[] | null;
    licenseVersion?: string;
    licenseNames?: string[];
    licenseUrls?: string[];
}): React.ReactNode | null {
    // Resolve each license into kind/label/url. Codes take precedence and carry
    // full phrasing info; otherwise fall back to the preliminary name/url pair
    // (rendered with generic phrasing since its kind is unknown).
    let licenses: AttributionLicense[];
    if (licenseCodes && licenseCodes.length > 0) {
        licenses = [];
        for (const code of licenseCodes) {
            const display = getMediaLicenseDisplay(
                code,
                licenseVersion as CreativeCommonsVersion | undefined,
            );
            // Unknown codes are already dropped by the worker; guard anyway.
            if (display) {
                licenses.push({
                    kind: display.kind,
                    label: display.label,
                    url: display.url,
                });
            }
        }
    } else {
        const names = asArray<string>(licenseNames);
        const urls = asArray<string | null>(licenseUrls);
        licenses = names.map((name, i) => ({
            kind: "generic" as const,
            label: name,
            url: urls[i] ?? null,
        }));
    }

    const hasAuthor = Boolean(authorName);
    const hasLicense = licenses.length > 0;

    if (!hasAuthor && !hasLicense) {
        return null;
    }

    // The subject of the sentence is the work itself: a quoted `imageName` when
    // supplied (TASL "Title"), otherwise the generic word "Image". It carries
    // the source link (`originalUrl`) since the title is where the work is
    // found.
    const subjectText = imageName
        ? t(
              "image-attribution-title",
              { title: imageName },
              `\u201C${imageName}\u201D`,
          )
        : t("image-attribution-image", undefined, "Image");
    const subjectNode = maybeLink(subjectText, originalUrl);

    const subjectAndAuthor = hasAuthor
        ? fill(
              t(
                  "image-attribution-by",
                  marks("work", "author"),
                  `${mark("work")} by ${mark("author")}`,
              ),
              { work: subjectNode, author: maybeLink(authorName, authorUrl) },
          )
        : subjectNode;

    // Join nodes with " or " (the dual-license connector), pairwise.
    function joinWithOr(nodes: React.ReactNode[]): React.ReactNode {
        return nodes.reduce((first, second) =>
            fill(
                t(
                    "image-attribution-or",
                    marks("first", "second"),
                    `${mark("first")} or ${mark("second")}`,
                ),
                { first, second },
            ),
        );
    }

    let sentence: React.ReactNode;
    if (!hasLicense) {
        // Author only.
        sentence = fill(
            t(
                "image-attribution-author-only",
                marks("work"),
                `${mark("work")}.`,
            ),
            { work: subjectAndAuthor },
        );
    } else if (licenses.every((l) => l.kind === "public-domain")) {
        // Public-domain works are dedicated/marked, not "licensed under".
        sentence = fill(
            t(
                "image-attribution-public-domain",
                marks("work", "licenses"),
                `${mark("work")} is in the public domain (${mark("licenses")}).`,
            ),
            {
                work: subjectAndAuthor,
                licenses: joinWithOr(
                    licenses.map((l, i) => maybeLink(l.label, l.url, i)),
                ),
            },
        );
    } else {
        // Licensed works. Each license becomes a clause phrased by kind, joined
        // with "or" for dual licensing. (A public-domain entry mixed into a
        // license list — not a realistic combination — falls through to the
        // "the <name>" form.)
        const clauses = licenses.map((l, i) => {
            const link = maybeLink(l.label, l.url, i);
            if (l.kind === "creative-commons") {
                return fill(
                    t(
                        "image-attribution-cc-license",
                        marks("license"),
                        `a ${mark("license")} license`,
                    ),
                    { license: link },
                );
            } else if (l.kind === "generic") {
                return link;
            } else {
                return fill(
                    t(
                        "image-attribution-named-license",
                        marks("license"),
                        `the ${mark("license")}`,
                    ),
                    { license: link },
                );
            }
        });
        sentence = fill(
            t(
                "image-attribution-licensed",
                marks("work", "licenses"),
                `${mark("work")} is licensed under ${mark("licenses")}.`,
            ),
            { work: subjectAndAuthor, licenses: joinWithOr(clauses) },
        );
    }

    return (
        <p id={`${idPrefix}-attribution`} className="image-attribution">
            {sentence}
        </p>
    );
}
