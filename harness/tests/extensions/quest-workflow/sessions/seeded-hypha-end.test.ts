/**
 * A hypha a sprout's start made goes as abandoned when its session
 * quits, where a cell asked the start and nothing was written under
 * it: driven through session_start and session_shutdown as pi runs
 * them, against a stand-in for the machine's node.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it } from "vitest";
import type { BudgetKeeper } from "../../../../extensions/quest-workflow/budget.ts";
import {
	readRecord,
	saveRecord,
} from "../../../../extensions/quest-workflow/sessions/records.ts";
import { removeSignalStamp } from "../../../../extensions/quest-workflow/sessions/signal-stamp.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { followSessionLife } from "../../../../extensions/quest-workflow/wiring/session.ts";
import {
	defaultWorkspaceRoot,
	workspaceDirOf,
} from "../../../../extensions/quest-workflow/workspace.ts";
import { addAliasesToQuest } from "../../../../lib/core/quest/front-matter.ts";
import { withSession } from "../../../../lib/core/session/index.ts";
import { forgetWanted, noteWanted } from "../../../../lib/guardian/wanted.ts";
import {
	automatedText,
	START_WORDS_REASON,
} from "../../../../lib/internal/automated.ts";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../lib/internal/quest/discovery/discovery.ts";
import { appendJourneyByPath } from "../../../../lib/internal/quest/documents/append-journey.ts";
import { parseQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import { questJourneyLines } from "../../../../lib/internal/quest/documents/journey.ts";
import { KEPT_SEED } from "../../../../lib/internal/quest/sessions/kept-seed.ts";
import { sayLine } from "../../../../lib/internal/quest/sessions/lines-said.ts";
import { markSignalled } from "../../../../lib/internal/quest/sessions/session-registry.ts";
import { addTreeToQuest } from "../../../../lib/internal/quest/workspace/trees.ts";
import { runStarted } from "../../../../lib/internal/session/first-prompt.ts";
import { PARKING } from "../../../../lib/internal/session/park.ts";
import { START_HANDED } from "../../../../lib/internal/session/person-behind.ts";
import {
	clearRefTypes,
	registerBuiltinRefTypes,
} from "../../../../lib/refs/index.ts";
import { socketFolder } from "../../../setup/temp-root.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard } from "../_helpers.ts";

const SEED = "QUEST_WORKFLOW_SPROUT";
const PROSE = "QUEST_WORKFLOW_FIRST_TEXT";
const SESSION = "sess-seeded";
const CELL = "C7TON6";

const envGuard = createEnvGuard();
let tmpRoot: string;
let savedHome: string | undefined;
let savedCache: string | undefined;
/** The session's own ties, which would reach its live mesh, host and node. */
const TIES = /^(PI_|MYCELIUM_|XDG_STATE_HOME$)/u;
let savedTies: [string, string][] = [];
/** A stand-in for the machine's node, closed after each test. */
let node: Server | undefined;
/** Where that node's socket lies, short enough to be listened on. */
let sockets = "";

beforeEach(() => {
	registerBuiltinRefTypes();
	envGuard.enter();
	// Made before the ties go, the run's short folder being named by one.
	sockets = socketFolder("she-");
	savedTies = Object.entries(process.env).flatMap(([name, value]) =>
		TIES.test(name) && value !== undefined && value !== "off"
			? [[name, value] as [string, string]]
			: [],
	);
	for (const [name] of savedTies) delete process.env[name];
	tmpRoot = mkdtempSync(join(tmpdir(), "seeded-end-"));
	savedHome = process.env.HOME;
	savedCache = process.env.XDG_CACHE_HOME;
	process.env.HOME = tmpRoot;
	process.env.XDG_CACHE_HOME = join(tmpRoot, "cache");
	clearDiscoveryCache();
	runStarted();
});

afterEach(async () => {
	// A session with a window listens for the signals that take it away.
	removeSignalStamp();
	// What a test held for the person's word is kept by the process.
	forgetWanted(contextWith([]) as ExtensionContext);
	const serving = node;
	node = undefined;
	if (serving) await new Promise((closed) => serving.close(closed));
	rmSync(sockets, { recursive: true, force: true });
	if (savedHome !== undefined) process.env.HOME = savedHome;
	else delete process.env.HOME;
	if (savedCache !== undefined) process.env.XDG_CACHE_HOME = savedCache;
	else delete process.env.XDG_CACHE_HOME;
	delete process.env[SEED];
	delete process.env[PROSE];
	clearDiscoveryCache();
	for (const [name, value] of savedTies) process.env[name] = value;
	rmSync(tmpRoot, { recursive: true, force: true });
	envGuard.leave();
	clearRefTypes();
});

/** What a node says of a start a cell asked, with nobody behind it. */
const cellAsked = (): Record<string, unknown> => ({
	at: Date.now() - 1000,
	by: { cell: CELL },
	asked_of: { address: CELL, at: Date.now() - 1000 },
});

/** Serve `said` as the node's answer of who started this process's hold. */
async function nodeSays(said: () => Record<string, unknown>): Promise<void> {
	const socket = join(sockets, "worker.sock");
	const serving = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", () => {
			client.write(`${JSON.stringify({ Ok: { StartedOwn: said() } })}\n`);
		});
	});
	node = serving;
	await new Promise<void>((listening) => serving.listen(socket, listening));
	process.env.MYCELIUM_WORKER_SOCKET = socket;
}

/**
 * The context of a session in a window, which is the kind that keeps a
 * record of how it ended, its log holding `entries`.
 */
function contextWith(entries: readonly unknown[]): unknown {
	return {
		cwd: tmpRoot,
		hasUI: true,
		isIdle: () => true,
		ui: new Proxy({}, { get: () => () => undefined }),
		sessionManager: {
			getSessionId: () => SESSION,
			getSessionFile: () => undefined,
			isPersisted: () => true,
			getEntries: () => entries,
			getBranch: () => entries,
		},
	};
}

/** A session a sprout started, on the hypha its start made. */
interface Sprouted {
	readonly pi: FakePi;
	/** The hypha its start made. */
	readonly id: string;
	/** That hypha's folder. */
	readonly dir: string;
	/** Its log as it stands: what its start kept, and its first turn. */
	readonly log: unknown[];
	/** End it for `reason`, as pi's shutdown does. */
	readonly ends: (reason?: string) => Promise<void>;
	/** The hypha's status, as its README says it now. */
	readonly status: () => string | undefined;
}

/** Start a session from a seed, as its node does, and let it make its hypha. */
async function sprout(seed: Record<string, unknown> = {}): Promise<Sprouted> {
	const raw = JSON.stringify({ v: 1, words: "the work", id: "S70", ...seed });
	process.env[SEED] = raw;
	process.env[PROSE] = "the node's prose";
	const pi = fakePi();
	const state = createQuestState({ questsRoot: join(tmpRoot, "hyphae") });
	const budgets = { keep: async () => undefined, forget: () => undefined };
	followSessionLife(pi, state, budgets as unknown as BudgetKeeper, undefined);
	const [start] = pi.recorded.handlers.get("session_start") ?? [];
	const [shutdown] = pi.recorded.handlers.get("session_shutdown") ?? [];
	await withSession(SESSION, async () => {
		await start?.(
			{ type: "session_start", reason: "startup" },
			contextWith([]),
		);
	});
	const id = state.questId;
	if (!id) throw new Error("the sprout made no hypha");
	clearDiscoveryCache();
	const dir = discoverQuests(state.questsRoot).index.quests.get(id)?.dir;
	if (!dir) throw new Error(`no folder for ${id}`);
	const log: unknown[] = [
		{
			type: "custom",
			customType: START_HANDED,
			data: { files: false, later: [] },
		},
		{
			type: "custom",
			customType: KEPT_SEED,
			data: { session: SESSION, seed: raw },
		},
		{
			type: "message",
			message: {
				role: "user",
				content: automatedText(START_WORDS_REASON, "the sprout's first words"),
			},
		},
		{ type: "message", message: { role: "assistant", content: "ready" } },
	];
	return {
		pi,
		id,
		dir,
		log,
		ends: async (reason = "quit") => {
			await withSession(SESSION, async () => {
				await shutdown?.(
					{ type: "session_shutdown", reason },
					contextWith(log),
				);
			});
			clearDiscoveryCache();
		},
		status: () =>
			parseQuestFrontMatter(readFileSync(join(dir, "README.md"), "utf8"))
				?.frontMatter.status,
	};
}

it("retires the hypha its start made when a cell asked it, nothing was written and it quits", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();

	await made.ends();

	expect(made.status(), "abandoned, never landed").toBe("retired");
	const readme = readFileSync(join(made.dir, "README.md"), "utf8");
	const journey = questJourneyLines(made.dir, readme).join("\n");
	expect(journey, "which session quit").toContain(`session ${SESSION} quit`);
	expect(journey, "and that nothing was written").toContain(
		"nothing was written under it",
	);
});

it.each([
	["a reload", "reload"],
	["a swap to another conversation", "new"],
])("leaves it at %s", async (_, reason) => {
	await nodeSays(cellAsked);
	const made = await sprout();

	await made.ends(reason);

	expect(made.status()).toBe("active");
});

it("leaves it at a park", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();
	made.pi.events.emit(PARKING, { session: SESSION, addresses: [] });

	await made.ends();

	expect(made.status()).toBe("active");
});

it("leaves it where a signal took the session away", async () => {
	await nodeSays(() => {
		// The signal's own listener stamps the record before any answer comes.
		const record = readRecord(SESSION);
		if (record) saveRecord(markSignalled(record, new Date()));
		return cellAsked();
	});
	const made = await sprout();

	await made.ends();

	expect(readRecord(SESSION)?.endReason).toBe("signalled");
	expect(made.status()).toBe("active");
});

it.each<[string, () => Record<string, unknown>]>([
	[
		"the person asked its start",
		() => ({
			...cellAsked(),
			asked: {
				by: "person",
				at: Date.now() - 1000,
				words: "a".repeat(64),
				from: "kestrel",
			},
		}),
	],
	[
		"the cell that asked said the person was behind it",
		() => ({ ...cellAsked(), behind: true }),
	],
	["its node names no cell that asked", () => ({ at: Date.now() - 1000 })],
])("leaves it where %s", async (_, said) => {
	await nodeSays(said);
	const made = await sprout();

	await made.ends();

	expect(made.status()).toBe("active");
});

it("leaves it where no node can be asked who started it", async () => {
	const made = await sprout();

	await made.ends();

	expect(made.status()).toBe("active");
});

it("leaves it where its log holds a line of the person's", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();
	made.log.push({
		type: "message",
		message: { role: "user", content: "carry on with the second part" },
	});

	await made.ends();

	expect(made.status()).toBe("active");
});

it.each(["retire", "conclude"])(
	"leaves it where a %s of it waits on the person's word",
	async (act) => {
		await nodeSays(cellAsked);
		const made = await sprout();
		// As the seal's guard holds the act its session tried.
		noteWanted(
			contextWith(made.log) as ExtensionContext,
			`seal:${act}:${made.id}`,
			`${act} of the hypha its start made`,
			Date.now(),
		);

		await made.ends();

		expect(made.status()).toBe("active");
	},
);

it.each<[string, (made: Sprouted) => void]>([
	[
		"a Journey entry",
		(made) => appendJourneyByPath(made.dir, "Read the first file."),
	],
	[
		"an attachment",
		(made) => {
			mkdirSync(join(made.dir, "attachments"), { recursive: true });
			writeFileSync(join(made.dir, "attachments", "notes.md"), "found\n");
		},
	],
	[
		"a document",
		(made) => {
			mkdirSync(join(made.dir, "plans"), { recursive: true });
			writeFileSync(join(made.dir, "plans", "PLAN-20261216-AAAAAA.md"), "x\n");
		},
	],
	[
		"a file in its scratch folder",
		(made) => {
			const scratch = workspaceDirOf(defaultWorkspaceRoot(), made.id) ?? "";
			mkdirSync(join(scratch, "tmp", "run"), { recursive: true });
			writeFileSync(join(scratch, "tmp", "run", "out.log"), "ran\n");
		},
	],
	[
		"a tree",
		(made) => {
			addTreeToQuest(made.dir, {
				path: join(tmpRoot, "tree"),
				providerId: "git-worktree",
				origin: "scaffolded",
			});
		},
	],
	[
		"an alias of its own",
		(made) => {
			addAliasesToQuest(made.dir, [{ type: "github-pr", value: "o/r#7" }]);
		},
	],
])("leaves it where it holds %s", async (_, write) => {
	await nodeSays(cellAsked);
	const made = await sprout();
	write(made);

	await made.ends();

	expect(made.status()).toBe("active");
});

it("leaves it where another session is on it", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();
	const readme = join(made.dir, "README.md");
	const other = [
		"sessions:",
		"  - id: sess-other",
		"    cwd: /somewhere",
		"    started: 2026-12-16T00:00:00.000Z",
		"    status: detached",
	].join("\n");
	const text = readFileSync(readme, "utf8");
	// Wherever its own session is listed, another joins the list.
	writeFileSync(
		readme,
		text.includes("sessions: []")
			? text.replace("sessions: []", other)
			: text.replace("sessions:", other),
	);

	await made.ends();

	expect(made.status()).toBe("active");
});

it("goes still where its session's harness said its word of the person's lines", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();
	sayLine(made.dir, { id: SESSION, instance: "p1", word: "never" });

	await made.ends();

	expect(made.status()).toBe("retired");
});

it("goes still where it holds only its scratch folder's empty folders and the link its seed named", async () => {
	await nodeSays(cellAsked);
	const made = await sprout();
	const scratch = workspaceDirOf(defaultWorkspaceRoot(), made.id) ?? "";
	mkdirSync(join(scratch, "tmp", "jiti"), { recursive: true });
	addAliasesToQuest(made.dir, [{ type: "github-pr", value: "o/r#7" }]);
	// The seed its log keeps is the one that names the link.
	made.log[1] = {
		type: "custom",
		customType: KEPT_SEED,
		data: {
			session: SESSION,
			seed: JSON.stringify({
				v: 1,
				words: "the work",
				id: "S70",
				link: "https://github.com/o/r/pull/7",
			}),
		},
	};

	await made.ends();

	expect(made.status()).toBe("retired");
});
