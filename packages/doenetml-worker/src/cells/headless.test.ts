/**
 * The cells core behind the `HeadlessCore` interface (`./headless.ts`): what
 * the principle cases rely on beyond the cases themselves, which run it on
 * every case (`doenetml-worker-javascript/src/test/principles`).
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createCellsHeadlessCoreFactory } from "./headless";

const CELLS_CORE = path.resolve(__dirname, "../../../cells-core");

let factory: HeadlessCoreFactory;

beforeAll(async () => {
    factory = await createCellsHeadlessCoreFactory({
        wasm: fs.readFileSync(path.join(CELLS_CORE, "pkg/cells_wasm_bg.wasm")),
    });
});

async function componentIdx(
    core: Awaited<ReturnType<HeadlessCoreFactory["create"]>>,
    name: string,
) {
    const resolved = await core.resolvePath(name);
    if (resolved.status !== "resolved") {
        throw Error(`${name} did not resolve`);
    }
    return resolved.component.componentIdx;
}

describe("cells headless core", () => {
    it("says what it supports", async () => {
        const core = await factory.create({ doenetML: `<p>hi</p>` });
        expect(core.capabilities).toEqual({
            loadState: false,
            grading: false,
        });
        expect(factory.dataFormatVersion).toMatch(/^cells-/);
        await expect(core.getAnswers()).rejects.toThrow(
            /not supported by the cells core/,
        );
        await expect(core.getDocumentCredit()).rejects.toThrow(
            /not supported by the cells core/,
        );
        await core.terminate();
    });

    it("resolves paths, reads public properties, and takes actions", async () => {
        const core = await factory.create({
            doenetML: `<mathInput name="mi" /><math name="m">$mi + 1</math>`,
        });
        expect(await core.resolvePath("nothing")).toEqual({
            status: "notFound",
        });
        const mi = await componentIdx(core, "mi");
        const m = await componentIdx(core, "m");
        expect(
            await core.readProperties(m, ["value", "noSuchProperty"]),
        ).toEqual({ value: "＿ + 1" });

        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
            args: { text: "x" },
        });
        expect(await core.readProperties(m, ["value"])).toEqual({
            value: "x + 1",
        });
        await expect(
            core.dispatchAction({ componentIdx: m, actionName: "noSuch" }),
        ).rejects.toThrow();
        await core.terminate();
    });

    it("gives the document as flat DAST", async () => {
        const core = await factory.create({
            doenetML: `<p><text name="t">hello</text></p>`,
        });
        const t = await componentIdx(core, "t");
        const dast = await core.getFlatDast();
        expect(dast.type).toBe("root");
        expect(
            dast.elements.find((e) => e?.type === "element" && e.data.id === t),
        ).toMatchObject({ type: "element", name: "text" });
        await core.terminate();
    });

    it("reports diagnostics with their level and position", async () => {
        const doenetML = `<p>$nothing</p>`;
        const core = await factory.create({ doenetML });
        const diagnostics = await core.getDiagnostics();
        const error = diagnostics.find((d) => d.type === "error");
        expect(error).toBeDefined();
        expect(error!.position).toBeDefined();
        const { start, end } = error!.position!;
        expect(doenetML.slice(start.offset, end.offset)).toBe("$nothing");
        await core.terminate();
    });

    it("restores a saved state", async () => {
        const doenetML = `<mathInput name="mi" /><math name="m">$mi</math>`;
        const core = await factory.create({ doenetML });
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "mi"),
            actionName: "updateValue",
            args: { text: "y" },
        });
        const savedState = await core.serializeState();
        await core.terminate();

        const restored = await factory.create({ doenetML, savedState });
        expect(
            await restored.readProperties(await componentIdx(restored, "m"), [
                "value",
            ]),
        ).toEqual({ value: "y" });
        await restored.terminate();
    });
});
