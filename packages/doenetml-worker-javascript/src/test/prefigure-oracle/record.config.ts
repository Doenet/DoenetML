/**
 * Runs the JS core's PreFigure tests (all but the live validation, which
 * runs PreFigure itself) with `record.setup.ts`, to collect the oracle's
 * corpus. See `README.md`.
 */
import { defineConfig, mergeConfig } from "vitest/config";
import base from "../../../vite.config";

export default mergeConfig(
    base,
    defineConfig({
        test: {
            setupFiles: ["./src/test/prefigure-oracle/record.setup.ts"],
            include: ["src/test/prefigure/*.test.ts"],
            exclude: ["src/test/prefigure/*-live-validation.test.ts"],
        },
    }),
);
