/**
 * How a carry ordered of a session stands, as its peer says it in the
 * session's presence: at once, taken back when no order stands, and
 * never by a session that has ended or one that only began. And what
 * that peer says its carry leaves where it lies, for whoever would
 * move it: a session a pi runs is carried by the harness that pi
 * loaded, so only its own word, said while it runs, says what that
 * carry takes.
 */

import {
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { parkedPresence, wokenPresence } from "../../../../lib/mesh/parked.ts";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import {
	createPresences,
	rewritePresence,
} from "../../../../lib/mesh/presence.ts";
import type { CarrySaid } from "../../../../lib/mesh/presence-carry.ts";
import { session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-carry-said-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const REFUSED: CarrySaid = {
	to: "skiff",
	at: "2026-12-15T12:19:29.832Z",
	state: "refused",
	since: "2026-12-15T12:19:30.538Z",
	why: "it holds a lease on the build queue",
};

describe("how a carry ordered of this session stands", () => {
	it("is said at once in its presence, and taken back when no order stands", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		peer.refresh();
		expect(at.presences.of(session)).not.toHaveProperty("carry");

		peer.setCarry({ ...REFUSED, state: "waiting" });
		expect(at.presences.of(session)?.carry).toEqual({
			to: "skiff",
			at: REFUSED.at,
			state: "waiting",
			since: REFUSED.since,
		});

		peer.setCarry(REFUSED);
		expect(at.presences.of(session)?.carry).toEqual(REFUSED);

		peer.setCarry(undefined);
		expect(at.presences.of(session)).not.toHaveProperty("carry");
	});

	it("is not said by the session's next start, nor once it has ended", () => {
		const at = surroundingsAt(root);
		const peer = localPeer(at);
		peer.refresh();
		peer.setCarry(REFUSED);

		const started = localPeer(at);
		started.refresh();
		expect(
			at.presences.of(session),
			"an order is of the process that took it",
		).not.toHaveProperty("carry");

		started.setCarry(REFUSED);
		started.end();
		expect(at.presences.of(session)).not.toHaveProperty("carry");
	});
});

const LEAVES = ["older-files"];

/** The presence read from `kept` after a file there says `carryLeaves`. */
function readBack(kept: string, carryLeaves: unknown) {
	mkdirSync(kept, { recursive: true });
	writeFileSync(
		join(kept, "s-leaves.json"),
		JSON.stringify({
			session: "s-leaves",
			addresses: ["Q1W2E3"],
			groups: [],
			carryLeaves,
		}),
	);
	return createPresences(kept).of("s-leaves");
}

describe("what a session's peer says its carry leaves", () => {
	// A parked or ended session has no pi: whichever harness next
	// starts it carries it, so the word of the one that ran it would
	// let a mover take it on a carry nobody has read.
	it("is said as its harness names it while its pi runs, and by no session parked or ended", () => {
		const at = { ...surroundingsAt(root), carryLeaves: LEAVES };
		const peer = localPeer(at);
		expect(at.presences.of(session)?.carryLeaves).toEqual(LEAVES);

		peer.park("/run/wake");
		expect(at.presences.of(session), "parked").toMatchObject({
			state: "parked",
		});
		expect(at.presences.of(session), "parked").not.toHaveProperty(
			"carryLeaves",
		);

		peer.unpark();
		expect(at.presences.of(session)?.carryLeaves, "running again").toEqual(
			LEAVES,
		);

		peer.end();
		expect(at.presences.of(session), "it ended").toHaveProperty("ended");
		expect(at.presences.of(session), "ended").not.toHaveProperty("carryLeaves");
	});

	// A host rewrites a presence from the file as read. One that
	// changes another field keeps the word; one that rests the session
	// takes it, and its wake brings none back for the next pi to say.
	it("is kept through a host's rewrite of another field, and taken as its host rests it", () => {
		const at = { ...surroundingsAt(root), carryLeaves: LEAVES };
		localPeer(at);
		const kept = join(root, "presence");

		rewritePresence(kept, session, (one) => ({ ...one, repo: "anew" }));
		const rewritten = createPresences(kept).of(session);
		expect(rewritten?.repo, "it was rewritten").toBe("anew");
		expect(rewritten?.carryLeaves).toEqual(LEAVES);

		rewritePresence(kept, session, (one) =>
			parkedPresence(one, "/run/wake", new Date()),
		);
		const rested = createPresences(kept).of(session);
		expect(rested, "rested").toMatchObject({ state: "parked" });
		expect(rested, "rested").not.toHaveProperty("carryLeaves");

		rewritePresence(kept, session, (one) => wokenPresence(one, new Date()));
		const woken = createPresences(kept).of(session);
		expect(woken?.state, "woken").toBe("listening");
		expect(woken, "woken").not.toHaveProperty("carryLeaves");
	});

	// No list is a harness whose carry takes everything: an empty one
	// would say the same in more words, to a mover that reads the file.
	it("is left out of the file where its harness names nothing", () => {
		const unsaid = surroundingsAt(join(root, "unsaid"));
		localPeer(unsaid);
		unsaid.presences.settle();
		const empty = { ...surroundingsAt(join(root, "empty")), carryLeaves: [] };
		localPeer(empty);
		empty.presences.settle();

		for (const of of ["unsaid", "empty"]) {
			const dir = join(root, of, "presence");
			const files = readdirSync(dir).filter((name) => name.endsWith(".json"));
			expect(files, of).toHaveLength(1);
			const written = JSON.parse(
				readFileSync(join(dir, files[0] ?? ""), "utf8"),
			);
			expect(written, of).toHaveProperty("session", session);
			expect(written, of).not.toHaveProperty("carryLeaves");
		}
	});

	// The words are read as the failed-carry steps are, by the one
	// reader moves.test.ts holds row by row: here, only that this
	// field is handed to it.
	it("is read back as the short plain words a presence lists, and no others", () => {
		const kept = join(root, "read");

		expect(
			readBack(kept, ["older-files", 3, "Older Files", "", "y".repeat(33)])
				?.carryLeaves,
		).toEqual(["older-files"]);
		expect(
			readBack(kept, "older-files"),
			"a word and no list",
		).not.toHaveProperty("carryLeaves");
	});
});
