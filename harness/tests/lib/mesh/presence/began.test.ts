/**
 * When a session's run began, as its presence says it: one instant
 * read as the run begins, the same at every later write and through a
 * reload, and another once the session begins again.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { localPeer } from "../../../../lib/mesh/peer.ts";
import { presenceFrom } from "../../../../lib/mesh/presence.ts";
import { runSaid } from "../../../../lib/mesh/presence-run.ts";
import { presence, session, surroundingsAt } from "./support/presences.ts";

const NOON = Date.parse("2026-12-16T12:00:00.250Z");
const MINUTE = 60_000;

let root: string;
let clock: number;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "mesh-began-"));
	clock = NOON;
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

describe("when its run began, as this session's peer says it", () => {
	const here = () => ({
		...surroundingsAt(root),
		owner: { pid: 4100, startedAt: 1000 },
		now: () => clock,
	});
	const began = (at: ReturnType<typeof here>) =>
		at.presences.of(session)?.began;

	it("says the instant its peer was made, to the millisecond", () => {
		const at = here();

		localPeer(at);

		expect(began(at)).toBe("2026-12-16T12:00:00.250Z");
	});

	it("says the same at every later write", () => {
		const at = here();
		const peer = localPeer(at);

		clock += MINUTE;
		peer.setBusy(true);
		expect(began(at), "busy").toBe("2026-12-16T12:00:00.250Z");

		clock += MINUTE;
		peer.setBusy(false);
		expect(began(at), "at rest").toBe("2026-12-16T12:00:00.250Z");
	});

	it("says the same through a reload in its own process", () => {
		const at = here();
		localPeer(at);

		// A reload makes its peer anew in the process that ran it.
		clock += MINUTE;
		localPeer(at);

		expect(began(at)).toBe("2026-12-16T12:00:00.250Z");
	});

	it("says the same through a reload of a conversation its host holds", () => {
		const host = { pid: 4100, startedAt: 1000, session, host: "host-1" };
		const at = { ...here(), owner: host };
		localPeer(at);

		clock += MINUTE;
		localPeer(at);

		expect(began(at)).toBe("2026-12-16T12:00:00.250Z");
	});

	it.each([
		["another process", { pid: 5200, startedAt: 2000 }],
		[
			"a later process given its pid",
			{ pid: 4100, startedAt: 1000 + 60 * MINUTE },
		],
	])("says another once %s takes it up", (_, owner) => {
		const at = here();
		localPeer(at);

		clock += MINUTE;
		localPeer({ ...at, owner });

		expect(began(at)).toBe("2026-12-16T12:01:00.250Z");
	});

	it("says another as it starts again after a park, in the process that parked it", () => {
		const at = here();
		localPeer(at).park();
		expect(began(at), "parked").toBe("2026-12-16T12:00:00.250Z");

		// A host wakes its conversation in the process that parked it.
		clock += MINUTE;
		localPeer(at);

		expect(began(at)).toBe("2026-12-16T12:01:00.250Z");
	});

	it("says another once a session that ended is taken up again in its process", () => {
		const at = here();
		localPeer(at).end();

		// A plain pi switched away from it and now back.
		clock += MINUTE;
		localPeer(at);

		expect(began(at)).toBe("2026-12-16T12:01:00.250Z");
	});

	it("gives a log rolled over into a fresh session an instant of its own", () => {
		const at = here();
		localPeer({ ...at, session: "s-rolled" });

		clock += MINUTE;
		localPeer({ ...at, previous: "s-rolled" });

		expect(began(at)).toBe("2026-12-16T12:01:00.250Z");
	});

	it("begins anew at each start where the machine names no process", () => {
		const { owner: _, ...at } = here();
		localPeer(at);

		clock += MINUTE;
		localPeer(at);

		expect(at.presences.of(session)?.began).toBe("2026-12-16T12:01:00.250Z");
	});
});

describe("when a run began, as a presence read from disk says it", () => {
	it("is kept as it was said", () => {
		const said = presenceFrom(presence({ began: "2026-12-16T12:00:00.250Z" }));

		expect(said?.began).toBe("2026-12-16T12:00:00.250Z");
	});

	it.each([
		["a count", 1797422400250],
		["a time with no zone", "2026-12-16T12:00:00.250"],
		["words", "at noon"],
	])("is left out where it is %s", (_, value) => {
		expect(runSaid({ began: value })).toEqual({});
	});

	it("keeps when the session ended beside it", () => {
		expect(
			runSaid({
				began: "2026-12-16T12:00:00.250Z",
				ended: "2026-12-16T13:00:00.000Z",
			}),
		).toEqual({
			began: "2026-12-16T12:00:00.250Z",
			ended: "2026-12-16T13:00:00.000Z",
		});
		expect(runSaid({ ended: "" }), "an empty end").toEqual({});
	});
});
