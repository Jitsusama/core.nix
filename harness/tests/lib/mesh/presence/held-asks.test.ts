/**
 * The asks a session holds for its person's word and says no more,
 * in its presence: named from the record before the one that lacks
 * the ask, through a park, until the session that wakes says the ask
 * again.
 *
 * The person's daemon lets an ask go as soon as a presence is heard
 * without it, so a park that lowered a held row took it off their
 * list with no key of theirs. A presence that names the ask keeps
 * its row there, whatever its state, and their pick wakes the
 * session.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer, type Peer } from "../../../../lib/mesh/peer.ts";
import {
	createPresences,
	type Presence,
	presenceFileName,
} from "../../../../lib/mesh/presence.ts";
import type { Want } from "../../../../lib/mesh/want.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-held-asks-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const since = "2026-12-16T10:41:05.000Z";
const want = `approval@${since}`;

/** The row as its session's wants say it while it stands. */
const row: Want = {
	id: want,
	kind: "approval",
	since,
	said: "Held for your word: concluding Calm Water",
	ask: {
		choices: [
			{ value: "yes:1", label: "Conclude It" },
			{ value: "leave:1", label: "Keep It Open" },
		],
		raised: 7,
	},
};

/** This session's presence, as another process reads it from its file. */
const read = () => createPresences(join(root, "presence")).of(session);

/**
 * This session's surroundings, and each record a peer in them
 * publishes, in order: a reader may hear any one of them.
 */
function recorded() {
	const at = surroundingsAt(root);
	const records: Presence[] = [];
	const publish = (one: Presence) => {
		records.push(one);
		at.presences.publish(one);
	};
	return { at: { ...at, presences: { ...at.presences, publish } }, records };
}

/** Whether `one` says the row's ask or names it as held. */
const saysOrNames = (one: Presence) =>
	one.wants?.id === want ||
	one.heldAsks?.some((held) => held.want === want && held.raised === 7) ===
		true;

describe("the asks a session holds and says no more, in its presence", () => {
	it("are missing while it holds none, and never an empty list", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.refresh();
		expect(read()).not.toHaveProperty("heldAsks");

		peer.holds([]);

		expect(read()).not.toHaveProperty("heldAsks");
	});

	it("are named in a record that still says the ask, and on in the one that lacks it", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.want(row);

		peer.holds([{ want, raised: 7 }]);
		const named = read();
		peer.settle("approval");

		expect(named).toMatchObject({
			wants: { id: want, ask: { raised: 7 } },
			heldAsks: [{ want, raised: 7 }],
		});
		expect(read()).not.toHaveProperty("wants");
		expect(read()?.heldAsks).toEqual([{ want, raised: 7 }]);
	});

	it.each<[string, (peer: Peer) => void]>([
		[
			"the park's word",
			(peer) => {
				peer.park("/run/wake");
				peer.holds([{ want, raised: 7 }]);
				peer.settle("approval");
			},
		],
		[
			"the names",
			(peer) => {
				peer.holds([{ want, raised: 7 }]);
				peer.settle("approval");
				peer.park("/run/wake");
			},
		],
	])(
		"stand in every record of a park and in what it leaves, where %s came first",
		(_first, parks) => {
			const { at, records } = recorded();
			const peer = localPeer(at);
			peer.want(row);
			records.length = 0;

			parks(peer);
			peer.end();

			expect(
				records.filter((one) => !saysOrNames(one)),
				"a record lacked the ask and its name",
			).toEqual([]);
			expect(read()).toMatchObject({
				state: "parked",
				heldAsks: [{ want, raised: 7 }],
			});
			expect(read()).not.toHaveProperty("wants");
		},
	);

	it("are carried on by the session that wakes, until it says what it holds", () => {
		const { at, records } = recorded();
		const parked = localPeer(at);
		parked.holds([{ want, raised: 7 }]);
		parked.park("/run/wake");
		records.length = 0;

		// The process their pick woke: it holds nothing yet.
		const woken = localPeer(at);
		woken.refresh();
		const first = read();
		woken.want(row);
		const again = read();
		woken.holds([]);

		expect(first?.state, "it read as parked still").not.toBe("parked");
		expect(
			records.filter((one) => !saysOrNames(one)),
			"a record lacked the ask and its name",
		).toEqual([]);
		expect(records.length, "it published nothing").toBeGreaterThan(2);
		expect(again).toMatchObject({
			wants: { id: want },
			heldAsks: [{ want, raised: 7 }],
		});
		expect(read()).toMatchObject({ wants: { id: want } });
		expect(read()).not.toHaveProperty("heldAsks");
	});

	it("are carried on by a session whose log rolled onto a fresh one", () => {
		const at = surroundingsAt(root);
		at.presences.publish(
			presence({ session: "rolled", heldAsks: [{ want, raised: 7 }] }),
		);

		localPeer({ ...at, previous: "rolled" }).refresh();

		expect(read()?.heldAsks).toEqual([{ want, raised: 7 }]);
	});

	it("go once the session ends for good", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.holds([{ want, raised: 7 }]);

		peer.end();

		expect(read()).not.toHaveProperty("heldAsks");
	});

	it("are read from another machine's presence only where they read as said", () => {
		const dir = join(root, "presence");
		mkdirSync(dir, { recursive: true });
		const from = (heldAsks: unknown) => {
			writeFileSync(
				join(dir, presenceFileName("s-2")),
				JSON.stringify({ ...presence({ session: "s-2" }), heldAsks }),
			);
			return createPresences(dir).of("s-2");
		};

		expect(
			from([
				{ want, raised: 7, more: "unread" },
				{ want, raised: 9 },
				{ want, raised: 7 },
				{ want: "question@2026-12-16T10:41:05.000Z", raised: 3 },
				{ want: "approval@yesterday", raised: 3 },
				{ want, raised: 0 },
				{ want },
				"approval",
			])?.heldAsks,
		).toEqual([
			{ want, raised: 7 },
			{ want, raised: 9 },
		]);
		expect(from([])).not.toHaveProperty("heldAsks");
		expect(from({ want, raised: 7 })).not.toHaveProperty("heldAsks");
	});
});
