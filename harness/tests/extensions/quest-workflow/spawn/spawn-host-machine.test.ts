/**
 * An inoculate that names a machine beside `host`, and the words a host
 * answers an inoculate in. Five calls in five sessions on one machine in
 * a day were refused for naming that machine beside `host: background`:
 * each wanted a session there with no window, and named both since a
 * call that names no machine is the node's to place and one that names
 * no host opens a window. A machine naming this one says no more than
 * `host` does, so the call goes as `host` alone and its answer says so;
 * one naming another is refused, machine first, ending on the way there.
 * The refusal those five read named the act `spawn`, a word the tool
 * offers no session, so each sentence here that names the act says
 * `inoculate`.
 */
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import { handle } from "../../../../extensions/quest-workflow/transitions.ts";
import {
	type ControlCall,
	hostBySetting,
	hostTargetOf,
	spawnInHost,
} from "../../../../extensions/quest-workflow/verbs/spawn-host.ts";
import { hostSocketPath } from "../../../../host/service/address.ts";
import type { ControlRequest } from "../../../../host/service/protocol.ts";
import { listenControl } from "../../../../host/service/server.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";
import { fakePi } from "../../../support/fake-pi.ts";
import { createEnvGuard, freeTip, refused, succeeded } from "../_helpers.ts";

// This machine is osprey, whatever the machine running the cases is named.
vi.mock("node:os", async (actual) => ({
	...(await actual<typeof import("node:os")>()),
	hostname: () => "osprey",
}));

/** This machine as the unit cases judge it, with no name read. */
const here = (machine: string) => machine === "osprey";

/** What the answer says of a `machine` that named this one. */
const TAKEN_AS_HOST =
	"osprey is this machine, so the call was taken as `host` alone.";

/** What a call naming another machine beside `host` is refused with. */
const ANOTHER =
	"kestrel is another machine, and a host runs sessions on its own machine alone; leave `host` out to start on kestrel.";

const SAVED = ["HOME", "MYCELIUM_REALM", "XDG_RUNTIME_DIR", "XDG_STATE_HOME"];

const envGuard = createEnvGuard();
let root: string;
let runtime: string;
let saved: Record<string, string | undefined>;
let received: ControlRequest[];
let listener: Awaited<ReturnType<typeof listenControl>> | undefined;
let node: Server | undefined;

beforeEach(() => {
	envGuard.enter();
	saved = Object.fromEntries(SAVED.map((name) => [name, process.env[name]]));
	root = mkdtempSync(join(tmpdir(), "host-machine-"));
	runtime = mkdtempSync(join(tmpdir(), "hm-"));
	process.env.HOME = root;
	process.env.MYCELIUM_REALM = "home";
	process.env.XDG_RUNTIME_DIR = runtime;
	// An unanswered inoculate is kept under the state folder, here the case's.
	delete process.env.XDG_STATE_HOME;
	received = [];
});
afterEach(async () => {
	await listener?.close();
	listener = undefined;
	const served = node;
	node = undefined;
	if (served) await new Promise((closed) => served.close(closed));
	for (const [name, value] of Object.entries(saved)) {
		if (value === undefined) delete process.env[name];
		else process.env[name] = value;
	}
	rmSync(root, { recursive: true, force: true });
	rmSync(runtime, { recursive: true, force: true });
	envGuard.leave();
});

function ctx(sessionId: string) {
	return {
		cwd: root,
		sessionManager: { getSessionId: () => sessionId, isPersisted: () => true },
	} as unknown as Parameters<typeof handle>[2];
}

/** What a host answers an open with: the session it holds. */
function held(request: ControlRequest) {
	return {
		sessionId: "0199a6f0-0000-7000-8000-000000000001",
		file: join(root, "logs", "held.jsonl"),
		cwd: request.op === "open" ? request.cwd : root,
		state: "busy",
		since: new Date().toISOString(),
	};
}

/** The realm's background host on a real control socket, keeping each ask. */
async function serveHost() {
	listener = await listenControl({
		path: hostSocketPath("home", "background", runtime),
		backend: {
			identity: {
				key: "home-background",
				owner: { pid: process.pid, startedAt: 1 },
			},
			async execute(request) {
				received.push(request);
				return held(request);
			},
		},
		report: () => {},
	});
}

/** The realm's node, placing all work it is asked about on `machine`. */
async function serveNode(machine: string) {
	mkdirSync(join(runtime, "mycelium"), { recursive: true });
	const placed = { Ok: { Placement: { placed: { machine, passed: [] } } } };
	const server = createServer((client) => {
		client.on("data", () => client.write(`${JSON.stringify(placed)}\n`));
	});
	node = server;
	await new Promise<void>((done) =>
		server.listen(socketName(join(runtime, "mycelium", "home.sock")), done),
	);
}

/** A hypha no session extends, whose needs place it on kestrel. */
async function hyphaForKestrel() {
	await serveNode("kestrel");
	const hypha = await hyphaNamed("Alpha");
	succeeded(
		await handle(hypha.state, fakePi(), ctx("asker"), {
			action: "need-add",
			id: hypha.id,
			ref: "machine=kestrel",
		}),
	);
	return hypha;
}

/** A hypha no session extends, and the state it was made in. */
async function hyphaNamed(title: string) {
	const state = createQuestState({ questsRoot: join(root, "quests") });
	succeeded(
		await handle(state, fakePi(), ctx("asker"), { action: "create", title }),
	);
	freeTip(state.questDir, "asker");
	return { state, id: state.questId as string };
}

/** A background inoculate asked of the host directly. */
function background() {
	return {
		kind: "background" as const,
		questId: "QEST-1",
		cwd: root,
		chosenBy: "the folder the call named",
		env: { MYCELIUM_REALM: "home", XDG_RUNTIME_DIR: runtime },
		pending: join(root, "pending"),
	};
}

describe("a machine named beside host", () => {
	it("is taken as host alone where it names this machine, and says so", () => {
		const target = hostTargetOf(
			{ action: "spawn", host: "background", machine: "osprey" },
			here,
		);

		// The machine named stands where the hypha's needs would, as it
		// does with no host, so the call goes on naming none.
		expect(target).toEqual({
			ok: true,
			kind: "background",
			params: { action: "spawn", host: "background", needs: [] },
			note: TAKEN_AS_HOST,
		});
	});

	it("is refused where it names another, machine first and ending on the way there", () => {
		const target = hostTargetOf(
			{ action: "spawn", host: "background", machine: "kestrel" },
			here,
		);

		expect(target).toEqual({ ok: false, refusal: ANOTHER });
	});

	it("is left as it was where the call names no host", () => {
		const params = { action: "spawn", machine: "kestrel" };

		expect(hostTargetOf(params, here)).toEqual({ ok: true, params });
	});

	it("opens the session in this machine's host, the answer saying how it was taken", async () => {
		await serveHost();
		const { state, id } = await hyphaNamed("Alpha");

		const opened = succeeded(
			await handle(state, fakePi(), ctx("asker"), {
				action: "spawn",
				id,
				host: "background",
				machine: "osprey",
			}),
		);

		expect(received.map((request) => request.op)).toEqual(["open"]);
		expect(opened.details).toMatchObject({ how: "host" });
		expect(opened.message).toContain("The home-background host opened session");
		expect(opened.message).toContain(TAKEN_AS_HOST);
	});

	it("says the same of a dry run, which asks no host", async () => {
		const { state, id } = await hyphaNamed("Alpha");

		const planned = succeeded(
			await handle(state, fakePi(), ctx("asker"), {
				action: "spawn",
				id,
				host: "background",
				machine: "osprey",
				dryRun: true,
			}),
		);

		expect(planned.message).toContain("Would ask the home-background host");
		expect(planned.message).toContain(TAKEN_AS_HOST);
	});

	it("asks no host for a session it names another machine for", async () => {
		await serveHost();
		const { state, id } = await hyphaNamed("Alpha");

		const result = refused(
			await handle(state, fakePi(), ctx("asker"), {
				action: "spawn",
				id,
				host: "background",
				machine: "kestrel",
			}),
		);

		expect(result.guidance).toBe(`⊘ ${ANOTHER}`);
		expect(received).toEqual([]);
	});

	it("refuses a hypha its needs place on another machine in the same words", async () => {
		await serveHost();
		const { state, id } = await hyphaForKestrel();

		const result = refused(
			await handle(state, fakePi(), ctx("asker"), {
				action: "spawn",
				id,
				host: "background",
			}),
		);

		expect(result.guidance).toBe(
			`⊘ kestrel is another machine, where ${id}'s needs place it, and a host runs sessions on its own machine alone; leave \`host\` out to start on kestrel.`,
		);
		expect(received).toEqual([]);
	});

	// A machine the call names replaces the hypha's needs with no host
	// named, so it does beside one: the caller said where, and is not
	// sent to a machine it never asked for.
	it("opens such a hypha here where the call names this machine", async () => {
		await serveHost();
		const { state, id } = await hyphaForKestrel();

		const opened = succeeded(
			await handle(state, fakePi(), ctx("asker"), {
				action: "spawn",
				id,
				host: "background",
				machine: "osprey",
			}),
		);

		expect(received.map((request) => request.op)).toEqual(["open"]);
		expect(opened.message).toContain(TAKEN_AS_HOST);
	});
});

describe("what else is named beside host", () => {
	it.each([
		["terminal", { terminal: "kitty" }],
		["layout", { layout: "tab" }],
		["nesting", { nesting: "outermost" }],
		["needs", { needs: ["reach=home"] }],
		["command", { command: "pi --model x" }],
	])("refuses %s, naming the act inoculate", (name, clash) => {
		const target = hostTargetOf(
			{ action: "spawn", host: "background", ...clash },
			here,
		);

		expect(target).toEqual({
			ok: false,
			refusal: `An inoculate with \`host\` opens no terminal and runs the host's own pi on this machine, so ${name} can't go with \`host\`; use \`inoculate\` with \`host\` alone.`,
		});
	});

	it("refuses it still beside a machine naming this one, which it leaves unnamed", () => {
		const target = hostTargetOf(
			{ action: "spawn", host: "background", machine: "osprey", layout: "tab" },
			here,
		);

		if (target.ok) throw new Error("expected a refusal");
		expect(target.refusal).toContain("so layout can't go with `host`;");
	});
});

describe("the words a host answers an inoculate in", () => {
	/** A sentence that names the act by the word the tool had for it. */
	const OLD_WORD = /\bspawn/iu;

	it("name the act inoculate where no host can be asked", async () => {
		const none = refused(await spawnInHost({ ...background(), env: {} }));

		expect(none.guidance).toContain("No background host to inoculate into: ");
		expect(none.guidance).not.toMatch(OLD_WORD);
	});

	it("name it so where the host's answer was lost, and where the ask is made again", async () => {
		const sent: ControlRequest[] = [];
		const call: ControlCall = async (_socket, request) => {
			sent.push(request);
			if (sent.length === 1) throw new Error("Host control request timed out");
			throw Object.assign(new Error("connect ECONNREFUSED"), {
				code: "ECONNREFUSED",
			});
		};

		const lost = refused(await spawnInHost(background(), call));
		const down = refused(await spawnInHost(background(), call));

		expect(lost.guidance).toContain(
			"check the host's list before inoculating again. An inoculate asked again within",
		);
		expect(lost.guidance).not.toMatch(OLD_WORD);
		expect(down.guidance).toContain(
			`An earlier inoculate of QEST-1 (id ${sent[0]?.id}) went unanswered`,
		);
		expect(down.guidance).not.toMatch(OLD_WORD);
	});

	it("name it so where a note can't reach a session the host would adopt", async () => {
		const adopting = refused(
			await spawnInHost({
				...background(),
				note: "Carry on.",
				resume: {
					id: "0199a6f0-0000-7000-8000-000000000002",
					liveness: "idle",
				},
			}),
		);

		expect(adopting.guidance).toContain(
			"Inoculate without a note, or detach it from the hypha to start fresh.",
		);
		expect(adopting.guidance).not.toMatch(OLD_WORD);
	});

	it("name no act the tool doesn't offer where the setting sent it to the host", async () => {
		const chosen = await hostBySetting(
			{
				setting: "background",
				params: { action: "spawn" },
				placedHere: true,
				agent: async () => "pi",
				env: { MYCELIUM_REALM: "home", XDG_RUNTIME_DIR: runtime },
			},
			async (_socket, request) => ({
				v: 1,
				id: request.id,
				ok: true,
				result: { sessions: [] },
			}),
		);

		expect(chosen).toEqual({
			kind: "background",
			note: "quest-workflow.spawnHost is background, so it went to the host; name a terminal or a layout to open a window instead.",
		});
	});
});
