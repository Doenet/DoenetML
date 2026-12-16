import React from "react";

/**
 * What a field shows when every keystroke is sent to the core and the core
 * answers with the text it now holds.
 *
 * The answers arrive later than the keystrokes, so a field that showed the
 * core's text would go back to an earlier text while the student types on
 * ("world" shown as "w", then "wr"...), and lose keystrokes. The field shows
 * what was typed instead, while any keystroke it sent is still unanswered.
 * Each send is matched to its own answer, not to a text: `send` returns a
 * promise that settles once the core's answer to that send is in the store.
 * When the last one is answered, the field shows the text the core holds.
 * That is the core's answer even when it differs from what was typed (a
 * trimmed or normalised text, a bound value), and a keystroke that changed
 * nothing leaves nothing waiting.
 *
 * A text from the core that arrives with nothing in flight is a change from
 * elsewhere (a reset, another input bound to the same value), and the field
 * shows it at once.
 */
export function useTypedText(
    fromCore: string,
    send: (text: string) => Promise<unknown> | unknown,
): [string, (text: string) => void] {
    const [text, setText] = React.useState(fromCore);
    // Sends whose answers have not reached the store yet.
    const inFlight = React.useRef(0);
    // Bumped when a send is answered, so the field then takes the core's text
    // even if that text did not change.
    const [answered, setAnswered] = React.useState(0);

    React.useEffect(() => {
        if (inFlight.current === 0) {
            setText(fromCore);
        }
    }, [fromCore, answered]);

    const type = React.useCallback(
        (typed: string) => {
            setText(typed);
            inFlight.current += 1;
            Promise.resolve(send(typed))
                .catch(() => {})
                .finally(() => {
                    inFlight.current -= 1;
                    setAnswered((n) => n + 1);
                });
        },
        [send],
    );

    return [text, type];
}
