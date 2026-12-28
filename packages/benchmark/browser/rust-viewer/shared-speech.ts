/**
 * `?sharedSpeech=parent` (a same-origin iframe only): MathJax's speech
 * worker, which each viewer's MathJax starts for itself, is one worker for
 * every iframe of the page, kept on the parent page. Each viewer keeps its
 * own core worker. A measurement prototype for the memory benchmark
 * (`packages/memory-benchmark`, `--shared-speech`), not the viewer's path.
 *
 * MathJax 4 starts its speech worker from a small blob script
 * (`self.maps = …; importScripts(speech-worker.js)`) and speaks to it one
 * task at a time: the worker says `Ready` once, then answers each command
 * with `Finished` (and may `Log`). So the hub queues the viewers' commands,
 * sends one at a time and routes each answer to the viewer whose command it
 * answers. A viewer's `setup` (locale, domain, style, modality) is global in
 * the worker; before another viewer's command the hub sends that viewer's
 * own last setup again, so one viewer's speech settings don't reach
 * another's math.
 */
type Data = { cmd: string; data?: unknown };
type Client = {
    deliver(data: Data): void;
    setup: Data | null;
};
type Task = { client: Client; message: Data; internal: boolean };

class SpeechHub {
    private worker: Worker | null = null;
    private ready = false;
    private queue: Task[] = [];
    private busy: Task | null = null;
    /** The client whose setup the worker holds. */
    private setupOf: Client | null = null;
    private clients = new Set<Client>();

    constructor(private host: Window) {}

    connect(blob: Blob, client: Client) {
        if (!this.worker) {
            const url = (this.host as any).URL.createObjectURL(blob);
            this.worker = new (this.host as any).Worker(url) as Worker;
            (this.host as any).URL.revokeObjectURL(url);
            this.worker.onmessage = (e: MessageEvent<Data>) =>
                this.receive(e.data);
        }
        this.clients.add(client);
        // Each viewer's MathJax waits for its own `Ready`.
        if (this.ready) queueMicrotask(() => client.deliver({ cmd: "Ready" }));
    }

    disconnect(client: Client) {
        this.clients.delete(client);
        this.queue = this.queue.filter((t) => t.client !== client);
        if (this.setupOf === client) this.setupOf = null;
    }

    post(client: Client, message: Data) {
        if (message.cmd === "setup") client.setup = message;
        this.queue.push({ client, message, internal: false });
        this.next();
    }

    private receive(data: Data) {
        if (data.cmd === "Ready") {
            this.ready = true;
            for (const c of this.clients) c.deliver(data);
            this.next();
            return;
        }
        if (data.cmd !== "Finished") {
            // `Log`: to the viewer whose command is running.
            this.busy?.client.deliver(data);
            return;
        }
        const task = this.busy;
        this.busy = null;
        if (task && !task.internal && this.clients.has(task.client)) {
            task.client.deliver(data);
        }
        this.next();
    }

    private next() {
        if (!this.ready || this.busy || !this.queue.length) return;
        const task = this.queue[0];
        // The worker holds another viewer's setup: restore this one's first.
        if (
            task.message.cmd !== "setup" &&
            this.setupOf !== task.client &&
            task.client.setup
        ) {
            this.busy = {
                client: task.client,
                message: task.client.setup,
                internal: true,
            };
            this.setupOf = task.client;
            this.worker!.postMessage(task.client.setup);
            return;
        }
        this.queue.shift();
        if (task.message.cmd === "setup") this.setupOf = task.client;
        this.busy = task;
        this.worker!.postMessage(task.message);
    }
}

/** Route this realm's MathJax speech worker to the parent page's hub. */
export function shareSpeechWorkerWithParent() {
    const parent = window.parent as unknown as { __speechHub?: SpeechHub };
    parent.__speechHub ??= new SpeechHub(window.parent);
    const hub = parent.__speechHub;
    // MathJax makes its worker's blob, starts the worker from its URL and
    // revokes it at once: keep each small script blob, to hand to the hub.
    const blobs = new Map<string, Blob>();
    const createObjectURL = URL.createObjectURL.bind(URL);
    URL.createObjectURL = (obj: Blob | MediaSource) => {
        const url = createObjectURL(obj);
        if (obj instanceof Blob && obj.type === "text/javascript") {
            blobs.set(url, obj);
        }
        return url;
    };
    const RealWorker = window.Worker;
    window.Worker = function (
        this: unknown,
        url: string | URL,
        options?: WorkerOptions,
    ) {
        const blob = blobs.get(String(url));
        // MathJax's speech script is a two-line loader; anything else
        // (the core's worker) is a real worker of this realm.
        if (!blob || blob.size > 2048) return new RealWorker(url, options);
        blobs.delete(String(url));
        const facade = {
            onmessage: null as ((e: { data: Data }) => void) | null,
            onerror: null,
            postMessage(message: Data) {
                hub.post(client, message);
            },
            terminate() {
                hub.disconnect(client);
            },
            addEventListener() {},
            removeEventListener() {},
        };
        const client: Client = {
            setup: null,
            deliver: (data) => facade.onmessage?.({ data }),
        };
        hub.connect(blob, client);
        window.addEventListener("pagehide", () => hub.disconnect(client));
        return facade;
    } as unknown as typeof Worker;
}
