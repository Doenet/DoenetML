// @vitest-environment jsdom
/**
 * No renderer crashes on what an author writes (the exit's criterion 5).
 *
 * Every spec case (`docs/principles`, `docs/tags`), every DoenetML example
 * of the docs site and every schema tag alone is loaded on the cells core
 * and drawn in jsdom. With `CRASH_FUZZ` set, so is every schema tag with
 * each of its attributes set in turn to an odd value (empty, negative,
 * huge, `NaN`, a reference to nothing, a list where one value is
 * expected), inside a `<graph>` for a tag a graph holds.
 *
 * A finding is:
 * - `boundary`: a renderer threw, and its error boundary drew a box;
 * - `uncaught`: an error escaped every boundary;
 * - `console`: a `console.error` while the page was drawn, React's own
 *   warnings among them;
 * - `core`: the core panicked loading the document (a document the core
 *   refuses with a diagnostic is fine: its error box is the spec's).
 *
 * It fails on a finding that `renderer-crash.allowlist.ts` doesn't name, by
 * its signature (the message with its numbers and names blanked), on one
 * found in a case its entry's `only` leaves out, and on an allowlisted
 * signature no longer found, or not in each case its `only` names, as its
 * `seen` says (unless `CRASH_ONLY` or `CRASH_SHARD` narrows the run). The
 * fuzz takes about half an hour; `CRASH_SHARD=<i>/<n>` splits it over
 * processes. `CRASH_STRICT` draws under React's StrictMode, which runs every
 * effect twice, as in a host's development build. Slow, so it is in the `prop-audit` project: `npm run
 * test:prop-audit`. `AUDIT_WRITE=<file>` writes what it found there as JSON.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { Provider } from "react-redux";
import { beforeAll, expect, test, vi } from "vitest";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { createDoenetStore } from "../src/state/store";
import { _dastReducerActions } from "../src/state/redux-slices/dast";
import {
    Element,
    loadAllLazyRenderers,
    loadGraphRenderers,
} from "../src/renderers";
import { initCellsCore, loadCellsDocument } from "./cellsDocument";
import {
    type Case,
    docsExamples,
    everyTag,
    fuzzCases,
    repo,
    specCases,
} from "./audit-corpus";
import { CRASH_KNOWN } from "./renderer-crash.allowlist";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
for (const name of ["IntersectionObserver", "ResizeObserver"]) {
    (globalThis as any)[name] ??= class {
        observe() {}
        unobserve() {}
        disconnect() {}
    };
}
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

type Kind = "boundary" | "uncaught" | "console" | "core";
type Finding = {
    kind: Kind;
    signature: string;
    /** The cases that gave it, in the order drawn. */
    where: string[];
    count: number;
    /** The first message in full. */
    sample: string;
};

/** A message with what varies between documents blanked: numbers, names
 * and ids in quotes or backticks, so one fault is one signature. */
export function signatureOf(kind: Kind, message: string): string {
    const first = message.split("\n")[0].slice(0, 240);
    return `${kind}: ${first
        .replace(/`[^`]*`/g, "`…`")
        .replace(/"[^"]*"/g, '"…"')
        .replace(/'[^']*'/g, "'…'")
        .replace(/\d+(\.\d+)?/g, "N")}`;
}

function textOf(value: unknown): string {
    try {
        if (value instanceof Error) return value.stack ?? value.message;
        return typeof value === "string" ? value : String(value);
    } catch {
        // An object with no `toString` (a null prototype, a worker's
        // event): its type, and its message if it has one.
        try {
            const message = (value as { message?: unknown })?.message;
            return `${Object.prototype.toString.call(value)}${
                typeof message === "string" ? ` ${message}` : ""
            }`;
        } catch {
            return "(unprintable)";
        }
    }
}

beforeAll(async () => {
    await loadAllLazyRenderers();
    await loadGraphRenderers();
    await initCellsCore(
        readFileSync(
            resolve(repo, "packages/cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
});

test("no renderer throws on the spec, the docs examples or odd attributes", async () => {
    const findings = new Map<string, Finding>();
    let where = "";
    let drawing = false;
    const record = (kind: Kind, message: string) => {
        const signature = signatureOf(kind, message);
        const found = findings.get(signature);
        if (found) {
            found.count++;
            if (!found.where.includes(where)) found.where.push(where);
        } else
            findings.set(signature, {
                kind,
                signature,
                where: [where],
                count: 1,
                sample: message.slice(0, 1200),
            });
    };

    vi.spyOn(console, "log").mockImplementation(() => {});
    vi.spyOn(console, "warn").mockImplementation(() => {});
    vi.spyOn(console, "info").mockImplementation(() => {});
    vi.spyOn(console, "error").mockImplementation((...args: unknown[]) => {
        // The boundary's own report is counted as `boundary`.
        if (/^The <[^>]*> renderer failed:/.test(String(args[0]))) return;
        if (drawing) record("console", args.map(textOf).join(" "));
    });
    const onWindowError = (event: ErrorEvent) => {
        if (drawing) record("uncaught", textOf(event.error ?? event.message));
    };
    window.addEventListener("error", onWindowError);

    const cases: Case[] = [
        ...specCases(),
        ...docsExamples(),
        ...everyTag(),
        ...(process.env.CRASH_FUZZ ? fuzzCases() : []),
    ];
    // `CRASH_ONLY=<text>`: only the cases whose place holds it.
    // `CRASH_SHARD=<i>/<n>`: only every n-th case from the i-th (from 0),
    // for a run in several processes.
    const only = process.env.CRASH_ONLY;
    const [shard, shards] = (process.env.CRASH_SHARD ?? "0/1")
        .split("/")
        .map(Number);
    const write = () => {
        if (process.env.AUDIT_WRITE) {
            writeFileSync(
                process.env.AUDIT_WRITE,
                JSON.stringify(
                    [...findings.values()].sort((a, b) => b.count - a.count),
                    null,
                    1,
                ),
            );
        }
    };
    const Mode = process.env.CRASH_STRICT ? React.StrictMode : React.Fragment;
    let drawn = 0;
    for (const [index, c] of cases.entries()) {
        if (index % shards !== shard) continue;
        if (only && !c.where.includes(only)) continue;
        // What was found so far, should the run be stopped.
        if (++drawn % 250 === 0) write();
        where = c.where;
        let bridge: any;
        try {
            bridge = await loadCellsDocument(
                normalizeDocumentDast(lezerToDast(c.source)),
            );
        } catch (e) {
            const message = textOf(e);
            if (/panicked|unreachable|RuntimeError/.test(message)) {
                record("core", message);
            }
            continue;
        }
        let flat: any;
        try {
            flat = bridge.flatDast();
        } catch (e) {
            record("core", textOf(e));
            continue;
        }
        const store = createDoenetStore();
        const pageStore = {
            ...store,
            getState: () => {
                const state = store.getState();
                return {
                    ...state,
                    global: { ...state.global, renderingOnServer: false },
                };
            },
        };
        store.dispatch(_dastReducerActions._setFlatDastRoot(flat));
        const container = document.createElement("div");
        document.body.append(container);
        const root = createRoot(container, {
            onCaughtError: (error) => record("boundary", textOf(error)),
            onUncaughtError: (error) => record("uncaught", textOf(error)),
        });
        drawing = true;
        try {
            await act(async () => {
                root.render(
                    <Mode>
                        <Provider store={pageStore as any}>
                            {flat.children
                                .filter(
                                    (child: any) =>
                                        typeof child === "object" &&
                                        "id" in child,
                                )
                                .map((child: any) => (
                                    <Element
                                        key={child.id}
                                        id={child.id}
                                        ancestors=""
                                        annotation="original"
                                    />
                                ))}
                        </Provider>
                    </Mode>,
                );
            });
            // What an effect does once the first draw is on the page.
            await act(async () => {
                await new Promise((r) => setTimeout(r, 0));
            });
        } catch (e) {
            record("uncaught", textOf(e));
        }
        drawing = false;
        try {
            await act(async () => root.unmount());
        } catch (e) {
            record("uncaught", `unmount: ${textOf(e)}`);
        }
        container.remove();
    }
    window.removeEventListener("error", onWindowError);

    const found = [...findings.values()].sort((a, b) => b.count - a.count);
    write();
    const unknown = found
        .map((f) => {
            const known = CRASH_KNOWN[f.signature];
            const { only } = known ?? {};
            const where = only
                ? f.where.filter((w) => !only.includes(w))
                : known
                  ? []
                  : f.where;
            return { ...f, where };
        })
        .filter((f) => f.where.length > 0)
        .map(
            (f) =>
                `${f.signature} (×${f.count}, first in ${f.where[0]}; ${f.where.length} cases)`,
        );
    // What this run must find again: the corpus's entries, and with the
    // fuzz the fuzz's too; not what a run may miss.
    const fuzzed = Boolean(process.env.CRASH_FUZZ);
    const gone =
        only || shards > 1
            ? []
            : Object.entries(CRASH_KNOWN)
                  .filter(
                      ([, { seen }]) =>
                          seen === "always" || (seen === "fuzz" && fuzzed),
                  )
                  .flatMap(([s, { only }]) => {
                      const where = findings.get(s)?.where;
                      if (!where) return [s];
                      return (only ?? [])
                          .filter((w) => !where.includes(w))
                          .map((w) => `${s} (not in ${w})`);
                  });
    expect(
        unknown,
        "a renderer crash: fix it, or add it to CRASH_KNOWN with its issue",
    ).toEqual([]);
    expect(
        gone,
        "no longer found: remove these from CRASH_KNOWN in renderer-crash.allowlist.ts",
    ).toEqual([]);
});
