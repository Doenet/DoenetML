import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { checkMarked } from "./markerDrift";

const marker = {
    ref: "#1",
    reason: "probe",
    fails: ["after the load: shows"],
};

describe("a marker out of date", () => {
    let file: string;
    let saved: string | undefined;
    beforeEach(() => {
        saved = process.env.MARKER_DRIFT_FILE;
        file = path.join(
            fs.mkdtempSync(path.join(os.tmpdir(), "drift-test-")),
            "d.jsonl",
        );
        process.env.MARKER_DRIFT_FILE = file;
        vi.spyOn(console, "warn").mockImplementation(() => {});
    });
    afterEach(() => {
        process.env.MARKER_DRIFT_FILE = saved;
        vi.restoreAllMocks();
    });
    const reported = () =>
        fs.existsSync(file)
            ? fs
                  .readFileSync(file, "utf8")
                  .split("\n")
                  .filter((l) => l)
                  .map((l) => JSON.parse(l).kind)
            : [];

    it("is reported on the cells core: an unexpected pass, and a drift", () => {
        checkMarked("cells", [], marker, "f.md: c", "expectedFailures.cells");
        checkMarked(
            "cells",
            ['after the load: shows "x"', "after the load: renders P: coords"],
            marker,
            "f.md: c",
            "expectedFailures.cells",
        );
        checkMarked(
            "cells",
            ['after the load: shows "x"'],
            marker,
            "f.md: c",
            "expectedFailures.cells",
        );
        expect(reported()).toEqual(["unexpected pass", "drift"]);
    });

    it("fails on the JavaScript core", () => {
        expect(() =>
            checkMarked("js", [], marker, "f.md: c", "expectedFailures.js"),
        ).toThrow("but it passes");
        expect(() =>
            checkMarked(
                "js",
                ['after the load: shows "x"', "after the load: renders P"],
                marker,
                "f.md: c",
                "expectedFailures.js",
            ),
        ).toThrow("doesn't name");
        expect(reported()).toEqual([]);
    });

    it("of the wrong form fails on both cores", () => {
        const empty = { ...marker, fails: [] };
        for (const core of ["js", "cells"] as const) {
            expect(() =>
                checkMarked(core, ["x"], empty, "f.md: c", "here"),
            ).toThrow("fails is not a non-empty list");
        }
    });
});
