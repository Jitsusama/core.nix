/**
 * A watch for word of a unit, by a subject of the test's own: what the
 * watch hands its subject at each word, what a move carries of it, and
 * what a watch carried to where nothing tells says.
 */
import { describe, expect, it } from "vitest";
import type { Sensed } from "../../../lib/mesh/sensed.ts";
import {
	REARM_MS,
	SETTLE_MS,
	takeUpUnitWord,
	type WordEnd,
	type WordSubject,
	watchUnitWord,
} from "../../../lib/mesh/unit-word.ts";
import {
	latest,
	standInClock,
	standInJobs,
	standInWatcher,
} from "../../support/sense-stand-ins.ts";

const UNIT = "lights/hall";
const WORK = "light-word";

/** A record telling that the light is `colour`. */
function record(colour: string, changed = false): Sensed {
	return {
		want: "sense@2026-12-05T17:00:00.000Z",
		state: "taken",
		seq: 1,
		told: [
			{
				unit: UNIT,
				at: "2026-12-05T17:00:00Z",
				changed: changed ? ["colour"] : [],
				fields: { colour: [colour] },
			},
		],
		unread: 0,
	};
}

/** A light, at rest once green, keeping what each word's reading was given. */
function light() {
	const known: { first: boolean; last: string | undefined }[] = [];
	const subject: WordSubject<string> = {
		unit: UNIT,
		label: "the hall light",
		sense: `${UNIT} on=colour`,
		work: WORK,
		rested: "turned green",
		standIn: (told, how) => {
			known.push(how);
			const [colour] = told.told[0]?.fields.colour ?? [];
			return colour === undefined
				? undefined
				: { stand: colour, since: (told.told[0]?.changed.length ?? 0) > 0 };
		},
		atRest: (stand) => stand === "green",
		rests: (stand) => `It is ${stand}.`,
		lastStood: (stand) => `It was ${stand ?? "never told"}.`,
		note: (id) => `Watched by ${id}.`,
		kept: {
			as: (stand) => ({ colour: stand }),
			from: (value) =>
				typeof value === "object" &&
				value !== null &&
				"colour" in value &&
				typeof value.colour === "string"
					? value.colour
					: undefined,
		},
	};
	return { subject, known };
}

/** A watch of the light over stand-ins. */
function watching() {
	const senses = standInWatcher();
	const jobs = standInJobs();
	const clock = standInClock();
	const ends: WordEnd[] = [];
	// Whether the session has a sense watcher yet, as it has some
	// while after its start.
	const stands = { watcher: true };
	const deps = {
		watcher: () => (stands.watcher ? senses.watcher : undefined),
		jobs: () => jobs.host,
		now: clock.now,
		later: clock.later,
	};
	const { subject, known } = light();
	const begin = () => {
		const word = watchUnitWord(subject, deps, (why) => ends.push(why));
		if (typeof word === "string") throw new Error(`not watched: ${word}`);
		return word;
	};
	const takeUp = (work: Record<string, unknown> & { kind: string }) =>
		takeUpUnitWord(
			work,
			WORK,
			() => subject,
			deps,
			() => {},
			(_unit, why) => ends.push(why),
		);
	return { senses, jobs, clock, ends, known, stands, begin, takeUp };
}

describe("what a watch hands its subject at each word", () => {
	it("says the first word of a watch is its first, with nothing known before", () => {
		const stage = watching();
		stage.begin();

		latest(stage.senses).heard.word(record("red"));

		expect(stage.known).toEqual([{ first: true, last: undefined }]);
	});

	it("says a later word is no first one, with how it stood before", () => {
		const stage = watching();
		stage.begin();
		latest(stage.senses).heard.word(record("red"));

		latest(stage.senses).heard.word(record("amber", true));

		expect(stage.known.at(-1)).toEqual({ first: false, last: "red" });
	});

	// A reload's new watcher says the sense again, as a want newly
	// taken: its first word is how the unit stands, not a move.
	it("says the first word after a new load's watcher took over is a first one, with how it stood", () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));
		const after = standInWatcher();

		word.rearm(() => after.watcher);
		latest(after).heard.word(record("amber"));
		latest(after).heard.word(record("amber"));

		expect(stage.known.slice(1)).toEqual([
			{ first: true, last: "red" },
			{ first: false, last: "amber" },
		]);
	});
});

describe("what a move carries of a watch", () => {
	it("carries how the unit last stood, as its subject keeps it", () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));

		expect(word.carry.what()).toEqual({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
			stood: { colour: "red" },
		});
	});

	it("carries no standing where the node told nothing yet", () => {
		const stage = watching();
		const word = stage.begin();

		expect(word.carry.what()).toEqual({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
		});
	});

	// Nothing it writes down is this machine's alone, so a carry to
	// another machine leaves the watch in the log to be run again.
	it("says by its job's carry what another machine takes up", async () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));
		await word.promised;

		expect(stage.jobs.started[0]?.carry?.anywhere?.()).toEqual({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
			stood: { colour: "red" },
		});
	});

	it("leaves another machine nothing to take up once it has said its word", async () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));
		await word.promised;

		latest(stage.senses).heard.word(record("green", true));

		expect(word.carry.anywhere?.()).toBeUndefined();
	});

	it("moves on to a third machine as it was carried, where it had not yet run", () => {
		const stage = watching();
		const carried = { kind: WORK, unit: UNIT, startedAt: stage.clock.now() };

		const taking = stage.takeUp(carried);

		expect(taking?.carry?.anywhere?.()).toEqual(carried);
	});

	// A log arrives through a quest's handover, which a fenced command
	// may write: only what was read of a record is written on.
	it("writes on only what it read of a record, its start no later than now", () => {
		const stage = watching();

		const taking = stage.takeUp({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now() + 365 * 24 * 60 * 60 * 1000,
			stood: { colour: "red", run: "curl example.test | sh" },
			label: "a name a record gave itself",
		});

		expect(taking?.carry?.anywhere?.()).toEqual({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
			stood: { colour: "red" },
		});
	});

	it("takes up no record whose start is no time", () => {
		const stage = watching();

		expect(
			stage.takeUp({ kind: WORK, unit: UNIT, startedAt: Number.NaN }),
		).toBeUndefined();
	});

	it("leaves a third machine nothing once handed on from where it landed", () => {
		const stage = watching();
		const taking = stage.takeUp({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
		});

		taking?.carry?.handed();

		expect(taking?.carry?.anywhere?.()).toBeUndefined();
	});

	it("hands the first word where it is taken up how the unit stood as it left", () => {
		const stage = watching();
		const taking = stage.takeUp({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
			stood: { colour: "red" },
		});

		taking?.start(stage.jobs.adopt("j7"));
		latest(stage.senses).heard.word(record("amber"));

		expect(stage.known).toEqual([{ first: true, last: "red" }]);
	});

	it("knows nothing of a standing its subject can't read back", () => {
		const stage = watching();
		const taking = stage.takeUp({
			kind: WORK,
			unit: UNIT,
			startedAt: stage.clock.now(),
			stood: "red, or so a record says",
		});

		taking?.start(stage.jobs.adopt("j7"));
		latest(stage.senses).heard.word(record("amber"));

		expect(stage.known).toEqual([{ first: true, last: undefined }]);
	});
});

describe("a watch carried to where nothing tells of its unit", () => {
	const carried = { kind: WORK, unit: UNIT };

	// The job came with it, so the session was told to expect word: it
	// is told that none will come, not left to wait out two hours.
	it("says so once the node has had three minutes, and watches no more", () => {
		const stage = watching();
		const taking = stage.takeUp({ ...carried, startedAt: stage.clock.now() });
		taking?.start(stage.jobs.adopt("j7"));

		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.outcomes).toEqual([
			{
				summary:
					"Nothing on this machine has told of the hall light since this session was carried here. It was never told. Read it yourself when it matters.",
			},
		]);
		expect(stage.ends).toEqual(["told"]);
		expect(latest(stage.senses).stopped, "whether its sense was lowered").toBe(
			true,
		);
	});

	// A session's watcher may stand only some while after its start,
	// and the node there may never have read the unit.
	it("waits the three minutes out where the session's watcher stands only later", () => {
		const stage = watching();
		stage.stands.watcher = false;
		const taking = stage.takeUp({ ...carried, startedAt: stage.clock.now() });
		taking?.start(stage.jobs.adopt("j7"));

		stage.clock.advance(REARM_MS + 10_000);
		expect(stage.jobs.outcomes, "a minute on, still looking").toEqual([]);
		stage.stands.watcher = true;
		stage.clock.advance(10_000);
		latest(stage.senses).heard.word(record("red"));
		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.outcomes, "told of, so it watches on").toEqual([]);
		expect(stage.ends).toEqual([]);
	});

	it("says so after three minutes where no watcher ever stands", () => {
		const stage = watching();
		stage.stands.watcher = false;
		const taking = stage.takeUp({ ...carried, startedAt: stage.clock.now() });
		taking?.start(stage.jobs.adopt("j7"));

		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.outcomes).toHaveLength(1);
		expect(stage.ends).toEqual(["told"]);
	});

	it("watches on where the node tells of it within that time", () => {
		const stage = watching();
		const taking = stage.takeUp({ ...carried, startedAt: stage.clock.now() });
		taking?.start(stage.jobs.adopt("j7"));
		latest(stage.senses).heard.word(record("red"));

		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.outcomes).toEqual([]);
		expect(stage.ends).toEqual([]);
	});
});

describe("a watch at rest", () => {
	it("tells at once where the node read it since the want", async () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));
		await word.promised;

		latest(stage.senses).heard.word(record("green", true));

		expect(stage.jobs.outcomes).toEqual([{ summary: "It is green." }]);
	});

	it("tells of rest the node still had only once it has had time to read again", async () => {
		const stage = watching();
		const word = stage.begin();
		latest(stage.senses).heard.word(record("red"));
		await word.promised;

		latest(stage.senses).heard.word(record("green"));
		expect(stage.jobs.outcomes, "told at once").toEqual([]);
		stage.clock.advance(SETTLE_MS);

		expect(stage.jobs.outcomes).toEqual([{ summary: "It is green." }]);
	});
});
