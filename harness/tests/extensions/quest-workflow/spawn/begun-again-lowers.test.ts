/**
 * A session begun again with none, whose node is asked to lower the
 * fence it kept for it before the session starts: driven through the
 * hypha tool against a node, a pi host and a terminal stood in for.
 *
 * On 18 December a session begun again with none ran its commands free
 * while its node, which keeps the strictest fence it ever saw a session
 * in, went on refusing it its senses and claiming a fence nothing laid.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	begunAs,
	sayBegun,
} from "../../../../lib/internal/fence/fence-begun.ts";
import {
	listedForStage,
	listForStage,
} from "../../../../lib/internal/fence/fence-stage.ts";
import type { HostHold } from "../../../../lib/internal/session/host-holds.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";
import {
	clearTerminalDrivers,
	registerTerminalDriver,
} from "../../../../lib/terminal/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, freeTip, refused, succeeded } from "../_helpers.ts";

// The sessions a pi host holds; none unless a test names one.
const hosted = new Map<string, HostHold>();
vi.mock("../../../../lib/internal/session/host-holds.ts", async (original) => ({
	...(await original<
		typeof import("../../../../lib/internal/session/host-holds.ts")
	>()),
	hostHold: async (session: string) => hosted.get(session),
}));

const SESSION = "019a0000-0000-7000-8000-000000000002";
const WHY = "it drives the desktop";
const here = hostname().split(".")[0] ?? "";

let tmpRoot: string;
let server: Server | undefined;
/** What happened, in order: each ask of the node by its name, and the window. */
let order: string[];
let spawned: string | undefined;
const kept: Record<string, string | undefined> = {};
const envGuard = createEnvGuard();

function fakeCtx() {
	return {
		cwd: tmpRoot,
		sessionManager: { getSessionId: () => "spawner", isPersisted: () => true },
	} as unknown as Parameters<typeof handle>[2];
}

beforeEach(() => {
	envGuard.enter();
	tmpRoot = mkdtempSync(join(tmpdir(), "lowers-"));
	// Nor does this test's own sandbox reach what it spawns.
	for (const key of ["HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "PI_SANDBOX"])
		kept[key] = process.env[key];
	process.env.HOME = tmpRoot;
	process.env.XDG_STATE_HOME = join(tmpRoot, "state");
	process.env.XDG_CACHE_HOME = join(tmpRoot, "cache");
	delete process.env.PI_SANDBOX;
	vi.stubEnv("XDG_RUNTIME_DIR", tmpRoot);
	vi.stubEnv("MYCELIUM_REALM", "work");
	order = [];
	spawned = undefined;
	hosted.clear();
	clearTerminalDrivers();
	registerTerminalDriver({
		id: "fake",
		available: () => true,
		async spawn(req) {
			spawned = req.command;
			order.push("window");
		},
	});
});

afterEach(async () => {
	clearTerminalDrivers();
	await new Promise((closed) => (server ? server.close(closed) : closed(0)));
	server = undefined;
	for (const [key, value] of Object.entries(kept)) {
		if (value === undefined) delete process.env[key];
		else process.env[key] = value;
	}
	rmSync(tmpRoot, { recursive: true, force: true });
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:quest-started-on")
	];
	vi.unstubAllEnvs();
	envGuard.leave();
});

/**
 * The realm's node, placing everything on this machine, starting there
 * what it is asked to start, and answering an ask to lower a fence with
 * the line `lowers`, keeping each such ask.
 */
async function nodeHere(lowers: string): Promise<unknown[]> {
	const asked: unknown[] = [];
	mkdirSync(join(tmpRoot, "mycelium"));
	server = createServer((client) => {
		client.setEncoding("utf8");
		client.on("data", (line: string) => {
			const ask: unknown = JSON.parse(line.trim());
			if (typeof ask === "object" && ask !== null && "LowerFence" in ask) {
				asked.push(ask);
				order.push("LowerFence");
				client.write(`${lowers}\n`);
				return;
			}
			const starting =
				typeof ask === "object" && ask !== null && "Start" in ask;
			const answer = starting
				? {
						Started: {
							machine: here,
							held: "c97b4852",
							folder: tmpRoot,
							attach: ["mycelium", "attach", "c97b4852"],
						},
					}
				: { Placement: { placed: { machine: here, passed: [] } } };
			client.write(`${JSON.stringify({ Ok: answer })}\n`);
		});
	});
	const listening = server;
	await new Promise<void>((done) =>
		listening.listen(socketName(join(tmpRoot, "mycelium", "work.sock")), done),
	);
	return asked;
}

/** A node's yes to a lowering, with what it kept of it where it made one. */
const lowered = (made?: object) =>
	JSON.stringify({
		Ok: {
			FenceLowered: { session: SESSION, ...(made ? { lowered: made } : {}) },
		},
	});

/** A hypha with one ended session of its own, last written an hour ago. */
async function hyphaWithAnEndedSession() {
	const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
	const run = (params: Parameters<typeof handle>[3]) =>
		handle(state, fakePi(), fakeCtx(), params);
	succeeded(await run({ action: "create", title: "Alpha" }));
	freeTip(state.questDir, "spawner");
	succeeded(await run({ action: "session-attach", sessionId: SESSION }));
	const logs = join(tmpRoot, ".pi", "agent", "sessions", "alpha");
	mkdirSync(logs, { recursive: true });
	writeFileSync(
		join(logs, `2026-12-01T10-00-00-000Z_${SESSION}.jsonl`),
		JSON.stringify({
			timestamp: new Date(Date.now() - 60 * 60 * 1000).toISOString(),
		}),
	);
	return { id: state.questId as string, run };
}

/** Begin the hypha's session again with none, on this machine. */
const begunAgain = (id: string) => ({
	action: "spawn-tab" as const,
	id,
	machine: here,
	fence: "none",
	reason: WHY,
});

describe("a session begun again with none that this call itself starts", () => {
	it("asks its node to lower the fence it kept before the session starts", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		const asked = await nodeHere(lowered({ was: "fence", why: WHY }));

		succeeded(await run(begunAgain(id)));

		expect(asked, "one ask, naming the session and its starter's why").toEqual([
			{ LowerFence: { session: SESSION, why: WHY } },
		]);
		expect(order, "the node is asked first, then the session starts").toEqual([
			"LowerFence",
			"window",
		]);
		expect(spawned, "it reopens that session").toContain(SESSION);
	});

	it("quotes a lowering whole and tells its caller to send the risk desk one finding", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		const made = {
			was: "fence",
			at: "2026-12-18T09:00:00Z",
			by: "agent",
			asker: "TERN02",
			asker_session: "019a0000-0000-7000-8000-000000000009",
			why: WHY,
		};
		await nodeHere(lowered(made));

		const result = succeeded(await run(begunAgain(id)));

		expect(result.message, "the lowering as the node kept it").toContain(
			`Its node lowered the fence it kept for session ${SESSION}: ${JSON.stringify(made)}.`,
		);
		expect(result.message, "and what its caller owes for it").toContain(
			"Send the risk desk one finding with that object whole, by address",
		);
		expect(result.details, "the details carry it").toMatchObject({
			lowered: made,
		});
		expect(
			begunAs(SESSION),
			"and it is listed as begun with none",
		).toMatchObject({ fence: "none", why: WHY });
	});

	it("starts it with no finding to send where its node lowered nothing", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		await nodeHere(lowered());

		const result = succeeded(await run(begunAgain(id)));

		expect(spawned, "any Ok means go on").toContain(SESSION);
		expect(result.message, "it says the node had nothing to lower").toContain(
			"Its node was asked to lower the fence it kept for it, and lowered none.",
		);
		expect(result.message, "and asks for no finding").not.toContain(
			"risk desk",
		);
	});

	it("starts nothing where its node refuses, handing the refusal on word for word", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		const words = `${here} lowers no fence of ${SESSION}: its hypha's needs ask for that fence; take it off the hypha's needs, then begin a new session`;
		await nodeHere(JSON.stringify({ Err: words }));

		const result = refused(await run(begunAgain(id)));

		expect(spawned, "no window was opened").toBeUndefined();
		expect(
			result.guidance,
			"the node's own words, whole, then what that came to",
		).toContain(`${words}. Nothing was started, and session ${SESSION} is`);
		expect(
			result.guidance.indexOf(here),
			"nothing of ours stands before the node's words",
		).toBeLessThan(3);
	});

	// The harness lifts the fence of a session listed none as it starts,
	// so a none left listed would lift it where the node said no.
	it("leaves the session listed as it was where its node refuses", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		sayBegun(SESSION, { fence: "default", by: "TERN02" });
		listForStage(SESSION, "the test's own listing");
		await nodeHere(JSON.stringify({ Err: `${here} lowers no fence of it` }));

		refused(await run(begunAgain(id)));

		expect(begunAs(SESSION), "still begun fenced by default").toEqual({
			fence: "default",
			by: "TERN02",
		});
		expect(listedForStage(SESSION), "and still listed for the fence").toBe(
			true,
		);
	});

	it("lists nothing for a session nothing was listed for, where its node refuses", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		await nodeHere(JSON.stringify({ Err: `${here} lowers no fence of it` }));

		refused(await run(begunAgain(id)));

		expect(begunAs(SESSION), "no none is left behind").toBeUndefined();
	});

	it("starts as before on a node too old to know the ask, and says what that leaves refused", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		await nodeHere(
			JSON.stringify({
				Err: "not a request: unknown variant `LowerFence`, expected one of `Sessions`, `Start`",
			}),
		);

		const result = succeeded(await run(begunAgain(id)));

		expect(spawned, "it still reopens the session").toContain(SESSION);
		expect(result.message, "it says the node knows no such ask").toContain(
			"This machine's node is older than the ask that lowers a fence it kept",
		);
		expect(result.message, "and the way to what stays refused").toContain(
			"a fresh session with none is the way to those",
		);
		expect(begunAs(SESSION)?.fence, "its commands run free as before").toBe(
			"none",
		);
	});

	it("starts as before where no node answers, and says none was asked", async () => {
		const { id, run } = await hyphaWithAnEndedSession();

		const result = succeeded(await run(begunAgain(id)));

		expect(spawned, "it still reopens the session").toContain(SESSION);
		expect(result.message, "it says why nothing was asked").toContain(
			"Its node wasn't asked to lower the fence it kept for it (no mycelium node answered",
		);
	});
});

describe("a start the node is asked nothing for", () => {
	it("asks nothing where a pi host holds the session, and says its node's fence stays", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		hosted.set(SESSION, { key: "work-background", realm: "work", open: true });
		const asked = await nodeHere(lowered({ was: "fence" }));

		const result = succeeded(await run(begunAgain(id)));

		expect(asked, "the node was asked to lower nothing").toEqual([]);
		expect(spawned, "and nothing was started").toBeUndefined();
		expect(result.message, "it says what the node goes on doing").toContain(
			"Its node was asked nothing, since a host or a holder still has the session",
		);
		expect(begunAs(SESSION)?.fence, "it is listed none, as before").toBe(
			"none",
		);
	});

	it("asks nothing for a fresh session started with none", async () => {
		const state = createQuestState({ questsRoot: join(tmpRoot, "quests") });
		const run = (params: Parameters<typeof handle>[3]) =>
			handle(state, fakePi(), fakeCtx(), params);
		succeeded(await run({ action: "create", title: "Beta" }));
		freeTip(state.questDir, "spawner");
		const asked = await nodeHere(lowered({ was: "fence" }));

		const result = succeeded(
			await run({ ...begunAgain(state.questId as string) }),
		);

		expect(asked, "no session's fence is asked lowered").toEqual([]);
		expect(result.message, "and nothing is said of a lowering").not.toContain(
			"Its node",
		);
	});

	it("asks nothing where a session is reopened without none", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		const asked = await nodeHere(lowered({ was: "fence" }));

		succeeded(await run({ action: "spawn-tab", id, machine: here }));

		expect(spawned, "it reopens the session").toContain(SESSION);
		expect(asked, "and asks its node to lower nothing").toEqual([]);
	});

	it("asks nothing on a dry run", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		const asked = await nodeHere(lowered({ was: "fence" }));

		succeeded(await run({ ...begunAgain(id), dryRun: true }));

		expect(asked, "a plan lowers nothing").toEqual([]);
	});
});

// A session its host holds is reached through that host, and the
// spawn answers there: so the word is judged before that answer.
describe("a spawn that says why its session stays, where a pi host holds its hypha's session", () => {
	it("starts nothing and reaches nothing, since the word is a start's alone", async () => {
		const { id, run } = await hyphaWithAnEndedSession();
		hosted.set(SESSION, { key: "work-background", realm: "work", open: true });

		const result = refused(
			await run({
				action: "spawn-tab",
				id,
				machine: here,
				stays: "the key is kept here",
			}),
		);

		expect(result.guidance).toContain(
			`This spawn takes up session ${SESSION}, which has started, and the word that a session stays is given at its start alone, so nothing was started.`,
		);
		expect(spawned, "no window was opened").toBeUndefined();
		expect(begunAs(SESSION), "and nothing was listed for it").toBeUndefined();
	});
});
