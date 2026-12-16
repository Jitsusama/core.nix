/**
 * A need sent on: the cell a need reached by shared words says it is
 * no work of its own with one word of mesh_send, and its asker's
 * session sends the need on as that word arrives, with no turn of its
 * model: to the cell named, the next that works on it, or a cell of
 * its own.
 *
 * What a need's message carries and how routing passes a cell by are
 * tested where they are made (`tests/lib/mesh/need-onward.test.ts`);
 * this drives a session through both ends, since the word reaching the
 * asker's harness and the need going on from there are wiring nothing
 * else would miss.
 */

import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import type { Message } from "../../../lib/mesh/message.ts";
import { shortId } from "../../../lib/mesh/message.ts";
import {
	NEED_SCHEMA,
	needPutIn,
	needPutOmni,
	notMineOmni,
} from "../../../lib/mesh/need-onward.ts";
import { findNeedRoad } from "../../../lib/mesh/need-road.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { until } from "../../support/until.ts";
import {
	fixture,
	fromElsewhere,
	peer,
	type Sent,
	startSession,
} from "./support/mesh.ts";
import {
	asker,
	askingNeed,
	atADoor,
	keptNeedFile,
	sending,
	standInNode,
	tiedTo,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/** The cell a need about a carry is found at first, and the next. */
const FIRST = { key: "cell:5HJZ8Z", title: "Carry a Session" };
const NEXT = { key: "cell:K205V7", title: "Watch a Carry" };

/** What the session was handed that holds `words`. */
const handed = (sent: readonly Sent[], words: string) =>
	sent.filter((one) => one.message.content.includes(words));

/**
 * What the fixture's session sent, oldest first, known by its address:
 * a session at a worker's door signs with no pid of this process.
 */
function ownSent(): Message[] {
	const transport = folderTransport(join(fixture.paths.mesh, "messages"));
	return transport
		.ids()
		.map((id) => transport.read(id))
		.filter((one): one is Message => one?.from === "7M6JKG");
}

/** The need the fixture's session sent, as the cell it reached reads it. */
function needSent(): Message {
	const [need] = ownSent();
	if (need === undefined) throw new Error("the session sent no need");
	return need;
}

/** The id of the need a message carries. */
const idOf = (need: Message): string => needPutIn(need)?.id ?? "";

/** `from` saying of `need` that it is no work of its own. */
function turnedAway(need: Message, from: string, holder?: string): string {
	const text = `Not mine: ${from} holds nothing of a carry.`;
	fromElsewhere({
		from,
		to: ["@7M6JKG"],
		intent: "fyi",
		text,
		re: need.id,
		omni: notMineOmni({ id: idOf(need), ...(holder ? { holder } : {}) }),
	});
	return text;
}

/** Every line of today's kept needs. */
const keptNeeds = (): Record<string, unknown>[] =>
	keptNeedFile()
		.trim()
		.split("\n")
		.map((line) => JSON.parse(line));

describe("a need sent to the cell found for it", () => {
	it("says on its message what it is and which words found that cell", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		const env = await node([asker, FIRST], [tiedTo("5HJZ8Z")]);
		const { tools } = await startSession(env);

		const said = await askingNeed(
			tools,
			"Does a carry keep its tree?",
			"carry",
		);

		expect(said).toContain(
			"If that cell says it is no work of its own, the need is sent on by itself",
		);
		expect(needSent().omni).toEqual({
			need: {
				schema: NEED_SCHEMA,
				id: expect.stringMatching(/^7M6JKG\//),
				about: ["carry"],
				by: ["carry"],
			},
		});
	});
});

describe("a cell a need reached that is not its work", () => {
	const put = { id: "WCJQSG/mxp1.abc", about: ["fonts"], by: ["fonts"] };

	/** A need about fonts from WCJQSG, handed to the fixture's session. */
	async function reached() {
		peer("session-w", ["WCJQSG"], []);
		const started = await startSession();
		const need = fromElsewhere({
			to: ["@7M6JKG"],
			intent: "question",
			text: "Who keeps the launcher's fonts?",
			omni: needPutOmni({ ...put, passed: [] }),
		});
		await until(
			"the need is handed over",
			() => handed(started.sent, need.text).length === 1,
		);
		return { ...started, need };
	}

	it("reads that it came by shared words, and how to send it on", async () => {
		const { sent, need } = await reached();

		expect(handed(sent, need.text)[0]?.message.content).toContain(
			`[${shortId(need)}] reached you as a need about fonts, found for you by fonts alone, not by your name. If no part of it is your work, don't answer it in its asker's place: send mesh_send with re set to its id and notMine naming the cell that holds it, or unknown`,
		);
	});

	it("says so to its asker alone, with the need's id and who holds it", async () => {
		const { tools, need } = await reached();

		const said = await sending(tools, {
			intent: "fyi",
			text: "Not mine: the launcher is 5HJZ8Z's.",
			re: shortId(need),
			notMine: "5hjz8z",
		});

		expect(said).toContain(
			`to WCJQSG, answering [${shortId(need)}]. Its harness sends the need on to 5HJZ8Z, or past this peer where 5HJZ8Z is not there`,
		);
		expect(ownSent().at(-1)).toMatchObject({
			to: ["@WCJQSG"],
			intent: "fyi",
			re: need.id,
			omni: {
				need: {
					schema: NEED_SCHEMA,
					id: put.id,
					notMine: true,
					holder: "5HJZ8Z",
				},
			},
		});
	});

	it("is refused where what it answers is no need that reached it", async () => {
		peer("session-w", ["WCJQSG"], []);
		const { tools, sent } = await startSession();
		const plain = fromElsewhere({
			to: ["@7M6JKG"],
			intent: "question",
			text: "Who has qemu?",
		});
		await until(
			"it is handed over",
			() => handed(sent, plain.text).length === 1,
		);

		const said = await sending(tools, {
			intent: "fyi",
			text: "Not mine.",
			re: shortId(plain),
			notMine: "unknown",
		});

		expect(said).toMatch(
			/^Not sent: notMine answers a need that reached this peer, and re names no such message\./,
		);
		expect(ownSent()).toEqual([]);
	});

	it("is refused where it names no one cell, or itself", async () => {
		const { tools, need } = await reached();
		const turning = (notMine: string) =>
			sending(tools, {
				intent: "fyi",
				text: "Not mine.",
				re: shortId(need),
				notMine,
			});

		expect(await turning("whoever has fonts")).toMatch(
			/^Not sent: notMine names the one cell that holds the need, by its address, or says unknown/,
		);
		expect(await turning("7M6JKG")).toMatch(
			/^Not sent: notMine names 7M6JKG, this peer itself/,
		);
		expect(ownSent()).toEqual([]);
	});
});

/** That `word` was handed over as any message is, and nothing sent on for it. */
async function expectLeftToItsAsker(
	sent: Parameters<typeof handed>[0],
	word: Parameters<typeof handed>[1],
): Promise<void> {
	await until("the word is handed over", () => handed(sent, word).length === 1);
	expect(handed(sent, word)[0]?.message.content).not.toContain("The mesh,");
	expect(ownSent()).toHaveLength(1);
}

describe("a need its taker says is not its work", () => {
	/** The fixture's session with its need about a carry sent to a cell. */
	async function asked(cells: object[], ties: object[]) {
		peer("session-c", ["5HJZ8Z"], []);
		peer("session-k", ["K205V7"], []);
		const env = await node([asker, ...cells], ties);
		const started = await startSession(env);
		await askingNeed(started.tools, "Does a carry keep its tree?", "carry");
		const need = needSent();
		const took = need.to[0]?.slice(1) ?? "";
		return { ...started, need, took };
	}

	it("goes on to the next cell that works on it, said under the taker's word", async () => {
		const { sent, need, took } = await asked(
			[FIRST, NEXT],
			[tiedTo("5HJZ8Z"), tiedTo("K205V7", { strength: 1 })],
		);
		const next = took === "5HJZ8Z" ? "K205V7" : "5HJZ8Z";

		const word = turnedAway(need, took);

		await until(
			"the word is handed over",
			() => handed(sent, word).length === 1,
		);
		const [, onward] = ownSent();
		expect(onward).toMatchObject({
			to: [`@${next}`],
			intent: "question",
			text: need.text,
			omni: { need: { id: idOf(need), passed: [took] } },
		});
		expect(handed(sent, word)[0]?.message.content).toContain(
			`(The mesh, not its sender: ${took} said need ${idOf(need)} is no work of its own. So it was sent on as [${onward ? shortId(onward) : ""}]. The need, about carry, went to ${next}`,
		);
		expect(keptNeeds().at(-1)).toMatchObject({
			need: idOf(need),
			fit: next,
			notMine: [took],
		});
	});

	it("goes on saying what it bore: a line the person typed is one still", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		peer("session-k", ["K205V7"], []);
		const env = await node(
			[asker, FIRST, NEXT],
			[tiedTo("5HJZ8Z"), tiedTo("K205V7", { strength: 1 })],
		);
		const { emit, sent } = await startSession(env);
		await findNeedRoad({ emit })?.({
			about: "carry",
			text: "Does a carry keep its tree?",
		});
		const need = needSent();
		const took = need.to[0]?.slice(1) ?? "";

		const word = turnedAway(need, took);

		await until(
			"the word is handed over",
			() => handed(sent, word).length === 1,
		);
		const [, onward] = ownSent();
		expect(need.bears).toBe("typed-line");
		expect(onward).toMatchObject({ text: need.text, bears: "typed-line" });
	});

	it("goes straight to the cell its taker names, where that cell is there", async () => {
		peer("session-j", ["J7XHQN"], []);
		const { sent, need, took } = await asked([FIRST], [tiedTo("5HJZ8Z")]);

		const word = turnedAway(need, took, "J7XHQN");

		await until(
			"the word is handed over",
			() => handed(sent, word).length === 1,
		);
		expect(ownSent().at(-1)).toMatchObject({
			to: ["@J7XHQN"],
			text: need.text,
			omni: { need: { id: idOf(need), by: [], passed: [took] } },
		});
		expect(handed(sent, word)[0]?.message.content).toContain(
			"named J7XHQN as holding it, so it was sent on to J7XHQN as [",
		);
		expect(keptNeeds().at(-1)).toMatchObject({
			fit: "J7XHQN",
			notMine: [took],
			named: true,
		});
	});

	it("is said as sent to no cell where none is left and this session may start none", async () => {
		const { sent, need, took } = await asked([FIRST], [tiedTo("5HJZ8Z")]);

		const word = turnedAway(need, took);

		await until(
			"the word is handed over",
			() => handed(sent, word).length === 1,
		);
		expect(handed(sent, word)[0]?.message.content).toContain(
			`It was sent on to no cell. Not sent: ${took} said it is no work of its own, and no other cell works on a word of it. It is counted as lost and passed to nobody in its place.`,
		);
		expect(ownSent()).toHaveLength(1);
	});

	it("is left to its asker while a stop of the person's stands", async () => {
		const { sent, need, took } = await asked(
			[FIRST, NEXT],
			[tiedTo("5HJZ8Z"), tiedTo("K205V7", { strength: 1 })],
		);
		writeFileSync(
			join(fixture.root, "stops", "s1.json"),
			JSON.stringify({ id: "s1", shadow: false }),
		);

		const word = turnedAway(need, took);

		await expectLeftToItsAsker(sent, word);
	});

	it("is left as it is where the word comes from a cell it never went to", async () => {
		peer("session-j", ["J7XHQN"], []);
		const { sent, need } = await asked(
			[FIRST, NEXT],
			[tiedTo("5HJZ8Z"), tiedTo("K205V7", { strength: 1 })],
		);

		const word = turnedAway(need, "J7XHQN");

		await expectLeftToItsAsker(sent, word);
	});
});

describe("a need every cell that works on it turned away, on a worker machine", () => {
	it("starts a cell of its own through the session's node", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		const standIn = standInNode();
		const { sent, tools } = await atADoor([asker, FIRST], [tiedTo("5HJZ8Z")], {
			PATH: standIn.path,
		});
		await askingNeed(tools, "Does a carry keep its tree?", "carry");
		// A worker's session writes no message itself: its node does, which
		// this stand-in for one is not, so the need is filed here as that
		// node would have, under the id its kept line says.
		const id = String(keptNeeds()[0]?.need);
		const need = fromElsewhere({
			from: "7M6JKG",
			to: ["@5HJZ8Z"],
			intent: "question",
			text: "Does a carry keep its tree?",
			omni: needPutOmni({ id, about: ["carry"], by: ["carry"], passed: [] }),
		});

		const word = turnedAway(need, "5HJZ8Z");

		await until(
			"the word is handed over",
			() => handed(sent, word).length === 1,
		);
		expect(handed(sent, word)[0]?.message.content).toContain(
			"5HJZ8Z said it is no work of its own, and no other cell works on a word of it. So a cell was started for it, with nobody's word: a lane of its own on skiff, held there as 221afaaf.",
		);
		expect(readFileSync(standIn.asked, "utf8")).toContain(
			`A need no live cell holds started this session (need ${id}`,
		);
	});
});
