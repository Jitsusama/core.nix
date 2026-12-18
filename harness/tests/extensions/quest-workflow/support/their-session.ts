/**
 * A session a quest of the person's is made and acted on in, as the
 * tests of what closes on their word share it: its log holding lines
 * of their own, its rows heard as their launcher hears them, and what
 * the session is told of a pick.
 */

import { join } from "node:path";
import {
	type ExtensionAPI,
	SessionManager,
} from "@earendil-works/pi-coding-agent";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	raiseKeptRows,
	takeBackWanted,
	tellHeldThrough,
} from "../../../../lib/guardian/wanted.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { processEnds, rowsHeard } from "../../support/held-rows.ts";

/** What a quest verb is asked. */
export type Asked = Parameters<typeof handle>[3];

/**
 * A session under `root` whose log holds `lines` as the person's
 * own, its rows `shown` to them as the mesh shows them, or not:
 * the quest state it acts on, the verbs asked of it, the row it
 * raised, the picks made of it and what the session heard of them.
 * `startsAgain` ends its process and starts another on the same
 * session, as a new harness laid on its machine does, answering the
 * row and the picks of the process that follows. `takesBack` is the
 * session taking back an act it holds for their word, by its name.
 * Its verbs reach pi through `given`, which runs nothing unless a
 * test gives one that does; the one made where none is given writes
 * what a verb appends into the session's log, as pi does, so the log
 * says what the session germinated.
 */
export function theirSession(
	root: string,
	lines: readonly string[],
	shown: boolean,
	given?: ExtensionAPI,
) {
	const sessionManager = SessionManager.inMemory(root);
	const pi =
		given ??
		fakePi({
			appendEntry: (customType: string, data?: unknown) => {
				sessionManager.appendCustomEntry(customType, data);
			},
		});
	for (const content of lines) {
		sessionManager.appendMessage({
			role: "user",
			content,
			timestamp: Date.now(),
		});
	}
	const ctx = {
		cwd: root,
		hasUI: false,
		sessionManager,
		ui: { notify: () => undefined },
	} as unknown as Parameters<typeof handle>[2];
	const state = createQuestState({ questsRoot: join(root, "quests") });
	const { row, picks } = rowsHeard(shown);
	const heard: string[] = [];
	tellHeldThrough(ctx, (text) => heard.push(text));
	const act = (asked: Asked) => handle(state, pi, ctx, asked);
	const startsAgain = () => {
		processEnds();
		const next = rowsHeard(shown);
		tellHeldThrough(ctx, (text) => heard.push(text));
		raiseKeptRows(ctx);
		return next;
	};
	const takesBack = (name: string) => takeBackWanted(ctx, name);
	return { state, ctx, act, row, picks, heard, startsAgain, takesBack };
}
