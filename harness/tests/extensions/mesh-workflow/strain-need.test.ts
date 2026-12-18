/**
 * A cell's own overload put as a need: a session put more by address
 * in an hour than a cell can take is read as a strain by its own
 * harness, which puts one need about what the cell works on, past the
 * cell itself, with no turn of its model.
 *
 * The bars, the words and the record are tested where they are made
 * (`tests/lib/mesh/strain.test.ts`), and routing past the asker in
 * `tests/lib/mesh/need-onward.test.ts`; this drives a session through
 * hearing its sixtieth message, since the count reaching the need's
 * road is wiring nothing else would miss, and through each bound that
 * keeps it to one need a day from a record seeded as an earlier
 * judging would have left it.
 */

import {
	chmodSync,
	existsSync,
	mkdirSync,
	readFileSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	NEED_SCHEMA,
	type NeedPut,
	needAsks,
	needPutIn,
	needPutOmni,
} from "../../../lib/mesh/need-onward.ts";
import {
	HOUR_READ_FROM,
	keepStrain,
	MOST_FROM_ONE,
	NEED_PUT,
	OVERLOADED_FROM,
	overloadedKey,
	type StrainLine,
	strainFile,
	strainTime,
} from "../../../lib/mesh/strain.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { quietFor, until } from "../../support/until.ts";
import {
	fixture,
	fromElsewhere,
	markedRead,
	peer,
	startSession,
} from "./support/mesh.ts";
import {
	asker,
	atADoor,
	keptNeedFile,
	standInNode,
	tiedTo,
	turnedAway,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** A cell that works on two words of what the fixture's session does. */
const NEAR = { key: "cell:5HJZ8Z", title: "A Funnel Made a Web" };

/** A cell that shares one word of it alone. */
const THIN = { key: "cell:5HJZ8Z", title: "A Funnel Watched" };

/** A need that names nothing, where a message carries none. */
const NO_NEED: NeedPut = { id: "", about: [], by: [], passed: [] };

/** A cell that works on none of it. */
const FAR = { key: "cell:K205V7", title: "Watch a Carry" };

/**
 * The fixture's session on its quest, titled as its node keeps it,
 * its README's front matter stating `more` beside what every one says.
 */
function onItsQuest(title = "A Web, Not a Funnel", more = ""): void {
	const dir = join(fixture.paths.quests, "QEST-20261021-7M6JKG");
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		"---\nid: QEST-20261021-7M6JKG\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n" +
			`${more}---\n# ${title}\n`,
	);
}

/** What the fixture's session sent, oldest first. */
function ownSent(): Message[] {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	return transport
		.ids()
		.map((id) => transport.read(id))
		.filter((one): one is Message => one?.from === "7M6JKG");
}

/** Every line of today's record of strains, or none where none is kept. */
function keptStrains(): Record<string, unknown>[] {
	let said: string;
	try {
		said = readFileSync(strainFile(fixture.paths.mesh, Date.now()), "utf8");
	} catch {
		// No line kept yet.
		return [];
	}
	// A whole line at a time: one being appended ends in no break yet.
	return said
		.split("\n")
		.slice(0, -1)
		.map((line) => JSON.parse(line));
}

/** As many senders as a funnel's, none of them the fixture's session. */
const FIVE = ["WCJQSG", "5HJZ8Z", "K205V7", "HARBOR", "TERN01"];

/**
 * A PATH that holds no program. A session at a node's own socket asks
 * its node's program for a cell, so a case that starts none names
 * this, or it would run whichever program its machine holds.
 */
function noProgram(): string {
	return join(fixture.root, "no-programs");
}

/** The two live cells beside the fixture's session and the one near it. */
function beside(): void {
	peer("session-w", ["WCJQSG"], []);
	peer("session-k", ["K205V7"], []);
}

/**
 * `count` messages put to the fixture's session by address, by
 * `senders` in turn, after one, two and three to the three live cells
 * beside it: the median of the others is two, and would be three were
 * the session's own count among them. Settles once the session has
 * read the last of them.
 */
async function putTo(count: number, senders = FIVE): Promise<void> {
	fromElsewhere({ to: ["@WCJQSG"], from: "HARBOR", text: "one" });
	for (const text of ["one", "two"]) fromElsewhere({ to: ["@5HJZ8Z"], text });
	for (const text of ["one", "two", "three"]) {
		fromElsewhere({ to: ["@K205V7"], text });
	}
	let last = "";
	for (let at = 1; at <= count; at++) {
		last = fromElsewhere({
			to: ["@7M6JKG"],
			from: senders[at % senders.length] ?? "WCJQSG",
			text: `word ${at} of ${count}`,
		}).id;
	}
	await until("the last is read", () => markedRead("7M6JKG") === last, 20_000);
}

/** Keeps a line of the session's strain as one judged `ago` would have. */
async function seeded(
	ago: number,
	moved: StrainLine["moved"],
	more: Partial<StrainLine> = {},
): Promise<void> {
	const at = Date.now() - ago;
	await keepStrain(fixture.paths.mesh, at, {
		at: strainTime(at),
		strain: overloadedKey("7M6JKG"),
		moved,
		...more,
	});
}

const HOUR = 3_600_000;

/**
 * How long ago the last minute of yesterday's UTC day was: a line so
 * seeded is in the day before's file whenever the case runs, and under
 * a day old.
 */
const yesterday = () => (Date.now() % (24 * HOUR)) + 60_000;

/** A session on its quest beside a cell that works on a word of it. */
async function started(): Promise<void> {
	onItsQuest();
	peer("session-c", ["5HJZ8Z"], []);
	const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
	beside();
	await startSession(env);
}

/** Settles once today's record says the strain stands again, since before. */
async function saidAgain(): Promise<void> {
	await until("it is said to stand again", () =>
		keptStrains().some(
			(line) => line.moved === "stands" && line.since !== undefined,
		),
	);
	await quietFor(100);
}

/** The moves today's record holds that put or tried a need. */
function puts(): unknown[] {
	return keptStrains()
		.map((line) => line.moved)
		.filter((moved) => moved !== "stands");
}

describe("a session put more by address in an hour than a cell can take", () => {
	it("puts one need about its own work, past itself, to a cell that works on it", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR, FAR], [tiedTo("5HJZ8Z")]);
		beside();
		const session = await startSession(env);

		await putTo(OVERLOADED_FROM);

		await until("the need is put", () => ownSent().length === 1);
		const [need] = ownSent();
		expect(need).toMatchObject({
			to: ["@5HJZ8Z"],
			intent: "finding",
			omni: {
				need: {
					schema: NEED_SCHEMA,
					id: expect.stringMatching(/^7M6JKG\//),
					by: expect.arrayContaining(["funnel", "web"]),
					passed: ["7M6JKG"],
				},
			},
		});
		expect(need?.text).toContain(
			`7M6JKG was sent ${OVERLOADED_FROM} messages by address in the last hour by ${FIVE.length} cells, where the median cell was sent 2`,
		);
		expect(need?.text).toContain(
			`Of them 0 are questions and findings, which ask something of it, and ${OVERLOADED_FROM} are news, which asks nothing`,
		);
		expect(need?.text, "who sent it the most, by its own count").toContain(
			"The most came from 5HJZ8Z (12), HARBOR (12) and K205V7 (12).",
		);
		expect(need?.text, "where its hour is kept").toMatch(
			/its own log holds it, `mycelium entries \S+ --lean`/,
		);
		await until("its record is kept", () => keptStrains().length === 3);
		const key = overloadedKey("7M6JKG");
		const id = need === undefined ? undefined : needPutIn(need)?.id;
		expect(
			session.entries.filter((entry) => entry.type === NEED_PUT),
			"its own log keeps that it was put, wherever it runs next",
		).toMatchObject([{ data: { need: id } }]);
		expect(keptStrains()).toMatchObject([
			{
				strain: key,
				moved: "stands",
				heard: OVERLOADED_FROM,
				asks: 0,
				median: 2,
				by: FIVE.length,
				cells: 3,
			},
			{ strain: key, moved: "putting", need: id },
			{ strain: key, moved: "needed", need: id, took: "5HJZ8Z" },
		]);
		expect(
			need === undefined
				? ""
				: needAsks(needPutIn(need) ?? NO_NEED, "1a2b3c4d"),
			"its taker is not told the asker turned its own need away",
		).not.toContain("already said it is none of theirs");
		const line = JSON.parse(keptNeedFile().trim());
		expect(line).toMatchObject({ asker: "7M6JKG", fit: "5HJZ8Z" });
		expect(line.notMine, "no cell turned it away").toBeUndefined();
	}, 30_000);

	// A lead's need went by its hypha's title, which named work it had
	// left, to two cells of that work and then started a third.
	it("routes its need by its mission beside a title that no longer says its work", async () => {
		onItsQuest(
			"Rows in the Launcher",
			"purpose: Make a funnel a web.\ndone-when: No cell is a funnel.\n" +
				"mission-by: cell\nmission-at: 2026-12-16T10:00:00.000Z\nmission-changes: 0\n",
		);
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR, FAR], [tiedTo("5HJZ8Z")]);
		beside();
		await startSession(env);

		await putTo(OVERLOADED_FROM);

		await until("the need is put", () => ownSent().length === 1);
		const [need] = ownSent();
		expect(need).toMatchObject({
			to: ["@5HJZ8Z"],
			omni: { need: { by: expect.arrayContaining(["funnel", "web"]) } },
		});
	}, 30_000);

	it("is told nothing of it, and takes no turn for it", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		beside();
		const { sent } = await startSession(env);

		await putTo(OVERLOADED_FROM);
		await until("the need is put", () => ownSent().length === 1);

		const words = ["strain", "was sent", "7M6JKG/"];
		expect(
			sent.filter((one) =>
				words.some((word) => one.message.content.includes(word)),
			),
			"nothing handed to the session says the strain, its count or its need",
		).toEqual([]);
	}, 30_000);

	it("puts none while it is put less than the bar", async () => {
		await started();

		await putTo(OVERLOADED_FROM - 1);
		await quietFor(60);

		expect(ownSent()).toEqual([]);
		expect(keptStrains()).toEqual([]);
	}, 30_000);

	it("puts none where one sender alone put it past the bar", async () => {
		await started();

		await putTo(OVERLOADED_FROM + 10, ["HARBOR"]);
		await quietFor(60);

		expect(ownSent()).toEqual([]);
		expect(keptStrains()).toEqual([]);
	}, 30_000);

	it("puts none where one of five senders put most of it", async () => {
		await started();

		// Twenty in each twenty-four from one sender, as a program saying
		// the ends of runs the cell laid itself, and one from each other.
		const loud = Array.from({ length: 20 }, () => "HARBOR");
		const others = FIVE.filter((sender) => sender !== "HARBOR");
		await putTo(OVERLOADED_FROM * 2, [...loud, ...others]);
		await quietFor(60);

		expect(ownSent()).toEqual([]);
		expect(keptStrains()).toEqual([]);
	}, 30_000);

	it("puts none while a stop of the person's stands, and keeps why once", async () => {
		await started();
		writeFileSync(
			join(fixture.root, "stops", "s1.json"),
			JSON.stringify({ id: "s1", shadow: false }),
		);

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 2);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "unneeded", why: "a stop of the person's stands", held: true },
		]);
		expect(ownSent()).toEqual([]);
	}, 30_000);
});

describe("a session that starts again in the middle of a loud hour", () => {
	it("counts what it was put before it started, once it is put a quarter of the bar", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		beside();
		// Heard and read by the session's life before this one: a lay of
		// a new harness starts a session again several times an hour, and
		// a count that began at nothing each time would never reach the bar.
		let read = "";
		for (let at = 1; at <= OVERLOADED_FROM - HOUR_READ_FROM; at++) {
			read = fromElsewhere({
				to: ["@7M6JKG"],
				from: FIVE[at % FIVE.length] ?? "WCJQSG",
				text: `word ${at} before it started`,
			}).id;
		}
		folderTransport(join(fixture.paths.mesh, "messages")).markRead(
			"7M6JKG",
			read,
		);
		await startSession(env);

		await putTo(HOUR_READ_FROM);

		await until("the need is put", () => ownSent().length === 1);
		expect(ownSent()[0]?.text).toContain(
			`7M6JKG was sent ${OVERLOADED_FROM} messages by address in the last hour`,
		);
	}, 30_000);
});

describe("a session that stood overloaded before it started again", () => {
	it("puts no second need within a day of its first", async () => {
		await seeded(yesterday(), "stands", { heard: 70, median: 2 });
		await seeded(yesterday() - 30_000, "needed", {
			need: "7M6JKG/a.1",
			took: "5HJZ8Z",
		});
		await started();

		await putTo(OVERLOADED_FROM);
		await saidAgain();

		expect(ownSent()).toEqual([]);
		expect(puts(), "nothing put or tried today").toEqual([]);
	}, 30_000);

	// A session moved between two machines was put two needs in five
	// hours, and a cell was started for each: the bound was kept in the
	// first machine's record alone.
	it("puts no second need within a day of one its own log says it put elsewhere", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		beside();
		const at = strainTime(Date.now() - 5 * HOUR);
		await startSession(env, {}, [
			{ type: "custom", customType: NEED_PUT, data: { need: "7M6JKG/a", at } },
		]);

		await putTo(OVERLOADED_FROM);

		await until("it is said to stand", () => keptStrains().length === 1);
		await quietFor(200);
		expect(puts(), "this machine's record holds no need").toEqual([]);
		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("puts its next need once a day has passed since its last", async () => {
		await seeded(yesterday(), "stands", { heard: 70, median: 2 });
		await seeded(25 * HOUR, "needed", { need: "7M6JKG/a.1", took: "5HJZ8Z" });
		await started();

		await putTo(OVERLOADED_FROM);

		await until("the need is put", () => ownSent().length === 1);
		await until("its record is kept", () => puts().length === 2);
		expect(puts()).toEqual(["putting", "needed"]);
	}, 30_000);

	it("puts none for a need being put whose outcome was never kept", async () => {
		await seeded(yesterday(), "stands", { heard: 70, median: 2 });
		await seeded(HOUR, "putting", { need: "7M6JKG/a.1" });
		await started();

		await putTo(OVERLOADED_FROM);
		await saidAgain();

		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("leaves it after three tries in a day that the network answered with none", async () => {
		await seeded(yesterday(), "stands", { heard: 70, median: 2 });
		for (const ago of [3, 2, 1]) {
			await seeded(ago * HOUR, "unneeded", { why: "no node answered" });
		}
		await started();

		await putTo(OVERLOADED_FROM);
		await saidAgain();

		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("puts the need a stop held back once the stop is lifted", async () => {
		await seeded(yesterday(), "stands", { heard: 70, median: 2 });
		for (const ago of [3, 2, 1]) {
			await seeded(ago * HOUR, "unneeded", {
				why: "a stop of the person's stands",
				held: true,
			});
		}
		await started();

		await putTo(OVERLOADED_FROM);

		await until("the need is put", () => ownSent().length === 1);
	}, 30_000);

	it.each([
		{ how: "put less than the floor though not yet eased", count: 40 },
		{
			how: "put the floor by one sender too few",
			count: OVERLOADED_FROM,
			senders: FIVE.slice(0, 4),
		},
	])(
		"puts no need while it is $how",
		async ({ count, senders }) => {
			await seeded(yesterday(), "stands", { heard: 70, median: 2 });
			await started();

			await putTo(count, senders);
			await saidAgain();

			expect(ownSent()).toEqual([]);
			expect(puts(), "it stands still, and neither bar is asked twice").toEqual(
				[],
			);
		},
		30_000,
	);

	it("says it eased once it is put less than half the floor", async () => {
		await seeded(2 * HOUR, "stands", { heard: 70, median: 2 });
		await started();

		await putTo(10);

		await until("it is said to have eased", () => puts().includes("eased"));
		expect(keptStrains().at(-1)).toMatchObject({
			moved: "eased",
			heard: 10,
			why: "fell",
		});
		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("says it eased once one sender alone puts it the floor", async () => {
		await seeded(2 * HOUR, "stands", { heard: 70, median: 2 });
		await started();

		await putTo(OVERLOADED_FROM, ["WCJQSG"]);

		await until("it is said to have eased", () => puts().includes("eased"));
		expect(keptStrains().at(-1)).toMatchObject({
			moved: "eased",
			heard: OVERLOADED_FROM,
			spread: MOST_FROM_ONE,
		});
		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("sends no need where the line saying one is being put can't be kept", async () => {
		await seeded(0, "stands", { heard: 70, median: 2 });
		chmodSync(strainFile(fixture.paths.mesh, Date.now()), 0o444);
		await started();

		await putTo(OVERLOADED_FROM + 5);
		await quietFor(300);

		expect(ownSent(), "a need no line counts is never sent").toEqual([]);
		expect(keptStrains()).toHaveLength(1);
	}, 30_000);
});

describe("an overloaded session whose work a cell shares by one word alone", () => {
	it("sends it nothing, and keeps why, where no cell is started for it", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, THIN, FAR], [tiedTo("5HJZ8Z")]);
		beside();
		await startSession({ ...env, PATH: noProgram() });

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 3);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "putting" },
			{
				moved: "unneeded",
				why: "5HJZ8Z shares one word alone of this cell's work (funnel), too little to offer its load by, and no cell was started for it (mycelium isn't installed here, so nothing can be sprouted)",
			},
		]);
		expect(keptStrains()[2]?.held, "a try, not a hold").toBeUndefined();
		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("starts a cell beside it on a worker machine, and sends the one found nothing", async () => {
		onItsQuest();
		const standIn = standInNode();
		peer("session-c", ["5HJZ8Z"], []);
		beside();
		await atADoor([asker, THIN, FAR], [tiedTo("5HJZ8Z")], {
			PATH: standIn.path,
		});

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 3);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "putting" },
			{ moved: "needed", started: "221afaaf@skiff" },
		]);
		expect(ownSent()).toEqual([]);
	}, 30_000);

	it("starts a cell beside it at a node's own socket, naming itself as the asker", async () => {
		onItsQuest();
		const standIn = standInNode();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, THIN, FAR], [tiedTo("5HJZ8Z")]);
		beside();
		await startSession({ ...env, PATH: standIn.path });

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 3);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "putting" },
			{ moved: "needed", started: "221afaaf@skiff" },
		]);
		expect(readFileSync(standIn.asked, "utf8").split("\n")).toContain(
			"--asker=7M6JKG",
		);
		expect(ownSent()).toEqual([]);
	}, 30_000);
});

describe("an overloaded session whose work only a cell as loud as half the bar shares", () => {
	it("offers its load to no such cell, and keeps why", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR, FAR], [tiedTo("5HJZ8Z")]);
		beside();
		await startSession({ ...env, PATH: noProgram() });
		for (let at = 2; at < OVERLOADED_FROM / 2; at++) {
			fromElsewhere({ to: ["@5HJZ8Z"], text: `loud ${at}` });
		}

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 3);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "putting" },
			{
				moved: "unneeded",
				why: `5HJZ8Z was itself sent ${OVERLOADED_FROM / 2} messages by address in the last hour, too many to offer more to, and no cell was started for it (mycelium isn't installed here, so nothing can be sprouted)`,
			},
		]);
		expect(ownSent()).toEqual([]);
	}, 30_000);
});

describe("an overloaded session whose work no other cell works on, on a worker machine", () => {
	it("starts a cell beside it through its node, and keeps the lane", async () => {
		onItsQuest();
		const standIn = standInNode();
		beside();
		await atADoor([asker, FAR], [tiedTo("K205V7")], {
			PATH: standIn.path,
		});

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 3);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "putting" },
			{
				moved: "needed",
				need: expect.stringMatching(/^7M6JKG\//),
				started: "221afaaf@skiff",
			},
		]);
		expect(readFileSync(standIn.asked, "utf8")).toContain(
			`7M6JKG was sent ${OVERLOADED_FROM} messages by address in the last hour`,
		);
	}, 30_000);
});

describe("an overloaded session whose need the cell it reached turns away", () => {
	const id = "7M6JKG/mxq1.0a1b2c3d4e5f";
	const words = "A strain of the mycelium's own, put by 7M6JKG's harness.";

	/**
	 * The record and the need's message as a judging two hours ago left
	 * them, the cell the need reached there to turn it away, and a
	 * node's program that starts a cell where it is asked for one.
	 */
	async function putEarlier() {
		onItsQuest();
		const standIn = standInNode();
		await seeded(2 * HOUR, "stands", { heard: 70, median: 2 });
		await seeded(2 * HOUR, "putting", { need: id });
		await seeded(2 * HOUR, "needed", { need: id, took: "5HJZ8Z" });
		const need = fromElsewhere({
			from: "7M6JKG",
			to: ["@5HJZ8Z"],
			intent: "finding",
			text: words,
			omni: needPutOmni({
				id,
				about: ["funnel", "web"],
				by: ["funnel", "web"],
				passed: ["7M6JKG"],
			}),
		});
		peer("session-c", ["5HJZ8Z"], []);
		beside();
		const { sent } = await atADoor([asker, NEAR, FAR], [tiedTo("5HJZ8Z")], {
			PATH: standIn.path,
		});
		return { need, sent, asked: standIn.asked };
	}

	/** What the session was handed of the mesh's own word on its need. */
	const mesh = (sent: Awaited<ReturnType<typeof putEarlier>>["sent"]) =>
		sent.filter((one) =>
			one.message.content.includes("(The mesh, not its sender:"),
		);

	it("sends it on to nobody, and starts no cell, once what was put to it has passed", async () => {
		const { need, sent, asked } = await putEarlier();

		turnedAway(need, "5HJZ8Z");

		await until("the cell's word is acted on", () => mesh(sent).length === 1);
		await quietFor(100);
		expect(mesh(sent)[0]?.message.content).toContain(
			`5HJZ8Z said need ${id} is no work of its own. It was put for this cell's own overload, which has passed: the last hour's count by address is 1. So it was sent on to nobody, and no cell was started for it.)`,
		);
		expect(existsSync(asked), "no cell is asked of the node").toBe(false);
		expect(ownSent().map((one) => one.id)).toEqual([need.id]);
		expect(keptStrains()).toContainEqual({
			at: expect.any(String),
			strain: overloadedKey("7M6JKG"),
			moved: "unneeded",
			need: id,
			held: true,
			why: "the cell it reached turned it away after this cell's overload had passed (the last hour's count by address: 1), so it went no further",
		});
	}, 30_000);

	it("sends it on while it is still put as much", async () => {
		const { need, sent, asked } = await putEarlier();
		await putTo(OVERLOADED_FROM);

		turnedAway(need, "5HJZ8Z");

		await until("the cell's word is acted on", () => mesh(sent).length === 1);
		expect(
			readFileSync(asked, "utf8"),
			"a cell is asked of the node",
		).toContain(words);
		expect(
			keptStrains().filter((line) => line.moved === "unneeded"),
			"no line says it went no further",
		).toEqual([]);
	}, 30_000);
});
