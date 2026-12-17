/**
 * A change of this quest's said landed on the mesh is kept as said,
 * so the net never tells the person it merged without a word.
 *
 * A squash or a rebase the tool made on another machine leaves no
 * commit this one can read as the tool's, and was told here as a
 * merge that told the person nothing, of a merge that did. The note
 * every landing sends its repository's network is heard on every
 * machine, live and at a start's catch-up.
 */

import {
	existsSync,
	mkdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { describe, expect, it, vi } from "vitest";
import { tellRepository } from "../../../extensions/mesh-workflow/landing-notes.ts";
import {
	hearLanding,
	keepLandingHeard,
	LANDING_UNKEPT,
	landingConcern,
} from "../../../extensions/mesh-workflow/peer/landing-heard.ts";
import type { Landing } from "../../../lib/internal/session/landings.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { toJudge, UNTOLD_WAIT_MS } from "../../../lib/mesh/looks/untold.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { fixture, session, startSession } from "./support/mesh.ts";

/** The quest the fixture's session has loaded. */
const QUEST = "QEST-20261021-7M6JKG";
const PULL = "https://github.com/acme/widgets/pull/7";
const NOON = Date.parse("2026-12-16T12:00:00Z");

const LANDING: Landing = {
	at: new Date(NOON).toISOString(),
	ref: "widgets#7",
	what: "Count the Widgets Twice",
	person: "Nothing to see or try.",
	url: PULL,
};

const looks = () => join(fixture.root, "looks");
const record = () => ownChangesBeside(looks());

/** The note another machine's session tells the network of `landing`, on this mesh. */
function noted(landing: Landing = LANDING): Message {
	const told = tellRepository(
		{ signature: "GEC99M", keepsHome: false, landings: [] },
		folderTransport(join(fixture.paths.mesh, "messages")),
		landing,
	);
	if (!told) throw new Error("the landing names no repository to tell");
	return told;
}

/** The quest's change, proposed here and read merged onto trunk by this harness. */
function mergedElsewhere(quest = QUEST): string {
	keepProposed(record(), quest, [PULL]);
	const [change] = ownChanges(record(), quest);
	if (change === undefined) throw new Error("the change is not kept");
	keepStands(change, {
		state: "merged",
		readAt: NOON,
		mergedAt: NOON,
		onTrunk: true,
		base: "main",
		title: LANDING.what,
		mergeRead: true,
	});
	return change.file;
}

/** How the change `file` keeps was left, as the net's judgement says. */
function judged(file: string): unknown {
	const told = file.replace(/\.json$/, ".told");
	return existsSync(told) ? JSON.parse(readFileSync(told, "utf8")) : undefined;
}

/** The changes of the quest the net would still judge, well past its wait. */
const stillToJudge = () =>
	toJudge(ownChanges(record(), QUEST), NOON + 2 * UNTOLD_WAIT_MS);

/**
 * A peer as hearing a landing reads it, and what it logged: with
 * `quest` in hand, or with none, as `as` whose record may name one.
 */
function hearer(quest: string | null = QUEST, as = session) {
	const entries: [string, unknown][] = [];
	const pi = {
		appendEntry: (type: string, data: unknown) => entries.push([type, data]),
	};
	const m = {
		pi,
		paths: { ...fixture.paths, looks: looks() },
		peer: { session: as, ...(quest === null ? {} : { quest }) },
	} as never;
	return { m, entries };
}

describe("a landing said on the mesh, of a change this quest proposed", () => {
	it("is kept as said, so the net passes it by", async () => {
		const file = mergedElsewhere();
		expect(stillToJudge(), "before the note").toHaveLength(1);

		const wrote = await keepLandingHeard(hearer().m, noted(), NOON);

		expect(wrote, "this hearing wrote it").toBe(true);
		expect(judged(file)).toEqual({ v: 1, how: "said", at: NOON });
		expect(stillToJudge(), "after the note").toEqual([]);
	});

	it("is kept by the one session that hears it first", async () => {
		mergedElsewhere();
		const note = noted();

		const first = await keepLandingHeard(hearer().m, note, NOON);
		const second = await keepLandingHeard(hearer().m, note, NOON + 1);

		expect([first, second], "the first wrote, the second didn't").toEqual([
			true,
			false,
		]);
	});

	it("is kept where the note comes before the merge is read here", async () => {
		keepProposed(record(), QUEST, [PULL]);
		const [change] = ownChanges(record(), QUEST);

		await keepLandingHeard(hearer().m, noted(), NOON);

		expect(judged(change?.file ?? "")).toMatchObject({ how: "said" });
	});

	it("is kept where only the session's record names its quest", async () => {
		const file = mergedElsewhere();

		await keepLandingHeard(hearer(null).m, noted(), NOON);

		expect(judged(file)).toMatchObject({ how: "said" });
	});
});

describe("a note that keeps nothing", () => {
	it("is of a merge found, which nobody said", async () => {
		const file = mergedElsewhere();

		const wrote = await keepLandingHeard(
			hearer().m,
			noted({ ...LANDING, untold: true }),
			NOON,
		);

		expect(wrote, "nothing written").toBe(false);
		expect(judged(file)).toBeUndefined();
		expect(stillToJudge(), "still the net's to judge").toHaveLength(1);
	});

	it("is of a change another quest proposed", async () => {
		const file = mergedElsewhere("QEST-20261201-ABC123");

		const wrote = await keepLandingHeard(hearer().m, noted(), NOON);

		expect(wrote, "nothing written").toBe(false);
		expect(judged(file)).toBeUndefined();
	});

	it("is heard by a session on no quest", async () => {
		const file = mergedElsewhere();

		const wrote = await keepLandingHeard(
			hearer(null, "a-session-with-no-record").m,
			noted(),
			NOON,
		);

		expect(wrote, "nothing written").toBe(false);
		expect(judged(file)).toBeUndefined();
	});

	it("is any other word on the network", async () => {
		const file = mergedElsewhere();
		const other = { ...noted(), text: "GEC99M: widgets#7 is ready to merge." };

		const wrote = await keepLandingHeard(hearer().m, other, NOON);

		expect(wrote, "nothing written").toBe(false);
		expect(judged(file)).toBeUndefined();
	});
});

describe("whose business a merge the mesh told the network is", () => {
	it("is this peer's, of a change its quest proposed", async () => {
		mergedElsewhere();

		expect(await landingConcern(hearer().m, noted())).toBe("receiver");
	});

	it("is another's, of a change its quest never proposed", async () => {
		expect(await landingConcern(hearer().m, noted())).toBe("other");
	});

	it("is another's where the merge was found with nobody's word", async () => {
		mergedElsewhere();
		const found = noted({ ...LANDING, untold: true });

		expect(found.text).toContain("nobody had said it landed");
		expect(await landingConcern(hearer().m, found)).toBe("other");
	});

	it("is left unsaid of any other word on the network", async () => {
		const other = { ...noted(), text: "GEC99M: widgets#7 is ready to merge." };

		expect(await landingConcern(hearer().m, other)).toBeUndefined();
	});

	it("is left unsaid where the record can't be asked", async () => {
		// A name too long for a folder: the note is read whole.
		mergedElsewhere();

		expect(
			await landingConcern(hearer("Q".repeat(300)).m, noted()),
		).toBeUndefined();
	});
});

describe("a landing heard that can't be kept", () => {
	it("is said once in the session's log, and never thrown", async () => {
		// A name too long for a folder: the record can't be asked of it.
		mergedElsewhere();
		const { m, entries } = hearer("Q".repeat(300));
		const note = noted();

		hearLanding(m, note);
		hearLanding(m, note);

		await vi.waitFor(() => expect(entries).toHaveLength(1));
		expect(entries[0]).toEqual([
			LANDING_UNKEPT,
			{ id: note.id, why: expect.stringContaining("ENAMETOOLONG") },
		]);
	});
});

describe("a session hearing the mesh", () => {
	it("keeps a landing said as it lands", async () => {
		fixture.paths = { ...fixture.paths, looks: looks() };
		const file = mergedElsewhere();
		await startSession();

		noted();

		await vi.waitFor(() =>
			expect(judged(file), "kept as said").toMatchObject({ how: "said" }),
		);
	});

	it("keeps one said before it started, as it catches up", async () => {
		fixture.paths = { ...fixture.paths, looks: looks() };
		const file = mergedElsewhere();
		// Settled into its day's folder half an hour ago, where only a
		// start's catch-up lists: the watcher and the minute's look read
		// the top alone.
		const at = Date.now() - 30 * 60_000;
		const id = `${at}-GEC99M-7-dddddddd`;
		const day = join(
			fixture.paths.mesh,
			"messages",
			new Date(at).toISOString().slice(0, 10),
		);
		const top = noted();
		mkdirSync(day, { recursive: true });
		writeFileSync(
			join(day, `${id}.json`),
			JSON.stringify({ ...top, id, at: new Date(at).toISOString() }),
		);
		rmSync(join(fixture.paths.mesh, "messages", `${top.id}.json`));

		await startSession();

		await vi.waitFor(() =>
			expect(judged(file), "kept as said").toMatchObject({ how: "said" }),
		);
	});
});
