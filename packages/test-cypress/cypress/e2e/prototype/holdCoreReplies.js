/**
 * Hold the prototype's core replies back from the page, then let them through
 * one at a time, in order: a test of what a reader sees when the core answers
 * late. The cells worker talks to the page through Comlink, which listens for
 * `message` on a `Worker` or on a `MessagePort` (the shared worker pool's), so
 * both are wrapped. Only messages that come in while `hold` is set wait;
 * the rest, and everything once `hold` is cleared and `release()` called,
 * reach their listeners as they came.
 *
 * Call `holdCoreReplies(win)` before posting the document, so the viewer's
 * listeners are added through the wrapper.
 */
export function holdCoreReplies(win) {
    const control = {
        hold: false,
        /** The messages held so far, oldest first: `{ data }`. */
        held: [],
        /** Deliver the first `n` held messages (all of them by default). */
        release(n = control.held.length) {
            const out = control.held.splice(0, n);
            for (const m of out) m.deliver();
        },
    };
    for (const proto of [win.Worker.prototype, win.MessagePort.prototype]) {
        const add = proto.addEventListener;
        proto.addEventListener = function (type, listener, options) {
            if (type !== "message" || typeof listener !== "function") {
                return add.call(this, type, listener, options);
            }
            const wrapped = function (event) {
                if (!control.hold && control.held.length === 0) {
                    return listener.call(this, event);
                }
                control.held.push({
                    data: event.data,
                    deliver: () => listener.call(this, event),
                });
            };
            return add.call(this, type, wrapped, options);
        };
    }
    return control;
}
