/**
 * Which of a quest's changes on trunk are not on a machine the person
 * works at: named with the machine where its build holds the change's
 * repository, and counted as unread where none does.
 */

import { chmodSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { codeGround } from "../../../../lib/mesh/looks/grounds.ts";
import { saidElsewhereBeside } from "../../../../lib/mesh/looks/own-changes.ts";
import {
	ownChanges,
	type Stands,
} from "../../../../lib/mesh/looks/own-landed.ts";
import type { MachineHeld } from "../../../../lib/mesh/looks/reach-read.ts";
import { keepOfCommit } from "../../../../lib/mesh/looks/trunk-held.ts";
import {
	machinesHeld,
	notOnSaid,
	type ReachAsks,
	undeliveredAsked,
	undeliveredOf,
	unreadSaid,
	unsaidSaid,
} from "../../../../lib/mesh/looks/undelivered.ts";
import { keepStanding } from "../../../support/kept-changes.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-08T12:00:00Z");
const MINUTE = 60_000;
const WIDGETS = "github.com/acme/widgets";
const COMMIT = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";

let dir: string;
beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "undelivered-"));
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** A pull request's page in a made-up repository. */
const pull = (number: number, repository = "widgets") =>
	`https://github.com/acme/${repository}/pull/${number}`;

/** The quest's changes. */
const kept = () => ownChanges(join(dir, "looks"), QUEST);

/** Keep `url` as the quest's, standing as `stands`, read at noon. */
function standing(url: string, stands: Omit<Stands, "readAt">): void {
	keepStanding(join(dir, "looks"), QUEST, url, { ...stands, readAt: NOON });
}

/** A change merged onto main at `at`, as its host said. */
const merged = (at: number) =>
	({ state: "merged", mergedAt: at, onTrunk: true, base: "main" }) as const;

/** A machine whose build holds the widgets' trunk as of `made`. */
const holding = (machine: string, made: number): MachineHeld => ({
	machine,
	held: [{ repository: WIDGETS, made }],
	unanswered: [],
});

/** A machine whose host gave no answer of the widgets for its build. */
const unanswered = (machine: string): MachineHeld => ({
	machine,
	held: [],
	unanswered: [WIDGETS],
});

/** Asks that find `built` machines and count each run of `gh`. */
function asks(built: ReachAsks["built"]) {
	const ran: string[][] = [];
	const said: ReachAsks = {
		trunkHeld: join(dir, "trunk-held"),
		built,
		gh: async (args) => {
			ran.push([...args]);
			return undefined;
		},
		now: NOON,
	};
	return { said, ran };
}

describe("what of a quest's landings is undelivered", () => {
	it("names each change merged after the point a machine holds, with that machine, and none merged before it", () => {
		standing(pull(1), merged(NOON - 10 * MINUTE));
		standing(pull(2), merged(NOON - MINUTE));
		standing(pull(3), { state: "open" });

		expect(
			undeliveredOf(kept(), [holding("kestrel", NOON - 5 * MINUTE)]),
		).toEqual({
			notOn: [{ url: pull(2), machines: ["kestrel"], nowhere: true }],
			unread: 0,
			landed: 2,
			machines: { read: ["kestrel"], unknown: [] },
		});
	});

	it("looks only at what reached trunk since a time, where one is given", () => {
		standing(pull(1), merged(NOON - 10 * MINUTE));
		standing(pull(2), merged(NOON - MINUTE));

		expect(
			undeliveredOf(
				kept(),
				[holding("kestrel", NOON - 20 * MINUTE)],
				NOON - 5 * MINUTE,
			),
		).toEqual({
			notOn: [{ url: pull(2), machines: ["kestrel"], nowhere: true }],
			unread: 0,
			landed: 1,
			machines: { read: ["kestrel"], unknown: [] },
		});
	});

	// A quest's sessions run on more than one machine, and its landings are its own.
	it("names a change only another machine said the quest merged, as one of this machine's own", () => {
		keepStanding(saidElsewhereBeside(join(dir, "looks")), QUEST, pull(4), {
			...merged(NOON - MINUTE),
			readAt: NOON,
		});

		expect(
			undeliveredOf(kept(), [holding("kestrel", NOON - 5 * MINUTE)]),
		).toEqual({
			landed: 1,
			machines: { read: ["kestrel"], unknown: [] },
			notOn: [{ url: pull(4), machines: ["kestrel"], nowhere: true }],
			unread: 0,
		});
	});

	it("names only the machines behind a change where several hold its repository", () => {
		standing(pull(1), merged(NOON - 3 * MINUTE));

		expect(
			undeliveredOf(kept(), [
				holding("kestrel", NOON - MINUTE),
				holding("osprey", NOON - 5 * MINUTE),
			]).notOn,
		).toEqual([{ url: pull(1), machines: ["osprey"], nowhere: false }]);
	});

	it("names a change whose merge time is only when it was read, after the point held", () => {
		standing(pull(1), { state: "merged", onTrunk: true, base: "main" });

		expect(
			undeliveredOf(kept(), [holding("kestrel", NOON - MINUTE)]).notOn,
		).toEqual([{ url: pull(1), machines: ["kestrel"], nowhere: true }]);
	});

	it("names a machine that gave no answer of a change's repository where another holds it, and none where no machine does", () => {
		standing(pull(1), merged(NOON - 3 * MINUTE));

		expect([
			undeliveredOf(kept(), [holding("kestrel", NOON), unanswered("osprey")]),
			undeliveredOf(kept(), [unanswered("osprey")]),
		]).toEqual([
			{
				notOn: [{ url: pull(1), machines: ["osprey"], nowhere: false }],
				unread: 0,
				landed: 1,
				machines: { read: ["kestrel"], unknown: ["osprey"] },
			},
			{
				notOn: [],
				unread: 1,
				landed: 1,
				machines: { read: [], unknown: ["osprey"] },
			},
		]);
	});

	it("counts as unread, and names nowhere, a change in a repository no machine holds", () => {
		standing(pull(1, "gadgets"), merged(NOON - MINUTE));
		standing(pull(2), merged(NOON - MINUTE));

		expect([
			undeliveredOf(kept(), [holding("kestrel", NOON)]),
			undeliveredOf(kept(), []),
			undeliveredOf(kept(), undefined),
		]).toEqual([
			{
				notOn: [],
				unread: 1,
				landed: 2,
				machines: { read: ["kestrel"], unknown: [] },
			},
			{ notOn: [], unread: 2, landed: 2 },
			{ notOn: [], unread: 2, landed: 2 },
		]);
	});

	it("keeps which machines its landings were held against and which they could not be, a machine holding another repository left out", () => {
		standing(pull(1), merged(NOON - 3 * MINUTE));
		const elsewhere: MachineHeld = {
			machine: "tern",
			held: [{ repository: "github.com/acme/gadgets", made: NOON }],
			unanswered: [],
		};

		expect(
			undeliveredOf(kept(), [holding("kestrel", NOON), elsewhere]),
			"delivered on the one machine read, the other named as not known",
		).toEqual({
			notOn: [],
			unread: 0,
			landed: 1,
			machines: { read: ["kestrel"], unknown: ["tern"] },
		});
	});
});

describe("what of a quest's changes to the harness is undelivered", () => {
	/** A change to the harness alone, merged onto main at `at`. */
	const code = (at: number) => ({ ...merged(at), moves: "code" }) as const;

	/**
	 * Kestrel, its system holding the widgets as of `system` and its
	 * living sessions' code as of `run`: with none, no living session
	 * there says its code.
	 */
	const running = (system: number, run?: number): MachineHeld => ({
		machine: "kestrel",
		held: [
			{ repository: WIDGETS, made: system },
			...(run === undefined
				? []
				: [{ repository: codeGround(WIDGETS), made: run }]),
		],
		unanswered: [],
		...(run === undefined ? { noCodeSaid: true as const } : {}),
	});

	// The conclude held on a change every session on the laptop ran.
	it("holds nothing on one a living session's code holds, though the system doesn't", () => {
		standing(pull(1), code(NOON - 10 * MINUTE));

		expect(
			undeliveredOf(kept(), [running(NOON - 60 * MINUTE, NOON - 5 * MINUTE)]),
			"with the code ahead of the system",
		).toEqual({
			notOn: [],
			unread: 0,
			landed: 1,
			machines: { read: ["kestrel"], unknown: [] },
		});
	});

	it("names one the system holds and no living session's code does, with the machine", () => {
		standing(pull(1), code(NOON - 10 * MINUTE));

		expect(
			undeliveredOf(kept(), [running(NOON, NOON - 60 * MINUTE)]).notOn,
			"with the system ahead of the code",
		).toEqual([{ url: pull(1), machines: ["kestrel"], nowhere: true }]);
	});

	// A conclude went on, and dropped a row of theirs, over a change
	// nobody could say was live: every session on the laptop was parked.
	it("names one as not known yet where no living session on the machine says its code", () => {
		standing(pull(1), code(NOON - 10 * MINUTE));

		expect(
			undeliveredOf(kept(), [running(NOON)]),
			"with no code said, whatever the system holds",
		).toEqual({
			notOn: [
				{ url: pull(1), machines: ["kestrel"], nowhere: true, unsaid: true },
			],
			unread: 0,
			landed: 1,
			machines: { read: [], unknown: ["kestrel"] },
		});
	});

	it("still counts one as unread where sessions live there and no machine holds its repository", () => {
		standing(pull(1), code(NOON - 10 * MINUTE));
		const elsewhere: MachineHeld = {
			machine: "kestrel",
			held: [{ repository: "github.com/acme/gadgets", made: NOON }],
			unanswered: [],
		};

		expect(
			undeliveredOf(kept(), [elsewhere]),
			"with living code that is not the widgets', and no build of them",
		).toMatchObject({ notOn: [], unread: 1 });
	});

	it("still counts one that moved both as unread where no machine's build holds its repository either", () => {
		standing(pull(1), { ...merged(NOON - 10 * MINUTE), moves: "both" });
		const elsewhere: MachineHeld = {
			machine: "kestrel",
			held: [{ repository: "github.com/acme/gadgets", made: NOON }],
			unanswered: [],
			noCodeSaid: true,
		};

		expect(
			undeliveredOf(kept(), [elsewhere]),
			"with no code said and no build of the widgets: more than the code is not known",
		).toMatchObject({ notOn: [], unread: 1 });
	});

	it("names one that moved both where either is behind, and as not known yet where only the code is not known", () => {
		standing(pull(1), { ...merged(NOON - 10 * MINUTE), moves: "both" });
		const of = (machine: MachineHeld) => {
			const { notOn, unread } = undeliveredOf(kept(), [machine]);
			return [
				notOn.map((one) => [
					...one.machines,
					...(one.unsaid ? ["unsaid"] : []),
				]),
				unread,
			];
		};

		expect(
			[
				of(running(NOON, NOON)),
				of(running(NOON, NOON - 60 * MINUTE)),
				of(running(NOON - 60 * MINUTE, NOON)),
				of(running(NOON)),
				of(running(NOON - 60 * MINUTE)),
			],
			"both hold it; the code behind; the system behind; no code said; no code said and the system behind",
		).toEqual([
			[[], 0],
			[[["kestrel"]], 0],
			[[["kestrel"]], 0],
			[[["kestrel", "unsaid"]], 0],
			[[["kestrel"]], 0],
		]);
	});

	it("says one not known yet apart from one not on a machine, and the way on, the machine first", () => {
		const notOn = [
			{ url: pull(1), machines: ["kestrel"] },
			{ url: pull(2), machines: ["kestrel"], unsaid: true as const },
			{ url: pull(3), machines: ["kestrel"], unsaid: true as const },
		];

		expect(
			[notOnSaid(notOn), unsaidSaid(notOn), unsaidSaid(notOn.slice(0, 1))],
			"the phrases for a row, the line for the session, and no line where none is unsaid",
		).toEqual([
			[
				"1 change merged and not yet on kestrel (widgets#1)",
				"2 changes merged and not known yet on kestrel (widgets#2, widgets#3)",
			],
			"On kestrel no living session says the code it runs, so whether 2 changes to the harness are live there is not known yet: ask again once a session runs there.",
			undefined,
		]);
	});
});

describe("asking what each machine holds", () => {
	it("asks nobody for a quest with nothing on trunk", async () => {
		standing(pull(1), { state: "open" });
		let asked = 0;
		const { said, ran } = asks(async () => {
			asked += 1;
			return [];
		});

		expect(await machinesHeld(kept(), said)).toEqual([]);
		expect([asked, ran]).toEqual([0, []]);
	});

	it("is nothing where no node answers, so every landing is unread", async () => {
		standing(pull(1), merged(NOON - MINUTE));
		const { said } = asks(async () => undefined);

		expect(await undeliveredAsked(join(dir, "looks"), QUEST, said)).toEqual({
			notOn: [],
			unread: 1,
			landed: 1,
		});
	});

	it("holds each landing against what is kept of the machine's commit, asking no host again", async () => {
		standing(pull(1), merged(NOON - MINUTE));
		keepOfCommit(
			join(dir, "trunk-held"),
			COMMIT,
			WIDGETS,
			NOON - 5 * MINUTE,
			NOON,
		);
		const { said, ran } = asks(async () => [
			{ machine: "kestrel", commit: COMMIT, since: NOON },
		]);

		expect(await undeliveredAsked(join(dir, "looks"), QUEST, said)).toEqual({
			notOn: [{ url: pull(1), machines: ["kestrel"], nowhere: true }],
			unread: 0,
			landed: 1,
			machines: { read: ["kestrel"], unknown: [] },
		});
		expect(ran).toEqual([]);
	});

	it("is nothing where the record of what the quest proposed can't be read", async () => {
		standing(pull(1), merged(NOON - MINUTE));
		const folder = join(dir, "looks", QUEST);
		chmodSync(folder, 0);
		const { said } = asks(async () => []);

		const read = await undeliveredAsked(join(dir, "looks"), QUEST, said);
		chmodSync(folder, 0o700);

		expect(read).toBeUndefined();
	});
});

describe("how the undelivered are said", () => {
	it("says a phrase for each set of machines, the changes in the order of their numbers", () => {
		expect(
			notOnSaid([
				{ url: pull(12), machines: ["kestrel"] },
				{ url: pull(3), machines: ["kestrel"] },
				{ url: pull(7), machines: ["osprey", "kestrel"] },
			]),
		).toEqual([
			"2 changes merged and not yet on kestrel (widgets#3, widgets#12)",
			"1 change merged and not yet on kestrel and osprey (widgets#7)",
		]);
	});

	it("names eight at the most and counts the rest", () => {
		const many = Array.from({ length: 10 }, (_, index) => ({
			url: pull(index + 1),
			machines: ["kestrel"],
		}));

		expect(notOnSaid(many)[0]).toMatch(
			/^10 changes merged and not yet on kestrel \(.*widgets#8 and 2 more\)$/u,
		);
	});

	it("names every one where its reader is told to name more than eight", () => {
		const many = Array.from({ length: 10 }, (_, index) => ({
			url: pull(index + 1),
			machines: ["kestrel"],
		}));

		expect(notOnSaid(many, many.length)[0]).toMatch(
			/^10 changes merged and not yet on kestrel \(.*widgets#9, widgets#10\)$/u,
		);
	});

	it("says the unread as a merge and no more, and nothing where there are none", () => {
		expect([unreadSaid(0), unreadSaid(1), unreadSaid(2)]).toEqual([
			undefined,
			"Whether 1 change it merged is on a machine of the person's could not be read here: no machine of theirs says a build, and no living session there says code, that holds its repository, so a merge is all that is known of it.",
			"Whether 2 changes it merged are on a machine of the person's could not be read here: no machine of theirs says a build, and no living session there says code, that holds their repository, so a merge is all that is known of them.",
		]);
	});
});
