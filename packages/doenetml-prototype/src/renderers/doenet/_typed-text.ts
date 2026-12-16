import React from "react";

/**
 * What a field shows when every keystroke is sent to the core and the core
 * answers with the text it now holds.
 *
 * The answers arrive later than the keystrokes, so a field that showed the
 * core's text would go back to an earlier text while the student types on
 * ("world" shown as "w", then "wr"...), and lose keystrokes. The field shows
 * what was typed instead, and keeps a list of the texts it has sent and not
 * yet seen back. A text from the core that is on the list is the echo of a
 * keystroke: it and the texts sent before it are done with, and the field
 * takes it only once nothing sent after it is waiting. Any other text is a
 * change from elsewhere (a reset, another input bound to the same value), and
 * the field shows it at once.
 *
 * A text sent that the core already held brings no change, so it may stay on
 * the list until the next text arrives; it is then dropped with the others
 * before that one.
 */
export function useTypedText(
    fromCore: string,
    send: (text: string) => void,
): [string, (text: string) => void] {
    const [text, setText] = React.useState(fromCore);
    const pending = React.useRef<string[]>([]);

    React.useEffect(() => {
        const { stillPending, show } = takeFromCore(pending.current, fromCore);
        pending.current = stillPending;
        if (show) {
            setText(fromCore);
        }
    }, [fromCore]);

    const type = React.useCallback(
        (typed: string) => {
            setText(typed);
            pending.current.push(typed);
            send(typed);
        },
        [send],
    );

    return [text, type];
}

/**
 * The texts still waited for once the core answers `fromCore`, and whether
 * the field should now show it.
 */
export function takeFromCore(
    pending: readonly string[],
    fromCore: string,
): { stillPending: string[]; show: boolean } {
    const index = pending.indexOf(fromCore);
    if (index === -1) {
        return { stillPending: [], show: true };
    }
    const stillPending = pending.slice(index + 1);
    return { stillPending, show: stillPending.length === 0 };
}
