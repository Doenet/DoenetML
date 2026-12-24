/**
 * Runs the JS core's graph PreFigure tests (not the chart or field ones,
 * which are stream PF2's) with `record.setup.ts`, to collect the oracle's
 * corpus. See `README.md`.
 */
import { defineConfig, mergeConfig } from "vitest/config";
import base from "../../../vite.config";

export default mergeConfig(
    base,
    defineConfig({
        test: {
            setupFiles: ["./src/test/prefigure-oracle/record.setup.ts"],
            include: [
                "src/test/prefigure/graph-prefigure-core.test.ts",
                "src/test/prefigure/graph-prefigure-geometry.test.ts",
                "src/test/prefigure/graph-prefigure-text.test.ts",
                "src/test/prefigure/grid.test.ts",
                "src/test/prefigure/style.test.ts",
                "src/test/prefigure/formula-utils.test.ts",
            ],
        },
    }),
);
