/**
 * The count of waits on one named cell or machine: what a session's
 * «waiting on» lines and the mesh's questions make of a day.
 */
import { describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	ACTS,
	actOf,
	actsOf,
	asksOf,
	countOf,
	dayOf,
	itemsOf,
	onOf,
	renderWaits,
	type Said,
	safelyOf,
	type Wait,
	waitsOf,
} from "../../../lib/mesh/waits-on-one.ts";

const DAY = Date.parse("2026-12-15T00:00:00.000Z");
const HOUR_MS = 3_600_000;
const MINUTE_MS = 60_000;
const heard = new Set(["CELL0K", "CELL0P"]);

function said(hour: number, line: string, session = "kestrel"): Said {
	return { session, at: DAY + hour * HOUR_MS, line };
}

let made = 0;

function message(over: Partial<Message>): Message {
	made += 1;
	return {
		v: 1,
		id: `${DAY + made}-AAAAA1-1-${String(made).padStart(8, "0")}`,
		at: new Date(DAY + made * MINUTE_MS).toISOString(),
		from: "AAAAA1",
		to: ["@BBBBB2"],
		text: "will you run it?",
		intent: "question",
		pid: 1,
		...over,
	};
}

const alone = (address: string) => [address];

describe("what a wait is on", () => {
	it.each([
		["Nothing of yours", "nothing"],
		["the disk owner's yes on the night fold", "cell"],
		["CELL0K on the boot's sessions", "cell"],
		["Your steward's read of that quest's journal", "cell"],
		["You: the name for the site", "person"],
		["Joel to start the release", "person"],
		["The gate run on the fix, nothing of yours", "program"],
		["My council's read and my own gate", "program"],
		["a review round of the kept-seat fix", "program"],
		["the seat-change fix", "unknown"],
		["The next laptop update to carry the look fixes", "machine"],
		["then the switch that carries read-ahead 512", "machine"],
		["The 02:15Z read", "time"],
		["The 01:19Z wake to ask owners for card 191", "time"],
		["figures by about 10:00 UTC", "time"],
		["Two scans", "unknown"],
	])("reads «%s» as %s", (item, on) => {
		expect(onOf(item, heard)).toBe(on);
	});

	it("takes six capitals for a cell only where the mesh has heard the address", () => {
		expect(onOf("MERGED at last", heard)).toBe("unknown");
		expect(onOf("CELL0P at last", heard)).toBe("cell");
	});
});

describe("the act a wait is for", () => {
	it.each([
		["the rooms' secret runner", "key"],
		["the merge is the orchestrator's to give", "merge"],
		["The gate seat: three peers' changes run before mine", "merge"],
		["Machines taking the new harness", "lay"],
		["The next laptop update, which brings the third fix", "lay"],
		["node restart for 64 watches", "restart"],
		["The orchestrator to end this session", "end"],
		["Thursday's reads from home", "home"],
		["the disk owner's ruling on ignored files", "say"],
		["CELL0K's read of the review-desk shape", "review"],
		["peers' next heads as they push them", "work"],
		["The rooms' keeper on a missing seat", "other"],
	])("reads «%s» as %s", (item, act) => {
		expect(actOf(item)).toBe(act);
	});

	it("says a cell could merge, take a yes or be reviewed by itself, behind a check", () => {
		expect(["merge", "say", "review", "owner", "end"].map(safelyOf)).toEqual(
			Array.from({ length: 5 }, () => "itself"),
		);
	});

	it("says a lay, a restart, a read at home and a key are one place's, a program's", () => {
		expect(["lay", "restart", "home", "key"].map(safelyOf)).toEqual(
			Array.from({ length: 4 }, () => "program"),
		);
	});

	it("judges neither another cell's own work nor what it has no words for", () => {
		expect(safelyOf("work")).toBe("theirs");
		expect(safelyOf("other")).toBe("unjudged");
	});

	it("gives every act words for what it is and how it is made safe", () => {
		for (const act of ACTS) {
			expect(act.what).not.toBe("");
			expect(act.how).not.toBe("");
		}
	});
});

describe("the waits a session's lines make", () => {
	it("sets apart each thing a line names", () => {
		expect(itemsOf("The gate run; the owner's yes;  ")).toEqual([
			"The gate run",
			"the owner's yes",
		]);
	});

	it("has a line stand from when it was said until the next change", () => {
		const waits = waitsOf(
			[said(1, "the owner's yes; the gate run"), said(3, "")],
			DAY + 9 * HOUR_MS,
			heard,
		);
		expect(waits).toEqual([
			{
				session: "kestrel",
				item: "the owner's yes",
				on: "cell",
				act: "say",
				from: DAY + HOUR_MS,
				to: DAY + 3 * HOUR_MS,
				open: false,
			},
			{
				session: "kestrel",
				item: "the gate run",
				on: "program",
				from: DAY + HOUR_MS,
				to: DAY + 3 * HOUR_MS,
				open: false,
			},
		]);
	});

	it("counts a line said again unchanged once, from when it was first said", () => {
		const waits = waitsOf(
			[said(1, "the owner's yes"), said(2, "the owner's yes"), said(4, "")],
			DAY + 9 * HOUR_MS,
			heard,
		);
		expect(waits.map((wait) => [wait.from, wait.to])).toEqual([
			[DAY + HOUR_MS, DAY + 4 * HOUR_MS],
		]);
	});

	it("ends a line still standing where the session's log ends, and says it was open", () => {
		const [wait] = waitsOf(
			[said(1, "the laptop's update")],
			DAY + 5 * HOUR_MS,
			heard,
		);
		expect(wait).toMatchObject({
			on: "machine",
			act: "lay",
			to: DAY + 5 * HOUR_MS,
			open: true,
		});
	});

	it("makes no wait of a line cleared", () => {
		expect(waitsOf([said(1, "")], DAY + 5 * HOUR_MS, heard)).toEqual([]);
	});
});

describe("questions put to one address", () => {
	it("is answered by the asked cell's first message in the question's thread", () => {
		const asked = message({});
		const answer = { from: "BBBBB2", to: ["@AAAAA1"], intent: "fyi" } as const;
		const promise = message({ ...answer, re: asked.id });
		const later = message({ ...answer, re: promise.id });
		expect(asksOf([asked, promise, later], alone)).toEqual([
			{
				id: asked.id,
				asker: "AAAAA1",
				asked: "BBBBB2",
				at: Date.parse(asked.at),
				answered: Date.parse(promise.at),
			},
		]);
	});

	it("is answered by a line that names it and is put to its asker", () => {
		const asked = message({});
		const short = asked.id.slice(asked.id.lastIndexOf("-") + 1);
		const naming = message({
			from: "BBBBB2",
			to: ["@AAAAA1"],
			intent: "fyi",
			text: `on ${short}: done`,
		});
		expect(asksOf([asked, naming], alone)[0]?.answered).toBe(
			Date.parse(naming.at),
		);
	});

	it("is not answered by another cell's word, nor by the asked cell's line on another matter", () => {
		const asked = message({});
		const other = message({
			from: "CCCCC3",
			to: ["@AAAAA1"],
			intent: "fyi",
			re: asked.id,
		});
		const beside = message({ from: "BBBBB2", to: ["@AAAAA1"], intent: "fyi" });
		expect(asksOf([asked, other, beside], alone)[0]?.answered).toBeUndefined();
	});

	it("is answered under any address the asked cell goes by", () => {
		const asked = message({});
		const answer = message({
			from: "DDDDD4",
			to: ["@AAAAA1"],
			intent: "fyi",
			re: asked.id,
		});
		const aliases = (address: string) =>
			address === "BBBBB2" ? ["BBBBB2", "DDDDD4"] : [address];
		expect(asksOf([asked, answer], aliases)[0]?.answered).toBe(
			Date.parse(answer.at),
		);
	});

	it("leaves out a question to several addresses, to a group, or to the asker itself", () => {
		const messages = [
			message({ to: ["@BBBBB2", "@CCCCC3"] }),
			message({ to: ["#harness"] }),
			message({ to: ["@AAAAA1"] }),
			message({ intent: "fyi" }),
		];
		expect(asksOf(messages, alone)).toEqual([]);
	});
});

describe("a day's count", () => {
	const wait = (over: Partial<Wait>): Wait => ({
		session: "kestrel",
		item: "the owner's yes",
		on: "cell",
		act: "say",
		from: DAY + HOUR_MS,
		to: DAY + 3 * HOUR_MS,
		open: false,
		...over,
	});

	it("counts a wait a cell could have done itself as needless, with its hours", () => {
		const day = dayOf({ waits: [wait({})], asks: [], messages: [] }, DAY);
		expect(day).toMatchObject({
			day: "2026-12-15",
			sessions: 1,
			needless: 1,
			needlessHours: 2,
			onOnePlace: 0,
		});
	});

	it("counts a wait for what one place must do apart", () => {
		const lay = wait({
			on: "machine",
			act: "lay",
			item: "the laptop's update",
		});
		const day = dayOf({ waits: [lay], asks: [], messages: [] }, DAY);
		expect(day).toMatchObject({
			needless: 0,
			onOnePlace: 1,
			onOnePlaceHours: 2,
		});
	});

	it("counts neither a wait on a program nor one on another cell's own work", () => {
		const waits = [
			wait({ on: "program", act: undefined, item: "the gate run" }),
			wait({ act: "work", item: "peers' next heads" }),
		];
		const day = dayOf({ waits, asks: [], messages: [] }, DAY);
		expect(day).toMatchObject({ needless: 0, onOnePlace: 0 });
		expect(day.on).toMatchObject({ program: 1, cell: 1 });
	});

	it("gives a wait that crosses midnight only its hours within the day", () => {
		const over = wait({ from: DAY - 5 * HOUR_MS, to: DAY + HOUR_MS });
		const day = dayOf({ waits: [over], asks: [], messages: [] }, DAY);
		expect(day.needlessHours).toBe(1);
	});

	it("says what share of the questions put to named cells went to the most asked", () => {
		const at = (minute: number) =>
			new Date(DAY + minute * MINUTE_MS).toISOString();
		const to = (address: string, minute: number) =>
			message({ to: [`@${address}`], at: at(minute) });
		const messages = [
			...["A", "B", "C", "D", "E", "F"].map((cell, minute) =>
				to(`CELL0${cell}`, minute),
			),
			to("CELL0A", 7),
			to("CELL0A", 8),
			message({ to: ["@CELL0A"], at: at(9), intent: "fyi" }),
			message({ to: ["@CELL0A"], at: new Date(DAY - 1).toISOString() }),
		];
		const day = dayOf({ waits: [], asks: [], messages }, DAY);
		expect(day.questions).toBe(8);
		expect(day.mostAskedShare).toBe(0.88);
		expect(day.mostAsked[0]).toEqual(["CELL0A", 3]);
	});

	it("says no share on a day with no question", () => {
		const day = dayOf({ waits: [], asks: [], messages: [] }, DAY);
		expect(day.mostAskedShare).toBeNull();
	});

	it("says how long cells asked alone took to answer, and how many had not by the day's end", () => {
		const ask = (minutes: number | undefined, at: number) => ({
			id: String(at),
			asker: "AAAAA1",
			asked: "BBBBB2",
			at: DAY + at * MINUTE_MS,
			...(minutes === undefined
				? {}
				: { answered: DAY + (at + minutes) * MINUTE_MS }),
		});
		const asks = [ask(1, 0), ask(3, 1), ask(20, 2), ask(undefined, 3)];
		const day = dayOf({ waits: [], asks, messages: [] }, DAY);
		expect(day).toMatchObject({
			asks: 4,
			unanswered: 1,
			medianMinutes: 3,
			slowMinutes: 20,
		});
	});

	it("puts the act with the most hours first, over every day counted", () => {
		const waits = [
			wait({}),
			wait({
				on: "machine",
				act: "lay",
				from: DAY - 20 * HOUR_MS,
				to: DAY + 4 * HOUR_MS,
			}),
		];
		const counted = countOf(
			{ waits, asks: [], messages: [] },
			DAY + HOUR_MS,
			2,
		);
		expect(counted.days.map((day) => day.day)).toEqual([
			"2026-12-14",
			"2026-12-15",
		]);
		expect(counted.acts[0]).toEqual({
			act: "lay",
			safely: "program",
			waits: 1,
			hours: 24,
			longestHours: 24,
		});
		expect(actsOf(waits, DAY, DAY + 24 * HOUR_MS)[0]?.hours).toBe(4);
	});
});

describe("the count as a report", () => {
	it("says what it can't see before any figure, then a row a day and a row an act", () => {
		const counted = countOf(
			{ waits: [], asks: [], messages: [] },
			DAY + HOUR_MS,
			1,
		);
		const report = renderWaits(counted);
		expect(report.indexOf("Known wrong")).toBeLessThan(report.indexOf("| Day"));
		expect(report).toContain("| 2026-12-15 | 0 | 0 | 0 | 0 | 0 | 0 |  | 0 |");
		expect(report).toContain(
			"| a merge, or leave to merge | yes: the repository's gate decides",
		);
		expect(report).toContain("| anything else | not judged | 0 | 0 | 0 |");
	});
});
