// A slower CPU for every thread of the pages under test: the main thread,
// the workers, and the pool that compiles wasm. Chrome's own
// `Emulation.setCPUThrottlingRate` slows the main thread alone, so a core in a
// worker ran at full speed under it.
//
// Each renderer process is stopped and resumed (SIGSTOP, SIGCONT) a hundred
// times a second, running 1/rate of the time. That needs no privilege, and
// works where there are signals: not on Windows. To see what it does here:
//
//   node browser/tti/cpu-throttle.mjs 4
import { once } from "node:events";
import { pathToFileURL } from "node:url";
import {
    Worker,
    isMainThread,
    parentPort,
    workerData,
} from "node:worker_threads";

const PERIOD_MS = 10;
/** How often the list of renderer processes is read again. */
const POLL_MS = 20;
const MAX_PROCESSES = 32;

if (!isMainThread && workerData?.cpuThrottle) stopAndResume(workerData);

/** The timing loop, on a thread of its own so that the driver's work never
 * delays it. `shared[0]` is 1 while it runs, the rest are process ids. */
function stopAndResume({ shared, rate }) {
    const never = new Int32Array(new SharedArrayBuffer(4));
    const sleep = (ms) => ms > 0 && Atomics.wait(never, 0, 0, ms);
    const signal = (pid, name) => {
        try {
            process.kill(pid, name);
        } catch {
            // It has ended since the list was read.
        }
    };
    parentPort.postMessage("running");
    while (Atomics.load(shared, 0) === 1) {
        const start = performance.now();
        sleep(PERIOD_MS / rate);
        // The same processes resumed as stopped, whatever the list says now.
        const pids = [...shared.subarray(1)].filter((pid) => pid > 0);
        for (const pid of pids) signal(pid, "SIGSTOP");
        sleep((performance.now() - start) * (rate - 1));
        for (const pid of pids) signal(pid, "SIGCONT");
    }
}

/**
 * Slow every renderer of `browser`, those that start later too, to `rate`
 * times slower, until the returned `stop` is awaited (before the browser is
 * closed). A rate of 1 does nothing.
 */
export async function throttleCpu(browser, rate) {
    if (!(rate > 1)) return async () => {};
    if (process.platform === "win32")
        throw new Error("a slower CPU needs signals, which Windows lacks");
    const session = await browser.newBrowserCDPSession();
    const shared = new Int32Array(
        new SharedArrayBuffer(4 * (1 + MAX_PROCESSES)),
    );
    shared[0] = 1;
    async function readProcesses() {
        const { processInfo } = await session.send("SystemInfo.getProcessInfo");
        const pids = processInfo
            .filter((p) => p.type === "renderer")
            .map((p) => p.id);
        for (let i = 0; i < MAX_PROCESSES; i++)
            Atomics.store(shared, i + 1, pids[i] ?? 0);
    }
    await readProcesses();
    const worker = new Worker(new URL(import.meta.url), {
        workerData: { cpuThrottle: true, shared, rate },
        // Not the driver's, which may be for its own script (`--input-type`).
        execArgv: [],
    });
    const ended = once(worker, "exit");
    await once(worker, "message");
    let polling = true;
    const poll = (async () => {
        while (polling) {
            await new Promise((ok) => setTimeout(ok, POLL_MS));
            if (polling) await readProcesses();
        }
    })();
    // Seen by whoever awaits `stop`.
    poll.catch(() => {});
    ended.catch(() => {});
    return async () => {
        polling = false;
        Atomics.store(shared, 0, 0);
        await ended;
        await poll;
        await session.detach();
    };
}

/**
 * How many times slower `rate` makes a fixed loop, on the page and in a
 * worker of it at once.
 */
async function measure(browser, rate) {
    const page = await browser.newPage();
    const loops = () =>
        page.evaluate(async () => {
            const loop = `(() => {
                const start = performance.now();
                let x = 0;
                for (let i = 0; i < 1e8; i++) x += Math.sqrt(i);
                return performance.now() - start;
            })()`;
            const url = URL.createObjectURL(new Blob([`postMessage(${loop})`]));
            const worker = new Worker(url);
            const inWorker = new Promise((ok) => {
                worker.onmessage = (e) => ok(e.data);
            });
            const onPage = (0, eval)(loop);
            return { page: onPage, worker: await inWorker };
        });
    await loops();
    const before = await loops();
    const stop = await throttleCpu(browser, rate);
    const after = await loops();
    await stop();
    await page.close();
    return {
        page: after.page / before.page,
        worker: after.worker / before.worker,
    };
}

if (
    isMainThread &&
    import.meta.url === pathToFileURL(process.argv[1] ?? "").href
) {
    // Here, not above: the timing loop's thread loads this file too.
    const { launch } = await import("./common.mjs");
    const rate = Number(process.argv[2] ?? 4);
    const browser = await launch();
    for (let i = 0; i < 3; i++) {
        const { page, worker } = await measure(browser, rate);
        console.log(
            `asked ${rate}x: page ${page.toFixed(2)}x, worker ${worker.toFixed(2)}x`,
        );
    }
    await browser.close();
}
