/**
 * The role a session was started under, read from the head of its log.
 *
 * A session may be started on a role in a model's place: the kind of
 * work it is for, which its machine resolves to a model. pi writes what
 * a new session was started on as its log's first `model_change`, and a
 * role there is a model of the provider `role`, so the log says the
 * role with nothing more written.
 *
 * A log that continues another's, as a rolled log or a fork does, opens
 * with that one's entries, its first `model_change` among them. So it
 * says the role its history was started under, and a turn both logs
 * hold is counted under one role whichever log gave it.
 *
 * A role is said only by what a session was started on. A log whose
 * first `model_change` comes after an answer is of a session moved to
 * another model part way, and that session was started under no role.
 */

import { isRecord } from "../internal/record.ts";
import { ROLE_PROVIDER } from "../roles/index.ts";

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

/** A log's line as an entry, or nothing where it is not one. */
function entryOf(line: string): Record<string, unknown> | undefined {
	try {
		const value: unknown = JSON.parse(line);
		return isRecord(value) ? value : undefined;
	} catch {
		// A line cut short or not JSON says nothing of a role, and the
		// lines after it still may.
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
 * nothing where the lines don't yet say. It reads no further than the
 * first `model_change` or the first answer, whichever comes first.
 */
export function roleStartedUnder(
	lines: Iterable<string>,
): string | null | undefined {
	for (const line of lines) {
		const entry = entryOf(line);
		if (entry === undefined) continue;
		if (entry.type === "model_change") return roleNamed(entry);
		if (isAnswer(entry)) return null;
	}
	return undefined;
}
