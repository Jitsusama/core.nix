/**
 * A session's log and a roll of it, for the cases that carry a log
 * rolled: lines short enough to read in an assert, and a roll that
 * keeps the entries a case names, standing in for the session's own
 * (lib/internal/session/rollover.ts), which needs a branch pi made.
 */

import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import type { Rolls } from "../../../../../lib/internal/carry/log-rolled.ts";
import type {
	Entry,
	Rolled,
} from "../../../../../lib/internal/session/rollover.ts";

/** The header line of a log of the session `s-1`. */
export const HEADER = `{"type":"session","version":3,"id":"s-1","timestamp":"2026-12-10T00:00:00.000Z","cwd":"/x"}`;

/** The id of the record a roll here ends with. */
export const RECORD_ID = "rec-1";

/** One line of a log: an entry `id` after `parentId`, holding `text`. */
export const line = (id: string, parentId: string | null, text = ""): string =>
	JSON.stringify({ type: "message", id, parentId, text });

/** The entries a rollover keeps, `kept` by their ids, ending with its record of `parent`. */
export function rolledOf(parent: string, kept: readonly string[]): Rolled {
	const entries: Entry[] = kept.map((id, at) => ({
		type: "message",
		id,
		parentId: at === 0 ? null : (kept[at - 1] ?? null),
	}));
	const record = {
		parentSession: parent,
		parentLeaf: kept[kept.length - 1] ?? "",
		dropped: 1,
		carried: {},
	};
	entries.push({
		type: "custom",
		id: RECORD_ID,
		parentId: record.parentLeaf,
		customType: "session-rollover",
		data: record,
	});
	return {
		header: { type: "session", id: "other", timestamp: "now", cwd: "/y" },
		entries,
		record,
	};
}

/** A roll that keeps `kept` of a log no carry rolled before. */
export const keeping = (...kept: string[]): Rolls => ({
	roll: (parent) => rolledOf(parent, kept),
});

/** What `file`, gzipped, holds as lines. */
export const linesIn = (file: string): string[] =>
	gunzipSync(readFileSync(file)).toString("utf8").trimEnd().split("\n");
