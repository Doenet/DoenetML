/**
 * The global setup of marker drift (`./markerDrift.ts`): before the run, a
 * fresh `MARKER_DRIFT_FILE` (unless one is given) that the test workers,
 * started after it, append to; after it, a summary of what they reported,
 * printed and, on CI, appended to the job summary (`GITHUB_STEP_SUMMARY`):
 * "unexpected passes: N", "drifts: M", and each one's case.
 */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

type Report = { core: string; kind: string; what: string; detail: string };

export default function setup() {
    const given = process.env.MARKER_DRIFT_FILE;
    const file =
        given ??
        path.join(
            fs.mkdtempSync(path.join(os.tmpdir(), "marker-drift-")),
            "drift.jsonl",
        );
    fs.writeFileSync(file, "");
    process.env.MARKER_DRIFT_FILE = file;
    return () => {
        const reports: Report[] = fs
            .readFileSync(file, "utf8")
            .split("\n")
            .filter((l) => l !== "")
            .map((l) => JSON.parse(l));
        if (reports.length === 0) return;
        const of = (kind: string) => reports.filter((r) => r.kind === kind);
        const passes = of("unexpected pass");
        const drifts = of("drift");
        const summary = [
            "### Cells markers out of date",
            "",
            `unexpected passes: ${passes.length}`,
            `drifts (marked, failing other than as named): ${drifts.length}`,
            "",
            "Reported, not failed: the integrator's hourly pass clears them.",
            "",
            ...[...passes, ...drifts].map((r) => `- ${r.kind}: \`${r.what}\``),
            "",
        ].join("\n");
        console.warn(`\n${summary}`);
        const step = process.env.GITHUB_STEP_SUMMARY;
        if (step) fs.appendFileSync(step, summary + "\n");
    };
}
