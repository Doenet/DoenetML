import { BasicComponent } from "../types";

/**
 * An `<animateFromSequence>` draws nothing. Its steps come from the
 * document's clock (`keepClock`, `state/redux-slices/core/thunks.ts`), which
 * runs it where it isn't drawn too.
 */
export const AnimateFromSequence: BasicComponent = () => null;
