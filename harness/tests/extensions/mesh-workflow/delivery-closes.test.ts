/**
 * A hypha no session is left on concludes by itself once what it
 * merged is on the person's machines, in the machine's turn at such
 * hyphae: no session is kept to conclude it by hand, none is left
 * open for good, and the person is told nothing.
 */

import {
	appendFileSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	type DeliveryPass,
	MOST_HELD_A_TURN,
} from "../../../extensions/mesh-workflow/peer/delivery-closes.ts";
import {
	forgetLeftTurns,
	type Heard,
	type LeftTurn,
	takeLeftQuests,
} from "../../../extensions/mesh-workflow/peer/left-quests.ts";
import { automatedText } from "../../../lib/internal/automated.ts";
import { sessionsDir } from "../../../lib/internal/paths.ts";
import { readJourneyFile } from "../../../lib/internal/quest/documents/journey.ts";
import {
	journalSession,
	setJournalSession,
} from "../../../lib/internal/quest/fields/structural-journal.ts";
import { sessionFileName } from "../../../lib/internal/session/rollover.ts";
import type { BuiltFrom } from "../../../lib/mesh/built-from.ts";
import {
	keepConcludeAwaits,
	MOST_TRIES_A_BUILD,
} from "../../../lib/mesh/looks/delivered.ts";
import {
	LEFT_ASKED_FOR_MS,
	LEFT_TURN_MS,
} from "../../../lib/mesh/looks/left-quests.ts";
import {
	ownChangesBeside,
	ownerFolder,
} from "../../../lib/mesh/looks/own-changes.ts";
import { keepOfCommit } from "../../../lib/mesh/looks/trunk-held.ts";
import { addWaiting } from "../../../lib/mesh/waiting.ts";
import {
	questOnDisk,
	seedDocument,
	seedQuest,
	useQuestsRoot,
} from "../../core/quest/support/quests.ts";
import { keepStanding } from "../../support/kept-changes.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const BUILD = "d3049eb44b15c83bcf8d2f46f63d9f7ec8d368a3";
const NEXT_BUILD = "0123456789abcdef0123456789abcdef01234567";
const MERGED_AS = "fedcba9876543210fedcba9876543210fedcba98";
const SPROCKETS = "github.com/acme/sprockets";

/** The session whose clock takes the turn, on a hypha of its own. */
const TAKER = "01b2c350-3a39-75c3-91f3-664723afde2b";
const TAKERS: Heard = { session: TAKER, quest: "QEST-20261210-TAKER1" };
/** A session on the hypha a case is about. */
const ON_IT = "01b2c350-3a39-75c3-91f3-000000000009";

const HYPHA = "QEST-20261215-GONE01";
const PLAN = "PLAN-20261215-PLAN01";
/** The cell that asked for the hypha, by its address. */
const ASKER = "ASK3R1";
const pull = (n: number) => `https://github.com/acme/sprockets/pull/${n}`;

const questState = useQuestsRoot();
let root: string;
let dir: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "delivery-closes-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	dir = ownChangesBeside(join(root, "mesh", "looks"));
	mkdirSync(dir, { recursive: true });
	forgetLeftTurns();
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** Keep change `n` of the hypha `id` as merged onto main a minute before noon. */
function landed(id: string, n: number): void {
	keepStanding(dir, id, pull(n), {
		state: "merged",
		readAt: NOON - MINUTE,
		mergedAt: NOON - MINUTE,
		onTrunk: true,
		base: "main",
		commit: MERGED_AS,
		mergeCommit: true,
	});
}

/**
 * The hypha, asked for by a cell unless `asker` says who, or nobody
 * where it is null, with change `n` merged onto main a minute before
 * noon.
 */
function merged(asker: string | null = ASKER, n = 1): string {
	const made = seedQuest(questState(), "Calm Water", {
		id: HYPHA,
		...(asker === null ? {} : { _extra: { asker } }),
	});
	landed(HYPHA, n);
	return made;
}

/** Something of the hypha's that waits on the person. */
function waitsOnThem(): void {
	addWaiting(join(root, "waiting"), {
		id: "a",
		title: "Press the button",
		why: "only a hand can",
		minutes: 1,
		window: null,
		quest: HYPHA,
		ready: true,
		doneWhen: { by: "person" },
	});
}

/**
 * What the turns of a case asked and said, and the pass they share:
 * the host says the merge was `undone` or not, or gives no answer,
 * and `whileAsked` happens as it is asked whether the merge stands.
 */
function passing(
	built: readonly BuiltFrom[] | undefined,
	undone: boolean | "no answer" = false,
	whileAsked: () => void = () => {},
) {
	const told: { to: string; text: string }[] = [];
	const asked: string[] = [];
	let builds = built;
	const pass: DeliveryPass = {
		questsRoot: questState().questsRoot,
		waiting: join(root, "waiting"),
		trunkHeld: join(root, "trunk-held"),
		built: async () => builds,
		gh: async (args) => {
			asked.push(args.join(" "));
			// What a build holds of trunk, where a case kept none: a point
			// five minutes before noon, older than the merge.
			if (args.some((arg) => arg.includes("/compare/"))) {
				const made = new Date(NOON - 5 * MINUTE).toISOString();
				return JSON.stringify({ status: "behind", made });
			}
			whileAsked();
			if (undone === "no answer") return undefined;
			// The merge itself, then the commit that says it reverts it.
			const itself = { sha: MERGED_AS, message: "Merge it" };
			const reverts = {
				sha: NEXT_BUILD,
				message: `Revert it\n\nThis reverts commit ${MERGED_AS}.`,
			};
			const said = undone ? [itself, reverts] : [itself];
			return JSON.stringify({ count: said.length, cut: false, said });
		},
		tell: (to, text) => told.push({ to, text }),
	};
	const turn = (heard: readonly Heard[] = [TAKERS], at = NOON) =>
		takeLeftQuests({
			pi: {} as LeftTurn["pi"],
			dir,
			history: join(root, "mesh"),
			session: TAKER,
			heard: async () => heard,
			now: at,
			machine: "skiff",
			asking: async () => {},
			delivery: pass,
		});
	return {
		turn,
		told,
		asked,
		builtNow: (next: readonly BuiltFrom[] | undefined) => {
			builds = next;
		},
	};
}

/** Kestrel, built from `commit`, whose build holds the sprockets' trunk as of `made`. */
function kestrel(made: number, commit = BUILD): BuiltFrom[] {
	keepOfCommit(join(root, "trunk-held"), commit, SPROCKETS, made, NOON);
	return [{ machine: "kestrel", commit, since: made }];
}

const status = (made: string) => questOnDisk(made).status;

describe("a hypha no session is left on, whose merge is on their machine", () => {
	it("concludes by itself, saying which build delivered which change", async () => {
		const made = merged();
		const { turn, told } = passing(kestrel(NOON));

		const took = await turn();

		expect(took?.concluded).toEqual([HYPHA]);
		expect(status(made)).toBe("concluded");
		expect(readJourneyFile(made).join("\n")).toContain(
			"Autolysed by delivery, on no session's word: sprockets#1 is on kestrel, built from d3049eb44b15. No session was on this hypha and nothing else of it was open; `reopen` opens it again.",
		);
		expect(told, "nobody is told of a hypha that closed").toEqual([]);
	});

	it("stays open while their machine's build is older than the merge, and concludes once a later build holds it", async () => {
		const made = merged();
		const { turn, builtNow } = passing(kestrel(NOON - 5 * MINUTE));

		await turn();
		expect(status(made)).toBe("active");

		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);
		expect(status(made)).toBe("concluded");
	});

	it("is held once against the same builds, asking no host again", async () => {
		merged();
		const { turn, asked } = passing([
			{ machine: "kestrel", commit: BUILD, since: NOON },
		]);

		await turn();
		const first = asked.length;
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(first, "the host was asked what the build holds").toBeGreaterThan(0);
		expect(asked.length, "and not again for the same build").toBe(first);
	});

	it("stays open where no node says what their machines are built from", async () => {
		const made = merged();
		const { turn, builtNow } = passing(undefined);

		await turn();
		expect(status(made)).toBe("active");

		builtNow(kestrel(NOON));
		await turn([TAKERS], NOON + LEFT_TURN_MS);
		expect(status(made), "asked again once a node answers").toBe("concluded");
	});

	it("stays open where no machine of theirs is built from its repository", async () => {
		const made = merged();
		const { turn } = passing([
			{ machine: "kestrel", commit: BUILD, since: NOON },
		]);
		keepOfCommit(join(root, "trunk-held"), BUILD, SPROCKETS, "not-held", NOON);

		await turn();

		expect(status(made)).toBe("active");
	});
});

describe("a hypha whose merge was undone on trunk", () => {
	it("never concludes as delivered, and the cell that asked for it is told once", async () => {
		const made = merged();
		const { turn, told, builtNow } = passing(kestrel(NOON), true);

		await turn();
		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(told).toEqual([
			{
				to: ASKER,
				text: `The hypha ${HYPHA} (Calm Water), which you asked for, has no session on it, and sprockets#1 was merged and then undone on trunk. What is undone is never read as delivered, so the hypha stays open and nothing autolyses it by itself. This is said once.`,
			},
		]);
	});

	it("is held once against the same builds, asking and telling nobody again", async () => {
		merged();
		const { turn, told, asked } = passing(kestrel(NOON), true);

		await turn();
		const first = asked.length;
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(asked.length, "no host is asked again for the same build").toBe(
			first,
		);
		expect(told).toHaveLength(1);
	});

	it("stays open where the host won't say whether it was undone, and is asked again only a few times for the same builds", async () => {
		const made = merged();
		const { turn, asked } = passing(kestrel(NOON), "no answer");

		const after: number[] = [];
		for (let taken = 0; taken <= MOST_TRIES_A_BUILD; taken += 1) {
			await turn([TAKERS], NOON + taken * LEFT_TURN_MS);
			after.push(asked.length);
		}

		expect(status(made)).toBe("active");
		expect(after[1], "asked again at the next turn").toBeGreaterThan(
			after[0] ?? 0,
		);
		expect(
			after[MOST_TRIES_A_BUILD],
			"and not once it was tried as often as one is",
		).toBe(after[MOST_TRIES_A_BUILD - 1]);
	});
});

describe("a delivered hypha that is not delivery's to conclude", () => {
	it("stays open while a session is on it, a parked one too", async () => {
		const made = merged();
		const { turn } = passing(kestrel(NOON));

		await turn([TAKERS, { session: ON_IT, quest: HYPHA, state: "parked" }]);

		expect(status(made)).toBe("active");
	});

	it("stays open while a session its record names is heard, though that session says no hypha", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			sessions: [{ id: ON_IT }],
			_extra: { asker: ASKER },
		});
		keepStanding(dir, HYPHA, pull(1), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn } = passing(kestrel(NOON));

		await turn([TAKERS, { session: ON_IT }]);

		expect(status(made)).toBe("active");
	});

	it("stays open with an item of its plan unchecked, and the cell that asked for it is told once", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			primaryPlanId: PLAN,
			_extra: { asker: ASKER },
		});
		seedDocument(made, { id: PLAN }, "\n- [x] one\n- [ ] two\n");
		keepStanding(dir, HYPHA, pull(1), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn, told, builtNow } = passing(kestrel(NOON));

		await turn();
		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(told).toEqual([
			{
				to: ASKER,
				text: `The hypha ${HYPHA} (Calm Water), which you asked for, has no session on it, and what it merged is delivered: sprockets#1 is on kestrel, built from d3049eb44b15. It stays open, since it has 1 thing open beside what it merged, and nothing autolyses it by itself. This is said once.`,
			},
		]);
	});

	it("stays open where its record is not whole", async () => {
		const made = merged();
		writeFileSync(join(made, "stray.txt"), "left behind\n");
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
	});

	it("stays open with a live hypha under it, and the cell that asked for it is told once", async () => {
		const made = merged();
		seedQuest(questState(), "Still Water", {
			id: "QEST-20261216-UNDER1",
			parent: HYPHA,
		});
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(told.map(({ to }) => to)).toEqual([ASKER]);
	});

	it("stays open where something came to wait on them while its host was asked", async () => {
		const made = merged();
		const { turn } = passing(kestrel(NOON), false, waitsOnThem);

		await turn();

		expect(status(made)).toBe("active");
	});

	it("stays open where a session came onto it while its host was asked", async () => {
		const made = merged();
		const heard: Heard[] = [TAKERS];
		const { turn } = passing(kestrel(NOON), false, () => {
			heard.push({ session: ON_IT, quest: HYPHA });
		});

		await turn(heard);

		expect(status(made)).toBe("active");
	});

	it("stays open where nothing was written to its record in thirty days", async () => {
		const made = merged();
		const long = new Date(NOON - LEFT_ASKED_FOR_MS - MINUTE);
		utimesSync(ownerFolder(dir, HYPHA), long, long);
		const { turn, asked } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(asked).toEqual([]);
	});

	it("stays open where every change it proposed was closed and none merged", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: { asker: ASKER },
		});
		keepStanding(dir, HYPHA, pull(1), { state: "closed", readAt: NOON });
		const { turn, asked } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(asked).toEqual([]);
	});

	it("stays open with a change it proposed not yet merged", async () => {
		const made = merged();
		keepStanding(dir, HYPHA, pull(2), { state: "open", readAt: NOON });
		const { turn, asked } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(asked, "nobody is asked of a hypha with a change open").toEqual([]);
	});

	it("stays open where the person asked for it and no conclude of it was held for delivery", async () => {
		const byPerson = merged("person");
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(byPerson)).toBe("active");
	});

	it("stays open where its record names nobody as asker, which is read as the person", async () => {
		const byNobody = merged(null);
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(byNobody)).toBe("active");
	});

	it("stays open where its record names no asker and only the cell it split from", async () => {
		const bySplit = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: { "split-from": ASKER },
		});
		landed(HYPHA, 1);
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(bySplit)).toBe("active");
	});

	it("is never concluded by delivery a second time once it was opened again", async () => {
		const made = merged();
		const { turn, builtNow } = passing(kestrel(NOON));
		await turn();
		seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			_extra: { asker: ASKER },
		});

		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
	});
});

describe("what a turn that concludes by delivery costs and leaves", () => {
	it("holds only so many hyphae a turn, and the rest at the next", async () => {
		const ids = Array.from(
			{ length: MOST_HELD_A_TURN + 1 },
			(_, at) => `QEST-20261215-MANY0${at}`,
		);
		for (const [at, id] of ids.entries()) {
			seedQuest(questState(), `Water ${at}`, { id, _extra: { asker: ASKER } });
			landed(id, at + 1);
		}
		const { turn } = passing(kestrel(NOON));

		const first = await turn();
		const second = await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(first?.concluded).toEqual(ids.slice(0, MOST_HELD_A_TURN));
		expect(second?.concluded).toEqual(ids.slice(MOST_HELD_A_TURN));
	});

	it("journals the conclude as no session's, so the taker's undo never takes it back", async () => {
		merged();
		setJournalSession(TAKER);
		const { turn } = passing(kestrel(NOON));

		await turn();

		const journal = join(questState().questsRoot, ".structural-journal.jsonl");
		const entries = readFileSync(journal, "utf8")
			.trim()
			.split("\n")
			.map((line) => JSON.parse(line));
		expect(entries.map(({ op, session }) => ({ op, session }))).toEqual([
			{ op: "conclude", session: undefined },
		]);
		expect(journalSession(), "the taker's own changes stay its own").toBe(
			TAKER,
		);
		setJournalSession(undefined);
	});
});

describe("a delivered hypha under another that is delivered too", () => {
	it("concludes first, so the one above it concludes in the same turn and nobody is told", async () => {
		const above = merged();
		const UNDER = "QEST-20261216-UNDER1";
		const under = seedQuest(questState(), "Still Water", {
			id: UNDER,
			parent: HYPHA,
		});
		keepStanding(dir, UNDER, pull(2), {
			state: "merged",
			readAt: NOON - MINUTE,
			mergedAt: NOON - MINUTE,
			onTrunk: true,
			base: "main",
			commit: MERGED_AS,
		});
		const { turn, told } = passing(kestrel(NOON));

		const took = await turn();

		expect(took?.concluded).toEqual([UNDER, HYPHA]);
		expect([status(under), status(above)]).toEqual(["concluded", "concluded"]);
		expect(told).toEqual([]);
	});
});

describe("a hypha the person asked for, whose conclude was held for delivery", () => {
	it("concludes by itself once delivered, and tells them nothing", async () => {
		const made = merged("person");
		keepConcludeAwaits(dir, HYPHA, [pull(1)]);
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("concluded");
		expect(told).toEqual([]);
	});

	it("stays open where it merged another change since that conclude was held", async () => {
		const made = merged("person");
		keepConcludeAwaits(dir, HYPHA, [pull(1)]);
		landed(HYPHA, 2);
		const { turn } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
	});

	it("stays open with something waiting on them, and tells them nothing", async () => {
		const made = merged("person");
		keepConcludeAwaits(dir, HYPHA, [pull(1)]);
		waitsOnThem();
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(told).toEqual([]);
	});
});

// A cell's hypha they took up by writing in a session on it is theirs
// to close: no session is left whose own log a seal would read.
describe("a cell's delivered hypha whose record names a session that has ended", () => {
	/** What the harness says to a session under its own header. */
	const HARNESS_SAID = automatedText("a peer answered", "the gate is green");
	const THEIRS = "and mend the far gate too";

	beforeEach(() => {
		vi.stubEnv("HOME", join(root, "home"));
	});

	/** The hypha, asked for by a cell, its record naming the ended session. */
	function mergedWithASession(): string {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			sessions: [{ id: ON_IT }],
			_extra: { asker: ASKER },
		});
		landed(HYPHA, 1);
		return made;
	}

	/** Keep on this machine the ended session's log, holding `lines` as its user's. */
	function logged(lines: readonly string[]): void {
		const path = join(sessionsDir(), sessionFileName(ON_IT, new Date(NOON)));
		mkdirSync(sessionsDir(), { recursive: true });
		const said = lines.map((content, at) =>
			JSON.stringify({
				type: "message",
				id: `m${at}`,
				message: { role: "user", content, timestamp: at },
			}),
		);
		appendFileSync(path, `${said.join("\n")}\n`);
	}

	const leftOpenFor = (why: string) => [
		{
			to: ASKER,
			text: `The hypha ${HYPHA} (Calm Water), which you asked for, has no session on it, and what it merged is delivered: sprockets#1 is on kestrel, built from d3049eb44b15. It stays open, since it has ${why}, and nothing autolyses it by itself. This is said once.`,
		},
	];

	it("concludes by itself where that session's log holds no line of theirs", async () => {
		const made = mergedWithASession();
		logged([HARNESS_SAID, HARNESS_SAID]);
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("concluded");
		expect(told).toEqual([]);
	});

	it("stays open where they wrote in that session, and the cell that asked for it is told once", async () => {
		const made = mergedWithASession();
		logged([HARNESS_SAID, THEIRS]);
		const { turn, told, builtNow } = passing(kestrel(NOON));

		await turn();
		builtNow(kestrel(NOON + MINUTE, NEXT_BUILD));
		await turn([TAKERS], NOON + LEFT_TURN_MS);

		expect(status(made)).toBe("active");
		expect(told).toEqual(
			leftOpenFor("a line of the person's in one of its sessions"),
		);
	});

	it("stays open where this machine has no log of that session, which may hold a line of theirs", async () => {
		const made = mergedWithASession();
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(told).toEqual(
			leftOpenFor(
				"a session this machine can't read, which the person may have written in",
			),
		);
	});

	it("says what is open beside what it merged and their line together", async () => {
		const made = mergedWithASession();
		logged([HARNESS_SAID, THEIRS]);
		waitsOnThem();
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("active");
		expect(told).toEqual(
			leftOpenFor(
				"1 thing open beside what it merged and a line of the person's in one of its sessions",
			),
		);
	});

	it("stays open where they wrote in that session while its host was asked", async () => {
		const made = mergedWithASession();
		logged([HARNESS_SAID, HARNESS_SAID]);
		const { turn } = passing(kestrel(NOON), false, () => logged([THEIRS]));

		await turn();

		expect(status(made)).toBe("active");
	});

	it("concludes a hypha they asked for, held for delivery, whatever they wrote in its session", async () => {
		const made = seedQuest(questState(), "Calm Water", {
			id: HYPHA,
			sessions: [{ id: ON_IT }],
			_extra: { asker: "person" },
		});
		landed(HYPHA, 1);
		keepConcludeAwaits(dir, HYPHA, [pull(1)]);
		logged([HARNESS_SAID, THEIRS]);
		const { turn, told } = passing(kestrel(NOON));

		await turn();

		expect(status(made)).toBe("concluded");
		expect(told).toEqual([]);
	});
});
