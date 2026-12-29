// The vitest run of the comparison of the two cores (`./README.md`): one
// file, run once per shard by `./run.mjs`.
import { defineConfig } from "vitest/config";

export default defineConfig({
    test: {
        root: import.meta.dirname,
        include: ["*.run.ts"],
        testTimeout: 0,
        pool: "threads",
    },
});
