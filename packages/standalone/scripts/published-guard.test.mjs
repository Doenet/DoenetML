/**
 * The guards that keep the JavaScript core out of the published packages:
 * `scripts/published-build-guard.ts`, over a build's module graph, and
 * `scripts/check-published-files.mjs`, over the files that npm would publish.
 */
import path from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "vite";
import { describe, expect, it } from "vitest";
import {
    jsCorePathOf,
    noJsCorePlugin,
} from "../../../scripts/published-build-guard";
import {
    PUBLISHED,
    publishedFileProblems,
} from "../../../scripts/check-published-files.mjs";

const ROOT = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../..",
);

/** Build a script of one import, with the guard. */
function buildImporting(specifier) {
    return build({
        configFile: false,
        logLevel: "silent",
        root: ROOT,
        plugins: [
            {
                name: "entry",
                resolveId: (id) => (id === "entry" ? "\0entry" : undefined),
                load: (id) =>
                    id === "\0entry"
                        ? `import x from ${JSON.stringify(specifier)}; console.log(x);`
                        : undefined,
            },
            // Its contents don't matter, and it may not be built.
            {
                name: "stub",
                enforce: "pre",
                resolveId: (id) =>
                    id.startsWith(`${ROOT}/packages/`) ? id : undefined,
                load: (id) =>
                    id.startsWith(`${ROOT}/packages/`)
                        ? "export default 1;"
                        : undefined,
            },
            noJsCorePlugin(),
        ],
        build: { write: false, rollupOptions: { input: "entry" } },
    });
}

describe("noJsCorePlugin", () => {
    it.each([
        "packages/doenetml-legacy/src/index.ts",
        "packages/doenetml-legacy/dist/index.js",
        "packages/doenetml-worker-javascript/src/index.ts",
        "packages/doenetml-worker-rust/dist/index.js",
        "packages/doenetml-worker/dist/index.js?raw",
        "packages/doenetml-worker/dist/lib_doenetml_worker_bg.wasm?url&inline",
    ])("fails a build that imports %s", async (file) => {
        await expect(buildImporting(`${ROOT}/${file}`)).rejects.toThrow(
            /Its build reaches the JavaScript core/,
        );
    });

    it("lets the cells core and the viewer through", async () => {
        for (const file of [
            "packages/doenetml/src/index.ts",
            "packages/doenetml-worker/dist-cells/cells-worker.js?raw",
            "packages/doenetml-worker/dist/sharedCellsWasm.js",
        ]) {
            expect(jsCorePathOf(`${ROOT}/${file}`)).toBeUndefined();
            await buildImporting(`${ROOT}/${file}`);
        }
    });
});

describe("publishedFileProblems", () => {
    const worker = { path: "doenetml-worker/index.js", size: 220_000 };
    const wasm = {
        path: "doenetml-worker/cells_wasm_bg.wasm",
        size: 9_700_000,
    };
    const { core } = PUBLISHED.find(({ dir }) => dir === "standalone/dist");

    it("passes the cells core where it belongs", () => {
        expect(publishedFileProblems([worker, wasm], core, {})).toEqual([]);
        expect(
            publishedFileProblems([{ path: "index.js", size: 5 }], [], {}),
        ).toEqual([]);
    });

    it("names a file of the core that is missing or out of place", () => {
        expect(publishedFileProblems([worker], core, {})).toEqual([
            "doenetml-worker/cells_wasm_bg.wasm is missing",
        ]);
        expect(publishedFileProblems([worker], [], {})).toEqual([
            "doenetml-worker/index.js should not be there",
        ]);
    });

    it("tells the JavaScript core's worker by its size and its WASM", () => {
        expect(
            publishedFileProblems(
                [
                    { ...worker, size: 8_700_000 },
                    wasm,
                    {
                        path: "doenetml-worker/lib_doenetml_worker_bg.wasm",
                        size: 6_000_000,
                    },
                ],
                core,
                {},
            ),
        ).toEqual([
            expect.stringContaining("is 8700000 bytes, over 1000000"),
            "doenetml-worker/lib_doenetml_worker_bg.wasm is the JavaScript core's",
        ]);
    });

    it("names a private package it depends on", () => {
        expect(
            publishedFileProblems([], [], {
                peerDependencies: { react: "*", "@doenet/doenetml": "0.8.0" },
                dependencies: { "@doenet/doenetml-legacy": "*" },
            }),
        ).toEqual([
            "its dependencies name @doenet/doenetml-legacy, which is private",
        ]);
    });
});
