/**
 * How a carry ordered of a session stands, as its peer says it in the
 * session's presence: at once, taken back when no order stands, and
 * never by a session that has ended or one that only began.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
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
