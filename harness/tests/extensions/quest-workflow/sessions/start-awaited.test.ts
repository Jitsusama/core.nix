/**
 * A session that ends for its own start to follow is left listed as it
 * stands, by every road its end takes; its start writes it once, and a
 * start that never comes is detached by the next session to start.
 */
import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BudgetKeeper } from "../../../../extensions/quest-workflow/budget.ts";
import { captureSessionIdentity } from "../../../../extensions/quest-workflow/lifecycle.ts";
import { trackSession } from "../../../../extensions/quest-workflow/session-registry.ts";
import { readRecord } from "../../../../extensions/quest-workflow/sessions/records.ts";
import {
	installSignalStamp,
	removeSignalStamp,
	setSignalStampSession,
} from "../../../../extensions/quest-workflow/sessions/signal-stamp.ts";
import {
	awaitStart,
	endsForItsStart,
	releaseAtEnd,
	releaseStartsThatNeverCame,
	restartAsked,
	restartOver,
	START_COMES_WITHIN_MS,
	startAwaited,
	startCame,
	startsAwaitedDir,
} from "../../../../extensions/quest-workflow/sessions/start-awaited.ts";
import {
	createQuestState,
	type QuestState,
} from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	followSessionLife,
	recordHere,
} from "../../../../extensions/quest-workflow/wiring/session.ts";
import { attachSessionInQuestDir } from "../../../../lib/core/quest/sessions.ts";
import { sessionStamp } from "../../../../lib/core/session/host.ts";
import {
	type Host,
	type HostedState,
	installHost,
	type LaunchHints,
	releaseSession,
	SESSION_STAMP_EVENT,
	withSession,
} from "../../../../lib/core/session/index.ts";
import { tickedOwnerNow } from "../../../../lib/internal/process-ticks.ts";
import { clearDiscoveryCache } from "../../../../lib/internal/quest/discovery/discovery.ts";
import {
	PARK_UNDONE,
	PARKING,
	RESTART_ASK,
	type RestartAsk,
} from "../../../../lib/internal/session/park.ts";
import { SOCKET_NAMES_ENV } from "../../../../lib/internal/socket-name.ts";
import { parseQuestFrontMatter } from "../../../../lib/quest/index.ts";
import { type FakePi, fakePi } from "../../../support/fake-pi.ts";
import { succeeded } from "../_helpers.ts";

/**
 * When the machine says it booted, for a case that sets it: a start
 * reads the machine's own, and one that runs moments after a boot
 * would find no start late.
 */
const boot = vi.hoisted((): { at: number | undefined } => ({ at: undefined }));
vi.mock("../../../../lib/internal/machine/booted.ts", async (original) => {
	const real =
		await original<
			typeof import("../../../../lib/internal/machine/booted.ts")
		>();
	return {
		...real,
		machineBooted: (read?: () => string) => boot.at ?? real.machineBooted(read),
	};
});

let root: string;
/** The log the session under test runs on, and another. */
let log: string;
let other: string;

/** A session's context: `id`, running on `on`, with a screen or none. */
const context = (id: string, on: string | undefined, hasUI = false) =>
	({
		cwd: root,
		hasUI,
		isIdle: () => true,
		ui: new Proxy({}, { get: () => () => undefined }),
		sessionManager: {
			getSessionId: () => id,
			getSessionFile: () => on,
			isPersisted: () => true,
			getEntries: () => [],
			getBranch: () => [],
		},
	}) as unknown as Parameters<typeof handle>[2];

const budgets = {
	keep: async () => undefined,
	forget: () => undefined,
} as unknown as BudgetKeeper;

/** What a hypha's README lists of `id`. */
function listed(questDir: string | null, id: string) {
	const doc = parseQuestFrontMatter(
		readFileSync(join(questDir ?? "", "README.md"), "utf8"),
	);
	if (!doc) throw new Error("no hypha to read");
	return doc.frontMatter.sessions.find((s) => s.id === id);
}

/** The README's bytes, so a case can say nothing wrote it. */
const readme = (questDir: string | null): string =>
	readFileSync(join(questDir ?? "", "README.md"), "utf8");

/** A hypha made by session `id`, which is then listed on it, active. */
async function hyphaOf(
	id: string,
	pi: FakePi = fakePi(),
	hasUI = false,
): Promise<QuestState> {
	const state = createQuestState({ questsRoot: join(root, "quests") });
	succeeded(
		await handle(state, pi, context(id, log, hasUI), {
			action: "create",
			title: `Held by ${id}`,
		}),
	);
	expect(listed(state.questDir, id)?.status, "listed at its making").toBe(
		"active",
	);
	return state;
}

/**
 * A start's own ties, which would reach this machine's live mesh, host
 * and node: a start on a hypha asks its node to share it. A switch the
 * suite set off stays, since deleting it turns its reach on.
 */
const TIES = /^(PI_|MYCELIUM_)/u;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "start-awaited-"));
	for (const [name, value] of Object.entries(process.env)) {
		if (TIES.test(name) && name !== SOCKET_NAMES_ENV && value !== "off")
			vi.stubEnv(name, undefined);
	}
	vi.stubEnv("HOME", root);
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	log = join(root, "logs", "a.jsonl");
	other = join(root, "logs", "rolled.jsonl");
	clearDiscoveryCache();
});
afterEach(() => {
	boot.at = undefined;
	for (const id of ["a", "b", "tab", "aaaaaa"]) restartOver(id);
	clearDiscoveryCache();
	vi.restoreAllMocks();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

describe("a conversation its host holds", () => {
	let uninstall: (() => void) | undefined;
	const states = new Map<string, HostedState>();
	const hints = new Map<string, LaunchHints>();

	beforeEach(async () => {
		const owner = await tickedOwnerNow();
		if (!owner) throw new Error("test process has no identity");
		states.set("a", "busy");
		states.set("b", "idle");
		const host: Host = {
			kind: "pi-durable",
			key: "start-awaited-host",
			owner,
			holds: (id) => states.get(id),
			env: () => {
				throw new Error("no environment needed");
			},
			hints: (id) => {
				const found = hints.get(id) ?? {};
				hints.delete(id);
				return found;
			},
			close: (id) => {
				states.delete(id);
			},
			stamp: vi.fn(),
		};
		uninstall = installHost(host);
	});
	afterEach(() => {
		releaseSession("a");
		releaseSession("b");
		uninstall?.();
		states.clear();
		hints.clear();
	});

	/** pi's shutdown of `id` for `reason`, as quest-workflow answers it. */
	async function shutDown(
		pi: FakePi,
		id: string,
		on: string | undefined,
		reason = "quit",
	): Promise<void> {
		const [shutdown] = pi.recorded.handlers.get("session_shutdown") ?? [];
		if (!shutdown) throw new Error("quest-workflow follows no shutdown");
		await withSession(id, async () => {
			await shutdown({ type: "session_shutdown", reason }, context(id, on));
		});
	}

	/** A session `a` on a hypha, its life followed and its record kept. */
	async function followed(): Promise<{ pi: FakePi; state: QuestState }> {
		const pi = fakePi();
		const state = await withSession("a", () => hyphaOf("a", pi));
		withSession("a", () =>
			trackSession({
				sessionId: "a",
				cwd: root,
				...captureSessionIdentity(),
			}),
		);
		followSessionLife(pi, state, budgets, undefined);
		return { pi, state };
	}

	it("leaves a seat that quits for its own start listed as it stands, and awaits the start", async () => {
		const { pi, state } = await followed();
		const before = readme(state.questDir);
		const was = listed(state.questDir, "a");

		// As a seat starting again for a harness laid says it, then quits.
		const ask: RestartAsk = {
			session: "a",
			sessionFile: log,
			restarting: true,
		};
		pi.events.emit(RESTART_ASK, ask);
		pi.events.emit(PARKING, { session: "a", addresses: [] });
		await shutDown(pi, "a", log);

		expect(readme(state.questDir), "its end wrote nothing").toBe(before);
		expect(listed(state.questDir, "a")?.status).toBe("active");
		expect(readRecord("a")?.endReason, "this machine's record").toBe("parked");
		expect(startAwaited("a")).toMatchObject({
			session: "a",
			instanceId: was?.instanceId,
			questDir: state.questDir,
		});
	});

	it("leaves it listed when whoever starts it again answers after the ask is heard", async () => {
		const { pi, state } = await followed();
		// The park watch answers on the bus, after quest-workflow's listener.
		pi.events.on(RESTART_ASK, (data) => {
			(data as RestartAsk).restarting = true;
		});

		pi.events.emit(RESTART_ASK, { session: "a", sessionFile: log });
		pi.events.emit(PARKING, { session: "a", addresses: [] });
		await shutDown(pi, "a", log);

		expect(listed(state.questDir, "a")?.status).toBe("active");
		expect(startAwaited("a")?.session).toBe("a");
	});

	it("detaches at a quit after its start again was taken back", async () => {
		const { pi, state } = await followed();
		const ask: RestartAsk = {
			session: "a",
			sessionFile: log,
			restarting: true,
		};
		pi.events.emit(RESTART_ASK, ask);
		pi.events.emit(PARKING, { session: "a", addresses: [] });
		// The quit didn't hold: it is up after all, and says so.
		ask.restarting = false;
		pi.events.emit(PARK_UNDONE, { session: "a" });

		await shutDown(pi, "a", log);

		expect(listed(state.questDir, "a")?.status).toBe("detached");
		expect(startAwaited("a"), "no start is awaited").toBeUndefined();
		expect(readRecord("a")?.endReason).toBe("quit");
	});

	it("takes back the word of an end that wrote it and then stayed up", async () => {
		const { pi, state } = await followed();
		const ask: RestartAsk = {
			session: "a",
			sessionFile: log,
			restarting: true,
		};
		pi.events.emit(RESTART_ASK, ask);
		pi.events.emit(PARKING, { session: "a", addresses: [] });
		await shutDown(pi, "a", log);
		expect(startAwaited("a"), "said at its shutdown").toBeDefined();

		ask.restarting = false;
		pi.events.emit(PARK_UNDONE, { session: "a" });

		expect(startAwaited("a"), "it runs on: none is awaited").toBeUndefined();
		expect(
			releaseStartsThatNeverCame(new Date(Date.now() + 3_600_000), () => 0),
			"so no later start detaches a session that runs",
		).toEqual([]);
		expect(listed(state.questDir, "a")?.status).toBe("active");
	});

	it.each([
		["nobody said it will be started again", { restarting: undefined }],
		["it was refused", { restarting: false, why: "its person is at it" }],
	])("detaches at a quit where %s", async (_why, answer) => {
		const { pi, state } = await followed();
		pi.events.emit(RESTART_ASK, { session: "a", sessionFile: log, ...answer });

		await shutDown(pi, "a", log);

		expect(listed(state.questDir, "a")?.status).toBe("detached");
		expect(startAwaited("a")).toBeUndefined();
	});

	it("detaches a session that starts again on another log, which is another session", async () => {
		const { pi, state } = await followed();
		// A rollover: the process starts again on the fresh log it wrote.
		pi.events.emit(RESTART_ASK, {
			session: "a",
			sessionFile: other,
			restarting: true,
		});

		await shutDown(pi, "a", log);

		expect(listed(state.questDir, "a")?.status).toBe("detached");
		expect(startAwaited("a")).toBeUndefined();
	});

	it("detaches where another session asked to be started again, not this one", async () => {
		const { pi, state } = await followed();
		pi.events.emit(RESTART_ASK, {
			session: "b",
			sessionFile: log,
			restarting: true,
		});

		await shutDown(pi, "a", log);

		expect(listed(state.questDir, "a")?.status).toBe("detached");
	});

	it("writes nothing at a reload, which ends nothing", async () => {
		const { pi, state } = await followed();
		const before = readme(state.questDir);

		await shutDown(pi, "a", log, "reload");

		expect(readme(state.questDir)).toBe(before);
		expect(startAwaited("a")).toBeUndefined();
	});

	/** Start `id` on the hypha `questId` as pi runs a start. */
	async function start(pi: FakePi, id: string, questId: string | null) {
		const state = createQuestState({ questsRoot: join(root, "quests") });
		followSessionLife(pi, state, budgets, undefined);
		const [begin] = pi.recorded.handlers.get("session_start") ?? [];
		if (!begin) throw new Error("quest-workflow follows no session start");
		if (questId) hints.set(id, { questId });
		await withSession(id, async () => {
			await begin(
				{ type: "session_start", reason: "startup" },
				context(id, log),
			);
		});
		return state;
	}

	it("leaves it listed when its host stops it, and writes it once at the start that follows", async () => {
		const made = await withSession("a", () => hyphaOf("a"));
		const pi = fakePi();
		const state = await start(pi, "a", made.questId);
		const left = listed(state.questDir, "a");
		const before = readme(state.questDir);

		pi.events.emit(RESTART_ASK, {
			session: "a",
			sessionFile: log,
			restarting: true,
		});
		pi.events.emit(PARKING, { session: "a", addresses: [] });
		pi.events.emit(SESSION_STAMP_EVENT, sessionStamp("a", "signalled"));
		await shutDown(pi, "a", log);

		expect(readme(state.questDir), "neither road wrote it").toBe(before);
		expect(startAwaited("a")?.instanceId).toBe(left?.instanceId);

		// Another process holds the conversation now.
		releaseSession("a");
		const again = await start(fakePi(), "a", made.questId);

		const now = listed(again.questDir, "a");
		expect(now?.status).toBe("active");
		expect(now?.instanceId, "this process over the one that left").not.toBe(
			left?.instanceId,
		);
		expect(startAwaited("a"), "its start took its word").toBeUndefined();
		expect(existsSync(join(startsAwaitedDir(), "a.json"))).toBe(false);
	});

	it("lists a session that came back on another hypha there alone", async () => {
		const elsewhere = await withSession("b", () => hyphaOf("b"));
		const { pi, state } = await followed();
		pi.events.emit(RESTART_ASK, {
			session: "a",
			sessionFile: log,
			restarting: true,
		});
		await shutDown(pi, "a", log);
		expect(listed(state.questDir, "a")?.status).toBe("active");

		releaseSession("a");
		const again = await start(fakePi(), "a", elsewhere.questId);

		expect(again.questDir).toBe(elsewhere.questDir);
		expect(listed(elsewhere.questDir, "a")?.status).toBe("active");
		expect(listed(state.questDir, "a")?.status).toBe("detached");
		expect(startAwaited("a")).toBeUndefined();
	});

	it("detaches, at another session's start, one whose start never came", async () => {
		const { pi, state } = await followed();
		pi.events.emit(RESTART_ASK, {
			session: "a",
			sessionFile: log,
			restarting: true,
		});
		await shutDown(pi, "a", log);
		const said = startAwaited("a");
		if (!said) throw new Error("no start awaited");
		// Its end was longer ago than a start takes, on a machine up longer.
		const long = new Date(Date.now() - START_COMES_WITHIN_MS - 1000);
		writeFileSync(
			join(startsAwaitedDir(), "a.json"),
			JSON.stringify({ ...said, at: long.toISOString() }),
		);
		boot.at = Date.now() - 3_600_000;

		await start(fakePi(), "b", null);

		expect(listed(state.questDir, "a")?.status).toBe("detached");
		expect(startAwaited("a")).toBeUndefined();
	});
});

describe("a pi in a window of its own", () => {
	beforeEach(() => {
		// A real re-raise would send the signal to the test runner.
		installSignalStamp({
			now: () => new Date("2026-12-18T20:00:00.000Z"),
			schedule: () => {},
			raise: () => {},
		});
	});
	afterEach(() => {
		removeSignalStamp();
		setSignalStampSession(undefined);
	});

	it("leaves it listed when a signal ends a session its load recorded", async () => {
		const state = await hyphaOf("tab", fakePi(), true);
		succeeded(
			await handle(state, fakePi(), context("tab", log, true), {
				action: "load",
				id: state.questId ?? undefined,
			}),
		);
		const before = readme(state.questDir);
		restartAsked({ session: "tab", sessionFile: log, restarting: true });

		process.emit("SIGHUP");

		expect(readme(state.questDir)).toBe(before);
		expect(startAwaited("tab")?.questDir).toBe(state.questDir);
	});

	it("leaves it listed when a signal ends a session its start recorded", async () => {
		const pi = fakePi();
		const state = await hyphaOf("tab", pi, true);
		recordHere(state, pi, context("tab", log, true));
		const before = readme(state.questDir);
		restartAsked({ session: "tab", sessionFile: log, restarting: true });

		process.emit("SIGHUP");

		expect(readme(state.questDir)).toBe(before);
		expect(startAwaited("tab")?.questDir).toBe(state.questDir);
	});

	it("detaches at a signal that no start again went before", async () => {
		const pi = fakePi();
		const state = await hyphaOf("tab", pi, true);
		recordHere(state, pi, context("tab", log, true));

		process.emit("SIGHUP");

		expect(listed(state.questDir, "tab")?.status).toBe("detached");
		expect(startAwaited("tab")).toBeUndefined();
	});
});

describe("what an end and a start say of a start awaited", () => {
	const at = new Date("2026-12-18T20:00:00.000Z");
	const later = (ms: number) => new Date(at.getTime() + ms);
	/** A machine that won't say when it booted: the file's time counts. */
	const unsaid = () => undefined;

	/** A hypha listing `id` as held by the process `instanceId`. */
	async function listing(id: string, instanceId: string): Promise<string> {
		const questDir = (await hyphaOf(id)).questDir ?? "";
		const attached = attachSessionInQuestDir(questDir, { id, instanceId });
		if (!attached.ok) throw new Error(attached.guidance);
		return questDir;
	}

	it("ends for its start only on the log it runs on, once told it will be started", () => {
		expect(endsForItsStart("a", log), "nothing asked").toBe(false);
		const ask: RestartAsk = { session: "a", sessionFile: log };
		restartAsked(ask);
		expect(endsForItsStart("a", log), "asked, not answered").toBe(false);
		ask.restarting = true;
		expect(endsForItsStart("a", log)).toBe(true);
		expect(endsForItsStart("a", other), "another log").toBe(false);
		expect(endsForItsStart("a", undefined), "no log").toBe(false);
		expect(endsForItsStart("b", log), "another session").toBe(false);
		restartAsked({ session: 7, sessionFile: log, restarting: true });
		restartAsked("a");
		expect(endsForItsStart("a", log), "what is no ask changes none").toBe(true);
		restartOver("a");
		expect(endsForItsStart("a", log), "taken back").toBe(false);
	});

	it("detaches as before where its word can't be written", async () => {
		const state = await hyphaOf("aaaaaa");
		restartAsked({ session: "aaaaaa", sessionFile: log, restarting: true });
		// A file where the folder would be: nothing can be said there.
		mkdirSync(dirname(startsAwaitedDir()), { recursive: true });
		writeFileSync(startsAwaitedDir(), "");

		releaseAtEnd(state, "aaaaaa", log);

		expect(listed(state.questDir, "aaaaaa")?.status).toBe("detached");
		expect(
			() => restartOver("aaaaaa"),
			"nor does taking it back throw",
		).not.toThrow();
	});

	it("names no file for a session whose id is no name", () => {
		expect(
			awaitStart({ session: "../a", instanceId: "left", questDir: root }, at),
		).toBe(false);
		expect(startAwaited("../a")).toBeUndefined();
		expect(existsSync(startsAwaitedDir())).toBe(false);
	});

	it("leaves the listing as its start wrote it, and takes the word", async () => {
		const questDir = await listing("aaaaaa", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir }, at);
		const attached = attachSessionInQuestDir(questDir, {
			id: "aaaaaa",
			instanceId: "came",
		});
		expect(attached.ok).toBe(true);
		const before = readme(questDir);

		expect(startCame("aaaaaa", questDir, "came")).toBe(false);

		expect(readme(questDir), "nothing written").toBe(before);
		expect(listed(questDir, "aaaaaa")?.instanceId).toBe("came");
		expect(startAwaited("aaaaaa")).toBeUndefined();
	});

	it("detaches at its start one that attached nothing", async () => {
		const questDir = await listing("aaaaaa", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir }, at);

		expect(startCame("aaaaaa", questDir, "came")).toBe(true);

		expect(listed(questDir, "aaaaaa")?.status).toBe("detached");
	});

	it("leaves one that never left, in the process that said it would", async () => {
		const questDir = await listing("aaaaaa", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir }, at);

		expect(startCame("aaaaaa", questDir, "left")).toBe(false);

		expect(listed(questDir, "aaaaaa")?.status).toBe("active");
		expect(startAwaited("aaaaaa")).toBeUndefined();
	});

	it("says nothing came where no end awaited a start", () => {
		expect(startCame("aaaaaa", null, "came")).toBe(false);
		expect(releaseStartsThatNeverCame(at, unsaid)).toEqual([]);
	});

	it("detaches only a start that is late, and only the process that left", async () => {
		const late = await listing("aaaaaa", "left");
		const soon = await listing("bbbbbb", "left");
		const taken = await listing("cccccc", "left");
		const gone = await listing("dddddd", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir: late }, at);
		awaitStart(
			{ session: "bbbbbb", instanceId: "left", questDir: soon },
			later(60_000),
		);
		awaitStart({ session: "cccccc", instanceId: "left", questDir: taken }, at);
		awaitStart({ session: "dddddd", instanceId: "left", questDir: gone }, at);
		// Its start wrote another process, and died before taking its word.
		attachSessionInQuestDir(taken, { id: "cccccc", instanceId: "came" });
		const takenBefore = readme(taken);
		// Its hypha's folder went meanwhile.
		rmSync(gone, { recursive: true, force: true });
		// And what is no word of an end's.
		writeFileSync(join(startsAwaitedDir(), "torn.json"), "{");
		writeFileSync(
			join(startsAwaitedDir(), "named-another.json"),
			JSON.stringify({
				session: "bbbbbb",
				instanceId: "left",
				questDir: soon,
				at: at.toISOString(),
			}),
		);
		writeFileSync(join(startsAwaitedDir(), "notes.txt"), "kept");

		expect(
			releaseStartsThatNeverCame(later(START_COMES_WITHIN_MS), unsaid),
			"at the bound it is still awaited",
		).toEqual([]);
		expect(listed(late, "aaaaaa")?.status).toBe("active");

		expect(
			releaseStartsThatNeverCame(later(START_COMES_WITHIN_MS + 1), unsaid),
		).toEqual(["aaaaaa"]);

		expect(listed(late, "aaaaaa")?.status).toBe("detached");
		expect(listed(soon, "bbbbbb")?.status, "a minute younger").toBe("active");
		expect(readme(taken), "another process holds it").toBe(takenBefore);
		// Beside the folder its writes go through.
		const files = readdirSync(startsAwaitedDir(), { withFileTypes: true })
			.filter((entry) => entry.isFile())
			.map((entry) => entry.name);
		expect(files.sort()).toEqual(["bbbbbb.json", "notes.txt"]);
	});

	// A machine stopped for days with its sessions between an end and a
	// start: the first one back would detach each of the others.
	it("counts a start's lateness from the machine's boot, where that is the later", async () => {
		const questDir = await listing("aaaaaa", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir }, at);
		const days = 16 * 24 * 3_600_000;
		const booted = () => at.getTime() + days;

		expect(
			releaseStartsThatNeverCame(later(days + START_COMES_WITHIN_MS), booted),
			"sixteen days old, on a machine up for as long as a start takes",
		).toEqual([]);
		expect(listed(questDir, "aaaaaa")?.status).toBe("active");
		expect(startAwaited("aaaaaa"), "still awaited").toBeDefined();

		expect(
			releaseStartsThatNeverCame(
				later(days + START_COMES_WITHIN_MS + 1),
				booted,
			),
		).toEqual(["aaaaaa"]);
		expect(listed(questDir, "aaaaaa")?.status).toBe("detached");
	});

	it("counts from its file's time on a machine that booted before it", async () => {
		const questDir = await listing("aaaaaa", "left");
		awaitStart({ session: "aaaaaa", instanceId: "left", questDir }, at);
		const booted = () => at.getTime() - 3_600_000;

		expect(
			releaseStartsThatNeverCame(later(START_COMES_WITHIN_MS), booted),
		).toEqual([]);
		expect(
			releaseStartsThatNeverCame(later(START_COMES_WITHIN_MS + 1), booted),
		).toEqual(["aaaaaa"]);
	});
});
