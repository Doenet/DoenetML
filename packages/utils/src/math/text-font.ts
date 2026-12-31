/**
 * Waiting for the text's font before typesetting math.
 *
 * MathJax scales an expression to the height of an `x` in the text around
 * it, once, when it typesets it. Math typeset before the text's web font has
 * loaded is scaled to the fallback font's `x`, and keeps that size when the
 * font arrives. So math waits for the font, though not for long: a font that
 * is slow or never comes must not hold up the document.
 */

/** The family the viewers' stylesheets draw text in. */
const TEXT_FAMILY = "Open Sans";

/**
 * How long, in milliseconds, math that is otherwise ready waits for its font.
 * It only runs once MathJax could typeset, and the font, a small file next to
 * MathJax, has been loading for as long as MathJax has.
 */
export const TEXT_FONT_TIMEOUT_MS = 1000;

/** The faces already waited for, loaded or not, and those being waited for. */
const waited = new Set<string>();
const waiting = new Map<string, Promise<void>>();
/** The families that took too long: their other faces aren't waited for. */
const slowFamilies = new Set<string>();

/** A face as `document.fonts` is asked for it, and as it is remembered here:
 * its size doesn't matter, and an `x` is drawn in the first family. */
function faceOf(style: string, weight: string, families: string): string {
    const family = families.split(",")[0].replace(/["']/g, "").trim();
    const number = { normal: "400", bold: "700" }[weight] ?? weight;
    return `${style} ${number} 16px "${family}"`;
}

/** The family of a face written by `faceOf`. */
function familyOf(face: string): string {
    return face.slice(face.indexOf('"'));
}

const REGULAR_FACE = faceOf("normal", "400", TEXT_FAMILY);

function pageFonts(): FontFaceSet | undefined {
    return typeof document === "undefined" ? undefined : document.fonts;
}

/**
 * Resolves once `face` has loaded, failed, or taken `TEXT_FONT_TIMEOUT_MS`;
 * `undefined` if there is nothing to wait for. A face is waited for once, and
 * once one takes too long, no other of its family is, so a font that never
 * comes delays the page's math once.
 */
function faceReady(
    fonts: FontFaceSet,
    face: string,
): Promise<void> | undefined {
    if (waited.has(face) || slowFamilies.has(familyOf(face))) {
        return undefined;
    }
    let wait = waiting.get(face);
    if (!wait) {
        try {
            if (fonts.check(face)) {
                return undefined;
            }
        } catch {
            // Not a font the page can be asked about.
            waited.add(face);
            return undefined;
        }
        wait = new Promise((resolve) => {
            const done = () => {
                clearTimeout(timer);
                waited.add(face);
                waiting.delete(face);
                resolve();
            };
            const timer = setTimeout(() => {
                slowFamilies.add(familyOf(face));
                done();
            }, TEXT_FONT_TIMEOUT_MS);
            fonts.load(face).then(done, done);
        });
        waiting.set(face, wait);
    }
    return wait;
}

/**
 * Start loading the text's regular face, which a page otherwise fetches only
 * once it has drawn text in it. Does nothing if the page doesn't declare it.
 */
export function startTextFont(): void {
    pageFonts()
        ?.load(REGULAR_FACE)
        .catch(() => {});
}

/**
 * Resolves once the text's regular face, and any other face of its family
 * that text on the page uses, has loaded, failed, or taken too long.
 */
export async function textFontReady(): Promise<void> {
    const fonts = pageFonts();
    if (!fonts) {
        return;
    }
    // A face starts loading when text in it is laid out: lay out what has
    // been drawn since the last frame, as typesetting it is about to.
    void document.body?.offsetHeight;
    const faces = new Set([REGULAR_FACE]);
    for (const { status, style, weight, family } of fonts) {
        if (
            status === "loading" &&
            family.replace(/["']/g, "") === TEXT_FAMILY
        ) {
            faces.add(faceOf(style, weight, family));
        }
    }
    await Promise.all([...faces].map((face) => faceReady(fonts, face)));
}

/**
 * Resolves once the faces `elements` are drawn in have loaded, failed, or
 * taken too long; `undefined` if there is nothing to wait for.
 */
export function elementFontsReady(
    elements: Iterable<HTMLElement>,
): Promise<unknown> | undefined {
    const fonts = pageFonts();
    if (!fonts) {
        return undefined;
    }
    const waits = new Set<Promise<void>>();
    for (const element of elements) {
        const { fontStyle, fontWeight, fontFamily } = getComputedStyle(element);
        const wait = faceReady(
            fonts,
            faceOf(fontStyle, fontWeight, fontFamily),
        );
        if (wait) {
            waits.add(wait);
        }
    }
    return waits.size > 0 ? Promise.all(waits) : undefined;
}
