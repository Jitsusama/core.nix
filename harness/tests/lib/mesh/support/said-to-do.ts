/**
 * One to-do as a session's presence says it, for the cases that list
 * the person's to-dos, keep his put-off of one and show them in
 * /needs: the same saying in each, so a case names only what it turns.
 */
import type { SaidToDo } from "../../../../lib/mesh/presence-to-dos.ts";

/** The hypha the to-do is of, which its session on skiff extends. */
export const SKIFF_QUEST = "QEST-20261210-SKIFF1";

/** The to-do, ready and raised on 10 December, `over` laid on. */
export function saidToDo(over: Partial<SaidToDo> = {}): SaidToDo {
	return {
		quest: SKIFF_QUEST,
		id: "sign-in",
		title: "Sign in to the registry",
		why: "Only the person holds the key",
		minutes: 5,
		ready: true,
		raisedAt: "2026-12-10T09:00:00.000Z",
		said: 2,
		done: "person",
		...over,
	};
}
