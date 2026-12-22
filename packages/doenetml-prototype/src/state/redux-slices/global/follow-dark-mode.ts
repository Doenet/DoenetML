/**
 * Follow the host's `darkMode` setting, as `DoenetViewer` does: "dark" and
 * "light" pin the theme, and anything else ("system", none, or the
 * prototype's old "auto") follows the OS's preference as it changes.
 * Calls `setDark` with the theme now and as it changes; returns a function
 * that stops following the OS.
 */
export function followDarkModeSetting(
    setting: string | undefined,
    setDark: (dark: boolean) => void,
): () => void {
    if (setting === "dark" || setting === "light") {
        setDark(setting === "dark");
        return () => {};
    }
    if (typeof window === "undefined" || !window.matchMedia) {
        return () => {};
    }
    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    const listener = () => setDark(mediaQuery.matches);
    mediaQuery.addEventListener("change", listener);
    listener();
    return () => mediaQuery.removeEventListener("change", listener);
}
