import React from "react";
import { useT } from "../i18n";
import { useAppDispatch, useAppSelector } from "../state/hooks";
import {
    _coreReducerActions,
    selfSelector as coreSelector,
} from "../state/redux-slices/core/slice";

/**
 * The notice beside the document that the host could not give the
 * reader's saved work, in the host's words, as `DocViewer`'s
 * `StateLoadNoticeRegion` (#1741): the document stays, started without
 * that work. While the reports are held back so that the work isn't
 * overwritten (#2759), it says so and offers the way out. Saved work the
 * worker could not restore (#1944) is told of here too, as `DocViewer`
 * tells of a state in an older format.
 *
 * `DoenetViewer`'s one `role="status"` region, which the document draws
 * first inside `div.doenet-viewer` (`Document`), always on the page, and
 * whose text is added only after it has been through a commit of its own:
 * text put on the page with its region is not announced.
 */
export type StateLoadNoticeValue = {
    /** The host's words for why it could not give the saved work. */
    message: string | null;
    /** Whether the reports are held back for it. */
    held: boolean;
    /** The reader's choice to replace the saved work. */
    onReplace: () => void;
};

/** What `DoenetML` has to say of the saved work (`useSpliceSavedState`),
 * for the notice the document draws. */
export const StateLoadNoticeContext = React.createContext<StateLoadNoticeValue>(
    { message: null, held: false, onReplace: () => {} },
);

export function StateLoadNotice() {
    const { message, held, onReplace } = React.useContext(
        StateLoadNoticeContext,
    );
    const t = useT();
    const dispatch = useAppDispatch();
    // Saved work the worker could not restore (#1944): the document
    // started fresh. The host's own words, when it has also said why it
    // could not give the work, come first.
    const refused = useAppSelector(coreSelector).savedStateRefused;
    const shown =
        message ??
        (refused === null
            ? null
            : refused.older
              ? t(
                    "saved-state-from-older-version",
                    undefined,
                    "It was saved by an earlier version of Doenet, so this activity has started fresh.",
                )
              : t(
                    "saved-state-started-fresh",
                    undefined,
                    "This activity has started fresh.",
                ));
    const shownHeld = held || (refused?.held ?? false);
    const replace = () => {
        dispatch(_coreReducerActions._setSavedStateRefused(null));
        onReplace();
    };
    const [regionOnPage, setRegionOnPage] = React.useState(false);
    React.useEffect(() => setRegionOnPage(true), []);
    return (
        <div role="status">
            {regionOnPage && shown !== null ? (
                <div
                    className="doenet-state-load-notice"
                    style={{
                        backgroundColor: "var(--canvas)",
                        color: "var(--canvasText)",
                        borderWidth: 2,
                        borderStyle: "solid",
                        borderColor: "var(--mainYellow)",
                        padding: "0.25em 0.5em",
                    }}
                >
                    <b>
                        {t(
                            "saved-state-unavailable",
                            undefined,
                            "Your saved work could not be loaded.",
                        )}
                    </b>{" "}
                    {shown}
                    {shownHeld ? (
                        <>
                            {" "}
                            {t(
                                "saved-state-held",
                                undefined,
                                "Your saved work is being kept, so nothing you do here is saved unless you replace it.",
                            )}{" "}
                            <button type="button" onClick={replace}>
                                {t(
                                    "saved-state-replace",
                                    undefined,
                                    "Replace saved work with this",
                                )}
                            </button>
                        </>
                    ) : null}
                </div>
            ) : null}
        </div>
    );
}
