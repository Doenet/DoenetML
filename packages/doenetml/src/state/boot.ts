/**
 * Bringing up the cells core's worker robustly, as `DocViewer.startCore`
 * does (`packages/doenetml-legacy/src/Viewer/coreWorkerBoot.ts`,
 * Doenet/DoenetApps#2957): the handshake (creating the worker and giving it
 * the source, the flags and the attempt) is time-boxed, and a handshake
 * that neither finishes nor fails in its budget is taken for a wedged
 * worker, which is ended and the handshake tried again with a fresh one,
 * after a backoff. The evaluation that follows (`retrieveDast`) is not
 * time-boxed: it is legitimately slow on a large document.
 *
 * The page-wide `doenetGlobalConfig` keys `DocViewer` reads are read here
 * too, so a host (or a test) tunes both viewers alike: `coreBootMaxAttempts`,
 * `coreHandshakeWatchdogMs`, and the test seam `__doenetTestCoreInitHook`.
 */
import type { DoenetInstance } from "./instance";

/** How many handshakes a load tries, unless the host says. */
export const DEFAULT_CORE_BOOT_MAX_ATTEMPTS = 3;
/** One handshake's budget on an uncontended page. */
export const DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS = 15_000;
/** The most a contended page widens it to. */
export const MAX_CORE_HANDSHAKE_WATCHDOG_MS = 90_000;
export const CORE_BOOT_RETRY_DELAY_MS = 250;
export const MAX_CORE_BOOT_RETRY_DELAY_MS = 4_000;

/** What a document whose worker never started shows, `DocViewer`'s
 * `CORE_START_FAILED_MESSAGE`. */
export const CORE_START_FAILED_MESSAGE =
    "This document could not be started. Please reload the page.";

/** The name of an error that says the document itself could not be built,
 * `DocViewer`'s `DOCUMENT_BUILD_ERROR_NAME`: no retry can help it. */
export const DOCUMENT_BUILD_ERROR_NAME = "DoenetDocumentBuildError";

/** What a document that could not be built shows ahead of its cause,
 * `DocViewer`'s `CORE_START_FAILED_DOCUMENT_MESSAGE`. */
export const CORE_START_FAILED_DOCUMENT_MESSAGE =
    "This document could not be built. There is a problem in the document itself, " +
    "so reloading will not help.";

/** Whether `err` says the document itself could not be built. */
export function isDocumentBuildError(err: unknown): boolean {
    return (
        typeof err === "object" &&
        err !== null &&
        (err as { name?: unknown }).name === DOCUMENT_BUILD_ERROR_NAME
    );
}

/** The name of an error that says a file the document needs could not be
 * loaded: the cells core's wasm (`packages/doenetml-worker`'s
 * `missingFileError.ts`) or the math engine's (`mathWasm.ts` of
 * `packages/doenetml-editor`). Its message says which file. */
export const MISSING_FILE_ERROR_NAME = "DoenetMissingFileError";

/** What such a document shows ahead of the error's message. */
export const CORE_START_MISSING_FILE_MESSAGE =
    "This document could not be started, because a file it needs could not be " +
    "loaded. Please reload the page.";

/** Whether `err` says a file the document needs could not be loaded. */
export function isMissingFileError(err: unknown): boolean {
    return (
        typeof err === "object" &&
        err !== null &&
        (err as { name?: unknown }).name === MISSING_FILE_ERROR_NAME
    );
}

/** The phases `DocViewer` awaits its test seam at. */
export type BootPhase = "stateLoad" | "handshake" | "generate";

type BootConfig = {
    coreBootMaxAttempts?: unknown;
    coreHandshakeWatchdogMs?: unknown;
    __doenetTestCoreInitHook?: unknown;
};

function config(): BootConfig {
    const shared = (globalThis as any).window?.doenetGlobalConfig;
    return typeof shared === "object" && shared !== null ? shared : {};
}

function positive(value: unknown): number | undefined {
    return typeof value === "number" && Number.isFinite(value) && value > 0
        ? value
        : undefined;
}

/** How many handshakes a load tries: the host's `coreBootMaxAttempts`, or
 * the default. */
export function maxBootAttempts(): number {
    const n = positive(config().coreBootMaxAttempts);
    return n === undefined ? DEFAULT_CORE_BOOT_MAX_ATTEMPTS : Math.floor(n);
}

/** Handshakes running on the page now, across documents. */
let handshakesInFlight = 0;

/**
 * One handshake's budget: the host's `coreHandshakeWatchdogMs` as it is, or
 * the base widened by how many handshakes the page runs per core, capped,
 * as `handshakeWatchdogMsFor` does (#1711).
 */
export function handshakeBudgetMs(): number {
    const explicit = positive(config().coreHandshakeWatchdogMs);
    if (explicit !== undefined) return explicit;
    const cores = pageCores();
    const pressure = Math.max(1, handshakesInFlight / cores);
    return Math.min(
        MAX_CORE_HANDSHAKE_WATCHDOG_MS,
        DEFAULT_CORE_HANDSHAKE_WATCHDOG_MS * pressure,
    );
}

/** The wait before retry `attempt` (0-based): exponential, capped, with a
 * jitter so documents that timed out together don't retry in lockstep. */
export function retryDelayMs(attempt: number): number {
    const backoff = CORE_BOOT_RETRY_DELAY_MS * 2 ** attempt;
    return (
        Math.min(backoff, MAX_CORE_BOOT_RETRY_DELAY_MS / 2) *
        (1 + Math.random())
    );
}

/**
 * The test seam at `phase`: what a test's hook returns, to await, or
 * nothing when no test set one, so a load in production never waits on it
 * (nor yields to the event loop for it), as in `DocViewer`.
 */
export function bootHook(
    phase: BootPhase,
    attempt: number,
): void | Promise<void> {
    const hook = config().__doenetTestCoreInitHook;
    if (typeof hook === "function") {
        return Promise.resolve(hook(phase, attempt));
    }
}

/** A handshake that ran out of its budget. `contended` when the page ran
 * more handshakes than it has cores as it started or timed out: then the time is put down
 * to the page being busy rather than to a wedged worker, as `DocViewer`
 * does (#1711). */
export class HandshakeTimeout extends Error {
    constructor(
        ms: number,
        readonly contended = false,
    ) {
        super(`The core's worker did not start within ${ms} ms`);
        this.name = "HandshakeTimeout";
    }
}

/** The cores the page may use, as `handshakeBudgetMs` counts them. */
function pageCores(): number {
    return Math.max(1, (globalThis as any).navigator?.hardwareConcurrency || 1);
}

/**
 * Run `handshake` within its budget: its result, or a `HandshakeTimeout`
 * once the budget is spent. The handshake counts toward the page's
 * pressure while it runs.
 */
export async function withHandshakeBudget<T>(
    handshake: () => Promise<T>,
): Promise<T> {
    const ms = handshakeBudgetMs();
    handshakesInFlight++;
    // Busy if more ran than the page has cores when it started, or when its
    // budget ran out: of handshakes that time out together, the first to
    // be ended leaves the rest fewer.
    const busyAtStart = handshakesInFlight > pageCores();
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
        return await Promise.race([
            handshake(),
            new Promise<never>((_, reject) => {
                timer = setTimeout(
                    () =>
                        reject(
                            new HandshakeTimeout(
                                ms,
                                busyAtStart || handshakesInFlight > pageCores(),
                            ),
                        ),
                    ms,
                );
            }),
        ]);
    } finally {
        clearTimeout(timer);
        handshakesInFlight--;
    }
}

/**
 * End a worker taken for wedged at once. A wedged worker serializes every
 * call behind the one that hung, so its own `terminate` would not answer:
 * its thread is ended without one, as `DocViewer` does on a timeout. Unless
 * the page was busy (`suspectWedge` false, #1711), it is ended as wedged, so
 * a worker shared with other documents takes no more cores, and a retry
 * starts on another; a busy page's shared worker goes on taking them.
 */
export function killWedgedWorker(
    instance: DoenetInstance,
    suspectWedge = true,
) {
    const { terminate } = instance;
    instance.worker = undefined;
    instance.terminate = undefined;
    terminate?.(suspectWedge);
}
