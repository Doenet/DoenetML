import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

// The core API's tests: the cells document through the API, in Node, with
// the cells core's wasm read from disk. They run on the core's test build
// (`pkg-test/`), the shipped binding with `Core.panic_for_test`, for the
// test of a panic's fatal result; as the worker's tests do.
const testBuild = fileURLToPath(
    new URL("../cells-core/pkg-test/cells_wasm.js", import.meta.url),
);
if (!existsSync(testBuild)) {
    throw Error(
        "The cells core's test build is missing: run `npm run build:rust:test -w @doenet/cells-core` (the package's `npm test` runs it first).",
    );
}

export default defineConfig({
    resolve: {
        alias: {
            "@doenet/cells-core/pkg/cells_wasm.js": testBuild,
        },
    },
    test: {
        include: ["test/**/*.test.ts", "src/**/*.test.ts"],
        testTimeout: 60000,
    },
});
