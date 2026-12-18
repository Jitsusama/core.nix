/**
 * A live session its node moves while it rests says so as it packs
 * itself: its done file says it lands parked and what a park keeps,
 * the presence a parking session leaves is in the log that goes, and
 * its warming's carry lies beside the done file before that file is
 * written. One with a word waiting says nothing, and what was laid for
 * a carry that then doesn't land it parked is taken back. Through
 * real git.
 */

import { appendFileSync, existsSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { gunzipSync } from "node:zlib";
import { afterEach, describe, expect, it } from "vitest";
import { carryThisSession } from "../../../extensions/mesh-workflow/carrying.ts";
import {
	leavingAtRest,
	type RestOf,
} from "../../../extensions/mesh-workflow/peer/leaves-at-rest.ts";
import type { WarmingCarry } from "../../../lib/internal/cache/warming-carry.ts";
import {
	doneFileOf,
	handoverOf,
} from "../../../lib/internal/carry/handover.ts";
import { warmAlong } from "../../../lib/internal/carry/parked-along.ts";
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
	const rest = leavingAtRest(
		{
			session: id,
			to: "skiff",
			here: "kestrel",
			rested: true,
			waits: () => undefined,
			said: () => ({ ...presence(id), addresses: ["ATREST", "S0REST"] }),
			// As pi appends a custom entry to the session's log.
			append: (customType, data) =>
				appendFileSync(
					file,
					`${JSON.stringify({ type: "custom", customType, data })}\n`,
				),
			warm: () => {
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
	const places = { home, notes: async () => [], loose: async () => 0 };
	const carry = () =>
		rest.through(
			carryThisSession(
				session(id, tree, file),
				{ to: "skiff" },
				{ ...places, ...rest.places },
			),
		);
	return { rest, carry, did, file, into, warm: join(into, warmAlong(id)) };
}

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
	});

	it("lays its warming's carry beside the done file, its owner's alone, as its pi would have written it", async () => {
		const one = await resting("s-rest-lays");

		await one.carry();

		const stat = statSync(one.warm);
		expect(stat.mode & 0o777, "the carry holds the conversation").toBe(0o600);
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

	it("has its carry beside the done file before the done file is written, and reads what waits last of all", async () => {
		const seen: string[] = [];
		const one = await resting("s-rest-order", {
			waits: () => {
				const done = doneFileOf(one.into, "s-rest-order");
				seen.push(
					`carry ${existsSync(one.warm) ? "laid" : "not laid"}, done file ${existsSync(done) ? "written" : "not written"}, kept presence ${keptWaits(entriesOf(one.file)) ? "in its log" : "not in its log"}`,
				);
				return undefined;
			},
		});

		const done = await one.carry();

		expect(done, "the done file it wrote").toBe(
			doneFileOf(one.into, "s-rest-order"),
		);
		expect(seen, "each look at what waits, in order").toEqual([
			"carry not laid, done file not written, kept presence not in its log",
			"carry laid, done file not written, kept presence in its log",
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
	});

	it("is one its order didn't see at rest", async () => {
		const one = await resting("s-rest-unseen", { rested: false });

		const done = await one.carry();

		expect(Object.keys(saidIn(done)), "its done file's words").not.toContain(
			"landsParked",
		);
		expect(one.did, "nothing is laid for it").toEqual([]);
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
		await one.rest.places.rests?.(QUEST);
		expect(existsSync(one.warm), "the carry it laid").toBe(true);

		await expect(
			one.rest.through(Promise.reject(new Error("a tree can't go."))),
			"the carry's own failure goes on",
		).rejects.toThrow("a tree can't go.");

		expect(existsSync(one.warm), "a carry no done file names").toBe(false);
		expect(one.did, "its warming goes on in its pi").toEqual([
			"warming taken",
			"warming given back",
		]);
		expect(
			keptWaits(entriesOf(one.file)),
			"the kept presence, marked taken: it is no parked session's",
		).toBe(false);
	});

	it("is taken back once its node says the carry failed before anything started", async () => {
		const one = await resting("s-rest-never");
		await one.carry();
		expect(one.did, "carried at rest, nothing is given back").toEqual([
			"warming taken",
		]);

		one.rest.places.neverLeft();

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
