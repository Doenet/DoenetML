// The vitest run of one shard of the measurement (`./measure.mjs`).
import { defineConfig } from "vitest/config";

export default defineConfig({
    test: {
        root: import.meta.dirname,
        include: ["*.run.ts"],
        testTimeout: 0,
        pool: "threads",
    },
});
