/**
 * The session that holds a hypha, as the launcher's start is told it
 * before it opens anything: one its record reads live here, one parked,
 * one on another machine by its presence, and nobody for a session
 * that ended, one that can't be told or the asker itself.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	attachedIn,
	heldLine,
	presenceMaySay,
} from "../../../../extensions/quest-workflow/starts/held-start.ts";
import {
	type HolderFacts,
	holderOf,
} from "../../../../extensions/quest-workflow/starts/hypha-holder.ts";
import type { LivenessAsked } from "../../../../lib/mesh/on-quest.ts";
import type { Presence } from "../../../../lib/mesh/presence.ts";

const HYPHA = "QEST-20261218-AAA111";

function presence(session: string, over: Partial<Presence> = {}): Presence {
	return {
		session,
		addresses: [session.toUpperCase()],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-18T05:00:00.000Z",
		quest: HYPHA,
		...over,
	};
}

/** A machine that says each session stands as `standing` names it. */
function machine(standing: Record<string, string> = {}): LivenessAsked {
	return {
		census: async (everyone) => ({
			present: everyone.filter((one) => standing[one.session] !== "gone"),
		}),
		liveness: async (one) => standing[one.session] ?? "present",
	};
}

/** The facts of a machine named skiff, with nothing recorded and nobody present. */
function facts(over: Partial<HolderFacts> = {}): HolderFacts {
	return {
		recorded: async () => [],
		everyone: () => [],
		asked: machine(),
		here: "skiff",
		...over,
	};
}

describe("the session that holds a hypha", () => {
	it("is the one its record reads live here, with no address where it has no presence", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({ recorded: async () => [{ id: "sess-here", liveness: "live" }] }),
		);

		expect(holder).toEqual({
			address: "-",
			machine: "skiff",
			session: "sess-here",
			state: "live",
		});
		expect(holder && heldLine(holder)).toBe("held - skiff sess-here live");
	});

	it("is one running here by the address its presence signs with", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				recorded: async () => [{ id: "sess-here", liveness: "live" }],
				everyone: () => [
					presence("sess-here", { addresses: ["AAA111", "SESSHERE"] }),
				],
			}),
		);

		expect(holder && heldLine(holder)).toBe("held AAA111 skiff sess-here live");
	});

	it("is a parked one, said parked", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				// Its process ended as it parked, so its record reads dead.
				recorded: async () => [{ id: "rests", liveness: "dead" }],
				everyone: () => [presence("rests", { state: "parked" })],
			}),
		);

		expect(holder && heldLine(holder)).toBe("held RESTS skiff rests parked");
	});

	it("is one on another machine of the realm, by its presence alone", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({ everyone: () => [presence("far", { machine: "kestrel" })] }),
		);

		expect(holder && heldLine(holder)).toBe("held FAR kestrel far live");
	});

	it("names the machine a relayed session runs on, not the link it came through", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				everyone: () => [
					presence("far", {
						machine: "kestrel",
						relayedFrom: "osprey",
						state: "parked",
					}),
				],
			}),
		);

		expect(holder && heldLine(holder)).toBe("held FAR osprey far parked");
	});

	it("is nobody where no session is recorded or present", async () => {
		expect(await holderOf(HYPHA, facts())).toBeUndefined();
	});

	it("is nobody for a session that ended, one that is gone and one that can't be told", async () => {
		expect(
			await holderOf(
				HYPHA,
				facts({
					recorded: async () => [
						{ id: "ended", liveness: "dead" },
						{ id: "far", liveness: "unknown" },
						{ id: "left", liveness: "detached" },
					],
					everyone: () => [
						presence("ended", { ended: "2026-12-18T04:00:00.000Z" }),
						presence("crashed"),
						presence("far", { machine: "tern" }),
					],
					asked: machine({ crashed: "gone", far: "unknown" }),
				}),
			),
		).toBeUndefined();
	});

	it("is nobody for a live record whose presence says it moved to another hypha", async () => {
		expect(
			await holderOf(
				HYPHA,
				facts({
					recorded: async () => [{ id: "moved", liveness: "live" }],
					everyone: () => [
						presence("moved", { quest: "QEST-20261218-BBB222" }),
					],
				}),
			),
		).toBeUndefined();
	});

	it("never counts the session that asks", async () => {
		expect(
			await holderOf(
				HYPHA,
				facts({
					recorded: async () => [{ id: "asker", liveness: "live" }],
					everyone: () => [presence("asker")],
					self: "asker",
				}),
			),
		).toBeUndefined();
	});

	it("is nobody where the records or the presences can't be read", async () => {
		expect(
			await holderOf(
				HYPHA,
				facts({
					recorded: () => Promise.reject(new Error("unreadable")),
					everyone: () => {
						throw new Error("unreadable");
					},
				}),
			),
		).toBeUndefined();
	});

	it("names a running one before a parked one, and then the one that has signed longest", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				everyone: () => [
					presence("rests", {
						state: "parked",
						signsSince: "2026-12-18T01:00:00.000Z",
					}),
					presence("later", { signsSince: "2026-12-18T03:00:00.000Z" }),
					presence("first", { signsSince: "2026-12-18T02:00:00.000Z" }),
				],
			}),
		);

		expect(holder?.session).toBe("first");
	});

	it("says a dash for a field that is no plain word, and leaves out a session no line can name", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				everyone: () => [
					presence("two words"),
					presence("--resume"),
					presence("sess\u001b[2J"),
					presence("sess", { addresses: ["A B"], machine: "" }),
				],
			}),
		);

		expect(holder && heldLine(holder)).toBe("held - - sess live");
	});

	// The launcher hands these on, so neither may read as an option.
	it("says a dash for an address or a machine that opens as an option would", async () => {
		const holder = await holderOf(
			HYPHA,
			facts({
				everyone: () => [
					presence("sess", { addresses: ["-A"], machine: "-oProxy=x" }),
				],
			}),
		);

		expect(holder && heldLine(holder)).toBe("held - - sess live");
	});
});

describe("whether a session could hold a hypha, read before the judge is loaded", () => {
	let root: string;

	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "held-start-"));
	});
	afterEach(() => {
		rmSync(root, { recursive: true, force: true });
	});

	/** Lay `said` as a presence file named `name`. */
	function laid(name: string, said: unknown): void {
		writeFileSync(
			join(root, name),
			typeof said === "string" ? said : JSON.stringify(said),
		);
	}

	it("is so for a presence that says the hypha and no end", () => {
		laid("other.json", presence("other", { quest: "QEST-20261218-BBB222" }));
		laid("runs.json", presence("runs"));

		expect(
			presenceMaySay(root, HYPHA),
			"a presence saying the hypha and no end may hold it",
		).toBe(true);
	});

	it("is not for one that ended, one that names the hypha only beside its own, and a file that is no presence's", () => {
		laid("ended.json", presence("ended", { ended: "2026-12-18T04:00:00Z" }));
		laid(
			"ramus.json",
			presence("ramus", { quest: "QEST-20261218-BBB222", owns: [HYPHA] }),
		);
		laid("none.json", { session: "none" });
		laid("list.json", [HYPHA]);
		laid("notes.txt", JSON.stringify(presence("runs")));

		expect(
			presenceMaySay(root, HYPHA),
			"none of these files says a session still at the hypha's tip",
		).toBe(false);
		expect(
			presenceMaySay(join(root, "no-folder"), HYPHA),
			"a folder that isn't there holds no presence",
		).toBe(false);
	});

	// Such a file is the judge's to make of, so it is never read as nobody.
	it("is so for a file that can't be read as JSON, and a folder that can't be listed", () => {
		laid("half.json", '{"session":"half","quest":"QEST-2026');

		expect(
			presenceMaySay(root, HYPHA),
			"a half-written presence is left to the judge",
		).toBe(true);
		expect(
			presenceMaySay(join(root, "half.json"), HYPHA),
			"a folder that can't be listed is left to the judge",
		).toBe(true);
	});

	it("reads a presence's hypha on one line, as every reader of a presence does", () => {
		laid("runs.json", presence("runs", { quest: `${HYPHA}\n` }));

		expect(
			presenceMaySay(root, HYPHA),
			"a hypha said with a line's end after it is still that hypha",
		).toBe(true);
	});

	/** Write the hypha's record with `sessions` as its front matter's lines. */
	function recorded(...sessions: string[]): void {
		mkdirSync(join(root, HYPHA), { recursive: true });
		writeFileSync(
			join(root, HYPHA, "README.md"),
			[
				"---",
				`id: ${HYPHA}`,
				"kind: quest",
				"parent: null",
				"status: active",
				"priority: driving",
				"rank: 1",
				"started: 2026-12-18",
				"updated: 2026-12-18",
				...(sessions.length > 0
					? ["sessions:", ...sessions]
					: ["sessions: []"]),
				"---",
				"# Lead",
				"",
			].join("\n"),
		);
	}

	it("names the sessions its record still has attached, and none it detached", () => {
		recorded(
			"  - id: sess-left",
			"    status: detached",
			"  - id: sess-there",
			"    status: active",
		);

		expect(attachedIn(root, HYPHA).map((one) => one.id)).toEqual([
			"sess-there",
		]);
	});

	it("names none where the record lists none, there is no record, or the id is no hypha's", () => {
		expect(attachedIn(root, HYPHA), "no record").toEqual([]);
		recorded();
		expect(attachedIn(root, HYPHA), "none listed").toEqual([]);
		expect(attachedIn(root, "../elsewhere"), "no hypha's id").toEqual([]);
	});
});
