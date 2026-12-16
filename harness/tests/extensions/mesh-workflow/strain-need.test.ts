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
 * road is wiring nothing else would miss.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import { NEED_SCHEMA, needPutIn } from "../../../lib/mesh/need-onward.ts";
import {
	OVERLOADED_FROM,
	overloadedKey,
	strainFile,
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
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** A cell that works on a word of what the fixture's session does. */
const NEAR = { key: "cell:5HJZ8Z", title: "A Funnel Watched" };

/** A cell that works on none of it. */
const FAR = { key: "cell:K205V7", title: "Watch a Carry" };

/** The fixture's session on its quest, titled as its node keeps it. */
function onItsQuest(): void {
	const dir = join(fixture.paths.quests, "QEST-20261021-7M6JKG");
	mkdirSync(dir, { recursive: true });
	writeFileSync(
		join(dir, "README.md"),
		"---\nid: QEST-20261021-7M6JKG\nkind: quest\nparent: null\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n---\n# A Web, Not a Funnel\n",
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

/**
 * `count` messages put to the fixture's session by address, after two
 * to one other cell and one to another, so the median cell was put
 * two. Settles once the session has read the last of them.
 */
async function putTo(count: number): Promise<void> {
	fromElsewhere({ to: ["@5HJZ8Z"], text: "one for another cell" });
	fromElsewhere({ to: ["@5HJZ8Z"], text: "two for another cell" });
	fromElsewhere({ to: ["@K205V7"], text: "one for a third" });
	let last = "";
	for (let at = 1; at <= count; at++) {
		last = fromElsewhere({
			to: ["@7M6JKG"],
			text: `word ${at} of ${count}`,
		}).id;
	}
	await until("the last is read", () => markedRead("7M6JKG") === last, 20_000);
}

describe("a session put more by address in an hour than a cell can take", () => {
	it("puts one need about its own work, past itself, to a cell that works on it", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR, FAR], [tiedTo("5HJZ8Z")]);
		peer("session-w", ["WCJQSG"], []);
		await startSession(env);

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
					by: ["funnel"],
					passed: ["7M6JKG"],
				},
			},
		});
		expect(need?.text).toContain(
			`7M6JKG was sent ${OVERLOADED_FROM} messages by address in the last hour, where the median cell was sent 2`,
		);
		await until("its record is kept", () => keptStrains().length === 2);
		const key = overloadedKey("7M6JKG");
		expect(keptStrains()).toMatchObject([
			{ strain: key, moved: "stands", heard: OVERLOADED_FROM, median: 2 },
			{
				strain: key,
				moved: "needed",
				need: need === undefined ? undefined : needPutIn(need)?.id,
				took: "5HJZ8Z",
			},
		]);
		const line = JSON.parse(keptNeedFile().trim());
		expect(line).toMatchObject({ asker: "7M6JKG", fit: "5HJZ8Z" });
		expect(line.notMine, "no cell turned it away").toBeUndefined();
	}, 30_000);

	it("is told nothing of it, and takes no turn for it", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		peer("session-w", ["WCJQSG"], []);
		const { sent } = await startSession(env);

		await putTo(OVERLOADED_FROM);
		await until("the need is put", () => ownSent().length === 1);

		expect(
			sent.filter((one) => one.message.content.includes("strain")),
			"nothing handed to the session says so",
		).toEqual([]);
	}, 30_000);

	it("puts none while it is put less than the bar", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		peer("session-w", ["WCJQSG"], []);
		await startSession(env);

		await putTo(OVERLOADED_FROM - 1);
		await quietFor(60);

		expect(ownSent()).toEqual([]);
		expect(keptStrains()).toEqual([]);
	}, 30_000);

	it("puts none while a stop of the person's stands, and keeps why", async () => {
		onItsQuest();
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, NEAR], [tiedTo("5HJZ8Z")]);
		peer("session-w", ["WCJQSG"], []);
		await startSession(env);
		writeFileSync(
			join(fixture.root, "stops", "s1.json"),
			JSON.stringify({ id: "s1", shadow: false }),
		);

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 2);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
			{ moved: "unneeded", why: "a stop of the person's stands" },
		]);
		expect(ownSent()).toEqual([]);
	}, 30_000);
});

describe("an overloaded session whose work no other cell works on, on a worker machine", () => {
	it("starts a cell beside it through its node, and keeps the lane", async () => {
		onItsQuest();
		const standIn = standInNode();
		peer("session-w", ["WCJQSG"], []);
		await atADoor([asker, FAR], [tiedTo("K205V7")], {
			PATH: standIn.path,
		});

		await putTo(OVERLOADED_FROM);

		await until("its record is kept", () => keptStrains().length === 2);
		expect(keptStrains()).toMatchObject([
			{ moved: "stands" },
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
