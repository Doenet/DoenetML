import type { Plugin } from "vite";

/**
 * Keep the fonts of `@doenet/doenetml`'s stylesheet in files of their own,
 * `dist/fonts/files/`, as they are in that package. A library build inlines
 * every file a stylesheet names, which would put half a megabyte of base64 in
 * front of the first drawing; from files, a browser fetches the faces a page
 * uses.
 */
export function fontsAsFilesPlugin(): Plugin {
    return {
        name: "fonts-as-files",
        // Before Vite's CSS plugin reads the URLs.
        enforce: "pre",
        transform(code, id) {
            if (!/\.css(\?|$)/.test(id) || !code.includes(".woff2")) return;
            return {
                code: code.replace(/(\.woff2)(["']?\))/g, "$1?no-inline$2"),
                map: null,
            };
        },
    };
}

/** Rollup's `assetFileNames`: the fonts together, all else at the top. */
export function fontAssetFileNames(asset: { names: string[] }) {
    return asset.names.some((name) => name.endsWith(".woff2"))
        ? "fonts/files/[name][extname]"
        : "[name][extname]";
}
