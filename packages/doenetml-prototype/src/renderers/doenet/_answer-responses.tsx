/**
 * The host's button beside an answer for the responses to it, as
 * `DoenetViewer`'s `AnswerResponseButton`
 * (`packages/doenetml-legacy/src/Viewer/renderers/utils/AnswerResponseButton.tsx`),
 * with its markup and stylesheet: shown with `showAnswerResponseButton`,
 * it reads the count of responses `answerResponseCounts` gives for the
 * answer, and a click asks the host for them (`requestAnswerResponses`).
 * An answer is known by the `rootName` its submitted event carries: its
 * element's html id as the view gives it, without the host's
 * `prefixForIds` (#3996).
 */
import React from "react";
import {
    Button,
    Tooltip,
    TooltipAnchor,
    TooltipProvider,
} from "@ariakit/react";
import { useAppStore } from "../../state/hooks";
import { useT } from "../../i18n";
import { IdPrefixContext } from "../utils";
import "@doenet/doenetml-editor/styles/renderers/utils/AnswerResponseButton.css";

export type AnswerResponses = {
    showAnswerResponseButton: boolean;
    answerResponseCounts: Record<string, number>;
};

export const AnswerResponsesContext = React.createContext<AnswerResponses>({
    showAnswerResponseButton: false,
    answerResponseCounts: {},
});

/** The button for the answer drawn as `htmlId`, element `componentIdx`;
 * none unless the host asked for it. */
export function AnswerResponseButton({
    htmlId,
    componentIdx,
}: {
    htmlId: string | undefined;
    componentIdx: number;
}) {
    const { showAnswerResponseButton, answerResponseCounts } = React.useContext(
        AnswerResponsesContext,
    );
    const idPrefix = React.useContext(IdPrefixContext);
    const store = useAppStore();
    const t = useT();
    if (!showAnswerResponseButton || !htmlId) return null;
    const rootName = htmlId.startsWith(idPrefix)
        ? htmlId.slice(idPrefix.length)
        : htmlId;
    const numResponses = answerResponseCounts[rootName] ?? 0;
    return (
        <TooltipProvider>
            <TooltipAnchor className="answer-response-tooltip-anchor">
                <Button
                    className="doenet-button action-button answer-response-button"
                    onClick={() => {
                        const host = store.instance.host;
                        const message = {
                            subject: "requestAnswerResponses",
                            answerComponentIdx: componentIdx,
                            answerId: rootName,
                            activityId: host.activityId,
                            docId: host.docId,
                        };
                        if (host.messageParent && window.parent) {
                            window.parent.postMessage(message);
                        } else {
                            window.postMessage(message);
                        }
                    }}
                >
                    {numResponses}
                </Button>
            </TooltipAnchor>
            <Tooltip className="answer-response-tooltip">
                {t(
                    "answer-show-responses",
                    { count: numResponses, answerId: rootName },
                    `Show ${numResponses} response${
                        numResponses === 1 ? "" : "s"
                    } to ${rootName}`,
                )}
            </Tooltip>
        </TooltipProvider>
    );
}
