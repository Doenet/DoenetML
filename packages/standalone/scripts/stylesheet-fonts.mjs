/**
 * What `check-bundle-size.mjs` asks of the fonts in the built stylesheet:
 * that it declares every face of Open Sans `@doenet/doenetml-editor`'s
 * `fonts.css` does, and that each font file it names is there. Without them
 * text is drawn in a fallback font, which looks like a style change rather
 * than a missing file.
 */
/** The `@font-face` rules of `css`: each one's family, weight and style, and
 * the files it names, without those inlined. */
export function fontFaces(css) {
    return [...css.matchAll(/@font-face\s*\{([^}]*)\}/g)].map(([, body]) => {
        const value = (name) =>
            body
                .match(new RegExp(`(?:^|[;\\s])${name}\\s*:\\s*([^;]+)`))?.[1]
                .trim()
                .replace(/["']/g, "") ?? "normal";
        const weight = value("font-weight");
        return {
            family: value("font-family"),
            // A minifier writes `normal` and `bold` as numbers.
            weight: { normal: "400", bold: "700" }[weight] ?? weight,
            style: value("font-style"),
            files: [...body.matchAll(/url\(\s*["']?([^"')]+)["']?\s*\)/g)]
                .map((m) => m[1])
                .filter((url) => !url.startsWith("data:")),
        };
    });
}

/** What is wrong with the fonts of the stylesheet `css`, whose files are
 * beside it (`exists`), given the faces it should have. */
export function fontProblems(css, wanted, exists) {
    const problems = [];
    const name = (f) => `${f.family} ${f.weight} ${f.style}`;
    const faces = fontFaces(css);
    const declared = new Set(faces.map(name));
    for (const face of wanted) {
        if (!declared.has(name(face)))
            problems.push(
                `style.css has no @font-face for ${name(face)}, so text in it is drawn in a fallback font`,
            );
    }
    for (const face of faces) {
        for (const file of face.files) {
            if (!exists(file))
                problems.push(
                    `style.css loads ${name(face)} from ${file}, which is not beside it`,
                );
        }
    }
    return problems;
}
