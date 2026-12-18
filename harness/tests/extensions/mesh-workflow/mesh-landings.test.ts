/**
 * What the mesh tells of a session's landings by itself: a change
 * merged goes, as one fyi, to its repository's network, and nothing
 * else a session lands tells anybody.
 */

import { describe, expect, it } from "vitest";
import { repositoryOf } from "../../../extensions/mesh-workflow/landing-notes.ts";
import {
	LANDING_WITHDRAW_ASK,
	type LandingWithdrawAsk,
} from "../../../lib/internal/session/landing-withdrawn.ts";
import { SESSION_LANDED } from "../../../lib/internal/session/landings.ts";
import { MOST_GROUP_CHARS } from "../../../lib/mesh/group.ts";
import { scopesOf } from "../../../lib/mesh/scope.ts";
import { ownPresence, sentOut, session, startSession } from "./support/mesh.ts";

/** A landing of `ref`, now. */
function landing(ref: string, over: Record<string, string | true> = {}) {
	return { at: new Date().toISOString(), ref, what: `${ref} landed`, ...over };
}

describe("a session's landings", () => {
	it("tells the repository's network of a change it merged, once", async () => {
		const { emit } = await startSession();

		emit(
			SESSION_LANDED,
			landing("agentic-harness.pi#920", {
				what: "Carry Background Jobs Across a Rollover",
				person: "A rollover keeps your background jobs.",
				url: "https://github.com/Jitsusama/agentic-harness.pi/pull/920",
			}),
		);
		// Said again, as a queued merge settling says it.
		emit(SESSION_LANDED, landing("agentic-harness.pi#920"));

		const told = sentOut();
		expect(told, "one note, to the repository's network").toHaveLength(1);
		expect(told[0]).toMatchObject({
			to: ["#repo/agentic-harness-pi"],
			intent: "fyi",
		});
		expect(told[0]?.text).toBe(
			`${told[0]?.from} landed agentic-harness.pi#920, Carry Background Jobs Across a Rollover. For the person: A rollover keeps your background jobs. https://github.com/Jitsusama/agentic-harness.pi/pull/920 Said by the mesh; feedback to ${told[0]?.from}.`,
		);
	});

	it("tells it of a merge it found that nobody said, as found", async () => {
		const { emit } = await startSession();

		emit(
			SESSION_LANDED,
			landing("agentic-harness.pi#921", {
				what: "Count the Widgets Twice",
				person: "Merged without a word to you.",
				untold: true,
				url: "https://github.com/Jitsusama/agentic-harness.pi/pull/921",
			}),
		);

		const [told] = sentOut();
		expect(told?.text).toBe(
			`${told?.from} found agentic-harness.pi#921, Count the Widgets Twice, merged, and nobody had said it landed. https://github.com/Jitsusama/agentic-harness.pi/pull/921 Said by the mesh; feedback to ${told?.from}.`,
		);
	});

	// The person's list keeps no line for such a merge, and the note is
	// where a count of merges that gave them nothing reads it.
	it("says nothing for the person where the merge said so", async () => {
		const { emit } = await startSession();
		const page = "https://github.com/Jitsusama/agentic-harness.pi/pull/922";

		emit(
			SESSION_LANDED,
			landing("agentic-harness.pi#922", {
				what: "Fold the Widget Counter",
				nothingForPerson: true,
				url: page,
			}),
		);
		// One whose merge gave no line at all says none, as before.
		emit(SESSION_LANDED, landing("agentic-harness.pi#923", { url: page }));

		const [said, unsaid] = sentOut();
		expect(said?.text).toBe(
			`${said?.from} landed agentic-harness.pi#922, Fold the Widget Counter. For the person: nothing. ${page} Said by the mesh; feedback to ${said?.from}.`,
		);
		expect(unsaid?.text).not.toContain("For the person");
	});

	// On one machine, 00:00 to 06:45 UTC on 18 December, 129 sessions
	// wrote 330 landing lines by hand beside 361 of these notes, to say
	// the commit, what undoes it and what is known wrong. The note says
	// all three, so the landing is said once.
	it("says what it landed as, what undoes it and what is known wrong with it", async () => {
		const { emit } = await startSession();
		const page = "https://github.com/Jitsusama/agentic-harness.pi/pull/924";

		emit(
			SESSION_LANDED,
			landing("agentic-harness.pi#924", {
				what: "Count the Widgets by Hand",
				nothingForPerson: true,
				commit: "a7ba8cf6a4d2c0ffee11",
				undo: "git revert -m 1 a7ba8cf6a4d2c0ffee11",
				wrong: "no machine ran it; a killed counter loses its count",
				url: page,
			}),
		);

		const [told] = sentOut();
		expect(told?.text).toBe(
			`${told?.from} landed agentic-harness.pi#924, Count the Widgets by Hand. For the person: nothing. Merged as a7ba8cf6a4d2. Undo: git revert -m 1 a7ba8cf6a4d2c0ffee11. Known wrong: no machine ran it; a killed counter loses its count. ${page} Said by the mesh; feedback to ${told?.from}.`,
		);
	});

	it("says none is known wrong where the merge said so, and nothing of it where the merge said nothing", async () => {
		const { emit } = await startSession();

		emit(SESSION_LANDED, landing("agentic-harness.pi#925", { wrong: "none" }));
		emit(SESSION_LANDED, landing("agentic-harness.pi#926"));

		const [said, unsaid] = sentOut();
		expect(said?.text).toContain(" Known wrong: none. ");
		expect(unsaid?.text).not.toContain("Known wrong");
	});

	// Nobody gave a found merge its words, and what the harness worked
	// out of it is the finder's guess at another's change.
	it("says none of the three of a merge it found", async () => {
		const { emit } = await startSession();

		emit(
			SESSION_LANDED,
			landing("agentic-harness.pi#927", {
				untold: true,
				commit: "a7ba8cf6a4d2c0ffee11",
				undo: "git revert -m 1 a7ba8cf6a4d2c0ffee11",
				wrong: "no machine ran it",
			}),
		);

		const [told] = sentOut();
		expect(told?.text).not.toContain("Merged as");
		expect(told?.text).not.toContain("Undo:");
		expect(told?.text).not.toContain("Known wrong");
	});

	it("tells nobody of a plan item ticked", async () => {
		const { emit } = await startSession();

		emit(SESSION_LANDED, landing("PLAN-20261030-QMUYBH#15"));

		expect(sentOut(), "a tick is the session's own progress").toEqual([]);
	});

	it("tells nobody of a review it approved", async () => {
		const { emit } = await startSession();

		emit(SESSION_LANDED, {
			...landing("wharf#88", { what: "Approved Harbour/wharf#88" }),
			approval: { change: "https://github.com/Harbour/wharf/pull/88" },
		});

		expect(sentOut(), "an approval merges nothing").toEqual([]);
	});

	it("names each repository's network as its scope does", () => {
		expect(repositoryOf(landing("core.nix#5061"))).toBe("#repo/core-nix");
		expect(repositoryOf(landing("wharf#88"))).toBe("#repo/wharf");
		expect(repositoryOf(landing("PLAN-20261030-QMUYBH#15"))).toBeUndefined();
		expect(repositoryOf(landing("#12"))).toBeUndefined();
		expect(repositoryOf(landing("notes#draft"))).toBeUndefined();
		// A long name is cut as its sessions' scope is, or none would hear.
		const long = `${"long-name-".repeat(12)}repo`;
		const named = repositoryOf(landing(`${long}#5`)) ?? "";
		expect(named).toBe(scopesOf({ questChain: [], repositories: [long] })[0]);
		// Uncut, both would agree and still name a group nobody keeps
		// (#2243's fourth council, F3).
		expect(
			named.length <= MOST_GROUP_CHARS,
			`${named} runs past the most a group may`,
		).toBe(true);
	});
});

// 16 December: a landing left the person's list only by the "read"
// their launcher sends, which a shell sent for three they never opened.
describe("a landing its session asks back over the bus", () => {
	it("is said withdrawn in its presence beside the landing, names what is left to take back, and tells nobody", async () => {
		const { emit } = await startSession();
		const said = landing("widgets#12");
		emit(SESSION_LANDED, said);
		emit(SESSION_LANDED, landing("PLAN-20261217-AAAAAA#4"));
		const told = sentOut().length;
		const ask: LandingWithdrawAsk = { session, ref: "widgets#12" };

		emit(LANDING_WITHDRAW_ASK, ask);

		expect(ask.took).toMatchObject({
			how: "taken",
			mark: { ref: "widgets#12", at: said.at },
		});
		expect(ask.holds?.map((one) => one.ref)).toEqual([
			"PLAN-20261217-AAAAAA#4",
		]);
		const row = ownPresence();
		expect(row?.landingsWithdrawn).toMatchObject([
			{ ref: "widgets#12", at: said.at },
		]);
		expect(row?.landings?.map((one) => one.ref).sort()).toEqual([
			"PLAN-20261217-AAAAAA#4",
			"widgets#12",
		]);
		expect(sentOut(), "a take-back sent a message").toHaveLength(told);
	});

	it("answers a session only for itself: another's ask is left unfilled, and nothing is marked", async () => {
		const { emit } = await startSession();
		emit(SESSION_LANDED, landing("widgets#12"));
		const ask: LandingWithdrawAsk = { session: "s-other", ref: "widgets#12" };

		emit(LANDING_WITHDRAW_ASK, ask);

		expect(ask).toEqual({ session: "s-other", ref: "widgets#12" });
		expect(ownPresence()?.landingsWithdrawn).toBeUndefined();
	});

	it("is left unfilled before its peer is made, so nothing says it took one back", async () => {
		const ask: LandingWithdrawAsk = { session, ref: "widgets#12" };

		await startSession({}, {}, [], undefined, undefined, (early) => {
			early(SESSION_LANDED, landing("widgets#12"));
			early(LANDING_WITHDRAW_ASK, ask);
		});

		expect(ask).toEqual({ session, ref: "widgets#12" });
		expect(ownPresence()?.landingsWithdrawn).toBeUndefined();
	});
});
