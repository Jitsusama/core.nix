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
	addressIn,
	asksOf,
	type Counted,
	countOf,
	dayOf,
	itemsOf,
	onceEach,
	onOf,
	renderWaits,
	roadOf,
	type Said,
	safelyOf,
	type Wait,
	waitsOf,
} from "../../../lib/mesh/waits-on-one.ts";

const DAY = Date.parse("2026-12-15T00:00:00.000Z");
const HOUR_MS = 3_600_000;
const MINUTE_MS = 60_000;
const heard = new Set(["CELL0K", "CELL0P", "CELL0K88"]);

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
		["CELL0K88's yes on the fold", "cell"],
		["Your steward's read of that quest's journal", "cell"],
		["Your laptop's next update", "machine"],
		["My lane's gate run", "program"],
		["then the 02:15Z read of CELL0K's change", "time"],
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
		["a grant to merge", "key"],
		["the merge is the orchestrator's to give", "merge"],
		["the disk owner's yes to merge", "merge"],
		["the update carrying the merge", "lay"],
		["the laptop's reads after the restart", "restart"],
		["the name of an owner for the fence", "owner"],
		["The emerging picture", "other"],
		["the reader's relay", "other"],
		["The gate seat: three peers' changes run before mine", "merge"],
		["Machines taking the new harness", "lay"],
		["The next laptop update, which brings the third fix", "home-lay"],
		["A home harness update that holds this morning's merges", "home-lay"],
		["The cloud machines' own update", "lay"],
		["The gate desk's run of that change", "gate"],
		["Gate desk to hand it to the merge loop", "gate"],
		["then the merge desk lays mine again by its own hand", "gate"],
		["The merge keeper to put the fix on main", "gate"],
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
		expect(
			["merge", "gate", "say", "review", "owner", "end"].map(safelyOf),
		).toEqual(Array.from({ length: 6 }, () => "itself"));
	});

	it("says a lay, a restart, a read at home and a key are one place's, a program's", () => {
		expect(["lay", "home-lay", "restart", "home", "key"].map(safelyOf)).toEqual(
			Array.from({ length: 5 }, () => "program"),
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
			act: "home-lay",
			to: DAY + 5 * HOUR_MS,
			open: true,
		});
	});

	it("makes no wait of a line cleared", () => {
		expect(waitsOf([said(1, "")], DAY + 5 * HOUR_MS, heard)).toEqual([]);
	});

	it("counts once a wait a rolled log carries under a new session, as the longest it stood", () => {
		const before = waitsOf(
			[said(1, "the owner's yes"), said(2, "the gate seat")],
			DAY + 3 * HOUR_MS,
			heard,
		);
		const after = waitsOf(
			[
				said(1, "the owner's yes", "osprey"),
				said(2, "the gate seat", "osprey"),
			],
			DAY + 7 * HOUR_MS,
			heard,
		);
		expect(
			onceEach([...before, ...after]).map((wait) => [
				wait.item,
				wait.session,
				wait.to,
			]),
		).toEqual([
			["the owner's yes", "kestrel", DAY + 2 * HOUR_MS],
			["the gate seat", "osprey", DAY + 7 * HOUR_MS],
		]);
	});

	it("keeps apart two sessions' waits in the same words said at different moments", () => {
		const waits = [
			...waitsOf([said(1, "the owner's yes")], DAY + 3 * HOUR_MS, heard),
			...waitsOf(
				[said(2, "the owner's yes", "osprey")],
				DAY + 3 * HOUR_MS,
				heard,
			),
		];
		expect(onceEach(waits)).toHaveLength(2);
	});
});

describe("what a session is told as it says what it waits on", () => {
	it("says when a merge that waits on a cell is the session's own to make, quoting the words it read", () => {
		expect(roadOf("the merge is the orchestrator's to give")).toBe(
			`"the merge is the orchestrator's to give" reads as a wait on one cell or machine for a merge, or leave to merge. If the change is your own, no cell gives its merge or runs it for you: the rule on merging a change you put up yourself says when that merge is yours to make, through the repository's own gate with review_offer merge, and what waits for the person instead. If it is another cell's change, a hold or the person's leave that you wait on, the line stands as you said it.`,
		);
	});

	it.each([
		["the merge machine"],
		["The gate seat: three peers' changes run before mine"],
		["Core's keeper to gate and merge the fold"],
		// Words can't tell whose change it is, so the note says when, not that.
		["Owners' next heads and merges"],
	])("says it of «%s»", (line) => {
		expect(roadOf(line)).toContain("If the change is your own");
	});

	it("says a merge's road of a desk waited on to merge, as of any cell", () => {
		expect(roadOf("The gate desk's re-run, then the merge loop")).toMatch(
			/reads as a wait on one cell or machine for a merge, or leave to merge\. If the change is your own/,
		);
	});

	it("says it once, of the first thing in a line that reads so", () => {
		const said = roadOf("the gate run; the owner's merge; the gate seat");
		expect(said).toMatch(/^"the owner's merge" reads as/);
		expect(said?.match(/review_offer merge/g)).toHaveLength(1);
	});

	it.each([
		["", "nothing said"],
		["Nothing of yours", "no wait"],
		["the merge queue", "a program"],
		["my lane's merge check", "the session's own"],
		["the 02:15Z read of the owner's merge", "a time"],
		["You: leave to merge", "the person"],
		["Joel's leave to merge, asked by the lead", "the person, beside a cell"],
		["the hub's hold on merges", "a hold"],
		["the merge, held by the lead until the read", "a hold"],
		[
			"CELL0K to merge the fold",
			"an address alone, which no record here knows",
		],
		["SHA256 of the merge by BASE64", "capitals that are no cell"],
		["the disk owner's yes", "a yes"],
		["the lead's review of the fold", "a read"],
		["the hub to say who owns the fence", "who holds a thing"],
		["the next laptop update, which carries the merge", "a lay"],
		["The gate desk's run of that change", "a desk, of no act with a road"],
		["the owner's next head", "another cell's work"],
		["The orchestrator to end this session", "an end"],
	])("says nothing of «%s»: %s", (line) => {
		expect(roadOf(line)).toBeUndefined();
	});
});

describe("an address a message is put to", () => {
	it("is read only where it is written as the mesh writes one", () => {
		expect(addressIn("@CELL0K")).toBe("CELL0K");
		expect(
			["#harness", "@machine", "@cell0k", "@X |\n\n# Anything", "CELL0K"].map(
				addressIn,
			),
		).toEqual(Array.from({ length: 5 }, () => undefined));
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

	it("is answered by the asked cell's line on anything said in the question's thread", () => {
		const asked = message({});
		const more = message({ intent: "fyi", re: asked.id });
		const answer = message({
			from: "BBBBB2",
			to: ["@AAAAA1"],
			intent: "fyi",
			re: more.id,
		});
		expect(asksOf([asked, more, answer], alone)[0]?.answered).toBe(
			Date.parse(answer.at),
		);
	});

	it("is answered, with the question asked again in its thread, by an answer to the second", () => {
		const first = message({});
		const second = message({ re: first.id });
		const answer = message({
			from: "BBBBB2",
			to: ["@AAAAA1"],
			intent: "fyi",
			re: second.id,
		});
		expect(
			asksOf([first, second, answer], alone).map((ask) => ask.answered),
		).toEqual([Date.parse(answer.at), Date.parse(answer.at)]);
	});

	it("is not answered by a line that names it but is put to another cell", () => {
		const asked = message({});
		const short = asked.id.slice(asked.id.lastIndexOf("-") + 1);
		const naming = message({
			from: "BBBBB2",
			to: ["@CCCCC3"],
			intent: "fyi",
			text: `on ${short}: theirs, not mine`,
		});
		expect(asksOf([asked, naming], alone)[0]?.answered).toBeUndefined();
	});

	it("leaves out a question its asker took back with a later message", () => {
		const asked = message({});
		const others = message({ from: "CCCCC3", supersedes: asked.id, to: [] });
		const again = message({ supersedes: asked.id, intent: "fyi" });
		expect(asksOf([asked, others], alone)).toHaveLength(1);
		expect(asksOf([asked, again], alone)).toEqual([]);
	});

	it("leaves out a question nobody can answer or whose time does not read", () => {
		const messages = [
			message({ from: "machine" }),
			message({ from: "mycelium@osprey" }),
			message({ fromRealm: "skiff" }),
			message({ at: "no time" }),
			message({ to: ["@bbbbb2"] }),
		];
		expect(asksOf(messages, alone)).toEqual([]);
	});

	// A program reads what answers its line, so its question waits on
	// the cell it was put to as a peer's does.
	it("counts a question a node said for a program, which reads its answer", () => {
		const asked = message({ from: "mycelium@osprey", program: "cadence" });

		expect(asksOf([asked], alone)).toHaveLength(1);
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
			message({ to: ["@CELL0A"], at: "no time" }),
			message({ to: ["@CELL0A"], at: at(10), from: "machine" }),
			message({ to: ["@CELL0A |\n\n# Anything"], at: at(11) }),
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

	it("counts an answer given after midnight as the day's ask answered, with its minutes", () => {
		const late = {
			id: "late",
			asker: "AAAAA1",
			asked: "BBBBB2",
			at: DAY + 1430 * MINUTE_MS,
			answered: DAY + 1450 * MINUTE_MS,
		};
		const records = { waits: [], asks: [late], messages: [] };
		expect(dayOf(records, DAY)).toMatchObject({
			asks: 1,
			unanswered: 0,
			medianMinutes: 20,
		});
		expect(dayOf(records, DAY + 24 * HOUR_MS).asks).toBe(0);
	});

	it("says how long cells asked alone took to answer, and how many have not", () => {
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

	it("puts each figure of a day and of an act under its own heading", () => {
		const counted: Counted = {
			days: [
				{
					day: "2026-12-15",
					sessions: 1,
					needless: 2,
					needlessHours: 3,
					onOnePlace: 4,
					onOnePlaceHours: 5,
					on: {
						cell: 0,
						machine: 0,
						person: 0,
						program: 0,
						time: 0,
						nothing: 0,
						unknown: 0,
					},
					questions: 6,
					mostAskedShare: 0.7,
					mostAsked: [
						["CELL0K", 12],
						["CELL0P", 13],
					],
					asks: 14,
					unanswered: 8,
					medianMinutes: 9,
					slowMinutes: 10,
					acts: [],
				},
			],
			acts: [
				{
					act: "lay",
					safely: "program",
					waits: 15,
					hours: 16,
					longestHours: 17,
				},
			],
		};
		const report = renderWaits(counted).split("\n");
		const day = report.findIndex((line) => line.startsWith("| Day"));
		expect(report[day]).toBe(
			"| Day | Sessions | Needless | Hours | One place | Hours | Questions | Share | Unanswered | Median min | Slow tenth min | Most asked |",
		);
		expect(report[day + 2]).toBe(
			"| 2026-12-15 | 1 | 2 | 3 | 4 | 5 | 6 | 0.7 | 8 | 9 | 10 | CELL0K 12, CELL0P 13 |",
		);
		const act = report.findIndex((line) => line.startsWith("| Act"));
		expect(report[act]).toBe(
			"| Act | Could the cell do it itself | Waits | Hours | Longest |",
		);
		expect(report[act + 2]).toBe(
			"| a build or a harness laid on a machine | through a program: the machine follows main by itself and lays what is green | 15 | 16 | 17 |",
		);
	});
});
