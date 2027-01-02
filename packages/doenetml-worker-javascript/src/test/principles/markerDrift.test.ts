import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { checkMarked, namesOnlyMissingInfos } from "./markerDrift";
import { CORE_FAULT } from "./referenceChecks";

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

    it("names no fault of the core's own, which fails the case", () => {
        const fault = `after the load: unexpected error ${CORE_FAULT} at "<p/>": stopped`;
        const named = { ...marker, fails: [...marker.fails, fault] };
        const failures = ['after the load: shows "x"', fault];
        for (const m of [marker, named]) {
            expect(() =>
                checkMarked("cells", failures, m, "f.md: c", "here"),
            ).toThrow("the core's own fault");
        }
        expect(reported()).toEqual([]);
    });

    describe("that names only missing infos, on the cells core", () => {
        const infos = {
            ...marker,
            fails: [
                'no info at "$l[$i]"',
                'after the load: no info at "length=\\"$n\\""',
            ],
        };
        const both = [
            'after the load: no info at "$l[$i]"',
            'after the load: no info at "length=\\"$n\\""',
        ];
        const check = (failures: string[], m = infos) =>
            checkMarked("cells", failures, m, "f.md: c", "here");

        it("fails for a failure that isn't about an info", () => {
            for (const line of [
                'after the load: shows "x", expected "y"',
                "after step 1 (click) (variant 2): renders P: coords",
                'after the load: no warning at "$a"',
                'after the load: unexpected error doenet-e0104 at "$b"',
                "after step 1 (click): Error: it stopped: no info at all",
            ]) {
                expect(() => check([...both, line])).toThrow(line);
                // also when its infos are there now
                expect(() => check([line])).toThrow(line);
            }
            expect(reported()).toEqual([]);
        });

        it("reports the rest", () => {
            check(both);
            expect(reported()).toEqual([]);
            check([]);
            check(both.slice(1));
            check([...both, 'after step 1 (click): no info at "$m[$i]"']);
            check([
                ...both,
                'after the load: unexpected info doenet-i0054 at "$m[$i]"',
            ]);
            expect(reported()).toEqual([
                "unexpected pass",
                "drift",
                "drift",
                "drift",
            ]);
        });

        it("only: one that names anything else reports every drift", () => {
            for (const other of [
                "after the load: shows",
                'no warning at "$a"',
                'unexpected info doenet-i0054 at "$l[$i]"',
            ]) {
                const fails = [...infos.fails, other];
                expect(namesOnlyMissingInfos(fails)).toBe(false);
                check(["after the load: renders P: coords"], {
                    ...infos,
                    fails,
                });
            }
            expect(reported()).toEqual(["drift", "drift", "drift"]);
            expect(namesOnlyMissingInfos(infos.fails)).toBe(true);
        });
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
