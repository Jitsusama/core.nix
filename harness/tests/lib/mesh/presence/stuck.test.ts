/**
 * A session's own stuck word in its presence: said as it is told,
 * held still while nothing about it changes, never said of a pause,
 * and taken back when what held it moves.
 */
import { mkdtempSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { createPresences } from "../../../../lib/mesh/presence.ts";
import { session, surroundingsAt } from "./support/presences.ts";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-stuck-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

const SINCE = Date.parse("2026-12-16T17:00:00.000Z");

/** The presence as another process would read it, from the file. */
const read = () => createPresences(join(root, "presence")).of(session);

/** When each presence file under the root was last written. */
const written = () =>
	readdirSync(join(root, "presence")).map(
		(name) => statSync(join(root, "presence", name)).mtimeMs,
	);

describe("a session's own stuck word in its presence", () => {
	it("is absent while the session is not stuck", () => {
		localPeer(surroundingsAt(root));

		expect(read()).not.toHaveProperty("stuck");
	});

	it("is said at once, as the session's word, and read back by another reader", () => {
		const peer = localPeer(surroundingsAt(root));

		peer.setStuck({
			why: "peer-silent",
			since: SINCE,
			of: "[c9314673] to KP0L6A",
		});

		expect(read()?.stuck).toEqual({
			why: "peer-silent",
			since: SINCE,
			by: "session",
			of: "[c9314673] to KP0L6A",
		});
	});

	it("is taken back when what held it moves", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setStuck({ why: "job-late", since: SINCE, of: "a build" });

		peer.setStuck(undefined);

		expect(read()).not.toHaveProperty("stuck");
	});

	// A node weighs every presence that moves, so the word is written
	// once and stands until why, since or what it is stuck on changes.
	it("writes nothing where it is told the same word again", async () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setStuck({ why: "job-late", since: SINCE, of: "a build" });
		const before = written();
		// So a write, were there one, would show in the file's time.
		await new Promise((resolve) => setTimeout(resolve, 20));

		peer.setStuck({ why: "job-late", since: SINCE, of: "a build" });

		expect(written()).toEqual(before);
	});

	// A session paused stands as its person left it: that is no stuck.
	it("is never said of a paused session, and is said again once it goes on", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setStuck({ why: "peer-silent", since: SINCE });

		peer.setPaused(true);
		const paused = read();
		peer.setPaused(false);

		expect(paused?.state).toBe("paused");
		expect(paused).not.toHaveProperty("stuck");
		expect(read()?.stuck?.why).toBe("peer-silent");
	});

	it("is not said by a session that has ended", () => {
		const peer = localPeer(surroundingsAt(root));
		peer.setStuck({ why: "turn-failed", since: SINCE });

		peer.end();

		expect(read()).not.toHaveProperty("stuck");
	});

	it("is not carried through a start: the next says its own", () => {
		const at = surroundingsAt(root);
		localPeer(at).setStuck({ why: "step-silent", since: SINCE });

		localPeer(at);

		expect(read()).not.toHaveProperty("stuck");
	});
});
