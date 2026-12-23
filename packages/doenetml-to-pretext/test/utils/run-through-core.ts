/**
 * This file exports an object that can be used in tests. It spawns a headless browser and
 * loads the doenet core worker into that browser.
 */
import http from "node:http";
import type { AddressInfo } from "node:net";
import { remote } from "webdriverio";
import type { FlatDastRoot } from "@doenet/doenetml-worker";
// @ts-ignore
import _convertScript from "./dist/dast-to-flat-dast/index.js?raw";
const convertScript: string = _convertScript;

/**
 * Serve the test page and the convert script to the browser over loopback.
 *
 * The convert script is ~37 MB. It used to be pushed into the page as the
 * argument of a `browser.execute`, serialized through WebDriver, which took
 * ~32 s of a browser startup on a 4-core machine — most of the 40 s the
 * `beforeAll` of `pretext-export.test.ts` then had. Fetched by Chrome itself,
 * it loads in a few seconds. Serving the page from a real HTTP origin also
 * keeps what the old `browser.mock` was for: module workers from blob URLs need
 * a non-null origin, and Chrome rejects them on about:blank.
 *
 * One server for the whole test process, started on first use; `unref` so it
 * never keeps the process alive.
 */
let pageServer: Promise<string> | undefined;
function servePage(): Promise<string> {
    pageServer ??= new Promise((resolve, reject) => {
        const server = http.createServer((req, res) => {
            if (req.url === "/convert.js") {
                res.writeHead(200, { "Content-Type": "text/javascript" });
                res.end(convertScript);
            } else {
                res.writeHead(200, { "Content-Type": "text/html" });
                res.end(
                    '<!DOCTYPE html><html><head><script type="module" src="/convert.js"></script></head><body></body></html>',
                );
            }
        });
        server.on("error", (error) => {
            pageServer = undefined;
            reject(error);
        });
        server.listen(0, "127.0.0.1", () => {
            server.unref();
            const { port } = server.address() as AddressInfo;
            resolve(`http://127.0.0.1:${port}/`);
        });
    });
    return pageServer;
}

/**
 * How long the *page* is given to produce an answer. Resolving rather than
 * rejecting is deliberate: the caller then gets a string that fails its
 * snapshot and names the problem, instead of a bare timeout.
 *
 * The literal is repeated inside the in-page function below and cannot be
 * shared with it — that function is serialized into the browser, where this
 * module does not exist. This constant is here to be *compared against*, in
 * {@link SESSION_BUDGET_MS}'s reasoning; keep the two in step by hand.
 */
const PAGE_BUDGET_MS = 5000;

/**
 * How long a whole `browser.execute` round trip is given, page work included.
 *
 * Anything past {@link PAGE_BUDGET_MS} is not the document taking its time —
 * the in-page watchdog would have answered by then. It is the WebDriver session
 * no longer answering at all, which is how `pretext-export.test.ts` failed
 * three times on this branch, always in the last tests of the file.
 *
 * What was actually wrong was upstream of WebDriver: every conversion leaked
 * its core worker, so one page accumulated ~50 of them. Measured across the
 * file, Chrome grew by 7.0 GB and was still climbing at the last test; with
 * the leak fixed the same measurement is 1.9 GB and plateaus. The renderer ran
 * the runner out of memory and stopped servicing BiDi — the run that prompted
 * this note reported it as `Command network.continueRequest ... timed out`.
 * `sharedConverter` fixes that — one converter, and so one core worker, for
 * the whole page: capped at 6 GB with `systemd-run -p MemoryMax=6G`, the
 * leaking build never finished at all while the fixed one passes in ~66 s. On
 * CI the same file went from 166,595 ms with two failures to ~52,000 ms with
 * none.
 *
 * This budget stays as the net underneath, because a session that has stopped
 * answering must not be waited on: it does not fail, it hangs, and a hang
 * spreads to every test after it. Blowing this budget means throwing the
 * session away rather than waiting on it.
 */
const SESSION_BUDGET_MS = 20000;

/**
 * How long {@link RunThroughCore.close} waits for a polite `deleteSession`
 * before walking away from it. Comfortably inside vitest's 10 s `afterAll`
 * hook timeout, so a session that has stopped answering cannot fail the hook.
 */
const CLOSE_BUDGET_MS = 5000;

/**
 * How long one attempt at starting the browser is given, from `remote()` to the
 * convert script being loaded into the page.
 *
 * Starting can hang rather than fail. Without a preinstalled ChromeDriver
 * (`CHROMEDRIVER_PATH`, which the devcontainer sets), webdriverio's `remote()`
 * downloads one on every fresh machine, and none of those requests has a
 * timeout. A hang throws nothing, so `pretext-export.test.ts`'s `beforeAll`
 * used to run into vitest's hook timeout (40 s, as it failed on CI) before its
 * retry loop ever got to retry. This budget turns a hang into an error the
 * loop can act on.
 *
 * A started browser is normally ready in a few seconds. The budget is generous
 * because a machine with no Chrome installed downloads one (~150 MB) here.
 */
export const STARTUP_BUDGET_MS = 60000;

/**
 * Sentinel for "did not settle within its budget" (see {@link within}): a
 * round trip that blew {@link SESSION_BUDGET_MS}, or a startup that blew
 * {@link STARTUP_BUDGET_MS}.
 */
const WEDGED = Symbol("webdriver session wedged");

/** Where webdriverio will get ChromeDriver from, for the startup log. */
function chromedriverSource() {
    return process.env.CHROMEDRIVER_PATH
        ? `preinstalled at ${process.env.CHROMEDRIVER_PATH}`
        : "downloaded by webdriverio (CHROMEDRIVER_PATH unset)";
}

/** Settle with `promise`, or with {@link WEDGED} if it takes over `ms`. */
async function within<T>(
    promise: Promise<T>,
    ms: number,
): Promise<T | typeof WEDGED> {
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
        return await Promise.race([
            promise,
            new Promise<typeof WEDGED>((resolve) => {
                timer = setTimeout(() => resolve(WEDGED), ms);
            }),
        ]);
    } finally {
        clearTimeout(timer);
    }
}

/**
 * End a session without ever waiting on it indefinitely.
 *
 * `deleteSession` is itself a WebDriver command, so on a session that has
 * stopped answering it does not answer either: it neither resolves nor rejects.
 */
async function endSession(browser: WebdriverIO.Browser) {
    await within(
        // Swallowing the rejection is what keeps a failed teardown from
        // becoming an unhandled rejection after the race has walked away, but
        // say so rather than losing it silently.
        browser.deleteSession().catch((error) => {
            console.warn(`Could not end the browser session: ${error}`);
        }),
        CLOSE_BUDGET_MS,
    );
}

/**
 * Times each step of a browser startup, so that a startup that hangs can say
 * which step it hung on, and one that succeeds can say where its time went.
 */
class StartupSteps {
    private readonly started = Date.now();
    private readonly finished: string[] = [];
    current = "not started";
    abandoned = false;

    async run<T>(name: string, step: () => Promise<T>): Promise<T> {
        if (this.abandoned) {
            throw new Error(`Browser startup abandoned before "${name}"`);
        }
        this.current = name;
        const start = Date.now();
        const result = await step();
        this.finished.push(`${name} ${Date.now() - start} ms`);
        this.current = "done";
        return result;
    }

    /** e.g. `start browser 524 ms, subscribe to page logs 2 ms` */
    summary() {
        return this.finished.join(", ") || "none";
    }

    elapsed() {
        return Date.now() - this.started;
    }
}

/**
 * What to ask the page for. One discriminated union rather than three
 * near-identical `browser.execute` calls, because the function below is
 * *serialized* into the browser and so cannot share anything with this module —
 * every helper it needs has to be written inside it, and was, three times over.
 */
type PageJob = { core: TestCore } & (
    | {
          kind: "convert";
          source: string;
          fragment: boolean;
          variantIndex?: number;
      }
    | { kind: "convertMultiple"; sources: string[] }
);

/**
 * The core the export runs on in this test run: the cells core, the
 * default, or the JavaScript core when `DOENET_PRETEXT_TEST_CORE` is
 * `javascript` (the `javascript` vitest project).
 */
export type TestCore = "cells" | "javascript";
export const TEST_CORE: TestCore =
    process.env.DOENET_PRETEXT_TEST_CORE === "javascript"
        ? "javascript"
        : "cells";

/**
 * A processor that allows calls to be made to core via a headless browser.
 */
export class RunThroughCore {
    browser?: WebdriverIO.Browser = undefined;
    /** The startup in progress or finished; `undefined` once closed. */
    private startup?: Promise<WebdriverIO.Browser>;
    /** Steps of {@link startup}, so {@link close} can abandon it mid-flight. */
    private startupSteps?: StartupSteps;

    constructor() {
        // Start right away, so the browser boots while vitest gets ready.
        this.beginStartup();
    }

    private beginStartup() {
        const steps = new StartupSteps();
        this.startupSteps = steps;
        this.startup = this.start(steps);
        // Claim the rejection: whoever calls `ready()` sees it and reports it.
        // Left alone, a failed startup the constructor began would also
        // surface as an unhandled rejection and fail the run on its own.
        this.startup.catch(() => {});
    }

    /**
     * Start the browser and load the convert script into it, within
     * {@link STARTUP_BUDGET_MS}, saying which step hung if it did not finish.
     */
    private async start(steps: StartupSteps): Promise<WebdriverIO.Browser> {
        let browser: WebdriverIO.Browser | undefined;
        const work = (async () => {
            browser = await steps.run("start browser", () =>
                remote({
                    capabilities: {
                        browserName: "chrome",
                        "goog:chromeOptions": {
                            args: ["headless", "disable-gpu"],
                        },
                        "moz:firefoxOptions": {
                            args: ["-headless"],
                        },
                    },
                    logLevel: "error",
                }),
            );
            const b = browser;
            await steps.run("subscribe to page logs", async () => {
                // Set up logging of console.log messages from scripts the
                // browser is executing
                await b.sessionSubscribe({ events: ["log.entryAdded"] });
                b.on("log.entryAdded", (entry) => this.onLog(entry));
            });
            // The page loads the convert script itself (see `servePage`);
            // a module script in <head> runs before the load event that
            // `url()` waits for.
            await steps.run("load page and convert script", async () =>
                b.url(await servePage()),
            );
            await steps.run("check convert script loaded", async () => {
                const loaded = await b.execute(
                    () => typeof (window as any).sharedConverter === "function",
                );
                if (!loaded) {
                    throw new Error(
                        "The page loaded, but the convert script did not define sharedConverter",
                    );
                }
            });
            return b;
        })();
        // Settle quietly if this startup is walked away from below; the
        // outcome is reported through `result` instead.
        work.catch(() => {});

        let result: WebdriverIO.Browser | typeof WEDGED;
        try {
            result = await within(work, STARTUP_BUDGET_MS);
        } catch (error) {
            steps.abandoned = true;
            if (browser) {
                await endSession(browser);
            }
            throw new Error(
                `Browser failed to start during "${steps.current}" (finished: ${steps.summary()}): ${error}`,
            );
        }

        if (result === WEDGED || steps.abandoned) {
            steps.abandoned = true;
            // A step still hanging may yet finish. Once it does, the next step
            // sees `abandoned` and gives up; end whatever session `remote()`
            // handed back by then, rather than leave Chrome running.
            work.catch(() => {}).then(() => {
                if (browser) {
                    return endSession(browser);
                }
            });
            throw new Error(
                result === WEDGED
                    ? `Browser did not start within ${STARTUP_BUDGET_MS} ms; stuck on "${steps.current}" (finished: ${steps.summary()}). ChromeDriver: ${chromedriverSource()}.`
                    : "Browser startup was abandoned by close()",
            );
        }

        // Straight to stderr: vitest does not print what a passing file sends
        // to `console`, and this line is wanted most when a run passes slowly.
        process.stderr.write(
            `[run-through-core] browser ready in ${steps.elapsed()} ms (${steps.summary()}); ChromeDriver: ${chromedriverSource()}\n`,
        );
        this.browser = result;
        return result;
    }

    async onLog(message: unknown) {
        console.log(
            "[webdriverio browser]",
            ...(message as any).args.map((a: any) => a.value),
        ); // (message as any).text, "args:", (message as any).args);
    }
    /**
     * Give the session back, without ever waiting on it indefinitely.
     *
     * Awaiting `deleteSession` bare — which is what this used to do — turns one
     * wedged round trip into a hang that outlives the test that caused it, so
     * the *next* test times out too and `afterAll` times out after that. That
     * is exactly the three-failure shape seen in
     * https://github.com/Doenet/DoenetML/actions/runs/31852722677.
     *
     * So: drop the handle first, then give the teardown a bounded chance to be
     * polite (see {@link endSession}). A startup still in flight is abandoned,
     * and ends its own session if it ever gets one. Either way the caller gets
     * control back and {@link ready} builds a fresh session.
     */
    async close() {
        const browser = this.browser;
        this.browser = undefined;
        this.startup = undefined;
        if (this.startupSteps) {
            this.startupSteps.abandoned = true;
            this.startupSteps = undefined;
        }
        if (browser) {
            await endSession(browser);
        }
    }

    /**
     * Have a live browser, starting one if there is not. Rejects, rather than
     * hangs, if starting takes longer than {@link STARTUP_BUDGET_MS}; the next
     * call then starts afresh.
     */
    async ready(): Promise<WebdriverIO.Browser> {
        if (!this.startup) {
            this.beginStartup();
        }
        const startup = this.startup!;
        try {
            return await startup;
        } catch (error) {
            if (this.startup === startup) {
                this.startup = undefined;
                this.startupSteps = undefined;
            }
            throw error;
        }
    }

    /**
     * Run one {@link PageJob} in the browser, giving up on a wedged session and
     * retrying on a fresh one.
     *
     * The retry is bounded at one, and it fires only on a session that has
     * missed {@link SESSION_BUDGET_MS} — four times what the page is allowed —
     * so it cannot paper over a slow or wrong document. A test whose page work
     * genuinely misbehaves still fails, with the in-page watchdog's message.
     */
    private async run(job: PageJob): Promise<unknown> {
        let lastError: unknown;

        for (let attempt = 0; attempt < 2; attempt++) {
            const browser = await this.ready();

            const execution = browser.execute(
                async (theJob: PageJob) =>
                    new Promise(async (resolve) => {
                        window.setTimeout(
                            () =>
                                resolve(
                                    "" +
                                        new Error(
                                            "Took too long to execute script",
                                        ),
                                ),
                            5000,
                        );
                        try {
                            if (theJob.kind === "convertMultiple") {
                                resolve(
                                    await sharedConverter(
                                        theJob.core,
                                    ).convertMultiple(theJob.sources),
                                );
                            } else {
                                // @ts-ignore
                                const dast = await sharedConverter(
                                    theJob.core,
                                ).convert(theJob.source, {
                                    fragment: theJob.fragment,
                                    variantIndex: theJob.variantIndex,
                                });
                                resolve(dast);
                            }
                        } catch (e) {
                            resolve("" + e);
                        }
                    }),
                job,
            );
            // The race below may walk away from this promise, and an abandoned
            // rejection is an unhandled one. Claim it here rather than letting
            // the session teardown surface as a process-level failure.
            execution.catch(() => {});

            const result = await within(execution, SESSION_BUDGET_MS);

            if (result !== WEDGED) {
                return result;
            }

            lastError = new Error(
                `WebDriver did not answer within ${SESSION_BUDGET_MS} ms, though the page had only ${PAGE_BUDGET_MS} ms to work; discarding the session.`,
            );
            // `close()` drops the handle before it waits, and bounds the wait,
            // so this both returns and leaves `ready()` able to build a new
            // session.
            await this.close().catch(() => {});
        }

        throw lastError;
    }

    /**
     * Create a PreTeXt document from DoenetML. This document includes a root `<pretext>` tag.
     *
     * If you only want a fragment of a PreTeXt document (e.g. without the root `<pretext>` tag), use `processToFlatDastAsFragment` instead.
     */
    async processToFlatDast(input: string): Promise<FlatDastRoot> {
        return (await this.run({
            core: TEST_CORE,
            kind: "convert",
            source: input,
            fragment: false,
        })) as FlatDastRoot;
    }
    /**
     * Create a fragment of a PreTeXt document from DoenetML. The output will not be a complete PreTeXt document,
     * but should be suitable for embedding inside a larger PreTeXt document.
     */
    async processToFlatDastAsFragment(
        input: string,
        { variantIndex }: { variantIndex?: number } = {},
    ): Promise<FlatDastRoot> {
        return (await this.run({
            core: TEST_CORE,
            kind: "convert",
            source: input,
            fragment: true,
            variantIndex,
        })) as FlatDastRoot;
    }

    /**
     * Convert multiple DoenetML fragments via doenetMLToPretextInstance.convertMultiple.
     * Each fragment is converted in fragment mode and should have unique xml:id's.
     */
    async processMultipleFragmentsToFlatDast(
        inputs: string[],
    ): Promise<string[]> {
        return (await this.run({
            core: TEST_CORE,
            kind: "convertMultiple",
            sources: inputs,
        })) as string[];
    }
}
