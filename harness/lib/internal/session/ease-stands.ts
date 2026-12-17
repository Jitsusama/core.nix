/**
 * Whether this machine's node reads it as short of memory now.
 *
 * The node says so one way: while its machine reads over by its own
 * pressure it leaves an ask to ease for each idle session it would
 * have park sooner, a file in `ease/` beside the park switch, writes
 * it again while that lasts and takes it back once the machine reads
 * calm. So an ask that stands for any session says the machine is
 * short, by the one reading the node already acts on: whoever would
 * start something heavy can hold back by it and keep no number of its
 * own. On 17 December a laptop's two worst stalls of the night both
 * began with under 1,340 MiB free, and nothing that started a session
 * read that.
 */

import { readdirSync } from "node:fs";
import { join } from "node:path";
import { isEased, parkFolder } from "./park.ts";

/**
 * Whether an ask to ease stands for any session in `folder`, the park
 * workflow's own, as `isEased` reads each. No folder of asks, or one
 * that can't be read, says the machine isn't short: the node writes
 * there only while it is.
 */
export function easeStands(
	folder: string = parkFolder(),
	now: number = Date.now(),
): boolean {
	try {
		return readdirSync(join(folder, "ease")).some((session) =>
			isEased(session, folder, now),
		);
	} catch {
		return false;
	}
}
