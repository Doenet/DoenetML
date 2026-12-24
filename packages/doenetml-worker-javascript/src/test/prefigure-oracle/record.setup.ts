/**
 * Records every DoenetML the JS core's PreFigure tests load (and its theme),
 * as one JSON line each, to `$PREFIGURE_ORACLE_CORPUS`: the oracle's corpus.
 * The tests run unchanged; `createTestCore` is wrapped, not replaced.
 */
import fs from "node:fs";
import path from "node:path";
import { expect, vi } from "vitest";

vi.mock("../utils/test-core", async (importOriginal) => {
    const original =
        await importOriginal<typeof import("../utils/test-core")>();
    return {
        ...original,
        createTestCore: (async (
            args: Parameters<typeof original.createTestCore>[0],
        ) => {
            const out = process.env.PREFIGURE_ORACLE_CORPUS;
            if (out && typeof args?.doenetML === "string") {
                fs.appendFileSync(
                    out,
                    JSON.stringify({
                        doenetML: args.doenetML,
                        theme: (args as { theme?: string }).theme ?? null,
                        test: expect.getState().currentTestName ?? null,
                        file: path.basename(expect.getState().testPath ?? ""),
                    }) + "\n",
                );
            }
            return original.createTestCore(args);
        }) as typeof original.createTestCore,
    };
});
