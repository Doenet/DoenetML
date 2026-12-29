import { createContext } from "react";

/**
 * Whether content is drawn inside a selected (highlighted) option of an
 * inline choice input, as the current viewer's
 * `ChoiceInputInlineContext.inOption`. A selected option has a dark
 * background, so content there leaves its text color to the option (white)
 * for contrast. With `selectMultiple`, more than one option can be selected.
 */
export const ChoiceOptionContext = createContext(false);
