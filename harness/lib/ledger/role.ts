/**
 * The role a session was started under, read from the head of its log,
 * and the role it was moved to part way, read from the entry of the
 * move wherever in the log that lies.
 *
 * A session may be started on a role in a model's place: the kind of
 * work it is for, which its machine resolves to a model. pi writes what
 * a new session was started on as its log's first `model_change`, and a
 * role there is a model of the provider `role`, so the log says the
 * role with nothing more written.
 *
 * A session may be handed a kind of work in its seed instead, and
 * names no model at all (lib/roles/handed.ts). Its log opens on the
 * model its machine starts any session on, and says the role in the
 * entry its move writes before its first request (`ROLE_ENTRY`): the
 * kind's role, whether or not the machine had a model for it. So a
 * first `model_change` that names a model settles nothing, and the
 * log is read on to that entry or to the first answer. Only an entry
 * that says the kind which chose the role is read so: a start on a
 * role writes one too, saying no kind, and a session started again
 * on a role may write it after its answers, where a roll would carry
 * it ahead of them.
 *
 * A log that continues another's, as a rolled log or a fork does, opens
 * with that one's entries, its first `model_change` among them. So it
 * says the role its history was started under, and a turn both logs
 * hold is counted under one role whichever log gave it.
 *
 * A role is said only by what a session was started on. A log whose
 * first `model_change` comes after an answer is of a session moved to
 * another model part way, and that session was started under no role;
 * so was one that names a role in a later `model_change`, with no
 * entry of its start.
 *
 * One log can say a role its history does not: where the log it
 * continues held an answer before any `model_change`, as a pi from
 * before the start was written leaves it, and named a role later. A
 * roll keeps the change and not the answer, so the rolled log opens on
 * the role. Its own turns are then counted under it.
 *
 * A session started on a role may be moved up to another at a
 * compaction, once (lib/roles/drift.ts), and its log says so in an
 * entry of its own, stamped as it is written. A roll keeps that
 * entry as it was, so a log that continues a moved one's says the
 * same move at the same time, ahead of every turn of its own.
 */

import { isRecord } from "../internal/record.ts";
import { DRIFT_ENTRY, ROLE_ENTRY, ROLE_PROVIDER } from "../roles/index.ts";

/**
 * A role's name. What a log says is kept in the ledger and printed in
 * its reports, so a word not shaped as a name is no role. It is held
 * to a name's shape and not to the roles this harness knows: a log is
 * read for its role once, and a pass of an older harness would keep
 * none for good of a role named since.
 */
const ROLE_NAME = /^[a-z][a-z0-9-]{0,31}$/u;

/** The role a `model_change` names, or null where it names a model. */
function roleNamed(entry: Record<string, unknown>): string | null {
	const { provider, modelId } = entry;
	if (provider !== ROLE_PROVIDER || typeof modelId !== "string") return null;
	return ROLE_NAME.test(modelId) ? modelId : null;
}

/**
 * The role the entry of a start that was handed a kind names, or null
 * where the entry is no such entry, says no kind, or its word is not
 * shaped as a name.
 */
function roleKept(entry: Record<string, unknown>): string | null {
	if (entry.type !== "custom" || entry.customType !== ROLE_ENTRY) return null;
	const { data } = entry;
	if (!isRecord(data) || typeof data.kind !== "string") return null;
	const { role } = data;
	return typeof role === "string" && ROLE_NAME.test(role) ? role : null;
}

/**
 * An entry's time as pi stamps one: an instant in UTC, whose text
 * sorts as its time does beside a turn's.
 */
const STAMP = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z$/u;

/**
 * The move the log's line `line` says: the role its session was moved
 * to and when. Nothing where the line is no entry of a move, names no
 * role, or is stamped with no time.
 */
export function moveSaid(
	line: string,
): { role: string; at: string } | undefined {
	const entry = entryOf(line);
	if (entry?.type !== "custom" || entry.customType !== DRIFT_ENTRY) {
		return undefined;
	}
	const { data, timestamp } = entry;
	if (!isRecord(data) || typeof data.to !== "string") return undefined;
	if (!ROLE_NAME.test(data.to)) return undefined;
	if (typeof timestamp !== "string" || !STAMP.test(timestamp)) return undefined;
	return { role: data.to, at: timestamp };
}

/** A log's line as an entry, or nothing where it will not read as one. */
function entryOf(line: string): Record<string, unknown> | undefined {
	try {
		const value: unknown = JSON.parse(line);
		return isRecord(value) ? value : undefined;
	} catch {
		// Not JSON: nothing can be said of what it was.
		return undefined;
	}
}

/** Whether an entry is a model's answer. */
function isAnswer(entry: Record<string, unknown>): boolean {
	return isRecord(entry.message) && entry.message.role === "assistant";
}

/**
 * The role the session of a log was started under, from the log's
 * lines in order: its name, null where it was started under none, and
 * nothing where the lines don't say. It reads no further than a
 * first `model_change` of the provider of roles, the entry of a start
 * handed a kind, or the first answer, whichever comes first. Only the
 * first `model_change` is read for a role: a later one is a move.
 *
 * A line that will not read as an entry ends the reading with nothing
 * said. It may have been the start itself, and the `model_change`
 * after a start on a role always names a model, so reading on would
 * say no role of a session started on one.
 */
export function roleStartedUnder(
	lines: Iterable<string>,
): string | null | undefined {
	let started = false;
	for (const line of lines) {
		if (line.trim() === "") continue;
		const entry = entryOf(line);
		if (entry === undefined) return undefined;
		if (entry.type === "model_change" && !started) {
			// A start on the provider of roles says its role here or none: no
			// kind was handed a session that named one.
			if (entry.provider === ROLE_PROVIDER) return roleNamed(entry);
			started = true;
			continue;
		}
		const kept = roleKept(entry);
		if (kept !== null) return kept;
		if (isAnswer(entry)) return null;
	}
	return undefined;
}
