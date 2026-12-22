import { describe, expect, it } from "vitest";
import type { HeadlessCoreFactory } from "@doenet/utils";
import {
    check,
    createHeadlessCore,
    gradeState,
    HeadlessError,
    javascriptCoreFactory,
    loadDefaultCoreFactory,
} from "../src";
import { stateAfter } from "./helpers";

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

    it("leaves the JavaScript core one option away", async () => {
        expect(javascriptCoreFactory.dataFormatVersion).not.toMatch(/^cells-/);
        const result = await check(`<answer name="ans">x</answer>`, {
            coreFactory: javascriptCoreFactory,
        });
        expect(result.answers.map((a) => a.stableKey)).toEqual(["ans"]);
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
});
