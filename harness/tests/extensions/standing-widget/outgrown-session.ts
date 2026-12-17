/**
 * A session with the telling of outgrown work wired, driven through
 * pi's events by hand, for the files that drive the signs: where the
 * machine keeps its records, what the mesh answers of the session, a
 * bus, and a log that compacts, rolls over and starts cells. The
 * clock stands at NOON until a test moves it.
 */

import { mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, vi } from "vitest";
import {
	outgrownRecord,
	tellOutgrown,
} from "../../../extensions/standing-widget/outgrown.ts";
import type { LandingPlaces } from "../../../extensions/standing-widget/reading.ts";
import {
	isOwnOnMeshAsk,
	OWN_ON_MESH_ASK,
} from "../../../lib/internal/session/own-on-mesh.ts";
import {
	type Entry,
	ROLLOVER_CARRY,
	rollOver,
} from "../../../lib/internal/session/rollover.ts";
import { keepProposed } from "../../../lib/mesh/looks/own-changes.ts";
import { keepStands, ownChanges } from "../../../lib/mesh/looks/own-landed.ts";
import { seedQuest, useQuestsRoot } from "../../core/quest/support/quests.ts";
import { plainTheme } from "../../lib/ui/fake-theme.ts";

type Handler = (event: unknown, ctx: unknown) => unknown;

export const SESSION = "the-session";
/** The id the session's log carries on under once it has rolled over. */
export const ROLLED = "the-session-rolled";
/** The id it carries on under once it has rolled over a second time. */
export const AGAIN = "the-session-rolled-again";
/** The id of a session whose log was forked from another's. */
export const FORK = "a-fork";
export const QUEST = "QEST-20261216-ABC123";
export const NOON = Date.parse("2026-12-16T12:00:00Z");
export const HOUR = 60 * 60_000;
export const HEADER =
	"[Automated message, no human input: signs, counted from this session's own record, that its work has outgrown one cell. It asks nothing and nobody wrote it.]";

/** What a test's sessions stand on, laid anew before each test. */
export const world = {} as {
	/** Where the machine keeps what the signs are counted from. */
	places: LandingPlaces;
	/** What the mesh answers of the session, or nothing where no mesh is loaded. */
	mesh:
		| {
				cell: string;
				unanswered: string[];
				waits: number;
				/** What asked something of it in the hour, where the mesh counts. */
				sought?: { count: number; by: number };
		  }
		| undefined;
	/** The quests the machine holds. */
	questState: ReturnType<typeof useQuestsRoot>;
};
let base: string;
/** How many compactions a test's sessions have had between them. */
let compactions = 0;
/** How many ids a test has made for entries that came with none. */
let made = 0;

/**
 * Lay the world anew before each test of the file that calls this,
 * and clear it away after: one quest, a mesh that names the session's
 * cell, empty records, and the clock at NOON.
 */
export function useOutgrownWorld(): void {
	world.questState = useQuestsRoot();
	beforeEach(() => {
		compactions = 0;
		made = 0;
		base = mkdtempSync(join(tmpdir(), "outgrown-wiring-"));
		world.mesh = { cell: "YDS9X3", unanswered: [], waits: 0 };
		world.places = {
			readings: join(base, "readings"),
			ownChanges: join(base, "own-changes"),
			waiting: join(base, "waiting"),
			trunkHeld: join(base, "trunk-held"),
			// No node says a build here, so no host is asked of one.
			built: async () => undefined,
			gh: async () => undefined,
			questOf: async () => QUEST,
			questsOf: async () => world.questState().questsRoot,
		};
		seedQuest(world.questState(), "Calm Water", { id: QUEST });
		listening.clear();
		vi.useFakeTimers({ toFake: ["Date"] });
		vi.setSystemTime(NOON);
	});
	afterEach(() => {
		vi.useRealTimers();
		rmSync(base, { recursive: true, force: true });
	});
}

/** Every line the machine's record holds, oldest file first. */
export function recorded(): Record<string, unknown>[] {
	let files: string[];
	try {
		files = readdirSync(outgrownRecord(world.places)).sort();
	} catch {
		// No folder yet: nothing was recorded.
		return [];
	}
	return files.flatMap((file) =>
		readFileSync(join(outgrownRecord(world.places), file), "utf8")
			.split("\n")
			.filter((line) => line !== "")
			.map((line) => JSON.parse(line)),
	);
}

/** Who hears each channel of the bus, let go before each test. */
const listening = new Map<string, ((data: unknown) => void)[]>();

/**
 * A bus on which the mesh answers what it holds of the session, and
 * whoever listens hears what is said.
 */
export const bus = {
	emit: (channel: string, data: unknown) => {
		for (const hear of listening.get(channel) ?? []) hear(data);
		if (channel !== OWN_ON_MESH_ASK || !isOwnOnMeshAsk(data)) return;
		if (world.mesh === undefined) return;
		if (![SESSION, ROLLED, AGAIN, FORK].includes(data.session)) return;
		data.cell = world.mesh.cell;
		data.unanswered = [...world.mesh.unanswered];
		data.waits = world.mesh.waits;
		if (world.mesh.sought) data.sought = { ...world.mesh.sought };
	},
	on: (channel: string, hear: (data: unknown) => void) => {
		listening.set(channel, [...(listening.get(channel) ?? []), hear]);
		return () => {};
	},
};

/**
 * A pi that keeps what an extension hands it, on a branch of `start`'s
 * entries, its log carrying the id `id`.
 */
export function fakeSession(start: unknown[] = [], id = SESSION) {
	const handlers = new Map<string, Handler[]>();
	/** Who listens on pi's bus, by channel. */
	const listeners = new Map<string, ((data: unknown) => void)[]>();
	/** What the session's log was given, each stamped as pi stamps an entry. */
	const entries: { customType: string; data: unknown; timestamp: string }[] =
		[];
	const sent: unknown[] = [];
	const tools = new Map<string, { execute: (...args: unknown[]) => unknown }>();
	const pi = {
		events: {
			emit: (channel: string, data: unknown) => {
				bus.emit(channel, data);
				for (const heard of listeners.get(channel) ?? []) heard(data);
			},
			on: (channel: string, heard: (data: unknown) => void) => {
				listeners.set(channel, [...(listeners.get(channel) ?? []), heard]);
				return () => {};
			},
		},
		on: (event: string, handler: Handler) =>
			handlers.set(event, [...(handlers.get(event) ?? []), handler]),
		registerTool: (tool: { name: string; execute: () => unknown }) =>
			tools.set(tool.name, tool),
		appendEntry: (customType: string, data: unknown) =>
			entries.push({ customType, data, timestamp: new Date().toISOString() }),
		sendMessage: (message: unknown) => sent.push(message),
	} as unknown as ExtensionAPI;
	const ctx = {
		hasUI: false,
		mode: "rpc",
		sessionManager: {
			getBranch: () => [...start, ...logged()],
			getSessionId: () => id,
		},
		ui: {
			theme: plainTheme(),
			setWidget() {},
			onTerminalInput: () => () => {},
		},
	};
	/** What the session's log was given, as a branch holds it. */
	function logged() {
		return entries.map((entry) => ({ type: "custom", ...entry }));
	}
	/** Every handler of `event` in turn; the last answer that is one. */
	const fire = async (event: string, said: object): Promise<unknown> => {
		let answer: unknown;
		for (const handler of handlers.get(event) ?? []) {
			answer = (await handler({ type: event, ...said }, ctx)) ?? answer;
		}
		return answer;
	};
	return { pi, ctx, entries, logged, sent, tools, fire };
}

/** A session with the telling wired, and nothing else of the strip. */
export function loaded(start: unknown[] = [], id = SESSION) {
	const session = fakeSession(start, id);
	tellOutgrown(session.pi, world.places);
	/** The session's newest compaction, as its log's own entry says it. */
	let last: { id: string; timestamp: string } | undefined;
	return {
		sent: session.sent,
		/** The session's log, for a session that starts again on it. */
		log: session.logged,
		/** Every entry its branch holds now, for a log forked from it. */
		branch: (): unknown[] => session.ctx.sessionManager.getBranch(),
		/** Say `data` on the session's bus, as another extension would. */
		emits: (channel: string, data: unknown) =>
			session.pi.events.emit(channel, data),
		/** The session starts on its log, as pi says when it has loaded one. */
		begins: () => session.fire("session_start", { reason: "resume" }),
		/**
		 * The fresh log this one rolls over into now, as rollover-workflow
		 * makes it: what each extension asks carried, then the entries a
		 * rollover keeps of the session's branch, which ends in the
		 * compaction it rolls at.
		 */
		rolls: (id = ROLLED): Entry[] => {
			if (last === undefined) throw new Error("no compaction to roll at");
			const keptFrom = `made-${++made}`;
			const held: { id?: string }[] = [
				{ type: "message", timestamp: last.timestamp },
				...(session.ctx.sessionManager.getBranch() as object[]),
				{ type: "message", id: keptFrom, timestamp: last.timestamp },
				{ type: "compaction", firstKeptEntryId: keptFrom, ...last },
			];
			const ids = held.map((entry) => entry.id ?? `made-${++made}`);
			const branch = held.map((entry, index) => ({
				...entry,
				id: ids[index],
				parentId: ids[index - 1] ?? null,
			})) as Entry[];
			// Asked once the branch is whole, as rollover-workflow asks.
			start.push(...branch.slice(-2));
			const carry = { carried: {} };
			session.pi.events.emit(ROLLOVER_CARRY, carry);
			const rolled = rollOver(branch, {
				parentSession: "/logs/the-session.jsonl",
				cwd: "/work",
				carried: carry.carried,
				id,
			});
			if (rolled === undefined) throw new Error("nothing rolled over");
			return [...rolled.entries];
		},
		/** What the session's log was given of `customType`, oldest first. */
		kept: (customType: string) =>
			session.entries
				.filter((entry) => entry.customType === customType)
				.map((entry) => entry.data),
		/** The session's log is compacted now. */
		compacts: () => {
			last = {
				id: `compaction-${++compactions}`,
				timestamp: new Date().toISOString(),
			};
			return session.fire("session_compact", {
				compactionEntry: { id: last.id },
			});
		},
		/** A `standing` call is answered; what was told after it, if anything. */
		stands: async (over: object = {}): Promise<string | undefined> => {
			const answer = (await session.fire("tool_result", {
				toolName: "standing",
				input: {},
				content: [{ type: "text", text: "The strip is set." }],
				isError: false,
				...over,
			})) as { content: { text: string }[] } | undefined;
			if (answer === undefined) return undefined;
			expect(answer.content[0]?.text).toBe("The strip is set.");
			return answer.content[1]?.text;
		},
		/** A `mesh_sprout` call is answered with `details`. */
		sprouts: (details: unknown, isError = false) =>
			session.fire("tool_result", {
				toolName: "mesh_sprout",
				input: {},
				content: [{ type: "text", text: "Sprouted." }],
				details,
				isError,
			}),
		/**
		 * A call of the hypha tool asking `input` is answered with
		 * `details`, under the name `tool` it was called by.
		 */
		spawns: (input: object, details: unknown, tool = "hypha") =>
			session.fire("tool_result", {
				toolName: tool,
				input,
				content: [{ type: "text", text: "Opened." }],
				details,
				isError: false,
			}),
	};
}

/** Compactions since a telling that have a session told again. */
const TOLD_AGAIN_AFTER = 3;

/**
 * As many compactions more of a session's log as have it told again,
 * a minute apart from `from`.
 */
export async function compactedAgain(
	session: { compacts: () => Promise<unknown> },
	from: number,
): Promise<void> {
	for (let done = 0; done < TOLD_AGAIN_AFTER; done++) {
		vi.setSystemTime(from + done * 60_000);
		await session.compacts();
	}
}

/** `count` compactions of a session's log, an hour apart, the last at noon. */
export async function compacted(
	session: ReturnType<typeof loaded>,
	count: number,
): Promise<void> {
	for (let left = count - 1; left >= 0; left--) {
		vi.setSystemTime(NOON - left * HOUR);
		await session.compacts();
	}
}

/** One more change of the quest's that reached trunk at `at`. */
export function landed(number: number, at: number): void {
	const url = `https://github.com/acme/widgets/pull/${number}`;
	keepProposed(world.places.ownChanges, QUEST, [url]);
	const change = ownChanges(world.places.ownChanges, QUEST).find(
		(one) => one.url === url,
	);
	if (change === undefined) throw new Error(`${url} is not kept`);
	keepStands(change, {
		state: "merged",
		onTrunk: true,
		mergedAt: at,
		readAt: at,
	});
}
