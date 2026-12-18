/**
 * A steer whose words ask no turn (`"no_turn": true`) is handed to
 * its session with none: idle it starts no run, and in a run it waits
 * for no end of one. The words are the machine's, said as no talk of
 * the person's, and the session's next model call reads them: the log
 * then says so once a steer, and so does the talk the steer opened.
 */
import { afterEach, describe, expect, it } from "vitest";
import { WORD } from "../../../extensions/mesh-workflow/peer/no-turn.ts";
import {
	personsTypedLines,
	personWroteIn,
} from "../../../lib/internal/session/person-behind.ts";
import { letIn, turnAway } from "../../../lib/internal/session/turned-away.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { isOthersSteerText } from "../../../lib/mesh/steer-whose.ts";
import { talkEvents } from "../../../lib/mesh/talk.ts";
import {
	ADDRESS,
	giveSteerRaw,
	handedIn,
	heardIn,
	newLog,
	removeRoots,
	SESSION,
	sessionOver,
	stagesOf,
	wordsIn,
} from "./support/no-turn-session.ts";

const SAID = "The person put this off; it stands in his Later.";

afterEach(removeRoots);

describe("a steer whose words ask no turn", () => {
	it("is handed to an idle session with no turn, as nobody's talk", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await one.look();
		one.stop();

		expect(one.sent, "as a user's message, which begins a run").toEqual([]);
		expect(handedIn(log), "with no turn").toEqual([
			[WORD, { file, address: ADDRESS }],
		]);
		expect(one.said, "said on the bus, as the person's talk is").toEqual([]);
		expect(one.reached, "what a talk reaches").toEqual([]);
	});

	it("waits for no run's end where one is under way", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();
		one.stop();

		expect(one.sent, "after the run, as a turn of its own").toEqual([]);
		expect(handedIn(log), "written before the turn's results are in").toEqual(
			[],
		);
		one.turn();
		expect(handedIn(log), "written once they are").toHaveLength(1);
	});

	it("reads as the machine's, asking nothing, whomever its file claims", async () => {
		for (const from of ["machine", "joel", "person", undefined]) {
			const log = newLog();
			const one = sessionOver(log, { idle: true });
			giveSteerRaw(one.root, { text: SAID, from, no_turn: true });
			await one.look();
			one.stop();

			const text = wordsIn(log)[0] ?? "";
			expect(isOthersSteerText(text), `signed ${from}: not his`).toBe(true);
			expect(text, `signed ${from}`).toMatch(
				/^\[Automated message, no human input: said by this machine's mycelium node and asking no turn, not by the person, through this session's steer inbox\.\] /,
			);
			expect(text, `signed ${from}: the words whole`).toMatch(
				new RegExp(`\\n\\n${SAID.replace(/[.;]/g, "\\$&")}$`),
			);
			expect(one.said, `signed ${from}: no talk of the person's`).toEqual([]);
			expect(
				personsTypedLines(log, [], false),
				`signed ${from}: among the lines the person typed`,
			).toEqual([]);
			expect(
				personWroteIn(log, [], false),
				`signed ${from}: held as the person's writing`,
			).toBe(false);
		}
	});

	it("is handed to a session its person holds as to any, lifting nothing", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true, paused: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();
		one.stop();

		expect(handedIn(log)).toHaveLength(1);
		expect(one.reached, "what a talk reaches").toEqual([]);
	});

	it("is said heard once, by the first model call that read the words", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			id: "t1",
			no_turn: true,
		});
		await one.look();

		expect(heardIn(log), "before any call read them").toEqual([]);
		expect(stagesOf(one.root, "t1"), "before any call").toEqual(["delivered"]);

		one.turn();
		one.turn();
		one.stop();

		expect(heardIn(log), "one entry a steer").toEqual([{ file, id: "t1" }]);
		expect(stagesOf(one.root, "t1"), "the talk's record").toEqual([
			"delivered",
			"heard",
		]);
	});

	it("opens no talk where its writer gave no id", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		const file = giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await one.look();
		one.turn();
		one.stop();

		expect(heardIn(log), "counted all the same").toEqual([{ file }]);
	});

	it("is not heard by a call that failed or was stopped", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();

		one.turn("error");
		one.turn("aborted");
		expect(heardIn(log), "by a call that read nothing").toEqual([]);

		one.turn();
		one.stop();
		expect(heardIn(log), "by the call that did").toHaveLength(1);
	});

	it("is heard by the round after the one it was handed into", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: false });
		giveSteerRaw(one.root, { text: SAID, from: "machine", no_turn: true });
		await one.look();

		one.turn();
		expect(heardIn(log), "by the round whose results it came after").toEqual(
			[],
		);

		one.turn();
		one.stop();
		expect(heardIn(log), "by the next").toHaveLength(1);
	});

	it("is kept across the session's restart until read", async () => {
		const log = newLog();
		const before = sessionOver(log, { idle: true });
		const file = giveSteerRaw(before.root, {
			text: SAID,
			from: "machine",
			no_turn: true,
		});
		await before.look();
		before.stop();

		// A pi started again on the same log, which holds the words.
		const after = sessionOver(log, { idle: true });
		after.turn();
		expect(heardIn(log), "by the start that read them").toEqual([{ file }]);

		// And one started after that says nothing again.
		const later = sessionOver(log, { idle: true });
		later.turn();
		later.stop();
		after.stop();
		expect(heardIn(log), "once a steer, however many starts").toHaveLength(1);
	});

	it("is kept out of a log its session is leaving, and its talk says why", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, {
			text: SAID,
			from: "machine",
			id: "t2",
			no_turn: true,
		});
		turnAway(SESSION, "This session was carried to osprey.", "open");
		try {
			await one.look();
		} finally {
			letIn(SESSION);
			one.stop();
		}

		expect(log, "kept or handed over").toEqual([]);
		const lines = talkEvents(inboxOf(one.root, ADDRESS), "t2");
		expect(lines.map(({ stage }) => stage)).toEqual(["delivered", "failed"]);
		expect(lines[1]).toMatchObject({
			why: "This session was carried to osprey.",
		});
	});

	// Pins: what stood before, and stands beside it.
	it("leaves the machine's words without it a turn of their own", async () => {
		const log = newLog();
		const one = sessionOver(log, { idle: true });
		giveSteerRaw(one.root, { text: SAID, from: "machine" });
		await one.look();
		one.stop();

		// pi reads followUp only into a run, and begins a turn with words that meet none.
		expect(one.sent, "as a turn").toEqual([{ deliverAs: "followUp" }]);
		expect(handedIn(log), "with no turn").toEqual([]);
	});
});
