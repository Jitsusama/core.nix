/**
 * An entry of the stripped-source cache put in other words, for a test
 * that shows a second start runs what the first kept: a start that says
 * the words read the entry, where one that stripped the file again
 * would run the file.
 */

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
	entryName,
	entryText,
	stripCodeHash,
} from "../../../lib/internal/stripped-source.mjs";

/** Where the cache keeps its entries, beneath a state folder. */
export const KEPT_UNDER = ["pi", "agentic-harness.pi", "stripped-source"];

/**
 * Writes `code` over the entry the cache under the state folder `state`
 * kept for the module at `file`, a real path, and throws where it kept
 * none.
 */
export function keptReads(state: string, file: string, code: string): void {
	const name = entryName(
		pathToFileURL(file).href,
		readFileSync(file, "utf8"),
		stripCodeHash(),
	);
	const [entry] = readdirSync(join(state, ...KEPT_UNDER), {
		recursive: true,
		withFileTypes: true,
	}).filter((each) => each.name === name);
	if (entry === undefined) throw new Error(`no entry kept for ${file}`);
	writeFileSync(join(entry.parentPath, name), entryText(code));
}
