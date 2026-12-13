/**
 * How the looks clock says that a carry's records couldn't be read.
 *
 * A look of a session that ended here goes only once the carry's
 * records say no carry closes it, and where they can't be read it
 * waits (looks.ts). So that this is no longer silent, the clock says
 * once a day where the record lies and the kernel's code, and that such
 * questions stay on the list meanwhile: on the session's screen
 * where it has one, and on standard error in a host, whose journal
 * that is, or where no screen took it, since a screen draws over
 * standard error.
 *
 * Each place and code is said once a day by every session that shares
 * this module, whichever of their clocks meets it first: a host runs
 * every conversation's clock, and each asks again every turn. Pi
 * loads the module once for the conversations a host opens in one
 * folder, so those share it; another folder's, and a reload, start
 * afresh and say it once more. What that costs: the other sessions
 * that share it show nothing, a plain pi with no screen writes it
 * where nothing may keep it, and what the sayer leaves unnamed past
 * its count waits its turn, a day or more (unread-said.ts).
 */

import { hosted } from "../../../lib/core/session/index.ts";
import {
	type UnreadSayer,
	unreadSayer,
} from "../../../lib/internal/carry/unread-said.ts";

/** Who says it on standard error. */
const WHO = "looks";

/** What every session that shares this module has said so far. */
const SAID = unreadSayer();

/** A session's screen, as much of it as saying this needs. */
export interface Screen {
	readonly hasUI: boolean;
	readonly ui: {
		readonly notify: (text: string, kind: "warning") => void;
	};
}

/**
 * Says that the carry's records failed to read with `errors` in one
 * turn of the clock, a line for each that `said` has words for
 * still: on `screen` where it has one, and on standard error in a
 * host or where no screen took it. Never throws: the look waits
 * whether or not anything heard why.
 */
export function tellUnread(
	errors: readonly unknown[],
	screen: Screen | undefined,
	said: UnreadSayer = SAID,
): void {
	for (const what of said(errors)) tell(what, screen);
}

/** Says `what` of a record that failed to read, and what it holds up. */
function tell(what: string, screen: Screen | undefined): void {
	const line = `${what}, so a question of a session that ended here stays on the list meanwhile.`;
	let seen = false;
	try {
		if (screen?.hasUI) {
			screen.ui.notify(line, "warning");
			seen = true;
		}
	} catch {
		// The screen is gone with its context: standard error has it.
	}
	if (seen && !hosted()) return;
	try {
		process.stderr.write(`${WHO}: ${line}\n`);
	} catch {
		// Standard error is closed; the look waits either way.
	}
}
