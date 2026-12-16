/**
 * A reader that keeps what a file read as (reread.ts), for a parse
 * that scrubs. Such a parse goes by the credentials the process knows
 * as much as by the text: a value kept from before a credential was
 * learnt still shows it. So what is kept is answered only while the
 * credentials known are those it was scrubbed by, and is otherwise
 * parsed, and so scrubbed, again.
 *
 * On 16 December no presence file on a laptop held a credential its
 * reader knew (0 of 394, by a resting session's environment), so this
 * guards what has not been seen. It costs one listing of the
 * environment's names for each text weighed: over 402 records, all
 * touched a round, 25 ms of processor a round against 14 ms without,
 * where parsing them all cost 70 ms.
 */

import { hash } from "node:crypto";
import { rereads } from "../files/reread.ts";
import { knownSecrets } from "./secrets.ts";

/**
 * What says, in a few bytes, which credentials the environment holds
 * by value: other whenever one is learnt, dropped or changed.
 */
function knownAs(env: NodeJS.ProcessEnv): string {
	const each = knownSecrets(env).map(({ name, value }) => `${name}=${value}`);
	return hash("sha256", each.join("\0"), "base64");
}

/**
 * A reader of texts by `parse`, which scrubs by the credentials `env`
 * holds: as `rereads` makes one, but what a file read as before is
 * answered only while those credentials are what they were when it
 * was weighed.
 */
export function rereadsScrubbed<T extends object>(
	parse: (text: string) => T | undefined,
	env: NodeJS.ProcessEnv = process.env,
): (text: string, was?: T) => T | undefined {
	return rereads(parse, () => knownAs(env));
}
