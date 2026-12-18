/**
 * A session its node says is a rehearsal takes up and changes only
 * the hyphae it germinated and the rami under them, driven through
 * the tool's dispatch against a store of its own: each act that would
 * change another is refused, each read still answers, and a session
 * that is no rehearsal is refused nothing.
 */

import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { answerRamusAsks } from "../../../../extensions/quest-workflow/sessions/ramus-asked.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { tagOf } from "../../../../lib/core/quest/said.ts";
import { discoverQuests } from "../../../../lib/internal/quest/discovery/discovery.ts";
import { askRamus } from "../../../../lib/internal/quest/sessions/ramus-ask.ts";
import {
	forgetRehearsal,
	learnRehearsal,
} from "../../../../lib/internal/session/rehearsal.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, journeyOf, refused, succeeded } from "../_helpers.ts";

type Params = Parameters<typeof handle>[3];

/** A session: its hypha state, its pi and a context that reads its log. */
interface Session {
	readonly state: ReturnType<typeof createQuestState>;
	readonly pi: FakePi;
	readonly ctx: Parameters<typeof handle>[2];
}

/** A hypha made in a case: its id, its tag and its folder. */
interface Made {
	readonly id: string;
	readonly tag: string;
	readonly dir: string;
}

let tmpRoot: string;
/** The session under test, which a case has its node call a rehearsal. */
let own: Session;
/** Another session, whose hyphae stood before the one under test began. */
let other: Session;

/** A session named `id`, whose context reads back what its pi logged. */
function session(id: string, pi: FakePi = fakePi()): Session {
	return {
		state: createQuestState({ questsRoot: join(tmpRoot, "quests") }),
		pi,
		ctx: {
			cwd: tmpRoot,
			sessionManager: {
				getSessionId: () => id,
				getEntries: () =>
					pi.recorded.entries.map((entry) => ({ type: "custom", ...entry })),
			},
		} as unknown as Parameters<typeof handle>[2],
	};
}

/** Run one act of the tool as `by`. */
function run(params: Params, by: Session = own) {
	return handle(by.state, by.pi, by.ctx, params);
}

/** A hypha `by` germinates with `title`, under `leading` where one is given. */
async function made(
	title: string,
	by: Session = own,
	leading?: string,
): Promise<Made> {
	const created = succeeded(
		await run(
			{
				action: "create",
				title,
				...(leading ? { kind: "subquest", parent: leading } : {}),
			},
			by,
		),
	);
	const { id, path } = created.details as { id: string; path: string };
	return { id, tag: tagOf(id) ?? id, dir: dirname(path) };
}

/** Have the node say the session under test was started as a rehearsal. */
async function rehearsing(): Promise<void> {
	await learnRehearsal(
		{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
		async () => true,
	);
}

/** What `result`, which must be a refusal, said. */
const refusedWith = (result: Awaited<ReturnType<typeof handle>>): string =>
	refused(result).guidance;

/** What the README of the hypha in `dir` holds. */
const readme = (dir: string): string =>
	readFileSync(join(dir, "README.md"), "utf8");

/** How many hyphae the store holds. */
const hyphae = (): number =>
	discoverQuests(join(tmpRoot, "quests")).index.quests.size;

const envGuard = createEnvGuard();
beforeEach(() => {
	envGuard.enter();
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	forgetRehearsal();
	tmpRoot = mkdtempSync(join(tmpdir(), "rehearsal-apart-"));
	own = session("sess-rehearsal");
	other = session("sess-standing");
});
afterEach(() => {
	forgetRehearsal();
	vi.unstubAllEnvs();
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
});

describe("a rehearsal and a hypha that stood before it", () => {
	let standing: Made;
	let throwaway: Made;

	beforeEach(async () => {
		standing = await made("The Standing Work", other);
		throwaway = await made("The Try");
		await rehearsing();
	});

	it("is refused an extend of it, and stays on the hypha it germinated", async () => {
		const said = refusedWith(await run({ action: "load", id: standing.id }));

		expect(said).toContain("`extend` would take up or change");
		expect(said).toContain(standing.tag);
		expect(said).toContain("started as a rehearsal");
		expect(said).toContain("`hypha germinate`");
		expect(own.state.questId).toBe(throwaway.id);
		expect(readme(standing.dir)).not.toContain("sess-rehearsal");
	});

	it("is refused a ramus germinated under it", async () => {
		const before = hyphae();

		const said = refusedWith(
			await run({
				action: "create",
				kind: "subquest",
				title: "A Piece",
				parent: standing.id,
			}),
		);

		expect(said).toContain("`germinate` would take up or change");
		expect(said).toContain(standing.tag);
		expect(hyphae()).toBe(before);
	});

	it("is refused an anastomosis germinated beside it", async () => {
		const before = hyphae();

		refused(
			await run({
				action: "create",
				kind: "sidequest",
				title: "Fused",
				parent: standing.id,
			}),
		);

		expect(hyphae()).toBe(before);
	});

	it("is refused a tie from its own hypha to it", async () => {
		const said = refusedWith(
			await run({ action: "tie", ref: `draws:${standing.tag}` }),
		);

		expect(said).toContain("`tie` would take up or change");
		expect(readme(throwaway.dir)).not.toContain("cause: draws");
	});

	it("is refused a tie kept on it", async () => {
		const was = readme(standing.dir);

		refused(
			await run({
				action: "tie",
				id: standing.id,
				ref: `nourishes:${throwaway.tag}`,
			}),
		);

		expect(readme(standing.dir)).toBe(was);
	});

	it.each<[string, (to: Made, from: Made) => Params]>([
		["a session inoculated onto it", (to) => ({ action: "spawn", id: to.id })],
		[
			"this session attached to it",
			(to) => ({ action: "session-attach", id: to.id }),
		],
		[
			"its own hypha rebranched under it",
			(to, from) => ({ action: "reparent", id: from.id, parent: to.id }),
		],
		[
			"it rebranched to lead from none",
			(to) => ({ action: "reparent", id: to.id, parent: "null" }),
		],
		[
			"its own hypha reclassified as a ramus of it",
			(to) => ({ action: "reclassify", kind: "subquest", parent: to.id }),
		],
		[
			"a Journey entry written to it",
			(to) => ({ action: "journal", id: to.id, note: "A try's note." }),
		],
		[
			"a section of it replaced",
			(to) => ({
				action: "section",
				id: to.id,
				title: "Context",
				body: "A try's words.",
			}),
		],
		["it retitled", (to) => ({ action: "retitle", id: to.id, title: "Mine" })],
		[
			"its mission stated",
			(to) => ({
				action: "mission",
				id: to.id,
				note: "Hold the try.",
				until: "the try ends",
			}),
		],
		[
			"an alias added to it",
			(to) => ({ action: "alias-add", id: to.id, ref: "note:a-try" }),
		],
		[
			"a need added to it",
			(to) => ({ action: "need-add", id: to.id, ref: "cloud" }),
		],
		[
			"its budget named",
			(to) => ({ action: "budget", id: to.id, ref: "none" }),
		],
		["it fed", (to) => ({ action: "promote", id: to.id })],
		[
			"it put first in the queue",
			(to) => ({ action: "queue-first", id: to.id }),
		],
		[
			"a tie taken off it",
			(to, from) => ({ action: "untie", id: to.id, ref: `draws:${from.tag}` }),
		],
		[
			"it autolysed",
			(to) => ({ action: "conclude", scope: "quest", id: to.id }),
		],
		[
			"it regressed",
			(to) => ({
				action: "retire",
				scope: "quest",
				id: to.id,
				reason: "a try",
			}),
		],
	])("is refused %s, which is left as it stood", async (_what, call) => {
		const was = readme(standing.dir);
		const journey = journeyOf(standing.dir);

		const said = refusedWith(await run(call(standing, throwaway)));

		expect(said).toContain(standing.tag);
		expect(said).toContain("started as a rehearsal");
		expect(readme(standing.dir)).toBe(was);
		expect(journeyOf(standing.dir)).toBe(journey);
		expect(own.state.questId).toBe(throwaway.id);
	});

	it.each<[string, Params]>([
		["a budget named for every hypha", { action: "budget-sweep" }],
		["every rank renumbered", { action: "renumber" }],
		["closed sessions reopened", { action: "reopen-sessions", force: true }],
	])(
		"is refused %s, which changes hyphae it does not name",
		async (_what, call) => {
			const was = readme(standing.dir);

			const said = refusedWith(await run(call));

			expect(said).toContain("changes hyphae it does not name");
			expect(said).toContain("started as a rehearsal");
			expect(readme(standing.dir)).toBe(was);
		},
	);

	it("is refused an act no list of reads names, so a new act fails closed", async () => {
		const said = refusedWith(
			await run({ action: "an-act-of-later", id: standing.id }),
		);

		expect(said).toContain("started as a rehearsal");
	});

	it.each<[string, (to: Made) => Params]>([
		["shown", (to) => ({ action: "show", id: to.id })],
		["found", () => ({ action: "find", query: "Standing" })],
		["read for its ties", (to) => ({ action: "tie", id: to.id })],
		["read for its budget", (to) => ({ action: "budget", id: to.id })],
		["read for its mission", (to) => ({ action: "mission", id: to.id })],
		[
			"asked what an autolyse of it would do, changing nothing",
			(to) => ({ action: "conclude", scope: "quest", id: to.id, dryRun: true }),
		],
	])("still has it %s", async (_what, call) => {
		const answered = await run(call(standing));

		// A read may refuse for its own reasons, never as a rehearsal's.
		const said = answered.ok ? answered.message : answered.guidance;
		expect(said).not.toContain("started as a rehearsal");
	});

	it("germinates a hypha of its own, extends it, and branches and ties under it", async () => {
		const second = await made("A Second Try");
		succeeded(await run({ action: "load", id: second.id }));
		const ramus = await made("A Piece of the Try", own, second.id);

		succeeded(await run({ action: "load", id: ramus.id }));
		succeeded(await run({ action: "tie", ref: `nourishes:${second.tag}` }));
		succeeded(
			await run({ action: "journal", id: second.id, note: "Tried it." }),
		);

		expect(own.state.questId).toBe(ramus.id);
		expect(journeyOf(second.dir)).toContain("Tried it.");
	});

	it("extends a ramus another session germinated under its own hypha", async () => {
		forgetRehearsal();
		const ramus = await made("A Lane's Piece", other, throwaway.id);
		await rehearsing();

		succeeded(await run({ action: "load", id: ramus.id }));

		expect(own.state.questId).toBe(ramus.id);
	});

	it("keeps what it germinated through a start made again on its log", async () => {
		const again = session("sess-rehearsal", own.pi);

		succeeded(await run({ action: "load", id: throwaway.id }, again));
		refused(await run({ action: "load", id: standing.id }, again));

		expect(again.state.questId).toBe(throwaway.id);
	});

	it("takes a tie off its own hypha that names it", async () => {
		forgetRehearsal();
		succeeded(await run({ action: "tie", ref: `draws:${standing.tag}` }));
		await rehearsing();

		succeeded(await run({ action: "untie", ref: `draws:${standing.tag}` }));

		expect(readme(throwaway.dir)).not.toContain("cause: draws");
	});

	it("is refused the ramus `mesh_sprout` asks for by a title under it", async () => {
		forgetRehearsal();
		succeeded(await run({ action: "load", id: standing.id }));
		await rehearsing();
		answerRamusAsks(own.pi, own.state);
		const before = hyphae();

		const came = await askRamus(
			own.pi.events,
			{ title: "A Piece", note: "Done once tried.", session: own.ctx },
			20_000,
		);

		expect(came).toEqual({
			refused: expect.stringContaining("started as a rehearsal"),
		});
		expect(hyphae()).toBe(before);
	});

	it("puts down one it came to extend before its node said so, and changes it by no other act", async () => {
		forgetRehearsal();
		succeeded(await run({ action: "load", id: standing.id }));
		await rehearsing();

		const said = refusedWith(await run({ action: "journal", note: "A try." }));
		expect(said).toContain("`hypha retract`");
		succeeded(await run({ action: "unload" }));

		expect(own.state.questId).toBeNull();
		expect(journeyOf(standing.dir)).not.toContain("A try.");
	});
});

describe("a session that is no rehearsal", () => {
	it("extends, writes to and branches from a hypha another session germinated", async () => {
		const standing = await made("The Standing Work", other);

		succeeded(await run({ action: "load", id: standing.id }));
		succeeded(await run({ action: "journal", note: "Real work." }));
		const ramus = await made("A Real Piece", own, standing.id);

		expect(own.state.questId).toBe(standing.id);
		expect(journeyOf(standing.dir)).toContain("Real work.");
		expect(existsSync(ramus.dir), "the ramus was not made").toBe(true);
	});
});
