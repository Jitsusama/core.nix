/**
 * The session a peer's presence says it carries on from, once pi has
 * rolled a log over into a fresh one: the same peer under a new
 * session id. A reader that keeps things by session ties the two by
 * this alone, since the old session's presence goes as the fresh
 * peer is made.
 */
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import {
	presenceFileName,
	rewritePresence,
} from "../../../../lib/mesh/presence.ts";
import { lay } from "../../internal/files/support/laid.ts";
import { session, surroundingsAt } from "./support/presences.ts";

const ROLLED = "01a19244-rolled";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-presence-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("the session a peer's presence says it carries on from", () => {
	const surroundings = () => surroundingsAt(root);
	const rolled = () => ({ ...surroundings(), session: ROLLED });
	/** What the presence file of `one` says, as a node reads it. */
	const onDisk = (one: string): unknown =>
		JSON.parse(
			readFileSync(join(root, "presence", presenceFileName(one)), "utf8"),
		);

	it("is the one its log rolled over from", () => {
		localPeer(surroundings());

		localPeer({ ...rolled(), previous: session });

		expect(onDisk(ROLLED)).toMatchObject({ rolled_from: session });
		expect(
			surroundings().presences.of(session),
			"the presence it took as its own",
		).toBeUndefined();
	});

	// The old session's presence may be gone by the fresh one's start,
	// and whoever kept things by it may hold them a while yet.
	it("is said where that session's presence had gone already", () => {
		localPeer({ ...rolled(), previous: session });

		expect(onDisk(ROLLED)).toMatchObject({ rolled_from: session });
	});

	it("is said again at each start of the fresh session, and read back from disk", () => {
		localPeer({ ...rolled(), previous: session });

		localPeer({ ...rolled(), previous: session }).refresh();

		expect(
			surroundings().presences.of(ROLLED),
			"at its next start",
		).toMatchObject({ rolled_from: session });
		rewritePresence(join(root, "presence"), ROLLED, (one) => ({
			...one,
			busy: true,
		}));
		expect(
			surroundings().presences.of(ROLLED),
			"written again from what was read",
		).toMatchObject({ busy: true, rolled_from: session });
	});

	it("is none for a session whose log rolled from none, or that names itself", () => {
		localPeer(surroundings());
		localPeer({ ...rolled(), previous: ROLLED });
		localPeer({ ...surroundings(), session: "01a19244-bare", previous: "" });

		expect(onDisk(session)).not.toHaveProperty("rolled_from");
		expect(onDisk(ROLLED), "one that names itself").not.toHaveProperty(
			"rolled_from",
		);
		expect(
			onDisk("01a19244-bare"),
			"a session named by no letter",
		).not.toHaveProperty("rolled_from");
	});

	it("is none where a presence on disk says an empty name, its own or no string", () => {
		localPeer(surroundings());
		const file = join(root, "presence", presenceFileName(session));
		const said = JSON.parse(readFileSync(file, "utf8"));

		for (const named of [7, "", session]) {
			lay(file, JSON.stringify({ ...said, rolled_from: named }));

			expect(
				surroundings().presences.of(session),
				`said as ${JSON.stringify(named)}`,
			).not.toHaveProperty("rolled_from");
		}
	});
});
