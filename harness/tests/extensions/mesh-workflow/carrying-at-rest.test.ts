/**
 * A live session its node moves while it rests says so as it packs
 * itself: its done file says it lands parked and what a park keeps,
 * the presence a parking session leaves is in the log that goes, and
 * its warming's carry lies beside the done file before that file is
 * written. One with a word waiting says nothing, and what was laid for
 * a carry that then doesn't land it parked is taken back. Through
 * real git.
 */

import {
	appendFileSync,
	existsSync,
	readdirSync,
	readFileSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import {
	leavingAtRest,
	type RestOf,
	type RestPlaces,
} from "../../../extensions/mesh-workflow/peer/leaves-at-rest.ts";
import type { WarmingCarry } from "../../../lib/internal/cache/warming-carry.ts";
import {
	doneFileOf,
	handoverOf,
} from "../../../lib/internal/carry/handover.ts";
import { warmAlong } from "../../../lib/internal/carry/parked-along.ts";
import { stagingOf } from "../../../lib/internal/carry/stage.ts";
import { closeLanded } from "../../../lib/internal/carry/under-way.ts";
import { thisMachine } from "../../../lib/internal/machine/machine.ts";
import { questWorkspacesRoot } from "../../../lib/internal/quest/workspace/workspace-root.ts";
import {
	keptWaits,
	PRESENCE_KEPT,
	presenceKeptIn,
} from "../../../lib/mesh/worker-presences.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { presence } from "../../support/worker-node.ts";
import { holdingTree, session } from "./support/carrying.ts";

const QUEST = "QEST-20261218-ATREST";
const IDS = [
	"s-rest-says",
	"s-rest-lays",
	"s-rest-kept",
	"s-rest-order",
	"s-rest-word",
	"s-rest-late",
	"s-rest-unseen",
	"s-rest-cold",
	"s-rest-unlaid",
	"s-rest-unsaid",
	"s-rest-failed",
	"s-rest-never",
	"s-rest-ran",
	"s-rest-nolog",
	"s-rest-after",
	"s-rest-stale",
	"s-rest-staged",
];

/** When the pack is made, by the clock it is given. */
const PACKED = Date.parse("2026-12-18T16:00:00.000Z");

/** When the session's cache entry was last refreshed. */
const REFRESHED = Date.parse("2026-12-18T15:30:00.000Z");

const made: string[] = [];
afterEach(() => {
	// A carried hold stays until its session's close lands.
	for (const id of IDS) closeLanded(id);
	removeAll(made);
});

/** The warming `id`'s pi holds, as its shutdown would have written it. */
const warmingOf = (id: string): WarmingCarry => ({
	sessionId: id,
	payload: { model: "m-1", messages: [{ role: "user", content: "go" }] },
	headers: { "anthropic-beta": "cache-1h" },
	provider: "a",
	modelId: "m-1",
	at: REFRESHED - 60_000,
	refreshedAt: REFRESHED,
	warms: 2,
	drawsOn: "harbour",
});

/** The entries of the log at `file`, a line each. */
const entriesOf = (file: string): unknown[] =>
	readFileSync(file, "utf8")
		.split("\n")
		.filter((line) => line !== "")
		.map((line) => JSON.parse(line));

/** A session at rest holding a tree, with what its leaving did. */
async function resting(id: string, over: Partial<RestOf> = {}) {
	const home = folder(made, "home");
	const { tree, file } = await holdingTree(made, QUEST, id, home);
	const into = handoverOf(questWorkspacesRoot(), QUEST, thisMachine());
	const did: string[] = [];
	const told: string[] = [];
	let went: (() => boolean) | undefined;
	const rest = leavingAtRest(
		{
			session: id,
			to: "skiff",
			here: "kestrel",
			rested: () => true,
			logged: () => existsSync(file),
			tell: (line) => told.push(line),
			waits: () => undefined,
			said: () => ({ ...presence(id), addresses: ["ATREST", "S0REST"] }),
			// As pi appends a custom entry to the session's log.
			append: (customType, data) =>
				appendFileSync(
					file,
					`${JSON.stringify({ type: "custom", customType, data })}\n`,
				),
			warm: (asks) => {
				went = asks;
				did.push("warming taken");
				return {
					carry: warmingOf(id),
					giveBack: () => did.push("warming given back"),
				};
			},
			flags: ["--model", "a/m-1", "--thinking", "high"],
			now: () => PACKED,
			...over,
		},
		() => did.push("told it never left"),
	);
	const base = { home, notes: async () => [], loose: async () => 0 };
	let given: RestPlaces | undefined;
	/** The carry as the session runs it: through its leaving, never beside it. */
	const through = (work: (places: RestPlaces) => Promise<string>) =>
		rest((places) => {
			given = places;
			return work(places);
		});
	const packs = (places: RestPlaces) =>
		carryThisSession(
			session(id, tree, file),
			{ to: "skiff" },
			{ ...base, ...places },
		);
	return {
		through,
		packs,
		carry: () => through(packs),
		/** Its node's word that the carry failed before anything started. */
		neverLeft: () => given?.neverLeft(),
		/** What its pi hears at a shutdown: whether the carry took its warming. */
		went: () => went?.(),
		did,
		told,
		file,
		into,
		warm: join(into, warmAlong(id)),
	};
}

/** The names of everything staged for a carry into `into`, so far. */
const stagedFor = (into: string): string[] =>
	readdirSync(stagingOf(into), { recursive: true, encoding: "utf8" });

/** What the done file at `done` says. */
const saidIn = (done: string): Record<string, unknown> =>
	JSON.parse(readFileSync(done, "utf8"));

describe("a session its node moves while it rests", () => {
	it("says in its done file that it lands parked, with what a park keeps", async () => {
		const one = await resting("s-rest-says");

		const done = await one.carry();

		const said = saidIn(done);
		expect(said.landsParked, "the one word a landing reads").toBe(true);
		const bytes = statSync(one.warm).size;
		expect(said.parked, "what its park keeps").toEqual({
			addresses: ["ATREST", "S0REST"],
			parkedAt: "2026-12-18T16:00:00.000Z",
			flags: ["--model", "a/m-1", "--thinking", "high"],
			warm: warmAlong("s-rest-says"),
			warmBytes: bytes,
		});
		expect(one.told, "what it says came of its rest, once").toEqual([
			"It lands parked on skiff.",
		]);
	});

	it("lays its warming's carry beside the done file, read as that file is, as its pi would have written it", async () => {
		const one = await resting("s-rest-lays");

		await one.carry();

		const stat = statSync(one.warm);
		expect(
			stat.mode & 0o777,
			"a node of another account that shares the done file shares it",
		).toBe(0o666 & ~process.umask());
		expect(
			JSON.parse(gunzipSync(readFileSync(one.warm)).toString("utf8")),
			"the carry as it was taken",
		).toEqual(warmingOf("s-rest-lays"));
		expect(
			stat.mtimeMs,
			"its file's time, which says when its entry is next due",
		).toBe(REFRESHED);
		expect(one.did, "taken once, and never given back").toEqual([
			"warming taken",
		]);
		expect(
			one.went(),
			"what its pi hears at its shutdown: the carry took it along",
		).toBe(true);
	});

	it("leaves in the log its done file names the presence a parking session leaves", async () => {
		const one = await resting("s-rest-kept");

		const done = await one.carry();

		const log = join(dirname(done), String(saidIn(done).sessionFile));
		const entries = entriesOf(log);
		expect(
			presenceKeptIn(entries, "s-rest-kept", "kestrel", PACKED)?.addresses,
			"read as the landing reads it, for the machine left",
		).toEqual(["ATREST", "S0REST"]);
		expect(
			presenceKeptIn(entries, "s-rest-kept", "skiff", PACKED),
			"a pi started on it where it lands takes nothing from it",
		).toBeUndefined();
		const kept = entries.filter(
			(entry) =>
				(entry as { customType?: string }).customType === PRESENCE_KEPT,
		);
		expect(kept, "one entry, as it was said").toEqual([
			{
				type: "custom",
				customType: PRESENCE_KEPT,
				data: {
					presence: {
						...presence("s-rest-kept"),
						addresses: ["ATREST", "S0REST"],
					},
					at: "2026-12-18T16:00:00.000Z",
					machine: "kestrel",
					leftFor: "skiff",
				},
			},
		]);
	});

	it("has its carry staged before its done file is written, reads what waits last of all, and places the two together", async () => {
		const seen: string[] = [];
		const one = await resting("s-rest-order", {
			waits: () => {
				const done = doneFileOf(one.into, "s-rest-order");
				const staged =
					existsSync(stagingOf(one.into)) &&
					stagedFor(one.into).some((name) =>
						name.endsWith(warmAlong("s-rest-order")),
					);
				seen.push(
					`carry ${staged ? "staged" : "not staged"} and ${existsSync(one.warm) ? "placed" : "not placed"}, done file ${existsSync(done) ? "written" : "not written"}, kept presence ${keptWaits(entriesOf(one.file)) ? "in its log" : "not in its log"}`,
				);
				return undefined;
			},
		});

		const done = await one.carry();

		expect(done, "the done file it wrote").toBe(
			doneFileOf(one.into, "s-rest-order"),
		);
		expect(seen, "each look at what waits, in order").toEqual([
			"carry not staged and not placed, done file not written, kept presence not in its log",
			"carry staged and not placed, done file not written, kept presence in its log",
		]);
		expect(existsSync(one.warm), "the carry, beside its done file").toBe(true);
	});

	it("reads what waits the second time only once its log is staged, which its trees go before", async () => {
		const seen: string[] = [];
		const one = await resting("s-rest-staged", {
			waits: () => {
				const staged = existsSync(stagingOf(one.into))
					? stagedFor(one.into)
					: [];
				seen.push(
					staged.some((name) => name.endsWith(".jsonl"))
						? "its log staged"
						: "nothing staged",
				);
				return undefined;
			},
		});

		await one.carry();

		expect(seen, "what was staged at each look").toEqual([
			"nothing staged",
			"its log staged",
		]);
	});
});

describe("a session that says nothing, and lands awake as before", () => {
	it("is one with a word waiting as it packs", async () => {
		const one = await resting("s-rest-word", {
			waits: () => "a steer waits in its inbox",
		});

		const done = await one.carry();

		const said = saidIn(done);
		expect(Object.keys(said), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(Object.keys(said), "its done file's words").not.toContain("parked");
		expect(one.did, "its warming stays its pi's").toEqual([]);
		expect(keptWaits(entriesOf(one.file)), "a kept presence in its log").toBe(
			false,
		);
	});

	it("is one a word reached while it packed, with what was laid taken back", async () => {
		let looks = 0;
		const one = await resting("s-rest-late", {
			waits: () => (looks++ === 0 ? undefined : "a word was heard"),
		});

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(existsSync(one.warm), "a carry no done file names").toBe(false);
		expect(one.did, "its warming goes on in its pi until it closes").toEqual([
			"warming taken",
			"warming given back",
		]);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence, marked taken in the log here",
		).toBe(false);
		expect(
			one.told,
			"why it lands awake, and what became of what it laid",
		).toEqual([
			"It lands awake on skiff, not parked: since it laid its rest, a word was heard.",
			"What it laid to land parked on skiff was taken back.",
		]);
	});

	it("is one whose run started, or was ended for the carry, while it packed", async () => {
		let looks = 0;
		const one = await resting("s-rest-ran", {
			// As its order answers once a run started since its taking.
			rested: () => looks++ === 0,
		});

		const done = await one.carry();

		const said = saidIn(done);
		expect(Object.keys(said), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(Object.keys(said), "its done file's words").not.toContain("parked");
		expect(existsSync(one.warm), "a carry no done file names").toBe(false);
		expect(one.did, "its warming goes back to its pi").toEqual([
			"warming taken",
			"warming given back",
		]);
		expect(keptWaits(entriesOf(one.file)), "a kept presence left untaken").toBe(
			false,
		);
		expect(one.told[0], "why it lands awake").toBe(
			"It lands awake on skiff, not parked: since it laid its rest, a run was started, or ended for the carry.",
		);
	});

	it("is one its order didn't see at rest, which is the usual carry and says nothing of it", async () => {
		const one = await resting("s-rest-unseen", { rested: () => false });

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.did, "nothing is laid for it").toEqual([]);
		expect(one.told, "what it says of its rest").toEqual([]);
	});

	it("is one with no log on disk, whose kept presence would reach no landing", async () => {
		const one = await resting("s-rest-nolog", { logged: () => false });

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.did, "its warming stays its pi's").toEqual([]);
		expect(
			entriesOf(one.file).filter(
				(entry) =>
					(entry as { customType?: string }).customType === PRESENCE_KEPT,
			),
			"entries kept in a log pi hasn't written",
		).toEqual([]);
		expect(one.told, "why it lands awake").toEqual([
			"It lands awake on skiff, not parked: it has no log on disk yet.",
		]);
	});

	it("is one whose presence nothing here says, which no landing could park", async () => {
		const one = await resting("s-rest-unsaid", { said: () => undefined });

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.did, "its warming stays its pi's").toEqual([]);
	});

	it("is one whose warming was taken and couldn't be laid, which would wake to a cold cache", async () => {
		const one = await resting("s-rest-unlaid", {
			warm: () => ({
				// A payload no JSON holds, so the library's write throws.
				carry: { ...warmingOf("s-rest-unlaid"), payload: 1n },
				giveBack: () => one.did.push("warming given back"),
			}),
		});

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.did, "its warming goes back to its pi").toEqual([
			"warming given back",
		]);
		expect(keptWaits(entriesOf(one.file)), "a kept presence left untaken").toBe(
			false,
		);
	});
});

describe("a session at rest whose pi holds no warming", () => {
	it("says it lands parked and names no carry", async () => {
		const one = await resting("s-rest-cold", { warm: () => undefined });

		const done = await one.carry();

		const said = saidIn(done);
		expect(said.landsParked, "it lands parked all the same").toBe(true);
		expect(said.parked, "what its park keeps").toEqual({
			addresses: ["ATREST", "S0REST"],
			parkedAt: "2026-12-18T16:00:00.000Z",
			flags: ["--model", "a/m-1", "--thinking", "high"],
		});
		expect(existsSync(one.warm), "a carry beside it").toBe(false);
	});
});

describe("what a session at rest laid, once its carry doesn't land it parked", () => {
	it("is taken back where the carry fails before its done file", async () => {
		const one = await resting("s-rest-failed");
		let went: boolean | undefined;

		await expect(
			one.through(async (places) => {
				places.rests?.(QUEST);
				went = one.went();
				throw new Error("a tree can't go.");
			}),
			"the carry's own failure goes on",
		).rejects.toThrow("a tree can't go.");

		expect(
			went,
			"what its pi hears at a shutdown while it packs: the carry hasn't taken it",
		).toBe(false);
		expect(existsSync(one.warm), "a carry no done file names").toBe(false);
		expect(one.did, "its warming goes on in its pi").toEqual([
			"warming taken",
			"warming given back",
		]);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence, marked taken: it is no parked session's",
		).toBe(false);
		expect(one.told, "what became of what it laid").toEqual([
			"What it laid to land parked on skiff was taken back.",
		]);
	});

	it("is taken back where the carry fails under a done file an earlier leaving wrote", async () => {
		const one = await resting("s-rest-stale");
		const done = doneFileOf(one.into, "s-rest-stale");

		await expect(
			one.through(async (places) => {
				places.rests?.(QUEST);
				// As an earlier carry's done file stands again once this one fails.
				writeFileSync(
					done,
					JSON.stringify({
						landsParked: true,
						parked: { parkedAt: "2026-12-18T09:00:00.000Z" },
					}),
				);
				throw new Error("a tree can't go.");
			}),
			"the carry's own failure goes on",
		).rejects.toThrow("a tree can't go.");

		expect(one.did, "its warming goes on in its pi").toEqual([
			"warming taken",
			"warming given back",
		]);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence of this leaving, marked taken",
		).toBe(false);
	});

	it("stays where the carry fails after its done file said it rests, since a start may have been asked", async () => {
		const one = await resting("s-rest-after");

		await expect(
			one.through(async (places) => {
				await one.packs(places);
				throw new Error("its node couldn't be told.");
			}),
			"the carry's own failure goes on",
		).rejects.toThrow("its node couldn't be told.");

		expect(one.did, "nothing is given back").toEqual(["warming taken"]);
		expect(existsSync(one.warm), "the carry its done file names").toBe(true);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence a landing may be reading",
		).toBe(true);
	});

	it("is taken back once its node says the carry failed before anything started", async () => {
		const one = await resting("s-rest-never");
		await one.carry();
		expect(one.did, "carried at rest, nothing is given back").toEqual([
			"warming taken",
		]);

		one.neverLeft();

		expect(one.did, "its warming, and whoever latched it as carried").toEqual([
			"warming taken",
			"warming given back",
			"told it never left",
		]);
		expect(existsSync(one.warm), "the carry it laid").toBe(false);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence, marked taken",
		).toBe(false);
	});
});
