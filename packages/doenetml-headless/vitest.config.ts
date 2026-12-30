import path from "node:path";
import { defineConfig } from "vitest/config";

// Not `vite.config.ts`, which is the library build. The tests run the source
// in `src/`, so they point the cells core's WASM locator at the repository's
// build of it; the built package finds its own copy beside `dist/`, which
// `test/built-package.test.ts` checks in plain Node.
export default defineConfig({
    test: {
        environment: "node",
        testTimeout: 120000,
        include: ["test/**/*.test.ts"],
        env: {
            DOENET_HEADLESS_CELLS_WASM: path.resolve(
                import.meta.dirname,
                "../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        },
    },
});
