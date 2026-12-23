import React from "react";
import { useT } from "../i18n";

/**
 * The notice beside the document that the host could not give the
 * reader's saved work, in the host's words, as `DocViewer`'s
 * `StateLoadNoticeRegion` (#1741): the document stays, started without
 * that work. While the reports are held back so that the work isn't
 * overwritten (#2759), it says so and offers the way out.
 *
 * A live region always on the page, whose text is added only after it has
 * been through a commit of its own: text put on the page with its region
 * is not announced.
 */
export function StateLoadNotice({
    message,
    held,
    onReplace,
}: {
    message: string | null;
    held: boolean;
    onReplace: () => void;
}) {
    const t = useT();
    const [regionOnPage, setRegionOnPage] = React.useState(false);
    React.useEffect(() => setRegionOnPage(true), []);
    return (
        <div role="status">
            {regionOnPage && message !== null ? (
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
                    {message}
                    {held ? (
                        <>
                            {" "}
                            {t(
                                "saved-state-held",
                                undefined,
                                "Your saved work is being kept, so nothing you do here is saved unless you replace it.",
                            )}{" "}
                            <button type="button" onClick={onReplace}>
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
