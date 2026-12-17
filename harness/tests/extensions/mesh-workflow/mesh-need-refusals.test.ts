/**
 * Whom a lost need's refusal says to ask: the owner, found in the
 * census, wherever this peer sits. Never a cell above it: not the
 * orchestrator a mark names, the head of its quest or the cell above
 * it talks with most (Joel, 16 December: "i am finding too much that
 * we are still following a hub and spoke").
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { Local } from "../../../extensions/mesh-workflow/tools/local.ts";
import {
	FIND_WHO_OWNS_IT,
	needRead,
} from "../../../extensions/mesh-workflow/tools/need.ts";
import type { NeedRecord } from "../../../lib/mesh/need-route.ts";
import { createPresences, type Presence } from "../../../lib/mesh/presence.ts";
import { fixture, onQuest, peer, startSession } from "./support/mesh.ts";
import { asker, expectNoBarAbove, sending } from "./support/need.ts";
import { closeNodes, node } from "./support/node.ts";

afterEach(closeNodes);

/**
 * The fixture's quest, 7M6JKG, under 5GV2AH, with `orchestrator: true` on
 * whichever of the two heads an orchestration.
 */
function questHeadedBy(head: "5GV2AH" | "7M6JKG"): void {
	for (const [id, parent] of [
		["QEST-20261021-7M6JKG", "QEST-20261021-5GV2AH"],
		["QEST-20261021-5GV2AH", "null"],
	] as const) {
		const heads = id.endsWith(head) ? "orchestrator: true\n" : "";
		mkdirSync(join(fixture.paths.quests, id), { recursive: true });
		writeFileSync(
			join(fixture.paths.quests, id, "README.md"),
			`---\nid: ${id}\nkind: quest\nparent: ${parent}\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-10-21\nupdated: 2026-10-21\n${heads}---\n# ${id}\n`,
		);
	}
}

/** A lost need from the fixture's session, and what its refusal said. */
async function lostNeed(): Promise<string> {
	peer("session-c", ["5HJZ8Z"], []);
	const env = await node(
		[asker, { key: "cell:5HJZ8Z", title: "Carry a Session" }],
		[{ key: "tie:7M6JKG~5HJZ8Z", strength: 3, heard: Date.now() }],
	);
	const { tools } = await startSession(env);
	return sending(tools, {
		to: "need",
		intent: "question",
		text: "Who keeps the launcher's fonts?",
		about: "fonts",
	});
}

/** That a refusal sends its asker to the census, and to nobody above. */
function expectSentToTheOwner(said: string): void {
	expect(said).toContain(FIND_WHO_OWNS_IT);
	expect(said).not.toMatch(/orchestrator/);
	expect(said).not.toMatch(/the cell above|the head of this peer's quest/);
	expect(said).not.toMatch(/ask (5GV2AH|7M6JKG)\b/);
	expectNoBarAbove(said);
}

describe("a lost need's refusal", () => {
	// Each refusal is checked against these words once, so the cases below
	// stay true to a rewording and can't pass on an empty sentence.
	it("says to find the owner in the census and ask it by address", () => {
		expect(FIND_WHO_OWNS_IT).toMatch(/find the owner in mesh_groups/);
		expect(FIND_WHO_OWNS_IT).toMatch(/ask it by address/);
		expect(FIND_WHO_OWNS_IT).not.toMatch(/above|orchestrator|hub/);
	});

	it("names no orchestrator when a mark names one above", async () => {
		questHeadedBy("5GV2AH");

		const said = await lostNeed();

		expect(said).toContain("Not sent: no word of its about");
		expectSentToTheOwner(said);
	});

	it("says the same to a peer whose own hypha still carries a mark", async () => {
		questHeadedBy("7M6JKG");

		const said = await lostNeed();

		expect(said).toContain("Not sent: no word of its about");
		expectSentToTheOwner(said);
		// It signs with its hypha's address, and says it heads nothing.
		const self = createPresences(join(fixture.paths.mesh, "presence"))
			.all()
			.find((one) => one.addresses.includes("7M6JKG"));
		expect(self).toBeDefined();
		expect(Object.keys(self ?? {})).not.toContain("orchestrates");
	});

	// Another live session signs with the quest's address and so plays its
	// head, leaving this one on the quest with no role. It was told to ask
	// that head; it owns nothing more of the need than any other cell.
	it("names no head of its quest for a peer on it that doesn't play the head", async () => {
		questHeadedBy("7M6JKG");
		peer("session-a", ["7M6JKG"], ["#quest/7m6jkg"]);

		const said = await lostNeed();

		expect(said).toContain("Not sent: no word of its about");
		expectSentToTheOwner(said);
	});

	// Under no mark, 5GV2AH's cell above is the one this peer talks with
	// most, which until 16 December made it its hub from use: found at
	// the session's start, every five minutes after and for every lost
	// need, each a listing asked of the node. Being talked to is no
	// reason to ask it more, so no session finds one.
	it("names no cell above this peer that it talks with most, and asks the node for none", async () => {
		let asks = 0;
		const { tools } = await underHub(() => {
			asks += 1;
			return Promise.resolve();
		});
		// Time for a find at the session's start, were there one.
		await new Promise((done) => setTimeout(done, 200));
		expect(asks, "the session's start asks the node for no ties").toBe(0);

		const said = await fontsNeed(tools);

		expect(said).toContain("Not sent: no word of its about");
		expectSentToTheOwner(said);
		// The need's own ask alone: no find for a cell above follows it.
		expect(asks, "the need's own ask, and no other").toBe(1);
	}, 15_000);

	it("says the same when no node answers the need", async () => {
		let answering = true;
		const started = await underHub(() =>
			answering ? Promise.resolve() : new Promise(() => {}),
		);
		answering = false;

		const said = await fontsNeed(started.tools);

		expect(said).toContain("Not sent: no node answered");
		// A node slow for a moment answers the next ask, so that comes first.
		expect(said).toContain(
			"Ask again in a moment; if none answers then, name the peers it is for by address.",
		);
		expectSentToTheOwner(said);
	}, 15_000);
});

/**
 * The fixture's session on 7M6JKG under 5GV2AH, with no mark, and
 * 5GV2AH's cell live on its own quest and tied to it, the cell above
 * it talks with most; the node holds each ask for ties on `held`.
 */
async function underHub(held: () => Promise<unknown>) {
	onQuest();
	createPresences(join(fixture.paths.mesh, "presence")).publish({
		session: "session-q",
		addresses: ["5GV2AH"],
		groups: ["#quest/5gv2ah"],
		joined: [],
		quest: "QEST-20261021-5GV2AH",
		worksOn: "",
		owns: [],
		busy: false,
		at: new Date().toISOString(),
	});
	const env = await node(
		[asker, { key: "cell:5GV2AH" }],
		[
			{
				key: "tie:7M6JKG~5GV2AH",
				strength: 2,
				heard: Date.now(),
				hour: [1, 1],
				today: [2, 2],
			},
		],
		held,
	);
	return startSession(env);
}

/** A need about the launcher's fonts, which no cell works on. */
function fontsNeed(
	tools: Awaited<ReturnType<typeof startSession>>["tools"],
): Promise<string> {
	return sending(tools, {
		to: "need",
		intent: "question",
		text: "Who keeps the launcher's fonts?",
		about: "fonts",
	});
}

/** A need the node answered as lost, no word of it held by any cell. */
const LOST_ON_WORDS: NeedRecord = {
	need: "8XK2PQ-lost",
	asker: "8XK2PQ",
	words: [],
	path: [],
	fit: null,
	at: 0,
	cells: 1,
};

/**
 * What needRead reads of a peer holding these roles, the presences as
 * `all` lists them, and the node answering the need with `found`. Only
 * the fields a lost need's refusal reads; the rest of a Local is never
 * touched, so a refusal that looked for a cell above would throw.
 */
function holding(
	roles: {
		orchestratedBy?: string;
		orchestrates?: string;
		questHeads?: string;
	},
	all: () => Presence[],
	found: NeedRecord | undefined,
): Local {
	const peer = { session: "session-s", addresses: ["8XK2PQ"], ...roles };
	return {
		peer,
		presences: { all },
		need: vi.fn().mockResolvedValue(found),
	} as unknown as Local;
}

/** The presence of the peer `holding` makes, on no quest. */
const ON_NO_QUEST: Presence = {
	session: "session-s",
	addresses: ["8XK2PQ"],
	groups: [],
	joined: [],
	worksOn: "",
	owns: [],
	busy: false,
	at: new Date().toISOString(),
};

/** What a need about the launcher's fonts was refused with, from `at`. */
async function refusedAt(at: Local): Promise<string> {
	const read = await needRead(at, {
		to: "need",
		intent: "question",
		text: "Who keeps the launcher's fonts?",
		about: "fonts",
	});
	return "refused" in read ? (read.refused.content[0]?.text ?? "") : "";
}

describe("a lost need's refusal, by where this peer sits", () => {
	it.each([
		["under a mark", { orchestratedBy: "5GV2AH" }],
		["heading an orchestration", { orchestrates: "8XK2PQ" }],
		["on a quest another session heads", { questHeads: "7M6JKG" }],
		["with nothing above it", {}],
	] as const)(
		"says the same %s, whether or not the node answered",
		async (_where, roles) => {
			for (const found of [LOST_ON_WORDS, undefined]) {
				const said = await refusedAt(
					holding(roles, () => [ON_NO_QUEST], found),
				);

				expectSentToTheOwner(said);
				// The hub this peer keeps is never read for whom to ask.
				expect(said).not.toContain("5GV2AH");
			}
		},
	);
});
