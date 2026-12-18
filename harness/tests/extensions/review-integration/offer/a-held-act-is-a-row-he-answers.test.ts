/**
 * An act held for the person's word is a row they can answer.
 *
 * On 11 December Joel was still finding sessions blocked on his word
 * where he could not give it: a refusal was said in the session's own
 * window, which he reads only where he sits at it, and a session with
 * no window was promised nothing at all. "we can't have things waiting
 * on me that i can't interact with." So the act held is also raised as
 * a row of the session's own, which his launcher lists wherever the
 * session runs: its yes names the act and the change, is his word for
 * that one act and no other, and starts the session on it; leaving it
 * leaves it undone. A row nobody of his answered does nothing.
 */

import { writeFileSync } from "node:fs";
import { join } from "node:path";
import {
	type ExtensionContext,
	SessionManager,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { takeBackWanted } from "../../../../lib/guardian/wanted.ts";
import { learnNoPerson } from "../../../../lib/internal/session/no-person.ts";
import { PARK_ASK } from "../../../../lib/internal/session/park.ts";
import { learnRehearsal } from "../../../../lib/internal/session/rehearsal.ts";
import { ROLLOVER_RECORD } from "../../../../lib/internal/session/rollover.ts";
import { answerWant, wantId } from "../../../../lib/internal/session/wants.ts";
import { link, session, told, WINDOW } from "../../support/asked-review.ts";
import {
	aHomeEachCase,
	doorIn,
	processEnds,
	rowsHeard,
} from "../../support/held-rows.ts";
import { HEADLESS } from "../../support/review-extension.ts";

const UNASKED =
	/^⊘ morgan wrote this change, and no line the person typed in this session's window asks for this of it/;
const ON_A_ROW = "on a row in their launcher";
/** What a yes shared by the acts that land and post nothing stops at. */
const SHORT_OF =
	"short of a merge, a close, a comment, or resolving or reopening a thread";

aHomeEachCase("held-rows-");

/**
 * A started session over morgan's changes, and the rows it raises,
 * its wants `shown` to the person as the mesh shows them, or not.
 */
const over = async (pulls: number[], ctx: object = WINDOW, shown = true) => {
	const made = session(pulls);
	const { row } = rowsHeard(shown);
	await made.stub.lifecycle.get("session_start")?.(
		{ type: "session_start", reason: "startup" },
		ctx,
	);
	const offer = (pull: number, action: string) =>
		made.call("review_offer", pull, { action }, ctx);
	const picks = (label: string) => {
		const standing = row();
		const choice = standing?.ask?.choices.find((one) => one.label === label);
		if (standing === undefined || choice === undefined) {
			throw new Error(`no row offers ${label}`);
		}
		return answerWant(wantId("approval", standing.since), {
			value: choice.value,
		});
	};
	const writes = () =>
		made.stub.commands
			.map((command) => command.join(" "))
			.filter((line) =>
				/^gh pr |--method|\bmutation\b|\/reruns?\b|POST/.test(line),
			);
	return { ...made, offer, row, picks, writes };
};

describe("an act on another's change, held for the person's word", () => {
	it("is a row that names the act and the change, in their window or not", async () => {
		const { offer, row } = await over([51]);

		expect(await offer(51, "merge")).toMatch(UNASKED);

		expect(row()).toMatchObject({
			said: "Held for your word: merging Harbour/wharf#51",
			ask: {
				choices: [
					{ value: expect.any(String), label: "Merge Harbour/wharf#51" },
					{ value: expect.any(String), label: "Leave It" },
				],
			},
		});
	});

	it("is done on the row's yes, which starts the session on it", async () => {
		const { offer, picks, stub, writes } = await over([52]);
		await offer(52, "close");

		expect(picks("Close Harbour/wharf#52"), "the pick was taken").toBe(true);

		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringMatching(/closing Harbour\/wharf#52.*do it now/su),
		});
		// Told into the run under way, since the yes runs from the pick.
		expect(stub.sentHow.at(-1)).toEqual({
			triggerTurn: true,
			deliverAs: "steer",
		});
		expect(await offer(52, "close")).not.toContain("wrote this change");
		expect(writes()).not.toEqual([]);
		expect(told.at(-1), "a row's yes was said as a line typed").toBe(
			'Going ahead with review_offer close on Harbour/wharf#52 on your yes to its row, "Close Harbour/wharf#52"',
		);
	});

	it("takes the row's yes for that act alone: another act on the change stays held", async () => {
		const { offer, picks, writes } = await over([53]);
		await offer(53, "close");
		picks("Close Harbour/wharf#53");

		expect(await offer(53, "merge")).toMatch(UNASKED);
		expect(writes()).toEqual([]);
	});

	it("stays undone where they leave it, and the session is told so", async () => {
		const { offer, picks, stub, writes } = await over([54]);
		await offer(54, "merge");

		picks("Leave It");

		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringMatching(/merging Harbour\/wharf#54.*undone/su),
		});
		const again = await offer(54, "merge");
		expect(again).toMatch(UNASKED);
		expect(again).toContain("left it undone on its row");
		expect(again, "a row was promised for an act left").not.toContain(ON_A_ROW);
		expect(again, "a yes was promised for an act left").not.toContain(
			"a plain yes typed there",
		);
		expect(writes()).toEqual([]);
	});

	it("is a row where the session has no window, and its refusal says so", async () => {
		const { offer, row } = await over([55], HEADLESS);

		const refused = await offer(55, "close");

		expect(refused).toMatch(UNASKED);
		expect(refused).toContain(ON_A_ROW);
		expect(row()?.said).toBe("Held for your word: closing Harbour/wharf#55");
		expect(told, "a session with no window was told in one").toEqual([]);
	});

	it("is done on the row's yes where the session has no window", async () => {
		const { offer, picks, writes } = await over([56], HEADLESS);
		await offer(56, "close");

		picks("Close Harbour/wharf#56");

		expect(await offer(56, "close")).not.toContain("wrote this change");
		expect(writes()).not.toEqual([]);
	});

	it("says in its window's refusal that the row does it too", async () => {
		const { offer } = await over([57]);

		expect(await offer(57, "close")).toContain(ON_A_ROW);
	});

	it("promises no row where nothing shows the session's rows to the person", async () => {
		const bare = await over([59], HEADLESS, false);
		expect(await bare.offer(59, "close")).not.toContain(ON_A_ROW);

		const seated = await over([60], WINDOW, false);
		const refused = await seated.offer(60, "close");
		expect(refused).toContain("A plain yes typed in this session's window");
		expect(refused).not.toContain(ON_A_ROW);
	});

	it("says what a row's yes covers where the act shares its yes with others", async () => {
		const { offer, picks, row, stub } = await over([61], HEADLESS);

		const refused = await offer(61, "ready");

		expect(refused).toContain(ON_A_ROW);
		expect(refused).not.toContain("this one act");
		expect(refused).toContain(`done to the change ${SHORT_OF}`);
		expect(row()?.said).toBe(
			"Held for your word: marking ready Harbour/wharf#61",
		);
		picks("Mark Ready Harbour/wharf#61");
		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringContaining(`done to the change ${SHORT_OF}.`),
		});
		expect(JSON.stringify(stub.sent.at(-1))).not.toContain("nothing else");
	});

	it("keeps its session from parking while the row stands", async () => {
		const { offer, picks, stub } = await over([62], HEADLESS);
		const parks = () => {
			const ask = {
				session: HEADLESS.sessionManager.getSessionId(),
				refusals: [] as string[],
			};
			stub.pi.events.emit(PARK_ASK, ask);
			return ask.refusals;
		};
		expect(parks(), "with nothing held").toEqual([]);
		await offer(62, "close");

		expect(parks()).toEqual(["an act waits on a row for the person's word"]);

		picks("Leave It");
		expect(parks(), "once the row was answered").toEqual([]);
	});

	// A session started again on a new harness is another process, and
	// until 16 December its rows went with the one that ended.
	it("stands through a start of its session as the row it was, and is done on its yes", async () => {
		const first = await over([63], HEADLESS);
		await first.offer(63, "close");
		const was = first.row();
		processEnds();

		const { offer, row, picks, stub, writes } = await over([63], HEADLESS);

		expect(was?.said).toBe("Held for your word: closing Harbour/wharf#63");
		expect(row(), "its start, its words or its count moved").toEqual(was);
		expect(picks("Close Harbour/wharf#63"), "the pick was taken").toBe(true);
		expect(stub.sent.at(-1)).toMatchObject({
			content: expect.stringMatching(/closing Harbour\/wharf#63.*do it now/su),
		});
		expect(await offer(63, "close")).not.toContain("wrote this change");
		expect(writes()).not.toEqual([]);
	});

	// A log that rolls onto a fresh one carries its session on under
	// another id, which no start of the one it was would ever read.
	it("stands on in the session its log rolled onto, as the row it was", async () => {
		const first = await over([64], HEADLESS);
		await first.offer(64, "close");
		const was = first.row();
		processEnds();
		const rolled = join(process.env.HOME ?? "", "rolled.jsonl");
		const id = HEADLESS.sessionManager.getSessionId();
		writeFileSync(rolled, `${JSON.stringify({ type: "session", id })}\n`);
		const fresh = SessionManager.inMemory(process.cwd());
		fresh.appendCustomEntry(ROLLOVER_RECORD, {
			parentSession: rolled,
			parentLeaf: "e-1",
		});
		const header = fresh.getHeader();
		fresh.getHeader = () =>
			header === null ? null : { ...header, parentSession: rolled };

		const { row, picks } = await over([64], {
			...HEADLESS,
			sessionManager: fresh,
		});

		expect(fresh.getSessionId()).not.toBe(id);
		expect(row(), "it came back as another ask, or not at all").toEqual(was);
		expect(picks("Close Harbour/wharf#64"), "the pick was taken").toBe(true);
	});

	// 16 December: an edit of another's change was held, later done by
	// another road, and its row asked the person for a yes an hour on:
	// its session had no call that took the row back.
	it("names in its refusal the door that takes the row back, and by that name the row goes and nothing is done", async () => {
		const { offer, row, stub, writes } = await over([65], HEADLESS);

		const refused = await offer(65, "merge");

		expect(refused).toContain(
			`If it stops being wanted, or needs no word of theirs after all, take it back with the away tool (withdraw: "merge:${link(65).toLowerCase()}", sent alone): that only stops asking them, and nothing is done or closed.`,
		);
		const taken = takeBackWanted(
			HEADLESS as unknown as ExtensionContext,
			doorIn(refused) ?? "",
		);
		expect(taken?.what).toBe("merging Harbour/wharf#65");
		expect(row(), "the row stood on").toBeUndefined();
		expect(writes(), "taking it back did something to the change").toEqual([]);
		expect(stub.sent, "the session was told of a pick").toEqual([]);
		processEnds();
		const next = await over([65], HEADLESS);
		expect(next.row(), "a start raised it again").toBeUndefined();
	});

	it("names the door in its window's refusal too, once, for an act that shares its yes", async () => {
		const { offer } = await over([66]);

		const refused = await offer(66, "ready");

		expect(doorIn(refused)).toBe(`tend:${link(66).toLowerCase()}`);
		expect(refused.split("withdraw:")).toHaveLength(2);
	});

	it("is asked anew, on one new row, where its session tries the act again after taking it back", async () => {
		const { offer, row } = await over([67], HEADLESS);
		takeBackWanted(
			HEADLESS as unknown as ExtensionContext,
			doorIn(await offer(67, "close")) ?? "",
		);

		const again = await offer(67, "close");

		expect(again).toMatch(UNASKED);
		expect(again).toContain(ON_A_ROW);
		expect(row()?.said).toBe("Held for your word: closing Harbour/wharf#67");
	});

	it("names no door for an act they left on its row", async () => {
		const { offer, picks } = await over([68], HEADLESS);
		await offer(68, "merge");
		picks("Leave It");

		expect(await offer(68, "merge")).not.toContain("withdraw");
	});

	it("promises no row where the session was started with no person", async () => {
		await learnNoPerson(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);
		const { offer, row } = await over([58], HEADLESS);

		const refused = await offer(58, "close");

		expect(refused).not.toContain(ON_A_ROW);
		expect(row(), "a row was said for nobody").toBeUndefined();
	});

	// A row held for their word releases its act on a yes, as a yes
	// typed in its window does: neither is promised, and nothing is kept.
	it.each([
		["with no window", HEADLESS],
		["at a window", WINDOW],
	])(
		"keeps nothing for a yes where the session was started as a rehearsal, %s",
		async (_where, ctx) => {
			await learnRehearsal(
				{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
				async () => true,
			);
			const { offer, row } = await over([59], ctx);

			const refused = await offer(59, "close");

			expect(refused).toContain("a rehearsal asks for none");
			expect(refused).not.toContain(ON_A_ROW);
			expect(refused).not.toContain("a plain yes typed there");
			expect(row(), "a row was said in a rehearsal").toBeUndefined();
		},
	);
});
