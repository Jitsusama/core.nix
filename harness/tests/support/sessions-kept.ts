/**
 * What a machine keeps of its sessions, written under a test's own
 * root as the harness finds it there with `XDG_STATE_HOME` set to the
 * root's `state`: a session's record, as the quest workflow leaves
 * one, and a host's roster of the conversations it keeps.
 */

import { mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** A folder of the harness's own state under `root`, made if missing. */
function kept(root: string, ...folder: string[]): string {
	const at = join(root, "state", "pi", "agentic-harness.pi", ...folder);
	mkdirSync(at, { recursive: true });
	return at;
}

/** What a record says of its session, beyond when it opened. */
export interface RecordLeft {
	sessionId: string;
	/** The folder the session worked in. */
	cwd: string;
	/** When it closed, as an ISO time; left out, the record is open. */
	closedAt?: string;
	/** How it ended: `died`, `parked` and the rest. */
	endReason?: string;
	/** When it opened, as an ISO time; left out, three days ago. */
	openedAt?: string;
	/** The quest it was on, by id. */
	quest?: string;
}

/**
 * Writes a session's record under `root`. Its file is dated `written`
 * where given, as one nothing wrote since.
 */
export function recordLeft(
	root: string,
	record: RecordLeft,
	written?: number,
): void {
	const file = join(
		kept(root, "quest-workflow", "sessions"),
		`${record.sessionId}.json`,
	);
	const opened = Date.now() - 3 * 24 * 60 * 60 * 1000;
	writeFileSync(
		file,
		JSON.stringify({
			instanceId: "instance",
			openedAt: new Date(opened).toISOString(),
			...record,
		}),
	);
	if (written !== undefined) {
		utimesSync(file, new Date(written), new Date(written));
	}
}

/**
 * Writes the roster of the host `key` under `root`, keeping one
 * conversation: the session `sessionId`, at work in `cwd`.
 */
export function rosterKeeps(
	root: string,
	key: string,
	sessionId: string,
	cwd: string,
): void {
	const entry = {
		sessionId,
		file: `/logs/${sessionId}.jsonl`,
		cwd,
		attended: false,
		since: "2026-11-11T00:30:00.000Z",
	};
	writeFileSync(
		join(kept(root, "host-rosters"), `${key}.json`),
		JSON.stringify({ v: 1, key, sessions: [entry] }),
	);
}
