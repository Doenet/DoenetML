import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { execFile } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { promisify } from "node:util";
import { loadDefaultCoreFactory, setValue, submit } from "../src";
import { stateAfter } from "./helpers";

// These run the built CLI (`npm run test` builds the package first) in a
// separate plain Node process, with no hint of where the WASM is: what a host
// that installed the package gets.
const CLI = path.resolve(import.meta.dirname, "../dist/cli.js");

/** The `data_format_version` the default core writes and reads. */
const data_format_version = (await loadDefaultCoreFactory()).dataFormatVersion;

function childEnv() {
    const env = { ...process.env };
    delete env.DOENET_HEADLESS_CELLS_WASM;
    return env;
}

async function runCli(args: string[], env: Record<string, string> = {}) {
    try {
        const { stdout, stderr } = await promisify(execFile)(
            process.execPath,
            [CLI, ...args],
            { env: { ...childEnv(), ...env }, timeout: 60000 },
        );
        return { code: 0, stdout, stderr };
    } catch (e: any) {
        if (e.killed) {
            throw Error("The CLI did not exit by itself");
        }
        return { code: e.code as number, stdout: e.stdout, stderr: e.stderr };
    }
}

const doenetML = `<selectFromSequence name="n" from="1" to="3" /><number name="m">$n</number>
<answer name="a">$n</answer>
<p><answer>x</answer></p>
`;

let dir: string;
let docFile: string;
let stateFile: string;

beforeAll(async () => {
    dir = fs.mkdtempSync(path.join(os.tmpdir(), "doenet-headless-cli-"));
    docFile = path.join(dir, "doc.doenet");
    fs.writeFileSync(docFile, doenetML);
    const state = await stateAfter(
        doenetML,
        async (core) => {
            const n = await core.resolvePath("m");
            if (n.status !== "resolved") throw Error("n");
            const { value } = await core.readProperties(
                n.component.componentIdx,
                ["value"],
            );
            await setValue(core, { answer: "a", position: 1 }, String(value));
            await submit(core, "a");
        },
        { variantIndex: 2 },
    );
    stateFile = path.join(dir, "state.json");
    fs.writeFileSync(stateFile, JSON.stringify(state));
});

afterAll(() => {
    fs.rmSync(dir, { recursive: true, force: true });
});

describe("doenet-headless CLI", () => {
    it("checks a file, as text", async () => {
        const { code, stdout } = await runCli(["check", docFile]);
        expect(code).toBe(0);
        expect(stdout).toContain(
            "variant 1 of 3, 2 answers, 1 without a stable key",
        );
        expect(stdout).toContain("  a: mathInput");
        expect(stdout).toContain("(no stable key, line 3, column 4)");
        expect(stdout).toMatch(
            /Diagnostics: 0 errors, 0 warnings, 0 infos, \d+ accessibility/,
        );
    });

    it("says a pretzel among the answers is scored as a whole", async () => {
        const pretzelFile = path.join(dir, "pretzel.doenet");
        fs.writeFileSync(
            pretzelFile,
            `<pretzel name="pz">
                <problem><statement><p>1+1?</p></statement><answer>2</answer></problem>
                <problem><statement><p>1+2?</p></statement><answer>3</answer></problem>
            </pretzel>`,
        );
        const { code, stdout } = await runCli(["check", pretzelFile]);
        expect(code).toBe(0);
        expect(stdout).toContain("  pz: a <pretzel>, scored as a whole");
    });

    it("checks a file, as JSON, and exits 1 on an error", async () => {
        const badFile = path.join(dir, "bad.doenet");
        fs.writeFileSync(badFile, "<bogus/>");
        const { code, stdout } = await runCli(["check", badFile, "--json"]);
        expect(code).toBe(1);
        const result = JSON.parse(stdout);
        expect(result.diagnostics.some((d: any) => d.type === "error")).toBe(
            true,
        );
        expect(result.numVariants).toBe(1);

        // and grading a state of such a document exits 1 too
        const badStateFile = path.join(dir, "bad-state.json");
        fs.writeFileSync(
            badStateFile,
            JSON.stringify(await stateAfter("<bogus/>", async () => {})),
        );
        const graded = await runCli([
            "grade",
            badFile,
            "--variant",
            "1",
            "--state",
            badStateFile,
        ]);
        expect(graded.code).toBe(1);
        expect(graded.stdout).toContain("Diagnostics: 1 error");
    });

    it("grades a saved state, as text and as JSON", async () => {
        const text = await runCli([
            "grade",
            docFile,
            "--variant",
            "2",
            "--state",
            stateFile,
        ]);
        expect(text.code).toBe(0);
        expect(text.stdout).toContain(
            "variant 2 of 3, state saved at a submission",
        );
        expect(text.stdout).toContain(
            "  a: credit 1 (stored: 1, 1 submission)",
        );

        const json = await runCli([
            "grade",
            docFile,
            "--variant",
            "2",
            "--state",
            stateFile,
            "--json",
        ]);
        expect(json.code).toBe(0);
        const result = JSON.parse(json.stdout);
        expect(result.answers[0]).toMatchObject({
            stableKey: "a",
            credit: 1,
            stored: { creditAchieved: 1, numSubmissions: 1 },
        });
        expect(result.savedState.dataFormatVersion).toBe(data_format_version);
    });

    it("exits 3 when it refuses the state", async () => {
        const { code, stderr } = await runCli([
            "grade",
            docFile,
            "--variant",
            "3",
            "--state",
            stateFile,
        ]);
        expect(code).toBe(3);
        expect(stderr).toContain("Refused (variantMismatch)");

        const oldFile = path.join(dir, "old.json");
        fs.writeFileSync(
            oldFile,
            JSON.stringify({
                ...JSON.parse(fs.readFileSync(stateFile, "utf8")),
                data_format_version: "0.7.0",
            }),
        );
        const json = await runCli([
            "grade",
            docFile,
            "--variant",
            "2",
            "--state",
            oldFile,
            "--json",
        ]);
        expect(json.code).toBe(3);
        const refusal = JSON.parse(json.stderr);
        expect(refusal.refused).toBe("dataFormatVersion");
        // It names the state's format and says what to do.
        expect(refusal.message).toContain('"0.7.0"');
        expect(refusal.message).toContain("grade it with a release that");

        // Valid JSON that is not a state report is refused, not a crash
        const notStateFile = path.join(dir, "not-state.json");
        fs.writeFileSync(
            notStateFile,
            JSON.stringify({
                ...JSON.parse(fs.readFileSync(stateFile, "utf8")),
                coreState: "not json",
            }),
        );
        const notState = await runCli([
            "grade",
            docFile,
            "--variant",
            "2",
            "--state",
            notStateFile,
        ]);
        expect(notState.code).toBe(3);
        expect(notState.stderr).toContain("Refused (invalidState)");

        // --attempt is checked against the attempt the state records (1)
        const graded = [
            "grade",
            docFile,
            "--variant",
            "2",
            "--state",
            stateFile,
        ];
        expect((await runCli([...graded, "--attempt", "1"])).code).toBe(0);
        const otherAttempt = await runCli([...graded, "--attempt", "2"]);
        expect(otherAttempt.code).toBe(3);
        expect(otherAttempt.stderr).toContain("Refused (attemptMismatch)");
    });

    it("exits 2 on a usage or file problem", async () => {
        expect((await runCli([])).code).toBe(2);
        expect((await runCli(["grade", docFile])).code).toBe(2);
        expect((await runCli(["check", docFile, "--variant", "0"])).code).toBe(
            2,
        );
        expect((await runCli(["check", path.join(dir, "missing")])).code).toBe(
            2,
        );
        const help = await runCli(["--help"]);
        expect(help.code).toBe(0);
        expect(help.stdout).toContain("Usage:");

        // Any other failure: here, no WASM where the core's is said to be
        const missingWasm = path.join(dir, "missing.wasm");
        const failed = await runCli(["check", docFile], {
            DOENET_HEADLESS_CELLS_WASM: missingWasm,
        });
        expect(failed.code).toBe(2);
        expect(failed.stdout).toBe("");
        expect(failed.stderr).toContain(missingWasm);
    });

    it("keeps what a core logs off standard output", async () => {
        // On standard output it would come before the report and break
        // --json. The cells core logs nothing, so a stand-in for `check` does.
        vi.resetModules();
        vi.doMock("../src/check", async (original) => {
            const actual = await original<typeof import("../src/check")>();
            return {
                ...actual,
                check: (...args: Parameters<typeof actual.check>) => {
                    for (const method of [
                        "log",
                        "info",
                        "debug",
                        "warn",
                    ] as const) {
                        console[method](method, "of the core");
                    }
                    return actual.check(...args);
                },
            };
        });
        try {
            const { runCli: runInProcess } = await import("../src/cli");
            const out: string[] = [];
            const err: string[] = [];
            const code = await runInProcess(["check", docFile, "--json"], {
                out: (t) => out.push(t),
                err: (t) => err.push(t),
            });
            expect(code).toBe(0);
            expect(() => JSON.parse(out.join("\n"))).not.toThrow();
            expect(err).toEqual([
                "log of the core",
                "info of the core",
                "debug of the core",
                "warn of the core",
            ]);
        } finally {
            vi.doUnmock("../src/check");
            vi.resetModules();
        }
    });

    it("has no option for another core", async () => {
        const { code, stderr } = await runCli([
            "check",
            docFile,
            "--core",
            "javascript",
        ]);
        expect(code).toBe(2);
        expect(stderr).toContain("--core");
    });

    it("restores the console after a run in-process", async () => {
        const { runCli: runInProcess } = await import("../src/cli");
        const log = console.log;
        const out: string[] = [];
        const err: string[] = [];
        const code = await runInProcess(["check", docFile, "--json"], {
            out: (t) => out.push(t),
            err: (t) => err.push(t),
        });
        expect(code).toBe(0);
        expect(() => JSON.parse(out.join("\n"))).not.toThrow();
        expect(console.log).toBe(log);
    });
});
