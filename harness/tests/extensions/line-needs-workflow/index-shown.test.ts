/**
 * The workflow wired into pi on a machine a person sits at, whose
 * config lists the realms that carry: a line is judged, kept and
 * carried only where its session is shown to be of its realm, by a
 * starter's word in its own presence or by a hypha that names the
 * realm and says a starter chose it, and a session that only took
 * the realm its machine starts in has its line counted once and
 * nothing more, whatever realm its hypha's README names.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	keepsMarks,
	type MarkingNode,
	markingNode,
} from "../../lib/mesh/support/marking-node.ts";
import { presence } from "../../support/worker-node.ts";
import {
	answers,
	asked,
	BEYOND,
	config,
	laid,
	QUEST,
	refHere,
	SESSION,
	SESSIONS,
	session,
	WORDS,
} from "./wired.ts";

const { lineSha } = await import("../../../lib/mesh/line-need.ts");
const { readLines } = await import(
	"../../../lib/internal/quest/documents/person-lines.ts"
);
const { createPresences } = await import("../../../lib/mesh/presence.ts");

const WITHIN = '{"beyond": false, "about": ""}';
/** Why a session that only took its machine's realm has nothing carried. */
const ONLY_TOOK =
	"no starter chose the realm tern for this session, which only took the realm its machine starts in";
/** Why the hypha of such a session doesn't show it either. */
const NOR_ITS_HYPHA = `${ONLY_TOOK}, and its hypha's README doesn't say a starter chose that realm for it`;

/** The lines the session's hypha holds. */
const held = () => readLines(laid("quests", QUEST)).lines;

/** Lay the session's own presence, saying `more` beside what every one says. */
async function present(more: object): Promise<void> {
	const presences = createPresences(
		laid("state", "pi", "agentic-harness.pi", "mesh-workflow", "presence"),
	);
	presences.publish({ ...presence(SESSION), ...more });
	await presences.settle();
}

/** Write the hypha's README, its front matter saying `fields` after its id. */
function hypha(fields: string): void {
	writeFileSync(
		laid("quests", QUEST, "README.md"),
		`---\nid: ${QUEST}\n${fields}kind: quest\nstatus: active\npriority: active\n---\n\n# Mend the Skiff's Rudder\n\n## 📋 Summary\n\nThe rudder sticks.\n`,
	);
}

/** Have the session extend no hypha. */
function onNoHypha(): void {
	writeFileSync(join(SESSIONS(), `${SESSION}.json`), "{}");
}

describe("a line typed on a person's machine whose config lists the session's realm", () => {
	let node: MarkingNode | undefined;
	beforeEach(() => {
		// No worker socket: a machine a person sits at, its node at its own.
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
		vi.stubEnv("AGENTS_RUNTIME_DIR", laid("run"));
		mkdirSync(laid("run", "mycelium"), { recursive: true });
		config({ sections: { "line-needs": { realms: ["tern"] } } });
	});
	afterEach(async () => {
		await node?.close();
		node = undefined;
	});

	describe("to a session that only took the realm its machine starts in", () => {
		it("is read by no model, kept in no hypha, sent nowhere, and counted once with why", async () => {
			answers["deep-1"] = BEYOND;
			const { pi, put, counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(asked, "a model read it").toEqual([]);
			expect(put, "a need went").toEqual([]);
			expect(held(), "its hypha kept it").toEqual([]);
			expect(pi.recorded.entries, "its log kept it").toEqual([]);
			expect(pi.recorded.sentWith, "the session was told").toEqual([]);
			expect(counted).toEqual([
				{
					at: expect.any(String),
					mechanism: "line-judge",
					fired: 0,
					session: SESSION,
					ref: await refHere(WORDS),
					why: NOR_ITS_HYPHA,
				},
			]);
		});

		it("is counted so on no hypha too", async () => {
			onNoHypha();
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(asked).toEqual([]);
			expect(counted).toMatchObject([
				{ mechanism: "line-judge", fired: 0, why: ONLY_TOOK },
			]);
		});

		// A hypha is stamped at its making with its maker's realm, a
		// session that only took that realm among them: its README's
		// word is no sign of whose a session is.
		it.each([
			["its own realm", "realm: tern\n"],
			["another realm", "realm: skiff\n"],
		])(
			"is counted so though its hypha's README names %s",
			async (_what, fields) => {
				hypha(fields);
				answers["deep-1"] = WITHIN;
				const { counted, reads, ends } = session();

				await reads(WORDS);
				await ends();

				expect(asked, "a model read it").toEqual([]);
				expect(held(), "its hypha kept it").toEqual([]);
				expect(counted).toMatchObject([
					{ mechanism: "line-judge", fired: 0, why: NOR_ITS_HYPHA },
				]);
			},
		);

		it("is judged, and kept whole, on a hypha whose README names its realm and says a starter chose it", async () => {
			hypha("realm: tern\nrealm-chosen-by: launcher\n");
			answers["deep-1"] = WITHIN;
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
			expect(held()).toMatchObject([{ words: WORDS, came: "within" }]);
		});

		it("is counted without a word of it, or its plain sum", async () => {
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			const said = JSON.stringify(counted);
			expect(said).not.toContain(lineSha(WORDS));
			for (const word of WORDS.split(" ").filter((one) => one.length > 4)) {
				expect(said, word).not.toContain(word);
			}
		});

		// Its sum goes to this machine's own node and nowhere else, as
		// every line's does whether or not it is carried.
		it("is still said typed to the machine's node and asked of, where the terminal gave it", async () => {
			node = await markingNode(
				laid("run", "mycelium", "tern.sock"),
				keepsMarks("tern-1"),
			);
			const { marks, counted, given, ends } = session();

			await given(WORDS);
			await ends();

			const sha = lineSha(WORDS);
			expect(node.heard).toMatchObject([
				[{ Typed: { session: SESSION, sha } }],
				[{ WasTyped: { sha, session: SESSION } }],
			]);
			expect(marks).toMatchObject([{ mechanism: "line-mark", fired: 1 }]);
			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 0 }]);
			expect(asked).toEqual([]);
		});
	});

	describe("to a session whose own presence says a starter chose its realm", () => {
		it("is judged, and kept whole in its hypha where it is the session's own", async () => {
			await present({ realmChosenBy: "launcher" });
			answers["deep-1"] = WITHIN;
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(asked).not.toEqual([]);
			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
			expect(held()).toMatchObject([{ words: WORDS, came: "within" }]);
		});

		it("is carried as a need where it asks beyond", async () => {
			await present({ realmChosenBy: "inoculate" });
			answers["deep-1"] = BEYOND;
			const { put, counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(put).toHaveLength(1);
			expect(counted.map(({ mechanism, fired }) => [mechanism, fired])).toEqual(
				[
					["line-judge", 1],
					["line-need", 1],
				],
			);
		});

		it("is judged on no hypha", async () => {
			onNoHypha();
			await present({ realmChosenBy: "launcher" });
			answers["deep-1"] = WITHIN;
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
		});

		it("is counted once and nothing more where its hypha names another realm", async () => {
			await present({ realmChosenBy: "launcher" });
			hypha("realm: skiff\n");
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(asked).toEqual([]);
			expect(held()).toEqual([]);
			expect(counted).toMatchObject([
				{
					mechanism: "line-judge",
					fired: 0,
					why: "a starter chose the realm tern for this session, but its hypha's README names another realm",
				},
			]);
		});

		it("is counted once and nothing more where the presence is its node's of the session on another machine", async () => {
			await present({ realmChosenBy: "launcher", machine: "osprey" });
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(asked).toEqual([]);
			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 0 }]);
		});

		it("is judged on a hypha whose README names its realm", async () => {
			await present({ realmChosenBy: "launcher" });
			hypha("realm: tern\n");
			answers["deep-1"] = WITHIN;
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await ends();

			expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
			expect(held()).toMatchObject([{ words: WORDS, came: "within" }]);
		});

		it("is read so at each line, so a presence that comes to say the word holds from the next", async () => {
			answers["deep-1"] = WITHIN;
			const { counted, reads, ends } = session();

			await reads(WORDS);
			await vi.waitFor(() => expect(counted).toHaveLength(1));
			await present({ realmChosenBy: "launcher" });
			await reads("and it has to start the cell itself");
			await ends();

			expect(counted.map(({ fired }) => fired)).toEqual([0, 1]);
			expect(held()).toMatchObject([
				{ words: "and it has to start the cell itself" },
			]);
		});
	});
});

describe("a line typed on a room whose config lists the session's realm", () => {
	it("is judged as before, whatever shows its session", async () => {
		config({ sections: { "line-needs": { realms: ["tern"] } } });
		answers["deep-1"] = WITHIN;
		const { counted, reads, ends } = session();

		await reads(WORDS);
		await ends();

		expect(counted).toMatchObject([{ mechanism: "line-judge", fired: 1 }]);
		expect(held()).toMatchObject([{ words: WORDS }]);
	});
});
