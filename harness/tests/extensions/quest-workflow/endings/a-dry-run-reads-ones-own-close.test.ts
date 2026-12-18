/**
 * A dry run of closing the hypha a session extends reads the close
 * and changes nothing.
 *
 * Five times in five sessions on one cloud machine in a day, a
 * session asked `autolyse` with `dryRun` of its own hypha and was
 * refused: only a sweep of hyphae it didn't extend previewed. Each
 * wanted to read, before it closed, what the close removes, since
 * files another cell still reads may lie in what goes.
 *
 * So the dry run answers: the scratch folder and the temporary folder
 * by path and whether each holds anything, each tree and the work it
 * holds, each document and the stage it would be left at, and what
 * would refuse the close, in the words the close itself says. Nothing
 * on disk moves, no row is raised and no provider is asked.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import { questWorkspace } from "../../../../lib/core/internal/quest/workspace.ts";
import { unmarked } from "../../../../lib/core/quest/verbs/shared.ts";
import { heldActs } from "../../../../lib/guardian/wanted.ts";
import { questWorkspacesRoot } from "../../../../lib/internal/quest/workspace/workspace-root.ts";
import { aHomeEachCase } from "../../support/held-rows.ts";
import { refused, succeeded } from "../_helpers.ts";
import { fixture, questWithTrees } from "../support/sealed-trees.ts";
import { theirSession } from "../support/their-session.ts";

/** How every dry run of a close ends. */
const NOTHING_DONE = "This was a dry run: nothing was done.";

aHomeEachCase("own-close-dry-home-");

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "own-close-dry-"));
	vi.stubEnv("XDG_CACHE_HOME", join(root, "cache"));
	vi.stubEnv("PI_QUEST_WORKSPACES", "");
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

/** Every file, folder and link under `dir`, each with what it holds. */
function everythingUnder(dir: string): Record<string, string> {
	const found: Record<string, string> = {};
	const walk = (at: string) => {
		for (const name of readdirSync(at).sort()) {
			const path = join(at, name);
			const is = lstatSync(path);
			if (is.isSymbolicLink()) found[path] = `link to ${readlinkSync(path)}`;
			else if (is.isDirectory()) {
				found[path] = "folder";
				walk(path);
			} else if (is.isFile()) found[path] = readFileSync(path, "utf8");
		}
	};
	if (existsSync(dir)) walk(dir);
	return found;
}

/** What a verb answered, as the session reads it. */
const said = (result: Awaited<ReturnType<typeof handle>>) =>
	result.ok ? result.message : result.guidance;

/**
 * A hypha a session made and extends with nothing of it open: a plan
 * being fruited whose one item is ticked, a scratch folder that holds
 * `scratch` and an empty temporary folder in it.
 */
async function ownHypha(scratch: readonly string[] = ["trace.jsonl"]) {
	const { state, ctx, act, row } = theirSession(root, [], true);
	succeeded(await act({ action: "create", title: "Calm Water" }));
	const id = state.questId ?? "";
	const dir = state.questDir ?? "";
	succeeded(await act({ action: "think", kind: "plan", note: "scope" }));
	succeeded(await act({ action: "draft", title: "The plan" }));
	const plan = String(state.documentId);
	const text = readFileSync(state.documentPath ?? "", "utf8");
	writeFileSync(
		state.documentPath ?? "",
		`${text.slice(0, text.indexOf("\n---\n") + 5)}# The plan\n\n## Work\n\n- [x] done item\n`,
	);
	succeeded(await act({ action: "build" }));
	const folders = questWorkspace(questWorkspacesRoot(), id);
	mkdirSync(folders.tmp, { recursive: true });
	for (const name of scratch) writeFileSync(join(folders.dir, name), "kept");
	const dry = (action: "conclude" | "retire" = "conclude", reason?: string) =>
		act({ action, id, dryRun: true, ...(reason ? { reason } : {}) });
	return { state, ctx, act, row, id, dir, plan, folders, dry };
}

describe("a dry run of autolysing the hypha a session extends", () => {
	it("answers, and leaves every file, folder and record as it was", async () => {
		const { state, dry, folders } = await ownHypha();
		const home = process.env.HOME ?? "";
		const before = [everythingUnder(root), everythingUnder(home)];

		const answer = succeeded(await dry());

		expect(answer.message.split("\n").at(-1)).toBe(NOTHING_DONE);
		expect([everythingUnder(root), everythingUnder(home)]).toEqual(before);
		expect(state.questStatus).toBe("active");
		expect(existsSync(folders.dir), "its scratch folder stands").toBe(true);
	});

	it("says the scratch and temporary folders by path and whether each holds anything", async () => {
		const { dry, folders } = await ownHypha(["trace.jsonl", "run.log"]);

		const answer = said(await dry());

		expect(answer).toContain(
			`Its scratch folder, ${folders.dir}, holds 3 entries and would be removed whole.`,
		);
		expect(answer).toContain(
			`Its temporary folder, ${folders.tmp}, holds nothing and would go with it.`,
		);
	});

	it("says no scratch folder stands where none does", async () => {
		const { dry, folders } = await ownHypha();
		rmSync(folders.dir, { recursive: true });

		expect(said(await dry())).toContain(
			`No scratch folder stands at ${folders.dir}, and no temporary folder at ${folders.tmp}.`,
		);
	});

	it("says each document and the stage it would be left at", async () => {
		const { act, dry, plan, state } = await ownHypha();
		succeeded(await act({ action: "think", kind: "research", note: "why" }));
		succeeded(await act({ action: "draft", title: "The reading" }));
		const research = String(state.documentId);
		succeeded(await act({ action: "conclude", id: research }));

		const answer = said(await dry());

		expect(answer).toContain(
			`- ${plan}, a plan, is fruiting and would be left sporulated.`,
		);
		expect(answer).toContain(
			`- ${research}, a research, is sporulated and would stay so.`,
		);
		expect(said(await dry("retire", "given up"))).toContain(
			`- ${plan}, a plan, is fruiting and would be left aborted.`,
		);
	});

	it("says the status and the growth its record would be left at", async () => {
		const { dry } = await ownHypha();

		expect(said(await dry())).toContain(
			"Its record would go from growing to autolysed, and its growth from vegetative to latent.",
		);
	});

	it("says what would refuse the close in the close's own words", async () => {
		const { act, dry, dir, id, state } = await ownHypha();
		writeFileSync(join(dir, "stray.log"), "raw data in the record");

		const answer = said(await dry());
		const real = refused(await act({ action: "conclude", id }));

		expect(real.guidance).toContain("record is not whole yet");
		expect(answer).toContain(
			`Run for real with no \`reason\` it would be refused in these words: ${unmarked(real.guidance)}`,
		);
		expect(state.questStatus).toBe("active");
	});

	it("says a regress needs its reason, as the regress would", async () => {
		const { act, dry, id } = await ownHypha();

		const answer = succeeded(await dry("retire"));
		const real = refused(await act({ action: "retire", id }));

		expect(answer.message).toContain(unmarked(real.guidance));
		expect(answer.message.split("\n").at(-1)).toBe(NOTHING_DONE);
	});

	it("says nothing would refuse it where nothing would", async () => {
		const { dry } = await ownHypha();

		expect(said(await dry())).toContain("Nothing read here would refuse it.");
	});

	it("names no hypha the session doesn't extend", async () => {
		const { act, dry, id } = await ownHypha();
		succeeded(await act({ action: "unload" }));

		// A sweep's preview, as it was.
		const answer = said(await dry());

		expect(answer).not.toContain(NOTHING_DONE);
		expect(answer).toContain(id);
	});
});

describe("a dry run of autolysing a hypha of the person's with something open", () => {
	/** A hypha they asked for, with one item of its plan unchecked. */
	async function theirs() {
		const { state, ctx, act, row } = theirSession(root, ["make it so"], true);
		succeeded(await act({ action: "create", title: "Calm Water" }));
		await act({ action: "think", kind: "plan", note: "scope" });
		await act({ action: "draft", title: "The plan" });
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [ ] open item\n",
		);
		const id = state.questId ?? "";
		return { state, ctx, act, row, id, dir: state.questDir ?? "" };
	}

	it("says the words that hold it, and raises no row", async () => {
		const { act, row, id, state } = await theirs();

		const answer = succeeded(
			await act({ action: "conclude", id, dryRun: true, reason: "soon" }),
		);

		expect(answer.message).toContain(
			"it has 1 item of its plan unchecked, so this session's word alone doesn't autolyse it.",
		);
		expect(row(), "a dry run raised a row").toBeUndefined();
		expect(state.questStatus).toBe("active");
		expect(answer.message.split("\n").at(-1)).toBe(NOTHING_DONE);
	});

	it("holds no act for a yes they type, where the session has a window", async () => {
		const { act, ctx, id } = await theirs();
		(ctx as { hasUI: boolean }).hasUI = true;

		succeeded(
			await act({ action: "conclude", id, dryRun: true, reason: "soon" }),
		);

		expect(heldActs(ctx)).toEqual([]);
	});

	it("leaves a row the close raised standing once nothing is open", async () => {
		const { act, row, id, state } = await theirs();
		refused(await act({ action: "conclude", id, reason: "soon" }));
		const raised = row();
		expect(raised, "the close raised its row").toBeDefined();
		writeFileSync(
			state.documentPath ?? "",
			"# The plan\n\n## Work\n- [x] open item\n",
		);

		const answer = said(await act({ action: "conclude", id, dryRun: true }));

		expect(answer).toContain("Nothing read here would refuse it.");
		expect(row(), "a dry run lowered the row").toEqual(raised);
	});

	it("says what the close itself is then told, word for word", async () => {
		const { act, id } = await theirs();

		const answer = said(await act({ action: "conclude", id, dryRun: true }));
		const real = refused(await act({ action: "conclude", id }));

		expect(answer).toContain(unmarked(real.guidance));
	});

	it("writes nothing in its Journey and keeps none of its items as unchecked at a refusal", async () => {
		const { act, id, dir, state } = await theirs();
		const before = everythingUnder(dir);

		await act({ action: "conclude", id, dryRun: true });

		expect(everythingUnder(dir)).toEqual(before);
		// Reworded since, the item is no item unchecked at a refusal.
		writeFileSync(state.documentPath ?? "", "# The plan\n\n## Work\nDone.\n");
		const sealed = succeeded(await act({ action: "conclude", id }));
		expect(sealed.message).not.toContain("reworded");
	});

	it("holds a regress in the regress's words, and raises no row", async () => {
		const { act, row, id, state } = await theirs();

		const answer = succeeded(
			await act({ action: "retire", id, dryRun: true, reason: "given up" }),
		);

		expect(answer.message).toContain(
			"so this session's word alone doesn't regress it.",
		);
		expect(row(), "a dry run raised a row").toBeUndefined();
		expect(state.questStatus).toBe("active");
	});
});

describe("a dry run of autolysing a hypha that cut a tree", () => {
	beforeEach(() => {
		vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
		vi.stubEnv("XDG_CACHE_HOME", join(fixture.root, "cache"));
	});

	/** Make the folder at `path` a repository holding one commit. */
	function committed(path: string) {
		const git = (...args: string[]) =>
			spawnSync("git", ["-C", path, ...args], { encoding: "utf8" });
		git("init", "-q");
		writeFileSync(join(path, "kept.txt"), "kept");
		git("add", "kept.txt");
		git(
			"-c",
			"user.name=Test",
			"-c",
			"user.email=test@example.com",
			"-c",
			"commit.gpgsign=false",
			"commit",
			"-qm",
			"keep",
		);
	}

	it("names the tree and the work it holds, and asks no provider to release it", async () => {
		const { state, act, asked, path } = await questWithTrees();
		committed(path);
		writeFileSync(join(path, "by-hand.txt"), "not committed");
		const id = state.questId ?? "";

		const answer = succeeded(
			await act({ action: "conclude", id, dryRun: true }),
		);

		expect(answer.message).toContain(
			`- ${path}: it holds uncommitted work; its provider would be asked to release it, told its work has ended.`,
		);
		expect(asked, "a provider was asked to release").toEqual([]);
		expect(readFileSync(join(path, "by-hand.txt"), "utf8")).toBe(
			"not committed",
		);
		expect(state.questStatus).toBe("active");
	});

	it("says the commits no remote holds", async () => {
		const { state, act, path } = await questWithTrees();
		committed(path);

		const answer = said(
			await act({ action: "conclude", id: state.questId ?? "", dryRun: true }),
		);

		expect(answer).toContain(`- ${path}: 1 commit on it is on no remote;`);
	});

	it("says a tree a session of the hypha stands in would be left, with why", async () => {
		const { state, act, attach, path, asked } = await questWithTrees();
		await attach("sess-2");

		const answer = said(
			await act({ action: "conclude", id: state.questId ?? "", dryRun: true }),
		);

		expect(answer).toContain(`- ${path}: `);
		expect(answer).toContain("it would be left standing:");
		expect(answer).toContain("sess-2");
		expect(asked).toEqual([]);
	});
});
