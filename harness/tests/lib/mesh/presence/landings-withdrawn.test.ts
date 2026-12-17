/**
 * The landings this session's peer took back from its person's list:
 * said in its presence beside the landings themselves, each by its
 * landing's ref and time letter for letter, for as long as the
 * landing is said, so a start says them again.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { Landing } from "../../../../lib/internal/session/landings.ts";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

const NOON = Date.parse("2026-12-17T12:00:00.000Z");
const MINUTE = 60_000;

/** When `minutes` from noon is, as a landing says a time. */
const at = (minutes: number) => new Date(NOON + minutes * MINUTE).toISOString();

/** A landing of `ref`, said `minutes` from noon. */
const landing = (ref: string, minutes = 0): Landing => ({
	at: at(minutes),
	ref,
	what: `${ref} landed`,
});

let root: string;
let clock: number;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-presence-"));
	clock = NOON + 60 * MINUTE;
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** This session's surroundings, on the test's clock. */
const clocked = (over: { session?: string; previous?: string } = {}) => ({
	...surroundingsAt(root),
	...over,
	now: () => clock,
});

/** What the session `of` says in its presence, as another reads it. */
const said = (of = session) => surroundingsAt(root).presences.of(of);

describe("a landing this session's peer takes back", () => {
	it("stays a landing, said withdrawn by its ref and its time letter for letter", () => {
		const peer = localPeer(clocked());
		// A time no clock here writes so: the mark copies it.
		const odd = { ...landing("widgets#12"), at: "2026-12-17T12:00:00+00:00" };
		peer.landed(odd);
		peer.landed(landing("notes#3", 5));

		const took = peer.withdrawLanding("widgets#12");

		const mark = { ref: "widgets#12", at: odd.at, withdrawn: at(60) };
		expect(took).toEqual({ how: "taken", landing: odd, mark });
		expect(said()?.landingsWithdrawn).toEqual([mark]);
		expect(said()?.landings?.map((one) => one.ref)).toEqual([
			"notes#3",
			"widgets#12",
		]);
		expect(peer.landingsWithdrawn).toEqual([mark]);
	});

	it("is said again by a start of the session, and by the log a rollover starts", () => {
		const first = localPeer(clocked());
		first.landed(landing("widgets#12"));
		first.withdrawLanding("widgets#12");
		const mark = { ref: "widgets#12", at: at(0), withdrawn: at(60) };

		clock += 30 * MINUTE;
		const again = localPeer(clocked());
		again.refresh();

		expect(again.landingsWithdrawn).toEqual([mark]);
		expect(said()?.landingsWithdrawn).toEqual([mark]);
		const rolled = localPeer(
			clocked({ session: "01a19244-rolled", previous: session }),
		);
		rolled.refresh();
		expect(rolled.landingsWithdrawn).toEqual([mark]);
		expect(said("01a19244-rolled")?.landingsWithdrawn).toEqual([mark]);
	});

	it("changes nothing asked back again: its mark keeps the time it was first taken back", () => {
		const peer = localPeer(clocked());
		peer.landed(landing("widgets#12"));
		peer.withdrawLanding("widgets#12");
		const mark = { ref: "widgets#12", at: at(0), withdrawn: at(60) };

		clock += 10 * MINUTE;
		const again = peer.withdrawLanding("widgets#12");

		expect(again).toEqual({
			how: "already",
			landing: landing("widgets#12"),
			mark,
		});
		expect(said()?.landingsWithdrawn).toEqual([mark]);
	});

	it("is its own alone: another session's is out of reach, and stays as that session said it", () => {
		const theirs = presence({
			session: "s-other",
			landings: [landing("gadgets#7")],
		});
		const about = clocked();
		about.presences.publish(theirs);
		const peer = localPeer(about);
		peer.landed(landing("widgets#12"));

		const took = peer.withdrawLanding("gadgets#7");

		expect(took).toEqual({ how: "none" });
		expect(said("s-other")).toEqual(theirs);
		expect(said()?.landingsWithdrawn).toBeUndefined();
	});

	it("says no mark once its landing is gone: let go after a day, taken back as a plan item unticked, or landed again", () => {
		const peer = localPeer(clocked());
		peer.landed(landing("widgets#12", -22 * 60));
		peer.landed(landing("PLAN-20261217-AAAAAA#4"));
		peer.landed(landing("notes#3"));
		for (const one of peer.landings) peer.withdrawLanding(one.ref);
		expect(said()?.landingsWithdrawn).toHaveLength(3);

		peer.unlanded("PLAN-20261217-AAAAAA#4");
		peer.landed(landing("notes#3", 61));
		clock += 2 * 60 * MINUTE;
		const again = localPeer(clocked());
		again.refresh();

		expect(again.landings.map((one) => one.ref)).toEqual(["notes#3"]);
		expect(again.landingsWithdrawn).toEqual([]);
		expect(said()?.landingsWithdrawn).toBeUndefined();
	});

	// What merged stays merged: the month's history keeps the landing
	// as it was said, and is told of nothing.
	it("tells the landings' history nothing", () => {
		const told: string[] = [];
		const peer = localPeer({
			...clocked(),
			history: {
				landed: (one: Landing) => {
					told.push(`landed ${one.ref}`);
				},
				unlanded: (_session: string, ref: string) => {
					told.push(`unlanded ${ref}`);
				},
			},
		});
		peer.landed(landing("widgets#12"));

		peer.withdrawLanding("widgets#12");

		expect(told).toEqual(["landed widgets#12"]);
	});

	it("reads from a presence only marks that name a landing and a time", () => {
		const about = clocked();
		const mark = { ref: "widgets#12", at: at(0), withdrawn: at(30) };
		const row = presence({ session, landings: [landing("widgets#12")] });
		// One out of shape, as a later version or a hand might write it.
		Reflect.set(row, "landingsWithdrawn", [
			mark,
			{ ref: "widgets#12", at: at(0) },
			"widgets#12",
		]);
		about.presences.publish(row);

		expect(said()?.landingsWithdrawn).toEqual([mark]);
		expect(localPeer(about).landingsWithdrawn).toEqual([mark]);
	});
});
