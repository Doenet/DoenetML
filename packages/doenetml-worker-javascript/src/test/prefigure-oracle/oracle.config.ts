/**
 * Runs the PreFigure oracle (`oracle.run.ts`) alone. See `README.md`.
 */
import { defineConfig } from "vitest/config";

export default defineConfig({
    test: {
        include: ["src/test/prefigure-oracle/oracle.run.ts"],
        testTimeout: 3_600_000,
        pool: "threads",
        setupFiles: ["./src/test/prefigure/graph-prefigure.setup.ts"],
    },
});
