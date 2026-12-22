import { it } from "vitest";
import fs from "node:fs";
import { headlessFactory } from "../utils/headless-cores";
it("dump", async () => {
    const doc = `<answer name="d"><boolean>true</boolean></answer>`;
    for (const coreName of ["js", "cells"] as const) {
        const core = await (
            await headlessFactory(coreName)
        ).create({
            doenetML: doc,
            references: [{ ref: "$d.submittedResponse" }],
        });
        const r = await core.showReference("$d.submittedResponse");
        fs.appendFileSync(
            "/tmp/claude-0/s/470402378696/scratchpad/dump.txt",
            coreName + " " + JSON.stringify(r).slice(0, 1500) + "\n",
        );
    }
}, 60000);
