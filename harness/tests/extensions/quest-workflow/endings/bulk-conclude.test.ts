import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { QUEST_PARAMETERS } from "../../../../extensions/quest-workflow/wiring/parameters.ts";
import { defaultWorkspaceRoot } from "../../../../extensions/quest-workflow/workspace.ts";
import { clearReviewProviders } from "../../../../lib/core/review/index.ts";
import {
	handoverOf,
	writeHandover,
} from "../../../../lib/internal/carry/handover.ts";
import { namesHere } from "../../../../lib/internal/machine/machine.ts";
import { stateDir } from "../../../../lib/internal/paths.ts";
import { harnessLogPath } from "../../../../lib/internal/quest/documents/harness-log.ts";
import { mutateQuestFrontMatter } from "../../../../lib/internal/quest/fields/mutate.ts";
import { ensureQuestScratchDir } from "../../../../lib/internal/quest/workspace/scratch.ts";
import {
	keepProposed,
	ownChangesBeside,
} from "../../../../lib/mesh/looks/own-changes.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { registerDraftProvider } from "../../../support/stub-provider.ts";
import { journeyOf } from "../_helpers.ts";

let root: string;
let savedCache: string | undefined;

function fakeCtx(cwd: string) {
	return {
		cwd,
		sessionManager: { getSessionId: () => "sess-1" },
	} as unknown as Parameters<typeof handle>[2];
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "bulk-conclude-"));
	savedCache = process.env.XDG_CACHE_HOME;
	process.env.XDG_CACHE_HOME = join(root, "cache");
});

afterEach(() => {
	if (savedCache === undefined) delete process.env.XDG_CACHE_HOME;
	else process.env.XDG_CACHE_HOME = savedCache;
	rmSync(root, { recursive: true, force: true });
	clearReviewProviders();
});

/**
 * No process works in any scratch folder: workspace.test.ts reads the
 * real `/proc`, and here it would only time this machine's process count.
 */
const nobody = () => [];

async function twoQuests() {
	const state = createQuestState({
		questsRoot: join(root, "quests"),
		inUse: nobody,
	});
	const ids: string[] = [];
	for (const title of ["First Sweep", "Second Sweep"]) {
		const created = await handle(state, fakePi(), fakeCtx(root), {
			action: "create",
			title,
		});
		if (!created.ok) throw new Error(created.guidance);
		ids.push(String(created.details?.id));
	}
	const workspace = (id: string, rel: string) =>
		join(defaultWorkspaceRoot(), id, rel);
	for (const id of ids) {
		for (const rel of ["tmp/run.log", "lab/results.csv"]) {
			mkdirSync(join(workspace(id, rel), ".."), { recursive: true });
			writeFileSync(workspace(id, rel), "x\n");
		}
	}
	const sweep = (action: "conclude" | "retire") =>
		handle(state, fakePi(), fakeCtx(root), {
			action,
			id: ids.join(","),
			reason: "swept",
		});
	return { state, ids, workspace, sweep };
}

/** A machine no test runs on, so its sessions are always another's. */
const FAR_MACHINE = "far-machine-of-the-test";

/** Records in a quest's README a session that ran on FAR_MACHINE. */
function ranElsewhere(questDir: string): void {
	const written = mutateQuestFrontMatter(questDir, (fm) => ({
		...fm,
		sessions: [
			...(fm.sessions ?? []),
			{
				id: "session-far-away",
				process: { hostId: FAR_MACHINE, pid: 1, startToken: "t" },
			},
		],
	}));
	if (!written.ok) throw new Error("could not record the far session");
}

/** A session no test runs, which a carry took from this machine. */
const CARRIED = "01a19111-carried-away";

/**
 * Writes, as a carry from this machine would, the done file of a
 * session of `id` that left one tree standing here; answers the tree.
 */
function carriedAway(id: string): string {
	const tree = join(root, "trees", `${id}-topic`);
	mkdirSync(tree, { recursive: true });
	const { record, kept, hostname } = namesHere();
	const from = handoverOf(
		defaultWorkspaceRoot(),
		id,
		record ?? kept ?? hostname,
	);
	mkdirSync(from, { recursive: true });
	writeHandover(from, {
		session: CARRIED,
		quest: id,
		cwd: tree,
		trees: [
			{
				path: tree,
				origin: "https://example.test/app.git",
				branch: "topic",
				head: "a".repeat(40),
				needs: [],
			},
		],
		at: "2026-12-18T07:00:00.000Z",
	});
	return tree;
}

async function batch(size: number) {
	const state = createQuestState({
		questsRoot: join(root, "quests"),
		inUse: nobody,
	});
	const ids: string[] = [];
	for (let n = 0; n < size; n++) {
		const created = await handle(state, fakePi(), fakeCtx(root), {
			action: "create",
			title: `Batch Hypha ${n}`,
		});
		if (!created.ok) throw new Error(created.guidance);
		ids.push(String(created.details?.id));
	}
	const dir = (n: number) => join(state.questsRoot, ids[n] ?? "");
	const put = (n: number, rel: string) => {
		mkdirSync(join(dir(n), rel, ".."), { recursive: true });
		writeFileSync(join(dir(n), rel), "x\n");
	};
	const status = (n: number) =>
		/^status: (\S+)$/m.exec(
			readFileSync(join(dir(n), "README.md"), "utf8"),
		)?.[1];
	const sweep = (
		action: "conclude" | "retire" | "undo",
		extra: Record<string, unknown> = {},
	) =>
		handle(state, fakePi(), fakeCtx(root), {
			action,
			...(action === "undo"
				? { id: ids[0] }
				: { id: ids.join(","), reason: "swept" }),
			...extra,
		});
	return { state, ids, put, status, sweep };
}

describe("sweeping hyphae by id", () => {
	for (const action of ["conclude", "retire"] as const) {
		it(`removes each hypha's whole scratch folder on ${action}`, async () => {
			const { state, ids, workspace, sweep } = await twoQuests();
			const result = await sweep(action);
			expect(result).toMatchObject({ ok: true });
			for (const id of ids) {
				expect(
					existsSync(workspace(id, "tmp")),
					`${workspace(id, "tmp")} is removed`,
				).toBe(false);
				expect(
					existsSync(workspace(id, "lab/results.csv")),
					`${workspace(id, "lab/results.csv")} is removed`,
				).toBe(false);
				const dir = join(state.questsRoot, id);
				expect(readFileSync(harnessLogPath(dir), "utf8")).toContain(
					"Removed its scratch folder",
				);
				expect(journeyOf(dir)).not.toContain("Removed its scratch folder");
			}
		});
	}

	it("names under each swept hypha the changes it proposed that still stand open", async () => {
		const { state, ids, sweep } = await twoQuests();
		const [first, second] = ids;
		if (first === undefined || second === undefined) throw new Error("two");
		const left = "https://github.com/acme/widgets/pull/51";
		keepProposed(ownChangesBeside(stateDir("looks")), first, [left]);

		const result = await sweep("conclude");

		const said = `1 change it proposed stood open when last read or was never read, and nothing closes it with the hypha: ${left}.`;
		if (!result.ok) throw new Error(result.guidance);
		expect(result.message).toContain(`- ${first}: ${said}`);
		expect(result.message).not.toContain(`- ${second}: 1 change`);
		expect(
			readFileSync(harnessLogPath(join(state.questsRoot, first)), "utf8"),
		).toContain(said);
	});

	it("closes on a retire each swept quest's drafts, and names them under it", async () => {
		const { state, ids, sweep } = await twoQuests();
		const [first, second] = ids;
		if (first === undefined || second === undefined) throw new Error("two");
		const draft = "https://github.com/acme/widgets/pull/52";
		keepProposed(ownChangesBeside(stateDir("looks")), first, [draft]);
		const closed = registerDraftProvider({ writer: "wren" });

		const result = await sweep("retire");

		const said = `Closed 1 draft it proposed, since nothing takes an abandoned hypha's draft up: ${draft}. review_offer reopen with its link opens one again.`;
		if (!result.ok) throw new Error(result.guidance);
		expect(closed.map((one) => one.url)).toEqual([draft]);
		expect(result.message).toContain(
			`The changes they proposed:\n- ${first}: ${said}`,
		);
		expect(result.message).not.toContain(`- ${second}: Closed`);
		expect(
			readFileSync(harnessLogPath(join(state.questsRoot, first)), "utf8"),
		).toContain(said);
	});

	it("says in its answer that each scratch folder went and undo keeps only status and priority", async () => {
		const { ids, sweep } = await twoQuests();
		const result = await sweep("conclude");
		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		for (const id of ids) {
			expect(result.message).toContain(`${id}: Removed its scratch folder`);
		}
		expect(result.message).toContain("undo brings back only");
		expect(result.message).toContain("status and priority");
		expect(result.message).not.toContain("reversible");
	});

	it("names in a dry run each scratch folder it would remove, removing none", async () => {
		const { ids, workspace, state } = await twoQuests();
		const bare = await handle(state, fakePi(), fakeCtx(root), {
			action: "create",
			title: "Bare Sweep",
		});
		if (!bare.ok) throw new Error(bare.guidance);
		const bareId = String(bare.details?.id);
		rmSync(join(defaultWorkspaceRoot(), bareId), {
			recursive: true,
			force: true,
		});
		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id: [...ids, bareId].join(","),
			dryRun: true,
		});
		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		for (const id of ids) {
			expect(result.message).toMatch(
				new RegExp(`${id}: .*quest-workspace/${id}/`),
			);
			expect(
				existsSync(workspace(id, "lab/results.csv")),
				`${workspace(id, "lab/results.csv")} is kept`,
			).toBe(true);
		}
		expect(result.message).not.toMatch(
			new RegExp(`${bareId}: .*quest-workspace`),
		);
		expect(result.message).toContain("undo brings back only");
		expect(result.message).toContain("attachments/");
	});

	it("tells the model in the tool's description that a sweep removes scratch", () => {
		const id: object = QUEST_PARAMETERS.properties.id;
		const said = "description" in id ? String(id.description) : "";
		expect(said).not.toContain("reversible");
		expect(said).toContain("scratch folder");
		expect(said).toContain("status and priority");
	});

	it("concludes the whole records and skips the rest, saying what to fix", async () => {
		const { status, put, sweep } = await batch(4);
		put(1, "lab/results.csv");
		put(3, "notes.txt");
		const result = await sweep("conclude");
		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect([0, 1, 2, 3].map(status)).toEqual([
			"concluded",
			"active",
			"concluded",
			"active",
		]);
		// Named, so the person can see which two went.
		expect(result.message).toMatch(
			/Autolysed 2 hyphae: QEST-\S+ \([^)]+\), QEST-\S+ \([^)]+\)\./,
		);
		expect(result.message).toContain("Skipped 2");
		expect(result.message).toMatch(
			/QEST-[^:]+:\n- lab is not part of the record/,
		);
		expect(result.message).toContain("- notes.txt is not part of the record");
	});

	it("refuses a batch with no whole record, changing nothing", async () => {
		const { status, put, sweep } = await batch(2);
		put(0, "lab/results.csv");
		put(1, "lab/results.csv");
		const result = await sweep("conclude");
		expect(result).toMatchObject({ ok: false });
		if (result.ok) return;
		expect(result.guidance).toContain("nothing was autolysed");
		expect([0, 1].map(status)).toEqual(["active", "active"]);
	});

	it("names what a dry run would skip and changes nothing", async () => {
		const { status, put, sweep } = await batch(2);
		put(1, "lab/results.csv");
		const result = await sweep("conclude", { dryRun: true });
		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain("would conclude 1 hypha");
		expect(result.message).toContain("Would skip 1 hypha");
		expect([0, 1].map(status)).toEqual(["active", "active"]);
	});

	it("retires untidy records as they stand", async () => {
		const { status, put, sweep } = await batch(2);
		put(1, "lab/results.csv");
		const result = await sweep("retire");
		expect(result).toMatchObject({ ok: true });
		expect([0, 1].map(status)).toEqual(["retired", "retired"]);
	});

	it("undoes only the hyphae the batch concluded", async () => {
		const { status, put, sweep } = await batch(3);
		put(1, "lab/results.csv");
		await sweep("conclude");
		const undone = await sweep("undo");
		expect(undone).toMatchObject({ ok: true });
		expect([0, 1, 2].map(status)).toEqual(["active", "active", "active"]);
	});

	it("holds a single hypha named by id to the same audit", async () => {
		const { state, ids, status, put } = await batch(2);
		put(0, "lab/results.csv");
		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id: ids[0],
		});
		expect(result).toMatchObject({ ok: false });
		expect(status(0)).toBe("active");
	});

	it("names the other machine where a hypha's sessions ran, whose scratch it can't remove", async () => {
		const { state, ids, sweep } = await twoQuests();
		const far = ids[0] ?? "";
		ranElsewhere(join(state.questsRoot, far));

		const result = await sweep("conclude");

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain("couldn't remove from here");
		expect(result.message).toContain(
			`${far}: Its scratch may remain on ${FAR_MACHINE}`,
		);
		expect(result.message).not.toContain(`${ids[1]}: Its scratch may remain`);
		expect(
			readFileSync(harnessLogPath(join(state.questsRoot, far)), "utf8"),
		).toContain(`may remain on ${FAR_MACHINE}`);
	});

	it("names in a dry run the other machine whose scratch it can't remove", async () => {
		const { state, ids } = await twoQuests();
		const far = ids[1] ?? "";
		ranElsewhere(join(state.questsRoot, far));

		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id: ids.join(","),
			dryRun: true,
		});

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain("these 2 scratch folders");
		expect(result.message).toContain(
			`${far}: Its scratch may remain on ${FAR_MACHINE}`,
		);
	});

	it("leaves standing the scratch of a hypha whose carry from this machine is owed a settle", async () => {
		const { state, ids, workspace, sweep } = await twoQuests();
		const [owed = "", other = ""] = ids;
		const tree = carriedAway(owed);

		const result = await sweep("conclude");

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		const whose = `Session ${CARRIED} was carried from this machine and 1 tree it left still stands here`;
		const [went = "", stayed = ""] = result.message.split(
			"\nWhat it left standing here:\n",
		);
		expect(went, "what went, under its own heading").toMatch(
			new RegExp(
				`What went with them, for good[^\\n]*:\\n- ${other}: Removed its scratch folder[^\\n]*$`,
			),
		);
		expect(stayed, "what stayed, apart from it").toMatch(
			new RegExp(`^- ${owed}: Left its scratch folder[^\\n]*: ${whose}`),
		);
		expect(
			existsSync(workspace(owed, "lab/results.csv")),
			`${workspace(owed, "lab/results.csv")} is kept`,
		).toBe(true);
		expect(existsSync(tree), `${tree} is kept`).toBe(true);
		expect(
			existsSync(workspace(other, "lab/results.csv")),
			`${workspace(other, "lab/results.csv")} is removed`,
		).toBe(false);
		expect(
			readFileSync(harnessLogPath(join(state.questsRoot, owed)), "utf8"),
		).toContain(whose);
	});

	it("names in a dry run the scratch folder it would leave standing for a carry's settle", async () => {
		const { state, ids } = await twoQuests();
		const [owed = "", other = ""] = ids;
		carriedAway(owed);

		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id: ids.join(","),
			dryRun: true,
		});

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain("it also removes this scratch folder");
		expect(result.message).toMatch(
			new RegExp(`removes this scratch folder[^]*\\n  ${other}: `),
		);
		expect(result.message).toMatch(
			new RegExp(
				`What it leaves standing here:\\n  ${owed}: .*quest-workspace/${owed}/: Session ${CARRIED} was carried from this machine and 1 tree it left still stands here`,
			),
		);
	});

	it("names the other machine when the hypha this session extends concludes", async () => {
		const { state } = await twoQuests();
		if (!state.questDir) throw new Error("no hypha was loaded");
		ranElsewhere(state.questDir);

		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id: state.questId ?? "",
		});

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain(
			`Its scratch may remain on ${FAR_MACHINE}`,
		);
	});

	it("leaves the scratch standing for a carry's settle when the hypha this session extends concludes", async () => {
		const { state, workspace } = await twoQuests();
		const id = state.questId ?? "";
		carriedAway(id);

		const result = await handle(state, fakePi(), fakeCtx(root), {
			action: "conclude",
			id,
		});

		expect(result).toMatchObject({ ok: true });
		if (!result.ok) return;
		expect(result.message).toContain("Left its scratch folder");
		expect(result.message).toContain(
			`Session ${CARRIED} was carried from this machine and 1 tree it left still stands here`,
		);
		expect(
			existsSync(workspace(id, "lab/results.csv")),
			`${workspace(id, "lab/results.csv")} is kept`,
		).toBe(true);
	});

	it("reaps the scratch each hypha recorded before workspaces", async () => {
		const { state, ids, sweep } = await twoQuests();
		const scratch = ids.map((id) =>
			ensureQuestScratchDir(join(state.questsRoot, id), id, null),
		);
		const result = await sweep("conclude");
		expect(result).toMatchObject({ ok: true });
		for (const [i, id] of ids.entries()) {
			expect(existsSync(scratch[i] ?? ""), `${scratch[i]} is removed`).toBe(
				false,
			);
			const readme = readFileSync(
				join(state.questsRoot, id, "README.md"),
				"utf8",
			);
			expect(readme).not.toContain("scratchDir");
		}
	});
});
