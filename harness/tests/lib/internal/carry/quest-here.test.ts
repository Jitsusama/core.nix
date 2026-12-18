/**
 * What a quest has on this machine for `pi-carry`: read from the quest
 * workflow's session records, the quest's README, the work broker's
 * records and pi's session store.
 */

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { hostname, tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createTreeMemory } from "../../../../lib/core/work/memory.ts";
import { heldToRealm } from "../../../../lib/internal/carry/above-realm.ts";
import {
	questHere,
	type Stores,
} from "../../../../lib/internal/carry/quest-here.ts";
import { serializeQuestFrontMatter } from "../../../../lib/internal/quest/documents/frontmatter.ts";
import {
	keepSeatSessions,
	readSeatSessions,
} from "../../../../lib/internal/quest/sessions/seat-sessions.ts";
import type { SessionRecord } from "../../../../lib/internal/quest/sessions/session-registry.ts";

const QUEST = "QEST-20261107-CARRY1";

/** No pi runs or holds any session, and no host's roster keeps one. */
const STILL = {
	runs: () => false,
	parked: () => false,
	hosts: () => ({ holds: new Map<string, string>(), unread: [] }),
};

/** Empty stores in a folder of their own, on a machine made to work. */
function stores(): Stores & { root: string } {
	const root = mkdtempSync(join(tmpdir(), "quest-here-"));
	const at = (name: string) => {
		const dir = join(root, name);
		mkdirSync(dir, { recursive: true });
		return dir;
	};
	return {
		root,
		registry: at("registry"),
		quests: at("quests"),
		treeRecords: at("cut"),
		sessionStore: at("sessions"),
		workspaces: at("scratches"),
		aboveStays: undefined,
	};
}

/** A session record as the quest workflow writes one. */
function record(
	at: Stores,
	sessionId: string,
	over: Partial<SessionRecord> = {},
): void {
	const written: SessionRecord = {
		sessionId,
		instanceId: `i-${sessionId}`,
		cwd: `/home/joel/src/${sessionId}`,
		quest: QUEST,
		openedAt: "2026-11-07T20:00:00.000Z",
		...over,
	};
	writeFileSync(
		join(at.registry, `${sessionId}.json`),
		JSON.stringify(written),
	);
}

describe("what a quest has on this machine", () => {
	it("names the sessions nobody closed that no pi runs or holds parked", () => {
		const at = stores();
		record(at, "s-rest");
		record(at, "s-runs");
		record(at, "s-parked");
		record(at, "s-quit", {
			closedAt: "2026-11-07T21:00:00.000Z",
			endReason: "quit",
		});
		record(at, "s-lost", {
			closedAt: "2026-11-07T21:00:00.000Z",
			endReason: "died",
		});
		record(at, "s-elsewhere", { quest: "QEST-20261107-OTHER1" });
		const folder = join(at.sessionStore, "--home-joel-src-s-rest--");
		mkdirSync(folder);
		writeFileSync(
			join(folder, "2026-11-07T20-00-00-000Z_s-rest.jsonl"),
			"{}\n",
		);
		mkdirSync(join(at.quests, QUEST));
		writeFileSync(
			join(at.quests, QUEST, "README.md"),
			`${serializeQuestFrontMatter({
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-11-07",
				updated: "2026-11-07",
				aliases: [],
				sessions: [{ id: "s-rest", name: "Resting" }],
			})}\n# Carry\n`,
		);

		const here = questHere(QUEST, at, {
			runs: (one) => one.sessionId === "s-runs",
			parked: (session) => session === "s-parked",
			hosts: STILL.hosts,
		});

		expect(here.resting).toEqual([
			{
				id: "s-lost",
				cwd: "/home/joel/src/s-lost",
			},
			{
				id: "s-rest",
				cwd: "/home/joel/src/s-rest",
				title: "Resting",
				file: join(folder, "2026-11-07T20-00-00-000Z_s-rest.jsonl"),
			},
		]);
	});

	// OSPHT4 [2e4aacbc], KP0L6A [9301591f], 15 November: a session pi
	// rolled over into died before its pi ran a turn, its log only its
	// parent's history, and carrying it would start that old copy there
	// while its parent's line of sessions went on.
	it("leaves out a session whose log holds nothing after its start", () => {
		const at = stores();
		const lost = {
			closedAt: "2026-11-13T19:24:49.341Z",
			endReason: "died" as const,
		};
		record(at, "s-never-ran", lost);
		record(at, "s-ran", lost);
		const folder = join(at.sessionStore, "--home-joel--");
		mkdirSync(folder);
		const log = (id: string, entries: readonly object[]) => {
			const file = join(folder, `2026-11-13T19-24-49-262Z_${id}.jsonl`);
			const header = {
				type: "session",
				id,
				timestamp: "2026-11-13T19:24:49.262Z",
				parentSession: "/sessions/parent.jsonl",
			};
			writeFileSync(
				file,
				`${[header, ...entries].map((one) => JSON.stringify(one)).join("\n")}\n`,
			);
			return file;
		};
		const copied = [
			{ type: "message", timestamp: "2026-11-13T19:23:08.603Z" },
			{
				type: "custom",
				customType: "session-rollover",
				timestamp: "2026-11-13T19:24:49.262Z",
			},
		];
		log("s-never-ran", copied);
		const ran = log("s-ran", [
			...copied,
			{ type: "message", timestamp: "2026-11-13T19:30:00.000Z" },
		]);

		const here = questHere(QUEST, at, STILL);

		expect(here.resting, "a session that never ran was carried").toEqual([
			{ id: "s-ran", cwd: "/home/joel/src/s-ran", file: ran },
		]);
		expect(
			here.sessions.has("s-never-ran"),
			"its trees stopped being the quest's",
		).toBe(true);
	});

	// On 15 November this quest's own 01a1c91d, signalled on 13 November,
	// would have been carried, though 01a1ccc9 continued it and that
	// line of sessions still runs.
	it("leaves out a session a later one continued", () => {
		const at = stores();
		const lost = {
			closedAt: "2026-11-13T22:40:01.238Z",
			endReason: "signalled" as const,
		};
		record(at, "s-continued", lost);
		record(at, "s-left", lost);
		const folder = join(at.sessionStore, "--home-joel--");
		mkdirSync(folder);
		const log = (id: string, parent?: string) => {
			const file = join(folder, `2026-11-13T10-00-00-000Z_${id}.jsonl`);
			const header = {
				type: "session",
				id,
				timestamp: "2026-11-13T10:00:00.000Z",
				...(parent ? { parentSession: parent } : {}),
			};
			const turn = { type: "message", timestamp: "2026-11-13T11:00:00.000Z" };
			writeFileSync(
				file,
				`${JSON.stringify(header)}\n${JSON.stringify(turn)}\n`,
			);
			return file;
		};
		const continued = log("s-continued");
		const left = log("s-left");
		// The one that went on, under another quest's record or none.
		log("s-next", continued);

		const here = questHere(QUEST, at, STILL);

		expect(here.resting, "a continued session was carried").toEqual([
			{ id: "s-left", cwd: "/home/joel/src/s-left", file: left },
		]);
	});

	// A pack in a fence can't ask after a pi outside it, and says each
	// session it is asked of as one that stays (pack-parked-asked.ts).
	it("asks whether a pi runs only of the sessions that would otherwise rest", () => {
		const at = stores();
		const lost = {
			closedAt: "2026-11-13T22:40:01.238Z",
			endReason: "signalled" as const,
		};
		record(at, "s-continued", lost);
		record(at, "s-never-ran");
		record(at, "s-rests");
		record(at, "s-quit", {
			closedAt: "2026-11-13T22:40:01.238Z",
			endReason: "quit",
		});
		const folder = join(at.sessionStore, "--home-joel--");
		mkdirSync(folder);
		const log = (id: string, entries: object[], parent?: string) => {
			const file = join(folder, `2026-11-13T10-00-00-000Z_${id}.jsonl`);
			const header = {
				type: "session",
				id,
				timestamp: "2026-11-13T10:00:00.000Z",
				...(parent ? { parentSession: parent } : {}),
			};
			writeFileSync(
				file,
				`${[header, ...entries].map((one) => JSON.stringify(one)).join("\n")}\n`,
			);
			return file;
		};
		const turn = { type: "message", timestamp: "2026-11-13T11:00:00.000Z" };
		log("s-next", [turn], log("s-continued", [turn]));
		log("s-rests", [turn]);
		log(
			"s-never-ran",
			[
				{ type: "message", timestamp: "2026-11-13T09:23:08.603Z" },
				{
					type: "custom",
					customType: "session-rollover",
					timestamp: "2026-11-13T09:24:49.262Z",
				},
			],
			"/sessions/parent.jsonl",
		);
		const asked: string[] = [];

		const here = questHere(QUEST, at, {
			...STILL,
			runs: (one) => {
				asked.push(one.sessionId);
				return false;
			},
		});

		expect(
			here.resting.map((one) => one.id),
			"the one session that rests",
		).toEqual(["s-rests"]);
		expect(asked, "and no other was asked after").toEqual(["s-rests"]);
	});

	it("names every session it has had, its trees here and the broker's", () => {
		const at = stores();
		record(at, "s-now");
		record(at, "s-moved-on", {
			quest: "QEST-20261107-OTHER1",
			previousQuests: { [QUEST]: "2026-11-07T20:30:00.000Z" },
		});
		const here = join(at.root, "trees", "here");
		const held = join(at.root, "trees", "held");
		mkdirSync(here, { recursive: true });
		mkdirSync(held, { recursive: true });
		createTreeMemory(at.treeRecords).remember({
			identity: { key: "held", shareable: false },
			path: held,
			providerId: "git",
			sessions: ["s-moved-on"],
		});
		mkdirSync(join(at.quests, QUEST));
		writeFileSync(
			join(at.quests, QUEST, "README.md"),
			`${serializeQuestFrontMatter({
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-11-07",
				updated: "2026-11-07",
				aliases: [],
				sessions: [{ id: "s-readme" }],
				trees: [
					{ path: here, providerId: "git", host: hostname() },
					// A host that can't be this one: the check host's own name was
					// this machine's when the check ran there (Y9XISP, 8 November).
					{
						path: "/elsewhere/tree",
						providerId: "git",
						host: `${hostname()}-elsewhere`,
					},
				],
			})}\n# Carry\n`,
		);

		const found = questHere(QUEST, at, STILL);

		expect([...found.sessions].sort()).toEqual([
			"s-moved-on",
			"s-now",
			"s-readme",
		]);
		expect(found.trees).toEqual([here]);
		expect(found.held).toEqual([{ path: held, sessions: ["s-moved-on"] }]);
	});

	it("names a Wharf tree by the src its checkout stands in", () => {
		const at = stores();
		// A Wharf dev-tree stands as trees/<name>/src, its git in src, while
		// the quest's README names trees/<name>, as tree-add writes it
		// (0FX11G's and MZ5YL7's carries, 27 November).
		const world = join(at.root, "wharf", "trees", "dev");
		mkdirSync(join(world, "src", ".git"), { recursive: true });
		const own = join(at.root, "trees", "own");
		mkdirSync(join(own, ".git"), { recursive: true });
		mkdirSync(join(own, "src", ".git"), { recursive: true });
		// Neither it nor its src has a git, so nothing says it is a checkout
		// one level down.
		const bare = join(at.root, "trees", "bare");
		mkdirSync(join(bare, "src"), { recursive: true });
		mkdirSync(join(at.quests, QUEST));
		writeFileSync(
			join(at.quests, QUEST, "README.md"),
			`${serializeQuestFrontMatter({
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-11-27",
				updated: "2026-11-27",
				aliases: [],
				sessions: [],
				trees: [
					{ path: world, providerId: "dev-tree", host: hostname() },
					{ path: own, providerId: "git", host: hostname() },
					{ path: bare, providerId: "git", host: hostname() },
				],
			})}\n# Carry\n`,
		);

		const found = questHere(QUEST, at, STILL);

		expect(
			found.trees,
			"a Wharf tree by its src, and a tree with a git of its own or none at all as named",
		).toEqual([join(world, "src"), own, bare]);
	});

	it("names the README of a quest above it that an earlier carry brought here", () => {
		const at = stores();
		const hub = "QEST-20261102-HUBQQQ";
		const readme = (id: string, parent?: string) =>
			`---\nid: ${id}\nkind: quest\n${parent ? `parent: ${parent}\n` : ""}status: active\npriority: active\nrank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n---\n\n# ${id}\n`;
		mkdirSync(join(at.quests, QUEST), { recursive: true });
		writeFileSync(join(at.quests, QUEST, "README.md"), readme(QUEST, hub));
		const copy = join(at.workspaces ?? "", ".above", QUEST, hub);
		mkdirSync(copy, { recursive: true });
		writeFileSync(join(copy, "README.md"), readme(hub));

		expect(questHere(QUEST, at, STILL).above).toEqual([
			{ quest: hub, readme: readme(hub) },
		]);
	});

	it("names the README of each quest above it, read where its own is", () => {
		const at = stores();
		const hub = "QEST-20261102-HUBQQQ";
		const lead = "QEST-20261101-LEADQQ";
		const readme = (id: string, parent?: string) =>
			`---\nid: ${id}\nkind: quest\n${parent ? `parent: ${parent}\n` : ""}status: active\npriority: active\nrank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n---\n\n# ${id}\n`;
		for (const [id, parent] of [
			[QUEST, hub],
			[hub, lead],
			[lead, undefined],
		] as const) {
			mkdirSync(join(at.quests, id), { recursive: true });
			writeFileSync(join(at.quests, id, "README.md"), readme(id, parent));
		}

		expect(questHere(QUEST, at, STILL).above).toEqual([
			{ quest: hub, readme: readme(hub, lead) },
			{ quest: lead, readme: readme(lead) },
		]);
	});
});

describe("what a hypha has on a machine nothing made", () => {
	const hub = "QEST-20261102-HUBQQQ";
	const lead = "QEST-20261101-LEADQQ";
	const readme = (id: string, fields: string) =>
		`---\nid: ${id}\n${fields}kind: quest\nstatus: active\npriority: active\nrank: 1\nstarted: 2026-11-01\nupdated: 2026-11-01\n---\n\n# ${id}\n`;

	// What rests is carried by `pi-carry`, which tells no session what it
	// left: the README of another realm's hypha goes with none of them.
	it("names no README above it that doesn't name the node's realm", () => {
		const at = { ...stores(), aboveStays: heldToRealm("work") };
		const own = readme(
			QUEST,
			`realm: work\nworks-to: ${hub}\nparent: ${lead}\n`,
		);
		for (const [id, text] of [
			[QUEST, own],
			[hub, readme(hub, "realm: home\n")],
			[lead, readme(lead, "realm: work\n")],
		] as const) {
			mkdirSync(join(at.quests, id), { recursive: true });
			writeFileSync(join(at.quests, id, "README.md"), text);
		}

		expect(questHere(QUEST, at, STILL).above).toEqual([
			{ quest: lead, readme: readme(lead, "realm: work\n") },
		]);
	});
});

describe("what a quest has on a room, whose sessions lie beside the README", () => {
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	// The round on #2882: read from the README alone, a room's own
	// sessions were carried untitled and the ones only attached not at all.
	it("titles a resting session and counts an attached one from the room's own file", () => {
		vi.stubEnv("MYCELIUM_WORKER_SOCKET", "/run/mycelium/worker.sock");
		const at = stores();
		record(at, "s-rest");
		const folder = join(at.sessionStore, "--wharf-trees-s-rest--");
		mkdirSync(folder);
		writeFileSync(
			join(folder, "2026-11-07T20-00-00-000Z_s-rest.jsonl"),
			"{}\n",
		);
		const questDir = join(at.quests, QUEST);
		mkdirSync(questDir);
		writeFileSync(
			join(questDir, "README.md"),
			`${serializeQuestFrontMatter({
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-11-07",
				updated: "2026-11-07",
				aliases: [],
				sessions: [{ id: "s-home" }, { id: "s-left" }],
			})}\n# Carry\n`,
		);
		keepSeatSessions(questDir, {
			sessions: [{ id: "s-rest", name: "Resting" }, { id: "s-attached" }],
			gone: ["s-left"],
		});
		expect(readSeatSessions(questDir)?.sessions, "kept").toHaveLength(2);

		const here = questHere(QUEST, at, STILL);

		expect(here.resting.map((one) => [one.id, one.title])).toEqual([
			["s-rest", "Resting"],
		]);
		expect([...here.sessions].sort()).toEqual([
			"s-attached",
			"s-home",
			"s-rest",
		]);
	});
});

describe("what a quest has on this machine beside a host", () => {
	// A host takes up again what its roster keeps, whatever a record's
	// stamp says, so a session on one that no pi runs isn't resting:
	// carried, it would run in two places.
	it("names apart each session a host's roster keeps that no pi runs or holds parked", () => {
		const at = stores();
		record(at, "s-rest");
		record(at, "s-hosted");
		record(at, "s-runs");
		record(at, "s-parked");
		record(at, "s-quit", {
			closedAt: "2026-11-07T21:00:00.000Z",
			endReason: "quit",
		});
		record(at, "s-elsewhere", { quest: "QEST-20261107-OTHER1" });
		// Its trees are still this quest's to carry, so it is named too.
		record(at, "s-moved-on", {
			quest: "QEST-20261107-OTHER1",
			previousQuests: { [QUEST]: "2026-11-07T20:30:00.000Z" },
		});
		let readings = 0;

		const here = questHere(QUEST, at, {
			runs: (one) => one.sessionId === "s-runs",
			parked: (session) => session === "s-parked",
			hosts: () => {
				readings += 1;
				return {
					holds: new Map([
						["s-hosted", "work-background"],
						["s-runs", "work-background"],
						["s-parked", "work-background"],
						["s-quit", "home-attended"],
						["s-elsewhere", "work-background"],
						["s-moved-on", "work-background"],
					]),
					unread: [],
				};
			},
		});

		expect(here.resting.map((one) => one.id)).toEqual(["s-rest"]);
		expect(here.hosted).toEqual([
			{ id: "s-hosted", host: "work-background" },
			{ id: "s-moved-on", host: "work-background", elsewhere: true },
			{ id: "s-quit", host: "home-attended" },
		]);
		expect(here.doubt).toBeUndefined();
		expect(readings, "the rosters are read once").toBe(1);
	});

	it("says which rosters couldn't be read, beside those resting", () => {
		const at = stores();
		record(at, "s-rest");

		const here = questHere(QUEST, at, {
			...STILL,
			hosts: () => ({
				holds: new Map(),
				unread: [
					"/r/a-attended.json",
					"/r/b-attended.json",
					"/r/c-attended.json",
				],
			}),
		});

		expect(here.resting.map((one) => one.id)).toEqual(["s-rest"]);
		expect(here.hosted).toEqual([]);
		expect(here.doubt).toBe(
			"a host's roster here couldn't be read (/r/a-attended.json, /r/b-attended.json and 1 more), so whether a host keeps a session of this hypha can't be told until each is mended by hand or moved away, which has its host forget what it kept",
		);
	});

	it("names what the rosters that read keep, beside the doubt of one that didn't", () => {
		const at = stores();
		record(at, "s-quit", {
			closedAt: "2026-11-07T21:00:00.000Z",
			endReason: "quit",
		});

		const here = questHere(QUEST, at, {
			...STILL,
			hosts: () => ({
				holds: new Map([["s-quit", "work-background"]]),
				unread: ["/r/a-attended.json"],
			}),
		});

		expect(here.hosted).toEqual([{ id: "s-quit", host: "work-background" }]);
		expect(here.doubt).toMatch(
			/^a host's roster here couldn't be read \(\/r\/a-attended\.json\), /,
		);
	});

	// A machine's own sessions are listed beside the README and may have
	// no record here, and a host may keep one all the same.
	it("names a hosted session the quest only lists", () => {
		const at = stores();
		const questDir = join(at.quests, QUEST);
		mkdirSync(questDir, { recursive: true });
		writeFileSync(
			join(questDir, "README.md"),
			`${serializeQuestFrontMatter({
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "active",
				rank: 1,
				started: "2026-11-07",
				updated: "2026-11-07",
				aliases: [],
				sessions: [{ id: "s-listed" }],
				trees: [],
			})}\n# Listed\n`,
		);

		const here = questHere(QUEST, at, {
			...STILL,
			hosts: () => ({
				holds: new Map([["s-listed", "work-background"]]),
				unread: [],
			}),
		});

		expect([...here.sessions]).toEqual(["s-listed"]);
		expect(here.hosted).toEqual([{ id: "s-listed", host: "work-background" }]);
	});

	it("says why where reading the rosters throws, and reads on", () => {
		const at = stores();
		record(at, "s-rest");

		const here = questHere(QUEST, at, {
			...STILL,
			hosts: () => {
				throw new Error("EMFILE: too many\nopen files");
			},
		});

		expect(here.resting.map((one) => one.id)).toEqual(["s-rest"]);
		expect(here.doubt).toBe(
			"the hosts' rosters here couldn't be read, so whether a host keeps a session of this hypha can't be told until they read again: EMFILE: too many open files",
		);
	});
});
