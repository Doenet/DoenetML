import { filterPositionInfo } from "@doenet/parser";
import type { FlatDastRoot } from "@doenet/doenetml-worker";

// Load all of our conversion functions into the global scope
import * as ConvertFunctions from "../../src/index";
Object.assign(globalThis, ConvertFunctions);

/**
 * The converter that every conversion in a test run shares. The cells core
 * runs in the page, instantiated once.
 */
const converter = new ConvertFunctions.DoenetMLToPretext();
(globalThis as any).sharedConverter = () => converter;

/**
 * Script to be called by `webdriverio` to get the flat DAST the export
 * renders, without its position information.
 */
async function getFlatDast(source: string) {
    const flatDast = await converter._getStaticDast(source);
    return filterPositionInfo(flatDast as any) as any as FlatDastRoot;
}

(globalThis as any).getFlatDast = getFlatDast;
