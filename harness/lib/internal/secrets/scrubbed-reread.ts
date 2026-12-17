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
 *
 * That listing for each text was, on a copy of a laptop's load on 17
 * December, 16 MB of the 97 MB a resting pi allocated over three of
 * its minute's looks. So a folder of such files says the same thing
 * once for all it keeps (`scrubbedFiles`, mirrored-files.ts): asked
 * before any kept parse is answered, it lets go every one, read again
 * or not, once the credentials known are not those it was scrubbed by.
 * A credential learnt while one listing is under way is caught by the
 * next ask, not inside that listing.
 */

import { hash } from "node:crypto";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import type { MirroredFiles } from "../files/mirrored-files.ts";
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

/**
 * How a folder's mirror reads files whose `parse` scrubs by the
 * credentials `env` holds: each file's text weighed as
 * `rereadsScrubbed` weighs it, none where the file can't be read or
 * parsed; and what the parses go by, for a folder read as asked to
 * let go what it kept by.
 */
export function scrubbedFiles<T extends object>(
	parse: (text: string) => T | undefined,
	env: NodeJS.ProcessEnv = process.env,
): Required<Pick<MirroredFiles<T>, "read" | "readOff" | "by">> {
	const reread = rereadsScrubbed(parse, env);
	return {
		read(path, was) {
			try {
				return reread(readFileSync(path, "utf8"), was);
			} catch {
				// Gone or torn since it was listed: nothing to read.
				return undefined;
			}
		},
		async readOff(path, was) {
			try {
				return reread(await readFile(path, "utf8"), was);
			} catch {
				// Gone or torn since it was listed: nothing to read.
				return undefined;
			}
		},
		by: () => knownAs(env),
	};
}
