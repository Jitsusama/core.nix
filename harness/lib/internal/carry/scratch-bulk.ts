/**
 * The folder `bulk` right in a scratch, which the harness keeps for
 * the parts of a scratch too large for one archive.
 *
 * A node brings such parts to `bulk/<the machine left>/`, each named
 * `<session>.scratch.<n>.tar` and `.partial` while it is staged, and
 * takes them away again. The parts of a pass sent ahead of a carry
 * lie there too, `<session>.ahead.<pass>.<n>.tar`, and on the
 * machine they are sent to the folder they are laid in,
 * `<session>.ahead/` (scratch-ahead.ts). So nothing under `bulk` goes with a carry,
 * and a carry says nothing of it, as of the harness's other names
 * (scratch-goes.ts). A session may have a folder of that name of its
 * own, though: none of 248 scratches did on 16 December 2026. Left
 * without a word, its work would be lost with a machine turned down
 * on a count it isn't part of, so a `bulk` holding anything but
 * parts where parts lie is named as staying, and needed.
 */

import { opendir } from "node:fs/promises";
import { join } from "node:path";
import { BULK } from "./scratch-goes.ts";

/** Why a `bulk` folder that holds more than parts is named. */
export const WHY_OTHERS =
	"a name the harness keeps, holding other than a carry's parts";

/** A part's name, a carry's or a pass's, laid or staged, numbered from one. */
const PART =
	/^[^/]+\.(scratch|ahead\.[1-9][0-9]*)\.[1-9][0-9]*\.tar(\.partial)?$/;

/** The name of the folder a session's passes are laid in. */
const LAID_AHEAD = /^[^/]+\.ahead$/;

/** The most entries looked at; a folder of more is said to hold others. */
const LOOKED_MOST = 16_384;

/**
 * Whether the entry `name` right in `scratch` is the parts' folder
 * and holds anything but parts: a folder to each machine left, and
 * in each only plain files named as parts are, and the folders
 * passes are laid in. One that can't be
 * read, or holds more entries than are looked at, is said to.
 */
export async function holdsOthers(
	scratch: string,
	name: string,
): Promise<boolean> {
	if (name !== BULK) return false;
	let looked = 0;
	try {
		for await (const machine of await opendir(join(scratch, BULK))) {
			if (!machine.isDirectory()) return true;
			const parts = await opendir(join(scratch, BULK, machine.name));
			for await (const part of parts) {
				looked += 1;
				if (looked > LOOKED_MOST) return true;
				if (part.isDirectory() && LAID_AHEAD.test(part.name)) continue;
				if (!part.isFile() || !PART.test(part.name)) return true;
			}
		}
	} catch {
		// A folder that can't be read may hold a session's own.
		return true;
	}
	return false;
}
