/** A session in a host ends its own conversation, and no other's. */

import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { expect, it, vi } from "vitest";
import {
	type Local,
	registerTools,
} from "../../../extensions/mesh-workflow/tools.ts";
import { tickedOwnerNow } from "../../../lib/internal/process-ticks.ts";
import {
	quitAsker,
	takeBackQuit,
} from "../../../lib/internal/session/quit-asker.ts";
import { createBoard } from "../../../lib/mesh/lease.ts";
import { flowFile, flowFolder } from "../../../lib/mesh/own-flow.ts";
import { localPeer, type Surroundings } from "../../../lib/mesh/peer.ts";
import { createPresences } from "../../../lib/mesh/presence.ts";
import { folderTransport } from "../../../lib/mesh/transport.ts";
import { hosted, inHost, peer, type Tool } from "./support/hosted.ts";

vi.mock("../../../lib/mesh/present.ts", () => ({
	keepPresent() {},
	whenPresent: () => () => {},
}));

/**
 * alpha, carrying the mark of `orchestrates` where one is given, in
 * `cwd`, with the mesh tools registered over `presences` and `more` of
 * its own, held as `held` says (a pi of its own unless it names a host);
 * its `mesh_end`, answering what it said; and its turn's end.
 */
function alpha(
	cwd: string,
	presences: ReturnType<typeof createPresences>,
	more: Partial<Local> = {},
	orchestrates?: string,
	held: Pick<Surroundings, "owner" | "hosted"> = {},
): {
	self: ReturnType<typeof localPeer>;
	end: (
		peer: string,
		signal?: AbortSignal,
		ctx?: unknown,
	) => Promise<string | undefined>;
	turnEnds: () => void;
} {
	const self = localPeer({
		session: "alpha-AAAAAAAA",
		cwd,
		records: hosted.paths,
		presences,
		...held,
	});
	const tools = new Map<string, Tool>();
	const turnEnded: (() => unknown)[] = [];
	registerTools(
		{
			registerTool: (tool: Tool) => tools.set(tool.name, tool),
			on: (name: string, handler: () => unknown) => {
				if (name === "agent_end") turnEnded.push(handler);
			},
			events: { on: () => () => {}, emit: () => {} },
		} as unknown as ExtensionAPI,
		() => ({
			peer: { ...self, orchestrates },
			presences,
			transport: folderTransport(join(hosted.paths.mesh, "messages")),
			board: createBoard(join(hosted.paths.mesh, "leases")),
			sent() {},
			...more,
		}),
	);
	const end = async (peer: string, signal?: AbortSignal, ctx?: unknown) =>
		(
			await tools
				.get("mesh_end")
				?.execute("end", { peer }, signal, undefined, ctx)
		)?.content[0]?.text;
	const turnEnds = () => {
		for (const handler of turnEnded) handler();
	};
	return { self, end, turnEnds };
}

it("lets a hosted session end its own conversation once its turn ends, marked or not", async () => {
	const { open, host, whys } = await inHost();
	const a = await peer("alpha-AAAAAAAA");
	await peer("bravo-BBBBBBBB");
	const presences = createPresences(join(hosted.paths.mesh, "presence"));
	// Its own peer says it is hosted, since each tool call publishes anew.
	const { self, end, turnEnds } = alpha(a.ctx.cwd, presences, {}, undefined, {
		owner: host.owner,
		hosted: { host: host.key, conversation: "alpha-AAAAAAAA" },
	});

	expect(await end("AAAAAAAA")).toContain(
		"closes once this turn ends; nothing is signalled",
	);
	expect(open.size, "nothing closes inside the turn that asked").toBe(2);
	turnEnds();
	await vi.waitFor(() => expect([...open]).toEqual(["bravo-BBBBBBBB"]));
	expect(whys, "the host's close says it ended itself").toEqual([
		"alpha-AAAAAAAA: closed, asked by mesh_end from AAAAAAAA, of itself",
	]);
	self.dispose();
});

it("says a hosted session carried on where its host's close is not known to have landed", async () => {
	const { host } = await inHost();
	const a = await peer("alpha-AAAAAAAA");
	const presences = createPresences(join(hosted.paths.mesh, "presence"));
	const { self, end, turnEnds } = alpha(
		a.ctx.cwd,
		presences,
		{ endProcess: async () => "unsure" },
		undefined,
		{
			owner: host.owner,
			hosted: { host: host.key, conversation: "alpha-AAAAAAAA" },
		},
	);
	const kept = () =>
		readFileSync(flowFile(flowFolder(), new Date().toISOString()), "utf8")
			.trim()
			.split("\n")
			.map((line) => JSON.parse(line) as { kind: string; why?: string });

	expect(await end("AAAAAAAA")).toContain("closes once this turn ends");
	turnEnds();

	await vi.waitFor(() =>
		expect(kept().at(-1)).toMatchObject({
			kind: "carried-on",
			why: "its close is not known to have landed",
		}),
	);
	self.dispose();
});

it("lets a pi of its own end itself by quitting once its turn ends, saying who asked and signalling nothing", async () => {
	const a = await peer("alpha-AAAAAAAA");
	const presences = createPresences(join(hosted.paths.mesh, "presence"));
	const owner = await tickedOwnerNow();
	if (!owner) throw new Error("test process has no owner");
	const { self, end, turnEnds } = alpha(a.ctx.cwd, presences, {}, undefined, {
		owner,
	});
	const quits: (string | undefined)[] = [];
	const ctx = {
		shutdown: () => quits.push(quitAsker()),
		sessionManager: { getSessionId: () => "alpha-AAAAAAAA" },
	};

	expect(
		await end("AAAAAAAA"),
		"a call handed nothing to quit by ends nothing",
	).toMatch(
		/gave the call nothing to quit by, so its window or its holder ends it, or .* by `mycelium holds self end`\.$/,
	);
	expect(await end("AAAAAAAA", undefined, ctx)).toContain(
		"closes once this turn ends; nothing is signalled",
	);
	expect(quits, "nothing quits inside the turn that asked").toEqual([]);
	turnEnds();
	await vi.waitFor(() =>
		expect(quits).toEqual(["mesh_end from AAAAAAAA, of itself"]),
	);
	takeBackQuit("mesh_end from AAAAAAAA, of itself");
	self.dispose();
});

// Until 16 December a session marked an orchestrator ended those under
// its mark on its machine: each was sent a pivot asking for its necromass
// line, then its pi was asked to quit or its host to close it, and one
// parked was woken to end. No session ends another now, marked or not.
it("ends no other session, marked above it or not, and says how that one ends", async () => {
	const { open, host, whys } = await inHost();
	const a = await peer("alpha-AAAAAAAA");
	await peer("bravo-BBBBBBBB");
	const presences = createPresences(join(hosted.paths.mesh, "presence"));
	const bravo = presences.of("bravo-BBBBBBBB");
	if (!bravo) throw new Error("bravo did not publish");
	// As an older harness wrote it, naming a session above.
	presences.publish({
		...bravo,
		owner: host.owner,
		orchestratedBy: "ORCHST",
	} as typeof bravo);
	const messages = join(hosted.paths.mesh, "messages");
	const written = () =>
		existsSync(messages) ? readdirSync(messages, { recursive: true }) : [];
	const before = written();
	const asked: string[] = [];
	const more: Partial<Local> = {
		endProcess: async (_owner, by) => {
			asked.push(by);
			return "ended";
		},
	};

	for (const orchestrates of ["ORCHST", undefined]) {
		const { self, end } = alpha(a.ctx.cwd, presences, more, orchestrates);
		for (const address of ["BBBBBBBB", "NOBODY"]) {
			const said = await end(address);

			expect(said).toContain("Nothing ended: a session ends only itself");
			expect(said).toContain(address);
			expect(said).toContain("mesh_end on its own address");
			expect(said).not.toMatch(/orchestrat/);
		}
		self.dispose();
	}

	expect(open.size, "both conversations are still open").toBe(2);
	expect(whys, "the host was asked to close nothing").toEqual([]);
	expect(asked, "no process was asked to end").toEqual([]);
	expect(written(), "and nothing was sent to the other session").toEqual(
		before,
	);
});
