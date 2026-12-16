/**
 * What the `standing` tool says of itself: the words the model reads to
 * know when to call it, and its arguments. They change when the contract
 * with the model does, which is never a reason for the wiring to change.
 */

import { Type } from "@sinclair/typebox";

/** Each line's argument: new words, "" to clear it, left out to keep it. */
const line = (what: string) =>
	Type.Optional(
		Type.String({
			description: `${what}, in a few plain words the person reads at a glance; "" clears it, and left out it stays as it was.`,
		}),
	);

/**
 * The `standing` tool as the model sees it, but for its name, which stays
 * where it is registered for the package's tool gates to read.
 */
export const STANDING_TOOL = {
	description:
		"Set the three lines pinned above the input of this session's window, which nothing scrolls away: what last landed, what you are doing now, and what you wait on. Each line you give is stamped with the time; a line left out stays as it was. The lines are kept with the session, so a park, a rejoin or a reload shows them again.",
	promptSnippet:
		"Keep the pinned Landed, Now and Waiting on lines above the input current with standing, so the person sees where things are without asking.",
	promptGuidelines: [
		'Call standing when something lands, when what you are doing changes, and when you start or stop waiting on someone, a job, a merge or a machine (a time only as the bound of such a wait, or one the person passed in); give only the lines that changed, and clear Waiting on with "" once what it names has come.',
		"The person reads a Landed line as something they can use now, so say where a change is: merged and still to reach their machine, or live on it.",
		"Write each standing line for the person in plain words, at most about 80 characters: no ids, paths or code.",
	],
	parameters: Type.Object({
		landed: line(
			"What last landed and where it is, such as a change merged that is still to reach the person's machine, a fix live on it or an answer given",
		),
		now: line("What you are doing now"),
		waitingOn: line("What you wait on, naming who or what"),
	}),
};
