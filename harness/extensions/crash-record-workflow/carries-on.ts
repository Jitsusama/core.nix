/**
 * A held pi names, while it runs, the command that carries its record
 * on (lib/internal/session/record-named.ts): at each start on a record,
 * at each run's end until it is named, and again once what its hold
 * was named was taken back. Why it is named none goes to the system's
 * log, once for each reason.
 *
 * Only a hold's own pi names anything: never a subagent, nor a pi a
 * session's command started, each of which runs below a hold that is
 * another pi's, and never one with no screen.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { isSubagent } from "../../lib/internal/fence/fence-stage.ts";
import {
	type JournalCommand,
	sayInJournal,
} from "../../lib/internal/session/journal.ts";
import {
	isNamingTakenBack,
	NAMING_TAKEN_BACK,
	recordNamer,
	unnamedLine,
} from "../../lib/internal/session/record-named.ts";
import { CALL_VARIABLE } from "../../lib/internal/shell/reap.ts";

/**
 * Has this pi name the command that carries its record on, where a hold
 * runs it. `pid` is this pi's own, by which a holder that runs it itself
 * is known.
 */
export function namesItsRecord(
	pi: ExtensionAPI,
	pid: number,
	journal: JournalCommand | undefined,
): void {
	const env = process.env;
	if (isSubagent(env) || env[CALL_VARIABLE] !== undefined) return;
	const namer = recordNamer({
		say: (unnamed) => sayInJournal(unnamedLine(unnamed), journal),
	});
	pi.events.on(NAMING_TAKEN_BACK, (data) => {
		if (isNamingTakenBack(data)) namer.takenBack(data.session);
	});
	pi.on("session_start", (_event, ctx) => {
		if (!ctx.hasUI) return;
		namer.runs({
			env,
			pid,
			args: process.argv.slice(2),
			session: ctx.sessionManager.getSessionId(),
			sessionFile: ctx.sessionManager.getSessionFile(),
			folder: ctx.cwd,
		});
	});
	pi.on("agent_end", () => namer.ended());
	// A reload, a resume or a fork starts a runtime whose own namer asks
	// afresh, and a quit ends the pi: an ask still out at either, as a
	// second-long one of the launcher's program is, names nothing after.
	// It reaches no naming made before the shutdown was said.
	pi.on("session_shutdown", () => namer.left());
}
