/**
 * Close a hypha this machine keeps, for the cell that asked for it
 * and asks from another machine, as the act a machine declares runs
 * it: what was done, one JSON object, on stdout.
 *
 * A hypha a cell on one machine starts is often kept on another, so
 * the asker's own machine holds no record of it and its `hypha
 * autolyse` there can close nothing. It asks its node for the act
 * `hypha-close` on the machine that keeps it
 * (extensions/quest-workflow/verbs/far/close-asked.ts). That machine's
 * configuration declares the act as the words of one command, told
 * its asker, and what the asker fed is this program's standard input:
 *
 *     env PI_PACKAGE_DIR=<pi's install> \
 *         node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON \
 *         <install>/scripts/pi-hypha-close-at-home.ts ADDRESS < fed
 *
 * ADDRESS is the node's word and nobody else's: the address its node
 * proved of the session that asks, added as the last word because the
 * act's row says `asker`. What is fed is one line of JSON of at most
 * 4,096 bytes, `{"id", "act", "reason", "dryRun"}`: the hypha by its
 * long id; `autolyse`, `regress` or `undo`; why, which a regress
 * needs; and whether only to say what would change. Nothing fed says
 * who asks.
 *
 * Whether it closes is judged here, from this machine's own files
 * (extensions/quest-workflow/verbs/far/there/): the hypha's record
 * names that address as its asker, and nothing a session here would
 * hold for the person holds it. It removes nothing, so the same cell
 * undoes what it closed.
 *
 * One of those files is the logs of the hypha's sessions, read as a
 * session reads them, by code that loads pi's packages. The harness's
 * install carries none, so PI_PACKAGE_DIR names this machine's pi and
 * every pi import is bound to it before anything that reads a log is
 * loaded, as a shared host binds its own (scripts/pi-host.ts). Where
 * it names none, node looks for pi as it would, which finds it in a
 * tree with its own packages and nowhere else: the program then ends
 * 1 and says to name it.
 *
 * It needs no fence's leave but this account's own files, to write:
 * the hyphae and the journal of their structural changes. It reads
 * the rows sessions here keep, the mesh's presences, what waits on
 * the person and the sessions' logs. It runs with no other
 * environment, so it reads the home realm's folders under the
 * account's own home.
 *
 * It ends 0 with its answer; 3 where its word or what was fed is in
 * no shape it reads; 4 where this machine holds no such hypha, or no
 * close of it to undo; 5 where this machine's judgement closes
 * nothing; and 1 where it could not be done. Each but 0 says why in
 * one line on stderr.
 */

import { registerHooks } from "node:module";
import { isAbsolute } from "node:path";
import { ENDS } from "../extensions/quest-workflow/verbs/far/there/wire.ts";
import { piFromHost } from "../host/service/pi-resolution.ts";
import { type ActEnded, endAs } from "../lib/core/review/posting/home/acted.ts";
import { thisMachine } from "../lib/internal/machine/machine.ts";

const packageDir = process.env.PI_PACKAGE_DIR;
if (packageDir && isAbsolute(packageDir))
	registerHooks({ resolve: piFromHost(packageDir) });

/** Whether `error` is node finding no module by a name it was asked for. */
function foundNone(error: unknown): boolean {
	return (
		error instanceof Error &&
		"code" in error &&
		error.code === "ERR_MODULE_NOT_FOUND"
	);
}

let ended: ActEnded;
try {
	// Loaded only now, so what reads the logs binds pi through the hook.
	const { closeHere } = await import(
		"../extensions/quest-workflow/verbs/far/there/here.ts"
	);
	ended = await closeHere(process.argv[2], process.stdin);
} catch (error) {
	const said = error instanceof Error ? error.message : String(error);
	ended = {
		code: ENDS.failed,
		why: foundNone(error)
			? `${thisMachine()}'s hypha-close found no pi to read its sessions' logs by: have its act's command name that machine's pi install in PI_PACKAGE_DIR.`
			: `${thisMachine()} could not close it: ${said}`,
	};
}
endAs("pi-hypha-close-at-home", ended);
