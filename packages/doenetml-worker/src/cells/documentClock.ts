/**
 * The clock of a document whose viewer keeps its timer (ADR 0116, ADR 0120
 * Decision 1): the core says when it next needs to hear the time, and the
 * viewer asks (`advanceClock`) once that long has passed. It tells the
 * document's own time, which stands still while a step is late: a step that
 * took longer than an animation's interval, or a page in the background, is
 * followed by the next one interval later, as in the JavaScript core, and not
 * by every step missed.
 */
export class DocumentClock {
    /** When the document next needs the time, in its own time. */
    _wakeAt: number | null = null;
    /** The time last told. */
    _told: number | null = null;
    /** What the page's clock is ahead by. */
    _lag = 0;

    _now() {
        return performance.now() - this._lag;
    }

    /** A document loaded, which needs the time at `wakeAt`. One restored
     * with an animation running has the time of the page that saved it. */
    start(wakeAt: number | null | undefined) {
        this._told = null;
        this._lag = 0;
        this.next(wakeAt);
        if (this._wakeAt !== null) this._lag = this._now() - this._wakeAt;
    }

    /** A call left the document needing the time at `wakeAt`. */
    next(wakeAt: number | null | undefined) {
        this._wakeAt = wakeAt ?? null;
    }

    /** How long until the document needs the time, in ms; null when nothing
     * waits for it. */
    wakeIn(): number | null {
        return this._wakeAt === null
            ? null
            : Math.max(0, this._wakeAt - this._now());
    }

    /** The time to tell the document, if it needs it now. */
    due(): number | null {
        if (this._wakeAt === null) return null;
        const now = this._now();
        if (now < this._wakeAt) return null;
        // An animation that just started asks for the time at once, which
        // the core says as the time it last heard: it starts now.
        const startsNow = this._told !== null && this._wakeAt <= this._told;
        if (!startsNow) this._lag += now - this._wakeAt;
        this._told = startsNow ? now : this._wakeAt;
        return this._told;
    }
}
