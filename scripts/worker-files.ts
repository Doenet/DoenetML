import path from "node:path";
import { fileURLToPath } from "node:url";
import type { Target } from "vite-plugin-static-copy";

const WORKER_PACKAGE = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../packages/doenetml-worker",
);

/**
 * `viteStaticCopy` targets that serve the cells core's worker at
 * `<dest>index.js`, with its source map and WASM beside it.
 *
 * Every build and page that has the worker takes it from here, so that it has
 * one name everywhere: the one a published `@doenet/doenetml-iframe` asks for,
 * whatever its version (ADR 0020 in `packages/cells-core`). In
 * `@doenet/doenetml-worker`'s own `dist-cells/` it is `cells-worker.js`, apart
 * from the JavaScript core's `dist/index.js`.
 */
export function cellsWorkerTargets(dest = "doenetml-worker/"): Target[] {
    const from = path.join(WORKER_PACKAGE, "dist-cells");
    return [
        {
            src: path.join(from, "cells-worker.js"),
            dest,
            rename: "index.js",
            transform: (contents) =>
                contents.replace(
                    /\/\/# sourceMappingURL=cells-worker\.js\.map\s*$/,
                    "//# sourceMappingURL=index.js.map\n",
                ),
        },
        {
            src: path.join(from, "cells-worker.js.map"),
            dest,
            rename: "index.js.map",
        },
        { src: path.join(from, "cells_wasm_bg.wasm"), dest },
    ];
}

/**
 * The same for the JavaScript core's worker, for the pages of this repository
 * that still draw the viewer of `packages/doenetml-legacy`. Its file is called
 * `index.js` as well, so it needs a directory of its own, which the page names
 * in `doenetGlobalConfig.doenetWorkerUrl` before that viewer loads. No
 * published package may have it (`scripts/published-build-guard.ts`).
 */
export function legacyWorkerTargets(
    dest = "legacy-doenetml-worker/",
): Target[] {
    const from = path.join(WORKER_PACKAGE, "dist");
    return ["index.js", "index.js.map", "lib_doenetml_worker_bg.wasm"].map(
        (file) => ({ src: path.join(from, file), dest }),
    );
}
