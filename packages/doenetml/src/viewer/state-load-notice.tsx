import React from "react";
import { useT } from "../i18n";
import { WaitingForSavedWorkContext } from "./waiting-for-saved-work";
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

const NOTICE_STYLE: React.CSSProperties = {
    backgroundColor: "var(--canvas)",
    color: "var(--canvasText)",
    borderWidth: 2,
    borderStyle: "solid",
    borderColor: "var(--mainYellow)",
    padding: "0.25em 0.5em",
};

/**
 * The message, in the same region, that the host hasn't answered with the
 * saved work (#5943), or only with another source's, and the way to start without it.
 */
function WaitingMessage() {
    const { message, saves, onStart } = React.useContext(
        WaitingForSavedWorkContext,
    );
    const t = useT();
    const ref = React.useRef<HTMLDivElement>(null);
    const start = () => {
        // The button goes, so the focus it had moves to the document.
        const document = ref.current
            ?.closest(".doenet-viewer")
            ?.querySelector<HTMLElement>(":scope > .doenet-document");
        if (document) {
            document.tabIndex = -1;
            document.style.outline = "none";
            document.focus({ preventScroll: true });
        }
        onStart();
    };
    return (
        <div
            ref={ref}
            className="doenet-saved-work-message"
            style={NOTICE_STYLE}
        >
            {message === "otherVersion" ? (
                <>
                    <b>
                        {t(
                            "saved-state-unavailable",
                            undefined,
                            "Your saved work could not be loaded.",
                        )}
                    </b>{" "}
                    {t(
                        "saved-work-other-version",
                        undefined,
                        "It belongs to another version of this activity.",
                    )}{" "}
                </>
            ) : (
                <>
                    <b>
                        {t(
                            "saved-work-waiting",
                            undefined,
                            "Your saved work hasn't loaded yet.",
                        )}
                    </b>{" "}
                    {t(
                        "saved-work-wait-or-start",
                        undefined,
                        "You can keep waiting, or start without it.",
                    )}{" "}
                </>
            )}
            {saves ? (
                <>
                    {t(
                        "saved-work-may-be-replaced",
                        undefined,
                        "If you start now, your earlier work may be replaced.",
                    )}{" "}
                </>
            ) : null}
            <button type="button" onClick={start}>
                {t(
                    "saved-work-start-without",
                    undefined,
                    "Start without saved work",
                )}
            </button>
        </div>
    );
}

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
    const { message: waitMessage } = React.useContext(
        WaitingForSavedWorkContext,
    );
    return (
        <div
            role="status"
            // Kept in view as the document is scrolled, over its graphs.
            style={
                waitMessage !== null
                    ? { position: "sticky", top: 0, zIndex: 1000 }
                    : undefined
            }
        >
            {regionOnPage && waitMessage !== null ? <WaitingMessage /> : null}
            {regionOnPage && shown !== null ? (
                <div className="doenet-state-load-notice" style={NOTICE_STYLE}>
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
