import { BasicComponent } from "../types";

type AnimateFromSequenceData = {
    props: {
        animationOn: boolean;
        /** Milliseconds between steps. */
        animationInterval: number;
    };
};

/**
 * An `<animateFromSequence>` draws nothing. Its steps come from the
 * document's own time: the worker tells the core the time when the core
 * asks for it (`setTime` at `nextWakeAt`, ADR 0120, Decision 1), and the
 * steps reach the viewer as replies it did not ask for. It is started and
 * stopped by the document (a `<callAction>`, an input bound to
 * `animationOn`).
 */
export const AnimateFromSequence: BasicComponent<
    AnimateFromSequenceData
> = () => null;
