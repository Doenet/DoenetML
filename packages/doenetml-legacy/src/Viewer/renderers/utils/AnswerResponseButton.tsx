import React from "react";
import {
    Button,
    Tooltip,
    TooltipProvider,
    TooltipAnchor,
} from "@ariakit/react";
import "@doenet/doenetml-editor/styles/renderers/utils/AnswerResponseButton.css";
import { DoenetMLFlags } from "../../../doenetml";
import { useT } from "../../../utils/i18n";

export function AnswerResponseButton({
    answerId,
    answerComponentIdx,
    activityId,
    docId,
    numResponses = 0,
    flags,
}: {
    answerId: string;
    answerComponentIdx: number;
    activityId: string;
    docId: string;
    numResponses?: number;
    flags: DoenetMLFlags;
}) {
    const t = useT();

    return (
        <TooltipProvider>
            <TooltipAnchor className="answer-response-tooltip-anchor">
                <Button
                    className="doenet-button action-button answer-response-button"
                    onClick={() => {
                        const message = {
                            subject: "requestAnswerResponses",
                            answerComponentIdx,
                            answerId,
                            activityId,
                            docId,
                        };
                        if (flags.messageParent && window.parent) {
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
                    { count: numResponses, answerId },
                    `Show ${numResponses} response${
                        numResponses === 1 ? "" : "s"
                    } to ${answerId}`,
                )}
            </Tooltip>
        </TooltipProvider>
    );
}
