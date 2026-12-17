/**
 * A room's seat started again on a harness tree of its session's own:
 * which call of the reload tool asks for such a start, what is checked
 * of the tree before one is queued, and what the pi it starts says.
 *
 * Counted on one cloud machine on 16 and 17 December: a reload onto a
 * tree was refused each time it was called, since pi is handed the
 * harness as a folder there and no settings entry is there to swap.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
	createEventBus,
	type ExtensionAPI,
	type ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { PACKAGE_NAME } from "../../../extensions/reload-workflow/lifecycle.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import {
	askOnto,
	type Onto,
	ontoStood,
	sayStartedOnto,
	startedOntoSaid,
	startInPlaceOfReload,
} from "../../../extensions/reload-workflow/tree-start.ts";
import { againCommand } from "../../../lib/internal/reload/laid.ts";
import type { LoadReport } from "../../../lib/internal/reload/load-check.ts";
import type { PackageSettings } from "../../../lib/internal/reload/settings.ts";

/** Settings that name no package at all, as a room's do. */
const NAMING_NONE: PackageSettings = {
	read: () => [],
	write: async () => {},
	rootOf: () => undefined,
};

const NEEDED = [
	"extensions/sandbox-file-interceptor/index.ts",
	"extensions/shell-workflow/index.ts",
	"extensions/secret-scrub-interceptor/index.ts",
];

let dir: string;
let tree: string;
let says: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "tree-start-"));
	tree = join(dir, "trees", "mine", "harness");
	for (const file of NEEDED) {
		mkdirSync(dirname(join(tree, file)), { recursive: true });
		writeFileSync(join(tree, file), "");
	}
	writeFileSync(
		join(tree, "package.json"),
		JSON.stringify({ name: PACKAGE_NAME }),
	);
	says = join(dir, "launcher-says");
	writeFileSync(says, "keeps-sessions\ntakes-harness-tree\n");
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("the start a room's seat asks for in place of a reload", () => {
	it("is one on the tree, where the settings name no entry and the launcher says it takes one", () => {
		expect(
			startInPlaceOfReload(
				{ reason: "try it", onto: tree },
				tree,
				NAMING_NONE,
				{},
				says,
			),
		).toEqual({ reason: "try it", tree });
	});

	it("is none where the launcher doesn't say so, and the reload's own refusal stands", () => {
		writeFileSync(says, "keeps-sessions\n");

		expect(
			startInPlaceOfReload({ reason: "try it" }, tree, NAMING_NONE, {}, says),
		).toBeUndefined();
	});

	it("is none where the settings name an entry a reload swaps the tree in for", () => {
		// An install of this harness, as a machine at home names one.
		const install = join(dir, "installed");
		mkdirSync(install);
		writeFileSync(
			join(install, "package.json"),
			JSON.stringify({ name: PACKAGE_NAME }),
		);
		const namingIt: PackageSettings = {
			read: () => [install],
			write: async () => {},
			rootOf: () => install,
		};

		expect(
			startInPlaceOfReload({ reason: "try it" }, tree, namingIt, {}, says),
		).toBeUndefined();
	});

	it("is one back on the harness laid, where this pi runs a tree its launcher took and the install is named", () => {
		expect(
			startInPlaceOfReload(
				{ reason: "done", onto: "installed" },
				undefined,
				NAMING_NONE,
				{ PI_ROOM_HARNESS_TREE: tree },
				says,
			),
		).toEqual({ reason: "done" });
	});

	it("is none for the install named by a pi that runs the harness laid, which a reload reads again", () => {
		expect(
			startInPlaceOfReload(
				{ reason: "read the settings again", onto: "installed" },
				undefined,
				NAMING_NONE,
				{},
				says,
			),
		).toBeUndefined();
	});
});

describe("the command a seat names to be started again on a tree", () => {
	it("names the tree last, after the model flags, where its node's screen takes one", () => {
		expect(
			againCommand("the-session", ["--thinking", "high"], "/trees/a/harness"),
		).toEqual([
			"pi",
			"--session",
			"the-session",
			"--thinking",
			"high",
			"--harness-tree",
			"/trees/a/harness",
		]);
	});
});

/** A seat that records what it is asked, and keeps a start for `why`. */
function standIn(why?: string) {
	const asked: Onto[] = [];
	const state = { dropped: 0 };
	return {
		asked,
		state,
		room: {
			onto: (one: Onto) => {
				asked.push(one);
				return why;
			},
			drop: () => {
				state.dropped += 1;
				return true;
			},
		},
	};
}

const LOADS: LoadReport = { ok: true, failures: [], commands: 41 };

describe("an ask for a start on a tree", () => {
	it("is queued once the tree loads in a pi of its own, and says when the start is made and whose guards then run", async () => {
		const seat = standIn();
		const progress: string[] = [];

		const said = await askOnto(
			seat.room,
			{ reason: "try it", tree },
			(text) => progress.push(text),
			async () => LOADS,
		);

		expect(seat.asked).toEqual([{ reason: "try it", tree }]);
		expect(seat.state.dropped).toBe(0);
		expect(progress).toHaveLength(1);
		expect(said).toBe(
			`A start on ${tree} is queued. It loads in a pi of its own: 41 commands, no extension failed. This session starts again on it, on this conversation, as soon as this run ends, so end your turn now, without another call. When it has started, a message says which code runs and you carry on from there; where something keeps it, as a command still out that a start can't carry or text typed and unsent, a message says what. The harness's guards inside pi are that tree's from then until the session's next start.`,
		);
	});

	it("is refused, and nothing queued, for a tree that lacks what the launcher needs of a harness", async () => {
		rmSync(join(tree, "extensions", "secret-scrub-interceptor"), {
			recursive: true,
		});
		const seat = standIn();

		await expect(
			askOnto(
				seat.room,
				{ reason: "try it", tree },
				() => {},
				async () => LOADS,
			),
		).rejects.toThrow(
			`Nothing starts this session again on ${tree}: it lacks extensions/secret-scrub-interceptor/index.ts, which this machine's launcher needs of a harness before it starts a session on it. Try the tree in a pi of its own, as a command: \`pi -p --no-session --no-extensions -e ${tree} "<what to try>"\`.`,
		);

		expect(seat.asked).toEqual([]);
	});

	it("is refused with what keeps the seat, where something does for good", async () => {
		const seat = standIn("its room keeps no conversation across a start");
		let loaded = 0;

		await expect(
			askOnto(
				seat.room,
				{ reason: "try it", tree },
				() => {},
				async () => {
					loaded += 1;
					return LOADS;
				},
			),
		).rejects.toThrow(
			`Nothing starts this session again on ${tree}: its room keeps no conversation across a start. Try the tree in a pi of its own`,
		);

		expect(loaded, "no pi is started to load a tree nothing will run").toBe(0);
	});

	it("is dropped again where the tree doesn't load, and says what failed", async () => {
		const seat = standIn();

		await expect(
			askOnto(
				seat.room,
				{ reason: "try it", tree },
				() => {},
				async () => ({
					ok: false,
					failures: [],
					problem: "pi never answered",
				}),
			),
		).rejects.toThrow(
			/pi never answered[\s\S]*Nothing is started again\. Fix what failed and ask again\./u,
		);

		expect(seat.state.dropped).toBe(1);
	});

	it("loads nothing for a start back on the harness laid", async () => {
		const seat = standIn();

		const said = await askOnto(
			seat.room,
			{ reason: "done" },
			() => {},
			async () => {
				throw new Error("no tree to load");
			},
		);

		expect(said).toMatch(
			/^A start on the harness laid for this machine is queued\. This session starts again on it/u,
		);
		expect(said).not.toContain("guards");
	});
});

/** A custom entry as a session's branch holds one. */
const entry = (customType: string, data: Record<string, unknown>) => ({
	type: "custom",
	customType,
	data,
});

describe("where a conversation stands with the starts its session asked for", () => {
	const asked = { reason: "try it", tree: "/trees/mine/harness" };

	it("owes the outcome of the newest start that carries an ask", () => {
		expect(
			ontoStood([
				entry(RESTARTING_ENTRY, { laid: "/store/now" }),
				entry(RESTARTING_ENTRY, { laid: asked.tree, asked }),
				{ type: "message" },
			]),
		).toEqual({ owed: asked });
	});

	it("owes nothing for a start its node's own lay made, or one whose quit didn't hold", () => {
		expect(
			ontoStood([
				entry(RESTARTING_ENTRY, { laid: asked.tree, asked }),
				entry(RESTARTING_ENTRY, { laid: "/store/now" }),
			]),
		).toEqual({});
		expect(
			ontoStood([
				entry(RESTARTING_ENTRY, { laid: asked.tree, asked }),
				entry(RESTARTING_ENTRY, { laid: asked.tree, stayed: true }),
			]),
		).toEqual({});
	});

	it("owes nothing once a pi has said it, and keeps the tree that pi ran", () => {
		expect(
			ontoStood([
				entry(RESTARTING_ENTRY, { laid: asked.tree, asked }),
				entry("reload-onto-said", { tree: asked.tree }),
			]),
		).toEqual({ ran: asked.tree });
	});
});

describe("what the pi a start made says of it", () => {
	const loadedFrom = (root: string) => ({ root });

	it("says it runs the tree, by its launcher's word, and how long the tree's guards run", () => {
		const said = startedOntoSaid(
			{ reason: "try the new mark", tree },
			loadedFrom("/run/seat/harness"),
			{ PI_ROOM_HARNESS_TREE: tree },
		);

		expect(said).toMatch(
			new RegExp(
				`^Started again on ${tree}, as asked: try the new mark\\. `,
				"u",
			),
		);
		expect(said).toContain(
			"The harness's guards inside this pi are that tree's until its next start: a start made for any other reason, a park and a wake included, takes up the harness laid for this machine again",
		);
		expect(said).toMatch(/Carry on from where you were\.$/u);
	});

	it("says its launcher did not take the tree, and why, where it began on the harness laid", () => {
		expect(
			startedOntoSaid({ reason: "try it", tree }, loadedFrom("/store/now"), {
				PI_ROOM_HARNESS_TREE_REFUSED: "it is not owned by worker",
			}),
		).toBe(
			`This session was started again to run ${tree}, as asked (try it), and its launcher did not take the tree: it is not owned by worker. ${PACKAGE_NAME} runs /store/now, not its install: pi's settings name no install of it. Try the tree in a pi of its own, as a command: \`pi -p --no-session --no-extensions -e ${tree} "<what to try>"\`.`,
		);
	});

	it("goes by the folder it loaded from where its launcher set neither word", () => {
		expect(
			startedOntoSaid({ reason: "try it", tree }, loadedFrom(tree), {}),
		).toMatch(/^Started again on /u);
		expect(
			startedOntoSaid({ reason: "try it", tree }, loadedFrom("/store/now"), {}),
		).toMatch(/^This session was started again to run /u);
	});

	it("says it runs the harness laid again, where that was asked", () => {
		expect(
			startedOntoSaid({ reason: "done" }, loadedFrom("/store/now"), {}),
		).toMatch(
			/^Started again on the harness laid for this machine, as asked: done\. .* Carry on from where you were\.$/u,
		);
	});
});

describe("a pi as it starts", () => {
	/** A pi and its session, whose branch holds `held` and what it appends. */
	function started(held: readonly unknown[]) {
		const branch = [...held];
		const told: { content?: unknown }[] = [];
		const pi = {
			events: createEventBus(),
			appendEntry: (type: string, data: Record<string, unknown>) => {
				branch.push(entry(type, data));
			},
			sendMessage: (message: { content?: unknown }) => {
				told.push(message);
			},
		} as unknown as ExtensionAPI;
		const ctx = {
			sessionManager: { getBranch: () => branch },
		} as unknown as ExtensionContext;
		return { pi, ctx, branch, told };
	}

	it("says what the start its session asked for runs, once", () => {
		const asked = { reason: "try it", tree };
		const seat = started([entry(RESTARTING_ENTRY, { laid: tree, asked })]);

		sayStartedOnto(seat.pi, seat.ctx, { root: tree }, {});
		sayStartedOnto(seat.pi, seat.ctx, { root: tree }, {});

		expect(seat.told.map((one) => String(one.content).slice(0, 16))).toEqual([
			"Started again on",
		]);
	});

	it("tells a session last told it runs a tree, once, that a pi started afresh runs it no longer", () => {
		const asked = { reason: "try it", tree };
		const seat = started([entry(RESTARTING_ENTRY, { laid: tree, asked })]);
		sayStartedOnto(seat.pi, seat.ctx, { root: tree }, {});

		sayStartedOnto(seat.pi, seat.ctx, { root: "/store/now" }, {});
		sayStartedOnto(seat.pi, seat.ctx, { root: "/store/now" }, {});

		expect(seat.told.slice(1).map((one) => one.content)).toEqual([
			`This session no longer runs ${tree}: this pi was started afresh, and a start that names no tree takes up the harness laid for this machine. ${PACKAGE_NAME} runs /store/now, not its install: pi's settings name no install of it. Call reload with onto that tree to run it again.`,
		]);
	});

	it("says nothing in a conversation that asked for no start", () => {
		const seat = started([entry(RESTARTING_ENTRY, { laid: "/store/now" })]);

		sayStartedOnto(seat.pi, seat.ctx, { root: "/store/now" }, {});

		expect(seat.told).toEqual([]);
		expect(seat.branch).toHaveLength(1);
	});
});
