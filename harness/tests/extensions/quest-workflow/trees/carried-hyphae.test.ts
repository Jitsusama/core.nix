/**
 * What this machine's hyphae say of the trees a carry brought: which
 * hyphae name a tree's sessions or list its folder, which of those
 * nobody will come back to, and the sessions the cells present run as;
 * and why none of it is said where the reading isn't whole.
 */

import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import { hyphaeOfCarried } from "../../../../extensions/quest-workflow/sessions/trees/carried-hyphae.ts";
import type { EndedTreesAsking } from "../../../../extensions/quest-workflow/sessions/trees/ended-trees-swept.ts";
import type { Exec } from "../../../../lib/core/exec/index.ts";
import type {
	CarriedAsked,
	HyphaeSaid,
} from "../../../../lib/core/work/carried-judged.ts";
import { SESSIONLESS_HYPHA_MS } from "../../../../lib/core/work/sweep-numbers.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	keepSeatSessions,
	seatSessionsPath,
} from "../../../../lib/internal/quest/sessions/seat-sessions.ts";
import { succeeded } from "../_helpers.ts";
import { fixture, questWithTrees } from "../support/sealed-trees.ts";

/** The session that makes each case's hypha. */
const SESSION = "sess-1";

/** The moment the hyphae of these cases are made at. */
const MADE = Date.now();

/** A moment past which a hypha made now has had no live cell for the bound. */
const A_WEEK_ON = MADE + SESSIONLESS_HYPHA_MS + 2 * 24 * 60 * 60 * 1000;

/** A session whose presence file a case leaves holding no presence. */
const TORN = "01a24551-25de-7528-af05-ab00eba482f1";

/** What a case says of the machine beside the moment it asks at. */
interface Over extends Partial<NonNullable<EndedTreesAsking["sight"]>> {
	/** The check of how the node is asked; one that refuses nothing by default. */
	frees?: EndedTreesAsking["frees"];
	/** How the node says a session stands, by its id; `unknown` of any other. */
	stands?: Record<string, unknown>;
	/** What the node's reader ends as, where it fails. */
	fails?: { code: number; stderr: string };
}

/**
 * The hyphae's word of `trees` at `now`, as a sweep's unit asks it:
 * the machine lays one worker socket, the node's reader answers
 * `unknown` of every session, no cell is present and no presence file
 * unread, unless `over` says.
 */
async function said(
	trees: readonly CarriedAsked[],
	now = MADE,
	{ stands = {}, fails, ...over }: Over = {},
) {
	clearDiscoveryCache();
	const workers = join(fixture.root, "workers");
	mkdirSync(workers, { recursive: true });
	writeFileSync(join(workers, "work-worker.sock"), "");
	const exec: Exec = async (_command, args) => {
		if (fails) return { code: fails.code, stdout: "", stderr: fails.stderr };
		const ids = args.slice(args.indexOf("--") + 1);
		const each = ids.map((id) => [id, stands[id] ?? { is: "unknown" }]);
		return {
			code: 0,
			stdout: JSON.stringify(Object.fromEntries(each)),
			stderr: "",
		};
	};
	// A case that names the check as left out hands in none.
	const { frees, ...sight } = { frees: () => undefined, ...over };
	return hyphaeOfCarried(
		{
			questsRoot: join(fixture.root, "quests"),
			env: {
				XDG_RUNTIME_DIR: fixture.root,
				XDG_STATE_HOME: join(fixture.root, "names-no-realm"),
			},
			frees,
			sight: {
				now: () => now,
				node: {
					reader: () => "/run/current-system/sw/bin/mycelium",
					workers,
					exec,
				},
				presences: () => [],
				unread: () => [],
				records: () => ({ seen: [], unreadAt: Number.NEGATIVE_INFINITY }),
				...sight,
			},
		},
		trees,
	);
}

/** The word, where it was read. */
function read(word: Awaited<ReturnType<typeof said>>): HyphaeSaid {
	if ("none" in word) throw new Error(`unread: ${word.none}`);
	return word;
}

/** A tree a carry brought for the cases' session, standing apart from every hypha's. */
const carried = (): CarriedAsked => ({
	path: join(fixture.root, "carried"),
	sessions: [SESSION],
});

describe("what the hyphae say of a tree a carry brought", () => {
	it("names the hypha whose record names its session, not ended while a session lived within the week", async () => {
		const { state } = await questWithTrees();

		const word = read(await said([carried()]));

		expect(word.naming(SESSION)).toMatchObject([
			{ id: state.questId, dir: state.questDir },
		]);
		expect(word.naming(SESSION)[0]?.ended).toBeUndefined();
		expect(word.naming("sess-of-nobody")).toEqual([]);
	});

	it("says a sealed hypha is one nobody will come back to", async () => {
		const { seal } = await questWithTrees();
		succeeded(await seal("conclude"));

		const word = read(await said([carried()]));

		expect(word.naming(SESSION).map((one) => one.ended)).toEqual(["is sealed"]);
	});

	it("says so of a live hypha with no live cell for seven days", async () => {
		await questWithTrees();

		const word = read(await said([carried()], A_WEEK_ON));

		expect(word.naming(SESSION).map((one) => one.ended)).toEqual([
			"has had no live cell for seven days",
		]);
	});

	it("doesn't say a hypha quiet here for seven days is ended for a session another machine's file keeps attached", async () => {
		const { state } = await questWithTrees();
		keepSeatSessions(
			state.questDir ?? "",
			{ sessions: [{ id: SESSION, status: "active" }], gone: [] },
			"osprey",
		);

		const word = read(await said([carried()], A_WEEK_ON));

		const [named] = word.naming(SESSION);
		expect(named?.ended, "why it is ended").toBeUndefined();
		expect(named?.keeps).toContain(
			"another machine's file of its sessions keeps that session attached",
		);
	});

	it("says so all the same where the other machine's file keeps that session detached", async () => {
		const { state } = await questWithTrees();
		keepSeatSessions(
			state.questDir ?? "",
			{ sessions: [{ id: SESSION, status: "detached" }], gone: [] },
			"osprey",
		);

		const word = read(await said([carried()], A_WEEK_ON));

		expect(word.naming(SESSION).map((one) => one.ended)).toEqual([
			"has had no live cell for seven days",
		]);
	});

	it("says a sealed hypha is ended whatever another machine's file keeps", async () => {
		const { state, seal } = await questWithTrees();
		keepSeatSessions(
			state.questDir ?? "",
			{ sessions: [{ id: SESSION, status: "active" }], gone: [] },
			"osprey",
		);
		succeeded(await seal("conclude"));

		const word = read(await said([carried()]));

		expect(word.naming(SESSION).map((one) => one.ended)).toEqual(["is sealed"]);
	});

	it("keeps a sealed hypha from reading as ended while a cell present extends it", async () => {
		const { state, seal } = await questWithTrees();
		succeeded(await seal("conclude"));

		const word = read(
			await said([carried()], MADE, {
				presences: () => [{ quest: state.questId ?? "" }],
			}),
		);

		expect(word.naming(SESSION)[0]?.ended).toBeUndefined();
	});

	it("names the hypha that lists a tree's folder among its trees here, whatever sessions it names", async () => {
		const { state, path } = await questWithTrees();

		const word = read(await said([{ path, sessions: ["sess-of-another"] }]));

		expect(word.listing(path)).toMatchObject([{ id: state.questId }]);
		expect(word.naming("sess-of-another")).toEqual([]);
		expect(word.listing(join(fixture.root, "carried"))).toEqual([]);
	});

	it("names the hypha another machine's file beside its README names the session in, kept there or taken out", async () => {
		const { state, seal } = await questWithTrees();
		const dir = state.questDir ?? "";
		// Carried on from kestrel to osprey, and from osprey on again.
		keepSeatSessions(dir, { sessions: [], gone: ["sess-went"] }, "kestrel");
		keepSeatSessions(
			dir,
			{ sessions: [{ id: "sess-far", status: "detached" }], gone: [] },
			"osprey",
		);
		succeeded(await seal("conclude"));

		const word = read(
			await said([
				{ path: join(fixture.root, "carried"), sessions: ["sess-far"] },
				{ path: join(fixture.root, "other"), sessions: ["sess-went"] },
			]),
		);

		expect(word.naming("sess-far")).toMatchObject([
			{ id: state.questId, ended: "is sealed" },
		]);
		expect(word.naming("sess-went")).toMatchObject([{ id: state.questId }]);
	});

	it("says nothing where a machine's file of a hypha's sessions can't be read", async () => {
		const { state } = await questWithTrees();
		const dir = state.questDir ?? "";
		keepSeatSessions(dir, { sessions: [], gone: ["sess-went"] }, "osprey");
		chmodSync(seatSessionsPath(dir, "osprey"), 0o000);

		try {
			expect(await said([carried()])).toMatchObject({
				none: expect.stringContaining(
					"a machine's file of a hypha's sessions couldn't be read",
				),
				once: "that is mended",
			});
		} finally {
			chmodSync(seatSessionsPath(dir, "osprey"), 0o644);
		}
	});

	it("says the sessions the cells present on the mesh run as", async () => {
		await questWithTrees();

		const word = read(
			await said([carried()], MADE, {
				presences: () => [{ session: "sess-live" }, { quest: "QEST-OTHER" }],
			}),
		);

		expect([...word.present]).toEqual(["sess-live"]);
	});

	it("says nothing where its runner hands it no check of how the node is asked", async () => {
		await questWithTrees();

		const word = await said([carried()], MADE, { frees: undefined });

		expect(word).toMatchObject({
			none: expect.stringContaining(
				"its runner handed in no check of how the node is asked",
			),
			once: "its node gives that word",
		});
	});

	it("says nothing where the node's reader gives no word", async () => {
		await questWithTrees();

		const word = await said([carried()], MADE, {
			fails: { code: 1, stderr: "no node answers at that socket" },
		});

		expect(word).toMatchObject({
			none: expect.stringContaining(
				"its node gave no word of how sessions stand",
			),
			once: "its node gives that word",
		});
	});

	it("says nothing where a presence file reads as none and no node says its session ended", async () => {
		await questWithTrees();
		const torn = join(fixture.root, "presence", `${TORN}.json`);

		const word = await said([carried()], MADE, { unread: () => [torn] });

		expect(word).toMatchObject({
			none: expect.stringContaining(
				`the presence file ${torn} holds no presence a reader here reads`,
			),
		});
	});

	it("says its word all the same where the node says that file's session ended", async () => {
		await questWithTrees();
		const torn = join(fixture.root, "presence", `${TORN}.json`);

		const word = await said([carried()], MADE, {
			unread: () => [torn],
			stands: { [TORN]: { is: "ended", by: ["seat", "spoke"] } },
		});

		expect(read(word).naming(SESSION)).toHaveLength(1);
	});

	it("says nothing where the cells present can't be read", async () => {
		await questWithTrees();

		const word = await said([carried()], MADE, {
			presences: () => {
				throw new Error("a folder of presences couldn't be listed");
			},
		});

		expect(word).toMatchObject({
			none: expect.stringContaining(
				"the cells present on its mesh couldn't be read",
			),
		});
	});
});
