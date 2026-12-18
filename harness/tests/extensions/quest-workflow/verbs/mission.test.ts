/**
 * Stating what a quest's cell is for and what ends it, and reading it.
 */

import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, journeyOf, refused, succeeded } from "../_helpers.ts";

let tmpRoot: string;
const envGuard = createEnvGuard();

const PURPOSE = "Keep the harness's gates green and land what passes them";
const UNTIL = "the gate runs with nobody watching it";
const ANEW =
	"It changes only on a new word from who asked for its cell: to state it anew, give `note`, `until` or `role` again, what is not given being kept, and as its cell give `reason` that word as it was said; a name that word holds (an id, a cell's address, a path, code) is kept in `reason` alone: `note` and `until` say what the thing is, or are refused.";

/**
 * The most characters a refusal written new may run to, by the
 * mycelium lead's ruling of 16 December 2026: a session in the
 * middle of its work skims a longer one.
 */
const HELD_MOST = 240;

/** What the session's log holds, as its context hands it over. */
let log: unknown[];

/** A line a person writes in the session's window, a second from now. */
function typed(text: string) {
	log.push({
		type: "message",
		timestamp: new Date(Date.now() + 1000).toISOString(),
		message: { role: "user", content: [{ type: "text", text }] },
	});
}

/**
 * A message of the peer KESTREL's as the session's log keeps its
 * delivery, `afterMs` from now: the text the session was shown, and
 * the message itself beside it.
 */
function peerSaid(text: string, afterMs: number) {
	log.push({
		type: "custom_message",
		customType: "mesh",
		timestamp: new Date(Date.now() + afterMs).toISOString(),
		content: `Mesh message [ab12cd34] (fyi) from KESTREL to @OSPREY:\n\n${text}`,
		details: { messages: [{ from: "KESTREL", text }] },
	});
}

function fakeCtx(session?: string) {
	return {
		cwd: tmpRoot,
		sessionManager: {
			getSessionId: () => session,
			isPersisted: () => false,
			getEntries: () => log,
		},
	} as unknown as Parameters<typeof handle>[2];
}

beforeEach(() => {
	envGuard.enter();
	log = [];
	tmpRoot = mkdtempSync(join(tmpdir(), "mission-"));
});
afterEach(() => {
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

/**
 * A session with a quest loaded, and what that quest's README states.
 * Given `session`, it is that session and the quest's record names it.
 */
async function loadedQuest(session?: string) {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(session), params);
	succeeded(await run({ action: "create", title: "Gate Quest" }));
	const id = state.questId ?? "";
	const readme = join(state.questDir ?? "", "README.md");
	const stated = () =>
		parseQuestFrontMatter(readFileSync(readme, "utf8"))?.frontMatter._extra ??
		{};
	const journey = () => journeyOf(join(readme, ".."));
	if (session !== undefined) {
		succeeded(await run({ action: "session-attach" }));
	}
	return { state, run, id, readme, stated, journey };
}

describe("a quest made by the session that becomes its cell", () => {
	const FIRST =
		"It states no mission yet. State it now, before other work: `hypha mission` with `note` what this cell is for, in one sentence of at most 240 bytes and in the words of who asked for it where they said it so, and `until` what ends it, in a few words, or `role` keeper, owner or lead for a cell that stands with no end; say what a thing is, never its id, a cell's address, a path or code: a statement that holds one is refused.";

	it("answers with how to state its mission first", async () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });

		const made = succeeded(
			await handle(state, fakePi(), fakeCtx(), {
				action: "create",
				title: "Gate Quest",
			}),
		);

		expect(made.message).toMatch(/^Germinated anastomosis /u);
		expect(made.message.endsWith(`. ${FIRST}`), made.message).toBe(true);
	});

	it("says nothing of a mission where the session stays on its own quest", async () => {
		const { run } = await loadedQuest();

		const made = succeeded(
			await run({ action: "create", title: "A Follow-Up" }),
		);

		expect(made.message).not.toContain("states no mission");
	});
});

describe("stating a quest's mission", () => {
	it("writes what its cell is for and what ends it, as the cell, and journals it", async () => {
		const { run, id, stated, journey } = await loadedQuest();

		const result = succeeded(
			await run({ action: "mission", note: PURPOSE, until: UNTIL }),
		);

		expect(stated()).toMatchObject({
			purpose: PURPOSE,
			"done-when": UNTIL,
			"mission-by": "cell",
			"mission-changes": 0,
		});
		expect(Date.parse(String(stated()["mission-at"]))).not.toBeNaN();
		expect(result.message).toBe(
			`${id} states its mission, by its cell: "${PURPOSE}"; done when "${UNTIL}".`,
		);
		expect(journey()).toContain(
			`Mission stated by its cell: "${PURPOSE}"; done when "${UNTIL}".`,
		);
	});

	it("is its starter's where the quest is not the one loaded here", async () => {
		const { run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "unload" }));
		succeeded(await run({ action: "create", title: "Another Quest" }));

		const result = succeeded(
			await run({ action: "mission", id, note: PURPOSE, role: "keeper" }),
		);

		expect(stated()).toMatchObject({
			purpose: PURPOSE,
			standing: "keeper",
			"mission-by": "starter",
		});
		expect(stated()).not.toHaveProperty("done-when");
		expect(result.message).toBe(
			`${id} states its mission, by its starter: "${PURPOSE}"; standing, as its keeper.`,
		);
	});

	it("says so and writes nothing where the same is stated again", async () => {
		const { run, id, stated, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const before = stated();

		const again = succeeded(
			await run({ action: "mission", note: `  ${PURPOSE}\n`, until: UNTIL }),
		);

		expect(again.message).toBe(
			`${id} already states that mission; nothing is written.`,
		);
		expect(stated()).toEqual(before);
		expect(journey().split("Mission stated")).toHaveLength(2);
	});

	it("counts one stated anew, and says what it read before", async () => {
		const { run, id, stated, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		typed("you own the gates from now, there is no end to that");

		const anew = succeeded(
			await run({
				action: "mission",
				note: PURPOSE,
				role: "owner",
				reason: "you own the gates from now",
			}),
		);

		expect(stated()).toMatchObject({
			standing: "owner",
			"mission-changes": 1,
		});
		expect(stated()).not.toHaveProperty("done-when");
		const SAID = `change 1: "${PURPOSE}"; standing, as its owner. It read: "${PURPOSE}"; done when "${UNTIL}". On the word of the person: "you own the gates from now".`;
		expect(anew.message).toBe(
			`${id} states its mission anew, by its cell, ${SAID}`,
		);
		expect(journey()).toContain(`Mission stated anew by its cell, ${SAID}`);
	});

	it("holds a cell's own mission where no new word changed it, and says where the work goes", async () => {
		const { run, id, stated, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const before = stated();

		const held = refused(
			await run({ action: "mission", note: "Rebuild the net instead" }),
		);

		expect(held.guidance).toBe(
			`⊘ ${id}'s mission, stated at ${String(before["mission-at"])}, changes only on a new word from who asked for this cell. Give \`reason\` that word as it was said, or put work past it to the network as a need (mesh_send to: need).`,
		);
		expect(held.guidance.length).toBeLessThanOrEqual(HELD_MOST);
		expect(stated()).toEqual(before);
		expect(journey().split("Mission stated")).toHaveLength(2);
	});

	it("says whose word it was where a peer said it since, and that its log holds none where it was said before", async () => {
		const LEAD = "you lead the net from here on";
		const { run, stated } = await loadedQuest();
		peerSaid(`${LEAD}, and the gates with it`, -60_000);
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		const before = succeeded(
			await run({ action: "mission", role: "lead", reason: LEAD }),
		);
		peerSaid(`as I said: ${LEAD}.`, 1000);
		const after = succeeded(
			await run({
				action: "mission",
				note: "Lead the net and its gates",
				reason: LEAD,
			}),
		);

		expect(
			before.message.endsWith(
				` On a word this session's log does not hold: "${LEAD}".`,
			),
			before.message,
		).toBe(true);
		expect(
			after.message.endsWith(` On the word of KESTREL: "${LEAD}".`),
			after.message,
		).toBe(true);
		expect(stated()).toMatchObject({
			purpose: "Lead the net and its gates",
			standing: "lead",
			"mission-changes": 2,
		});
	});

	it("writes the change where the word it quotes came in nowhere since, and says so beside it", async () => {
		const { run, stated, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		typed("how are the gates today?");

		succeeded(
			await run({
				action: "mission",
				note: "Rebuild the net instead",
				reason: "the work has moved past the gates",
			}),
		);

		expect(journey()).toContain(
			' On a word this session\'s log does not hold: "the work has moved past the gates".',
		);
		expect(stated()).toMatchObject({ "mission-changes": 1 });
	});

	it("finds no word in the harness's own sentence about a peer's message, nor in one or two words", async () => {
		const { run, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		peerSaid("the gates are green", 1000);

		succeeded(
			await run({
				action: "mission",
				role: "owner",
				reason: "from KESTREL to @OSPREY",
			}),
		);
		succeeded(
			await run({ action: "mission", role: "lead", reason: "the gates" }),
		);

		expect(journey()).toContain(
			'On a word this session\'s log does not hold: "from KESTREL to @OSPREY".',
		);
		expect(journey()).toContain(
			'On a word this session\'s log does not hold: "the gates".',
		);
	});

	it("keeps a word past the most a node reads cut short, and still finds who said it", async () => {
		const LONG = `own the gates from now ${"and the net ".repeat(30)}`.trim();
		const { run, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		typed(LONG);

		succeeded(await run({ action: "mission", role: "owner", reason: LONG }));

		const kept =
			/On the word of the person: "(own the gates from now[^"]*)"\./u.exec(
				journey(),
			);
		expect(kept?.[1]?.length ?? 0, journey()).toBeGreaterThan(100);
		expect(Buffer.byteLength(kept?.[1] ?? "")).toBeLessThanOrEqual(HELD_MOST);
	});

	it("holds a cell that put its quest down for the call, since its record names the session", async () => {
		const { run, id, stated } = await loadedQuest("session-osprey");
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const before = stated();
		succeeded(await run({ action: "unload" }));

		const held = refused(
			await run({ action: "mission", id, note: "Rebuild the net instead" }),
		);

		expect(held.guidance).toContain("changes only on a new word");
		expect(stated()).toEqual(before);
	});

	it("lets a cell say once, with no word, one that held a coined name in words that read cold", async () => {
		const COINED = "Land PLAN-20261216-ABC123 for the gates";
		const ENDS = "merged, and K3STR1 told";
		const { run, id, readme, stated, journey } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		const plain = readFileSync(readme, "utf8");
		writeFileSync(readme, plain.replace(PURPOSE, COINED).replace(UNTIL, ENDS));
		const since = stated()["mission-at"];
		const say = (note: string) => run({ action: "mission", note });

		const coinedStill = refused(await run({ action: "mission", until: UNTIL }));
		const endStill = refused(await say(PURPOSE));
		const cold = succeeded(
			await run({ action: "mission", note: PURPOSE, until: UNTIL }),
		);
		const again = refused(await say("Rebuild the net instead"));

		// Each half that still holds a coined name is said, with what says it again.
		const WAY = "a new word from who asked for this cell.";
		expect([coinedStill.guidance, endStill.guidance]).toEqual([
			`⊘ ${id}'s mission as given still holds a document's id in its purpose. Say it plainly with \`note\` and no \`reason\`, or give \`reason\` ${WAY}`,
			`⊘ ${id}'s mission as given still holds a cell's address in what ends it. Say it plainly with \`until\` and no \`reason\`, or give \`reason\` ${WAY}`,
		]);
		expect(coinedStill.guidance.length).toBeLessThanOrEqual(HELD_MOST);
		const SAID = `change 1: "${PURPOSE}"; done when "${UNTIL}". It read: "${COINED}"; done when "${ENDS}". Into words that read cold, on no word.`;
		expect(cold.message).toBe(
			`${id} states its mission anew, by its cell, ${SAID}`,
		);
		expect(journey()).toContain(`Mission stated anew by its cell, ${SAID}`);
		expect(again.guidance).toContain("changes only on a new word");
		expect(stated()).toMatchObject({
			purpose: PURPOSE,
			"mission-changes": 1,
			// What the cell is for is as it was, so what it landed since counts on.
			"mission-at": since,
		});
	});

	it("lets a cell take as its own a mission stated by a session that was never on the quest", async () => {
		const { state, run, id, stated } = await loadedQuest("session-osprey");
		const starter = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		succeeded(
			await handle(starter, fakePi(), fakeCtx("session-kestrel"), {
				action: "mission",
				id,
				note: PURPOSE,
				until: UNTIL,
			}),
		);
		expect(stated()).toMatchObject({ "mission-by": "starter" });

		succeeded(await run({ action: "mission", until: "the net is green" }));

		expect(state.questId).toBe(id);
		expect(stated()).toMatchObject({
			"done-when": "the net is green",
			"mission-by": "cell",
			"mission-changes": 1,
		});
	});

	it("keeps the half not said again where a mission stands", async () => {
		const { run, stated } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		typed("done once the net is green; just land what passes");
		succeeded(
			await run({
				action: "mission",
				until: "the net is green",
				reason: "done once the net is green",
			}),
		);
		typed("just land what passes, nothing more");
		succeeded(
			await run({
				action: "mission",
				note: "Land what passes",
				reason: "just land what passes, nothing more",
			}),
		);

		expect(stated()).toMatchObject({
			purpose: "Land what passes",
			"done-when": "the net is green",
			"mission-changes": 2,
		});
	});

	it("says a credential as its kind in what it keeps", async () => {
		const { run, readme, stated, journey } = await loadedQuest();
		const token = ["ghp", "A".repeat(36)].join("_");

		const result = succeeded(
			await run({
				action: "mission",
				note: `Post with ${token} each night`,
				until: UNTIL,
			}),
		);

		expect(readFileSync(readme, "utf8")).not.toContain(token);
		expect(result.message).not.toContain(token);
		expect(journey()).not.toContain(token);
		expect(stated().purpose).toBe(
			"Post with [secret scrubbed: GitHub token] each night",
		);
	});

	it("names whoever states it anew, not whoever stated it first", async () => {
		const { run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		succeeded(await run({ action: "unload" }));
		succeeded(await run({ action: "create", title: "Another Quest" }));

		const anew = succeeded(
			await run({ action: "mission", id, until: "the net is green" }),
		);

		expect(stated()).toMatchObject({
			"mission-by": "starter",
			"mission-changes": 1,
		});
		expect(anew.message).toContain("anew, by its starter, change 1");
	});

	it("is its cell's while the session's quest waits on a slow disk to load", async () => {
		const { state, run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "unload" }));
		state.pendingQuest = { questId: id };

		succeeded(
			await run({ action: "mission", id, note: PURPOSE, until: UNTIL }),
		);

		expect(stated()).toMatchObject({ "mission-by": "cell" });
	});

	it("states the quest's, not a document's, while a document is focused", async () => {
		const { state, run, stated } = await loadedQuest();
		succeeded(await run({ action: "think", kind: "plan", note: "x" }));
		succeeded(await run({ action: "draft", title: "A Plan" }));

		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		expect(state.documentId).not.toBeNull();
		expect(stated()).toMatchObject({ purpose: PURPOSE, "mission-by": "cell" });
	});

	it.each([
		"123",
		"yes",
		"null",
		"~",
		"true",
		"2026-12-12",
		"a: b # c",
		"- x",
		"[a, b]",
		"{a: b}",
		"'quoted' and \"quoted\"",
		"@at and \\ and é",
		"| block",
		"> folded",
		"& anchor *alias !tag %dir",
	])("keeps a text a README could read as something else: %s", async (text) => {
		const { run, stated } = await loadedQuest();

		succeeded(await run({ action: "mission", note: text, until: text }));
		const read = succeeded(await run({ action: "mission" }));

		expect(stated()).toMatchObject({ purpose: text, "done-when": text });
		expect(read.message).toContain(JSON.stringify(text));
	});

	it("says which fields a hand left it takes the place of", async () => {
		const { run, readme, stated, journey } = await loadedQuest();
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(
				/^---\n/u,
				"---\npurpose: An older word\nstanding: steward\n",
			),
		);

		const result = succeeded(
			await run({ action: "mission", note: PURPOSE, until: UNTIL }),
		);

		const TOOK =
			"It takes the place of purpose and standing, which a hand left and which read as no mission.";
		expect(result.message).toContain(TOOK);
		expect(journey()).toContain(TOOK);
		expect(stated()).toMatchObject({ purpose: PURPOSE, "mission-changes": 0 });
		expect(stated()).not.toHaveProperty("standing");
	});
});

describe("the stretch of quiet a mission states", () => {
	/** A quest stated by its cell, then read from a session never on it. */
	async function fromItsStarter() {
		const quest = await loadedQuest();
		succeeded(
			await quest.run({ action: "mission", note: PURPOSE, until: UNTIL }),
		);
		succeeded(await quest.run({ action: "unload" }));
		succeeded(await quest.run({ action: "create", title: "Another Quest" }));
		return quest;
	}

	it("is written in whole hours by whoever started it, journalled once and read back", async () => {
		const { run, id, stated, journey } = await fromItsStarter();

		const result = succeeded(await run({ action: "mission", id, limit: 2 }));
		const again = succeeded(await run({ action: "mission", id, limit: 2 }));
		const read = succeeded(await run({ action: "mission", id }));

		expect(stated()).toMatchObject({ "fallow-after": 2, purpose: PURPOSE });
		expect(result.message).toBe(
			`${id} states its stretch, by its starter: its cell is told that nothing flows to it after 2 hours of quiet. It read 24 hours.`,
		);
		expect(again.message).toBe(
			`${id} already states that stretch; nothing is written.`,
		);
		expect(journey().split("Stretch stated")).toHaveLength(2);
		expect(journey()).toContain(
			"Stretch stated by its starter: 2 hours of quiet. It read 24 hours.",
		);
		expect(read.message).toContain(
			" Its cell is told that nothing flows to it after 2 hours of quiet; `limit` alone states other hours.",
		);
	});

	it("is its own cell's to shorten with no word", async () => {
		const { run, stated } = await loadedQuest();

		succeeded(await run({ action: "mission", limit: 1 }));

		expect(stated()).toMatchObject({ "fallow-after": 1 });
	});

	it("holds its own cell from lengthening it with no word, and says where a wait goes", async () => {
		const { run, id, stated } = await loadedQuest();

		const held = refused(await run({ action: "mission", limit: 48 }));

		expect(held.guidance).toBe(
			`⊘ ${id}'s stretch stands at 24 hours. Its own cell lengthens it only with \`reason\`, the word of who asked for it; a cell that waits on something names the wait, which holds it whatever its stretch.`,
		);
		expect(Buffer.byteLength(held.guidance)).toBeLessThanOrEqual(HELD_MOST);
		expect(stated()).not.toHaveProperty("fallow-after");
	});

	it("lengthens it for its own cell on a word, and journals the word", async () => {
		const { run, stated, journey } = await loadedQuest();
		const reason = "give it two days,\nthe build is slow";

		succeeded(await run({ action: "mission", limit: 48, reason }));

		expect(stated()).toMatchObject({ "fallow-after": 48 });
		expect(journey()).toContain(
			'Stretch stated by its cell: 48 hours of quiet. It read 24 hours. On the word: "give it two days, the build is slow".',
		);
	});

	it.each<[string, Parameters<typeof handle>[3], string]>([
		[
			"hours past the most a mission states",
			{ action: "mission", limit: 721 },
			"⊘ A stretch is whole hours of quiet from 1 to 720, and 721 is not.",
		],
		[
			"a purpose or an end in the same call",
			{ action: "mission", limit: 2, note: PURPOSE },
			"⊘ State the stretch in a call of its own: `limit` alone, with `reason` where its own cell lengthens it.",
		],
	])("is refused for %s", async (_what, params, why) => {
		const { run, stated } = await loadedQuest();

		expect(refused(await run(params)).guidance).toBe(why);
		expect(stated()).not.toHaveProperty("fallow-after");
	});

	it("is refused for a mission that stands, which is read for none", async () => {
		const { run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, role: "keeper" }));

		const held = refused(await run({ action: "mission", limit: 2 }));

		expect(held.guidance).toBe(
			`⊘ ${id}'s mission stands with no end, so no stretch of quiet is read for its cell and none is kept.`,
		);
		expect(stated()).not.toHaveProperty("fallow-after");
	});

	it("is kept where the mission is stated anew, and goes where it is stated as standing", async () => {
		const { run, id, stated } = await fromItsStarter();
		succeeded(await run({ action: "mission", id, limit: 2 }));

		succeeded(
			await run({ action: "mission", id, until: "the net is rebuilt" }),
		);
		const kept = stated()["fallow-after"];
		succeeded(await run({ action: "mission", id, role: "keeper" }));

		expect(kept).toBe(2);
		expect(stated()).not.toHaveProperty("fallow-after");
	});
});

describe("a mission that can't be said whole", () => {
	const BOTH = "states no mission yet, so give both";

	it.each([
		["a purpose with no end where none stands", { note: PURPOSE }, BOTH],
		["an end with no purpose where none stands", { until: UNTIL }, BOTH],
		[
			"an end given as the word a change is let on, where none stands",
			{ note: PURPOSE, reason: UNTIL },
			" states no mission yet: give `note` what its cell is for, and beside it `until` what ends it or `role` keeper, owner or lead. `reason` is left out, since it is never what ends one.",
		],
		[
			"an end both said and standing",
			{ note: PURPOSE, until: UNTIL, role: "lead" },
			"never both",
		],
		[
			"a standing that is none of the three",
			{ note: PURPOSE, role: "steward" },
			'`role` is keeper, owner or lead; "steward" is none of them',
		],
		[
			"a purpose past the bound",
			{ note: "x".repeat(241), until: UNTIL },
			"The purpose can't be kept: it is 241 bytes on one line, 1 past the most a node reads, 240; say it in one shorter sentence, and give what ends it apart in `until`.",
		],
		[
			"an end past the bound",
			{ note: PURPOSE, until: "x".repeat(241) },
			"What ends it can't be kept: it is 241 bytes on one line, 1 past the most a node reads, 240; say it in one shorter sentence.",
		],
		[
			"a purpose left blank beside an end",
			{ note: " \n ", until: UNTIL },
			BOTH,
		],
		[
			"a purpose of nothing a line keeps",
			{ note: "\u0007\u0001", until: UNTIL },
			"The purpose can't be kept: it says nothing; say it in one sentence, and give what ends it apart in `until`.",
		],
	])(
		"is refused with why, and nothing is written: %s",
		async (_what, said, why) => {
			const { run, readme, journey } = await loadedQuest();
			const before = readFileSync(readme, "utf8");

			const refusal = refused(await run({ action: "mission", ...said }));

			expect(refusal.guidance).toContain(why);
			expect(readFileSync(readme, "utf8")).toBe(before);
			expect(journey()).not.toContain("Mission");
		},
	);

	it("is refused for a document: only a quest states one", async () => {
		const { state, run } = await loadedQuest();
		succeeded(await run({ action: "think", kind: "plan", note: "x" }));
		succeeded(await run({ action: "draft", title: "A Plan" }));

		const refusal = refused(
			await run({
				action: "mission",
				id: state.documentId ?? "",
				note: PURPOSE,
				until: UNTIL,
			}),
		);

		expect(refusal.guidance).toContain("only a hypha states a mission");
	});
});

describe("reading a quest's mission", () => {
	it("says none is stated and how to state one, asking nothing", async () => {
		const { run, id } = await loadedQuest();

		const read = succeeded(await run({ action: "mission" }));

		expect(read.message).toBe(
			`${id} states no mission. To state one: \`note\` what its cell is for, in one sentence of at most 240 bytes, and either \`until\` what ends it, in a few words, or \`role\` keeper, owner or lead for a cell that stands with no end; say what a thing is, never its id, a cell's address, a path or code: a statement that holds one is refused.`,
		);
	});

	it("reads a blank parameter as one not given", async () => {
		const { run, id } = await loadedQuest();

		const read = succeeded(
			await run({ action: "mission", note: "", until: " ", role: "" }),
		);

		expect(read.message).toContain(`${id} states no mission.`);
	});

	it("says one stated once, and how to state it anew", async () => {
		const { run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));

		const read = succeeded(await run({ action: "mission" }));

		expect(read.message).toBe(
			`${id}'s mission: "${PURPOSE}"; done when "${UNTIL}". Stated by its cell at ${String(stated()["mission-at"])}, never anew since. Its cell is told that nothing flows to it after 24 hours of quiet; \`limit\` alone states other hours. ${ANEW}`,
		);
	});

	it("refuses to say what a README that reads as none states", async () => {
		const { run, id, readme } = await loadedQuest();
		writeFileSync(readme, "no front matter here\n");

		const refusal = refused(await run({ action: "mission" }));

		expect(refusal.guidance).toContain(
			`${id}'s README can't be read as a hypha's, so what it states of a mission can't be said`,
		);
	});

	it("says the one stated, who stated it, when and how often anew", async () => {
		const { run, id, stated } = await loadedQuest();
		succeeded(await run({ action: "mission", note: PURPOSE, until: UNTIL }));
		typed("lead the gates from here on");
		succeeded(
			await run({
				action: "mission",
				role: "lead",
				reason: "lead the gates from here on",
			}),
		);

		const read = succeeded(await run({ action: "mission" }));

		expect(read.message).toBe(
			`${id}'s mission: "${PURPOSE}"; standing, as its lead. Stated by its cell at ${String(stated()["mission-at"])}, anew 1 time since the first. ${ANEW}`,
		);
	});

	it("reads one a hand left in part as none, and names what lies there", async () => {
		const { run, id, readme } = await loadedQuest();
		writeFileSync(
			readme,
			readFileSync(readme, "utf8").replace(
				/^---\n/u,
				`---\npurpose: ${PURPOSE}\nstanding: keeper\n`,
			),
		);

		const read = succeeded(await run({ action: "mission" }));

		expect(read.message).toContain(
			`${id} states no mission that reads whole: its README holds purpose and standing`,
		);
		expect(read.message).toContain("To state one");
	});
});
