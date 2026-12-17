/**
 * What this session's peer says its carry leaves where it lies, for
 * whoever would move it: a session is carried by the harness it
 * loaded, so only its own word says what that carry takes.
 */
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import {
	createPresences,
	rewritePresence,
} from "../../../../lib/mesh/presence.ts";
import { session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-leaves-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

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
	// A host rewrites a presence from the file as read (a park, a wake),
	// and a mover reads a parked session's, so the words outlive both.
	it("is said as its harness names it, and kept through a rewrite and its end", () => {
		const leaves = ["older-files"];
		const at = { ...surroundingsAt(root), carryLeaves: leaves };
		const peer = localPeer(at);
		expect(at.presences.of(session)?.carryLeaves).toEqual(leaves);

		const kept = join(root, "presence");
		rewritePresence(kept, session, (one) => ({ ...one, repo: "anew" }));
		const rewritten = createPresences(kept).of(session);
		expect(rewritten?.repo, "it was rewritten").toBe("anew");
		expect(rewritten?.carryLeaves).toEqual(leaves);

		peer.end();
		expect(at.presences.of(session), "it ended").toHaveProperty("ended");
		expect(at.presences.of(session)?.carryLeaves).toEqual(leaves);
	});

	// No list is a harness whose carry takes everything: an empty one
	// would read the same and say less.
	it("is left out where its harness names nothing", () => {
		const unsaid = surroundingsAt(root);
		localPeer(unsaid);
		const empty = { ...surroundingsAt(join(root, "empty")), carryLeaves: [] };
		localPeer(empty);

		expect(unsaid.presences.of(session)).not.toHaveProperty("carryLeaves");
		expect(empty.presences.of(session)).not.toHaveProperty("carryLeaves");
	});

	// A presence file is whatever its writer left, and a mover lets a
	// session go on these words: only short plain ones are read.
	it("is read back as the short plain words a presence lists, and no others", () => {
		const kept = join(root, "read");

		expect(
			readBack(kept, ["older-files", 3, "Older Files", "", "y".repeat(33)])
				?.carryLeaves,
		).toEqual(["older-files"]);
		expect(
			readBack(
				kept,
				Array.from({ length: 30 }, (_, nth) => `kind-${nth}`),
			)?.carryLeaves,
			"sixteen at the most",
		).toHaveLength(16);
		expect(
			readBack(kept, "older-files"),
			"a word and no list",
		).not.toHaveProperty("carryLeaves");
		expect(readBack(kept, [null, {}]), "no word among them").not.toHaveProperty(
			"carryLeaves",
		);
	});
});
