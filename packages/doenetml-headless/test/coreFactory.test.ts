import { describe, expect, it } from "vitest";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { createJavascriptHeadlessCoreFactory } from "@doenet/doenetml-worker-javascript/headless";
import type { HeadlessCoreFactory } from "@doenet/utils";
import {
    check,
    createHeadlessCore,
    gradeState,
    HeadlessError,
    loadDefaultCoreFactory,
    setValue,
    submit,
} from "../src";
import { stateAfter } from "./helpers";

const RESOLVER_WASM = path.resolve(
    import.meta.dirname,
    "../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
);

async function countingFactory(dataFormatVersion?: string) {
    const defaultCoreFactory = await loadDefaultCoreFactory();
    const factory = {
        dataFormatVersion:
            dataFormatVersion ?? defaultCoreFactory.dataFormatVersion,
        created: 0,
        create(options: Parameters<HeadlessCoreFactory["create"]>[0]) {
            factory.created++;
            return defaultCoreFactory.create(options);
        },
    };
    return factory;
}

describe("the default core", () => {
    it("is the cells core, made once per process", async () => {
        const factory = await loadDefaultCoreFactory();
        expect(factory.dataFormatVersion).toMatch(/^cells-/);
        expect(await loadDefaultCoreFactory()).toBe(factory);
        const result = await check(
            `<p name="p">Two is <number>1+1</number>.</p>`,
        );
        expect(result.diagnostics.filter((d) => d.type === "error")).toEqual(
            [],
        );
    });
});

describe("the coreFactory option", () => {
    it("is the core createHeadlessCore, gradeState and check run", async () => {
        const doenetML = `<answer name="ans">x</answer>`;
        const coreFactory = await countingFactory();

        const core = await createHeadlessCore({ doenetML, coreFactory });
        await core.terminate();
        expect(coreFactory.created).toBe(1);

        const state = await stateAfter(doenetML, async () => {});
        await gradeState(doenetML, 1, state, { coreFactory });
        expect(coreFactory.created).toBe(2);

        await check(doenetML, { coreFactory });
        expect(coreFactory.created).toBe(3);
    });

    it("gives gradeState the data_format_version it checks a state against", async () => {
        const doenetML = `<answer name="ans">x</answer>`;
        const state = await stateAfter(doenetML, async () => {});
        const coreFactory = await countingFactory("not-a-version");

        const error = await gradeState(doenetML, 1, state, {
            coreFactory,
        }).catch((e) => e);
        expect(error).toBeInstanceOf(HeadlessError);
        expect((error as HeadlessError).code).toBe("dataFormatVersion");
        expect(coreFactory.created).toBe(0);
    });

    it("runs the JavaScript core, and grades a state it saved", async () => {
        // The other core in the repository, which no published package holds:
        // its states are in a format of their own.
        const coreFactory = createJavascriptHeadlessCoreFactory({
            wasm: () => readFile(RESOLVER_WASM),
        });
        const doenetML = `<answer name="ans">x</answer>`;
        const core = await createHeadlessCore({ doenetML, coreFactory });
        await setValue(core, { answer: "ans", position: 1 }, "x");
        await submit(core, "ans");
        const state = await core.serializeState();
        await core.terminate();

        const graded = await gradeState(doenetML, 1, state, { coreFactory });
        expect(graded.answers.map((a) => a.credit)).toEqual([1]);

        const error = await gradeState(doenetML, 1, state).catch((e) => e);
        expect((error as HeadlessError).code).toBe("dataFormatVersion");
        const wrongVariant = await gradeState(doenetML, 2, state, {
            coreFactory,
        }).catch((e) => e);
        expect((wrongVariant as HeadlessError).code).toBe("variantMismatch");
    });
});
