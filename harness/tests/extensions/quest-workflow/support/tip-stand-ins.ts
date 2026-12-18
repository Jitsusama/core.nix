/**
 * Stand-ins for who is at a hypha's tip: a presence that says the
 * hypha, and a machine that says how each session stands. Shared by the
 * tests of the tip's judge and of the launcher's start, which read the
 * same judge and so must stand the same things in.
 */

import type { LivenessAsked } from "../../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";

/** The hypha a stand-in presence says it extends. */
export const TIP_HYPHA = "QEST-20261218-AAA111";

/** `session`'s presence at TIP_HYPHA, signed by its id in capitals. */
export function tipPresence(
	session: string,
	over: Partial<Presence> = {},
): Presence {
	return {
		session,
		addresses: [session.toUpperCase()],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-18T05:00:00.000Z",
		quest: TIP_HYPHA,
		...over,
	};
}

/** A machine that says each session stands as `standing` names it. */
export function tipMachine(
	standing: Record<string, string> = {},
): LivenessAsked {
	return {
		census: async (everyone) => ({
			present: everyone.filter((one) => standing[one.session] !== "gone"),
		}),
		liveness: async (one) => standing[one.session] ?? "present",
	};
}
