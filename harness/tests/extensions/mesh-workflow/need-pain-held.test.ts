/**
 * A need that carries a pain's key starts no cell where a hypha's
 * record already holds that key.
 *
 * A machine's count has a session put a pain to the network under one
 * key, the same on every machine for the same refusal. One such pain
 * was put from three machines in seven hours and started a cell each
 * time, since each machine's need found no listed cell on its words.
 * The cell the first one started says the key in its own summary, so
 * the next asker is told that hypha and starts nothing.
 *
 * Another was put by six sessions in thirteen hours and each need went
 * to the live cell on the hypha that holds its key, which answered six
 * times. So such a need is sent to nobody on its first way either.
 */

import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { cellStarted, heldOf } from "../../../lib/internal/pain/met.ts";
import { JOURNEY_POINTER } from "../../../lib/internal/quest/documents/journey.ts";
import { needPutOmni } from "../../../lib/mesh/need-onward.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { until } from "../../support/until.ts";
import { fixture, fromElsewhere, peer, startSession } from "./support/mesh.ts";
import {
	asker,
	atADoor,
	besideCell,
	expectSentToNobody,
	keptNeedFile,
	sending,
	standInNode,
	tiedTo,
	turnedAway,
} from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

const KEY = "pain-27b24bacb4";
const GATE = "QEST-20261217-KESTRL";

/** A hypha's record whose summary is `summary` and journey `journey`. */
function hypha(id: string, summary: string, journey = ""): void {
	const file = join(fixture.paths.quests, id, "README.md");
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(
		file,
		[
			`---\nid: ${id}\nstatus: active\n---\n`,
			"# The Gate Refuses a Substitution\n",
			"## 📋 Summary\n",
			`${summary}\n`,
			"## 🌄 Journey\n",
			`${JOURNEY_POINTER}\n`,
			...(journey === "" ? [] : [`- **2026-12-17 06:41 +00:00**: ${journey}`]),
			"",
		].join("\n"),
	);
}

/** A cell on the mesh extending `id`. */
function cellOn(id: string, address: string): void {
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: `session-${address}`,
		addresses: [address],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		quest: id,
		at: new Date().toISOString(),
	});
}

/** A pain put to the network where no listed cell works on its words. */
async function puttingThePain(text = `A pain this machine counted (${KEY}).`) {
	const standIn = standInNode();
	const env = await node([asker], []);
	const { tools } = await startSession({ ...env, PATH: standIn.path });
	const said = await sending(tools, {
		to: "need",
		intent: "question",
		text,
		about: "fonts",
	});
	return { said, started: existsSync(standIn.asked) };
}

/** The mesh's answer `said`, as a machine's count of its pains is given it. */
const answered = (said: string) => ({
	tool: "mesh_send",
	isError: true,
	ran: true,
	stopped: false,
	text: said,
});

describe("a need carrying a pain's key", () => {
	it("starts no cell where a hypha's summary says the key, and names the hypha and the cell on it", async () => {
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);
		cellOn(GATE, "5HJZ8Z");

		const { said, started } = await puttingThePain();

		expect(said).toBe(
			`Not sent: hypha KESTRL «The Gate Refuses a Substitution» (active) holds ${KEY} already, and 5HJZ8Z is on it now. hypha show with ${GATE} reads how it stands; ask 5HJZ8Z by address only for what that lacks.`,
		);
		expect(started, "a cell was asked of the node").toBe(false);
		expectSentToNobody();
		// A machine's count keeps the pain as held by this answer, so the
		// two are held to each other here: reword one, and this fails.
		expect(heldOf(answered(said)), "what the count reads of it").toEqual({
			sign: KEY,
			hypha: "KESTRL",
			cell: "5HJZ8Z",
		});
	});

	it("says how to read the hypha where no cell is on it, and the way on where it found another cause", async () => {
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);

		const { said, started } = await puttingThePain();

		expect(said).toMatch(
			new RegExp(
				`holds ${KEY} already, and no live cell is on it\\. hypha show with ${GATE} reads how it stands; where that is not the cause on this machine, put the need again in words of what happened here, leaving ${KEY} out, and it goes its way\\.$`,
			),
		);
		expect(started, "a cell was asked of the node").toBe(false);
		expect(heldOf(answered(said)), "what the count reads of it").toEqual({
			sign: KEY,
			hypha: "KESTRL",
		});
	});

	it("starts a cell where only a journey says the key, as a count's own does", async () => {
		hypha(GATE, "Each machine counts its own pain.", `Put ${KEY} to need.`);

		const { said, started } = await puttingThePain();

		expect(said).toContain("So a cell was started for it");
		expect(started, "no cell was asked of the node").toBe(true);
		expect(cellStarted(answered(said)), "the count reads it as put").toBe(true);
		expect(
			heldOf(answered(said)),
			"the count reads it as held",
		).toBeUndefined();
	});

	it("starts a cell where no record says the key", async () => {
		hypha(GATE, "A need started this session. Its words: a pain.");

		const { started } = await puttingThePain();

		expect(started, "no cell was asked of the node").toBe(true);
	});

	it("is sent to nobody where a hypha's summary says the key, though a live cell works on its words", async () => {
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);
		cellOn(GATE, "K205V7");
		const tools = await besideCell("Carry a Session");

		const said = await sending(tools, {
			to: "need",
			intent: "finding",
			text: `A carry lost its tree (${KEY}).`,
			about: "carry",
		});

		expect(said).toBe(
			`Not sent: hypha KESTRL «The Gate Refuses a Substitution» (active) holds ${KEY} already, and K205V7 is on it now. hypha show with ${GATE} reads how it stands; ask K205V7 by address only for what that lacks.`,
		);
		expectSentToNobody();
		expect(heldOf(answered(said)), "what the count reads of it").toEqual({
			sign: KEY,
			hypha: "KESTRL",
			cell: "K205V7",
		});
	});

	it("goes to the cell that works on its words where it is an fyi, which wants nothing", async () => {
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);
		const tools = await besideCell("Carry a Session");

		const said = await sending(tools, {
			to: "need",
			intent: "fyi",
			text: `A carry lost its tree (${KEY}).`,
			about: "carry",
		});

		expect(said).not.toContain(`holds ${KEY} already`);
		expect(said).not.toMatch(/^Not sent/);
	});

	it("starts no cell once every cell that works on it turned it away, where a hypha's summary has come to say the key", async () => {
		peer("session-c", ["5HJZ8Z"], []);
		const standIn = standInNode();
		const { sent, tools } = await atADoor(
			[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
			[tiedTo("5HJZ8Z")],
			{ PATH: standIn.path },
		);
		const text = `A carry lost its tree (${KEY}).`;
		await sending(tools, {
			to: "need",
			intent: "question",
			text,
			about: "carry",
		});
		// A worker's session writes no message itself: its node does, which
		// this stand-in for one is not, so the need is filed here as that
		// node would have, under the id its kept line says.
		const id = String(JSON.parse(keptNeedFile().trim()).need);
		// The hypha comes to hold the key only now, as one a need put on
		// another machine started meanwhile does.
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);
		const need = fromElsewhere({
			from: "7M6JKG",
			to: ["@5HJZ8Z"],
			intent: "question",
			text,
			omni: needPutOmni({ id, about: ["carry"], by: ["carry"], passed: [] }),
		});

		const word = turnedAway(need, "5HJZ8Z");

		const handed = () =>
			sent.filter((one) => one.message.content.includes(word));
		await until("the word is handed over", () => handed().length === 1);
		expect(handed()[0]?.message.content).toContain(
			`turned away by 5HJZ8Z, which it reached by carry alone; no other cell shares two words of it. No cell was started for it: hypha KESTRL «The Gate Refuses a Substitution» (active) holds ${KEY} already, and no live cell is on it. hypha show with ${GATE} reads how it stands; where that is not the cause on this machine, put the need again in words of what happened here, leaving ${KEY} out, and it goes its way.`,
		);
		expect(existsSync(standIn.asked), "a cell was asked of the node").toBe(
			false,
		);
	});

	it("starts a cell for a need that carries no key, whatever the records hold", async () => {
		hypha(GATE, `A need started this session. Its words: a pain (${KEY}).`);

		const { started } = await puttingThePain("Who keeps the fonts?");

		expect(started, "no cell was asked of the node").toBe(true);
	});
});
