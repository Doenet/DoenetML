import type {
    HeadlessCore,
    HeadlessCoreFactory,
    HeadlessCoreOptions,
} from "@doenet/utils";
import { coreFactoryOrDefault } from "./defaultCore";

export type CreateHeadlessCoreOptions = HeadlessCoreOptions & {
    /** The core to run, in place of the cells core. */
    coreFactory?: HeadlessCoreFactory;
};

/**
 * Create a core running `doenetML` without a browser.
 *
 * A `savedState` is applied as it is, without the checks `gradeState` makes;
 * use `gradeState` to grade one. Call `terminate()` on the core when done.
 */
export async function createHeadlessCore({
    coreFactory,
    ...options
}: CreateHeadlessCoreOptions): Promise<HeadlessCore> {
    return (await coreFactoryOrDefault(coreFactory)).create(options);
}
