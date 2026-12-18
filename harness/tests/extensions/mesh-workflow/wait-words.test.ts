/**
 * What mesh_wait says it is for.
 *
 * Joel, 8 December: a session laid a row on his list for a Slack
 * draft it had saved, as though sending it were a thing only he could
 * do that its work waited on. "stop blocking on me". A saved draft is
 * his to send when he likes: nothing waits on it, so it is no row.
 */

import { describe, expect, it } from "vitest";
import { registerGuardian } from "../../../lib/guardian/register.ts";
import { startSession } from "./support/mesh.ts";

describe("mesh_wait", () => {
	it("says a message saved as a draft for the person to send is no row", async () => {
		const started = await startSession();

		expect(started.tools.get("mesh_wait")?.description).toMatch(
			/Not for a message saved as a draft for them to send \(a Slack draft, a mail draft or any other tool's; not a review's draft\): carry on, and say once, in the reply that ends the run, where it is and that nothing was sent\. Not to hold back a review they asked for, either: publish it with review_draft once you are confident in it, and only their own line asking to see it before it is posted \(as "show me first" or "give me an overview before posting"\) makes it wait: said to you, or passed on to you word for word, with its time, by the session they said it to\.$/,
		);
	});

	// The person, the same day, of a commit a session kept back and laid
	// a wait over: "you don't ever need my permission to push a branch."
	// Said before the draft's sentence, which the case above holds last.
	it("says a push of a branch is no row, but for one that replaces or goes to trunk", async () => {
		const started = await startSession();

		expect(started.tools.get("mesh_wait")?.description).toContain(
			" Not for a push of a branch to the remote its checkout fetches from, which needs nobody's word unless it replaces what the remote holds or goes to trunk: push it. Not for a message saved as a draft",
		);
	});

	// 17 December: a to-do the person had put off came back each time
	// its session reworded why it waits, as if it asked something new.
	// The launcher holds their word to what the item asks now (core's
	// modules/quickshell/WaitingWord.js), so a session is told what
	// brings one back, and that other words bring nothing. Their done
	// is held the same way: once it stayed gone though the item asked
	// something else of them, which they then never saw.
	it("says what brings an item the person answered back to them", async () => {
		const started = await startSession();

		expect(started.tools.get("mesh_wait")?.description).toContain(
			" An item the person answered, done or put off, comes back to them only by what it asks: once its title, steps, at, deadline or doneWhen changes, or once it is settled and said anew. Rewording why or when brings nothing back. Not for a push",
		);
	});

	// A council, 8 December: put after the first sentence, the words
	// made "It shows in the launcher's Needs You" read as the draft.
	it("keeps what it says of the item together", async () => {
		const started = await startSession();

		expect(started.tools.get("mesh_wait")?.description).toContain(
			"or that it no longer waits. It shows in the launcher's Needs You",
		);
	});

	// A check runs later with no call of its own, so a guard reads it
	// here or never: each place the tool takes one is a place read.
	it("takes a check only where the guards read one", async () => {
		const started = await startSession();
		const tool = started.tools.get("mesh_wait") as unknown as {
			parameters: { properties: Record<string, { properties?: object }> };
		};
		const places = Object.entries(tool.parameters.properties)
			.filter(([, at]) => at.properties && "check" in at.properties)
			.map(([name]) => name);
		type Heard = (
			event: unknown,
			ctx: unknown,
		) => Promise<{ reason?: string } | undefined>;
		const heard: Heard[] = [];
		registerGuardian(
			{
				on: (name: string, handler: Heard) => {
					if (name === "tool_call") heard.push(handler);
				},
			} as never,
			{ detect: () => true, parse: (c) => c, review: async () => undefined },
		);

		const refusals = await Promise.all(
			places.map((name) =>
				heard[0]?.(
					{
						type: "tool_call",
						toolCallId: "w",
						toolName: "mesh_wait",
						input: { [name]: { check: "true" } },
					},
					{ hasUI: true },
				),
			),
		);

		expect(places.length, "the tool takes a check somewhere").toBeGreaterThan(
			0,
		);
		expect(
			refusals.map((refused, at) =>
				refused?.reason?.includes(`Its ${places[at]} check is one a guard`),
			),
		).toEqual(places.map(() => true));
	});
});
