/**
 * What a message that reaches a session costs in listings of the
 * mesh's presences. A listing stats every presence on the machine and
 * parses each one laid anew since the last. On 18 December a resting
 * session on a machine holding 511 presences listed them four times
 * for each message that reached it: to keep a bearing the message did
 * not lay, for the peer's refresh, to ask whether its sender was
 * stopped, and to ask that again as it was handed over; 1.3 of the 1.7
 * processor seconds an hour its hearing took were the first of those.
 *
 * So a message is routed on one listing, which the peer's refresh
 * shares; a stop reads the one presence it names; and the peers are
 * listed for a bearing only once a laying asks whether the keeper of
 * the one kept still stands.
 *
 * Beside parked peers a landing cost more still: each running session
 * read every parked peer's presence, and then every presence, to ask
 * whom a message carried in from another machine wakes. News that
 * answers nothing wakes nobody, so nothing is read for it.
 */

import type * as Fs from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { writeParked } from "../../../lib/internal/session/park.ts";
import {
	bearingKept,
	bearingSaid,
	bearingsIn,
	layBearing,
} from "../../../lib/mesh/bearing.ts";
import {
	createPresences,
	presenceFileName,
} from "../../../lib/mesh/presence.ts";
import {
	caughtUp,
	fixture,
	fromElsewhere,
	peer,
	startSession,
	stopping,
} from "./support/mesh.ts";

/** Every path the thread stats, while a case counts. */
const stats = vi.hoisted(() => ({ paths: undefined as string[] | undefined }));

vi.mock("node:fs", async (real) => {
	const fs = await real<typeof Fs>();
	const statSync = (...args: Parameters<typeof fs.statSync>) => {
		stats.paths?.push(String(args[0]));
		return fs.statSync(...args);
	};
	return { ...fs, default: { ...fs, statSync }, statSync };
});

/** The folder the fixture's mesh keeps its presences in. */
const folder = () => join(fixture.paths.mesh, "presence");

/**
 * What the thread stats of the presences while `heard` runs: how often
 * it lists the folder, which stats it first, and each presence file it
 * stats, by its session.
 */
async function counting(heard: () => Promise<void>) {
	const paths: string[] = [];
	stats.paths = paths;
	try {
		await heard();
	} finally {
		stats.paths = undefined;
	}
	return {
		listings: paths.filter((path) => path === folder()).length,
		statsOf: (session: string) =>
			paths.filter((path) => path === join(folder(), presenceFileName(session)))
				.length,
	};
}

/** A session at rest in `#harness`, beside the peers WCJQSG and P9R1KI. */
async function resting() {
	peer("session-w", ["WCJQSG"], ["#harness"]);
	peer("session-p", ["P9R1KI"], ["#harness"]);
	const started = await startSession({}, { isIdle: () => true });
	await started.tools
		.get("mesh_join")
		?.execute("call-1", { group: "#harness" });
	await caughtUp(started.emit);
	return started;
}

/** A bearing of `#harness` as its keeper says it, at a minute past noon. */
const bearing = (keeper: string, version: number, minute: number) => ({
	group: "#harness",
	version,
	keeper,
	when: `2026-12-18T12:0${minute}:00.000Z`,
	text: `Thinnest path first, as ${keeper} says it.`,
});

const kept = () => bearingKept(bearingsIn(fixture.paths.mesh), "#harness");

/** A session parked here that hears `#harness`, and one on osprey. */
function besideParked(): string {
	const asleep = "01a1fc10-93e7-77b8-95cc-2a7894d52cae";
	vi.stubEnv("XDG_STATE_HOME", join(fixture.root, "state"));
	writeParked({
		session: asleep,
		sessionFile: join(fixture.root, `${asleep}.jsonl`),
		cwd: fixture.root,
		addresses: ["4U90K6"],
		parkedAt: new Date().toISOString(),
		pid: process.pid + 2,
		wake: join(fixture.root, "4U90K6.wake"),
	});
	const presences = createPresences(folder());
	const said = { worksOn: "", owns: [], busy: false };
	const at = new Date().toISOString();
	presences.publish({
		...said,
		session: asleep,
		addresses: ["4U90K6"],
		groups: ["#harness"],
		state: "parked",
		at,
	});
	presences.publish({
		...said,
		session: "01a1ecc0-0ce5-76e8-8e98-0c2d25243c75",
		addresses: ["85PKB2"],
		groups: ["#harness"],
		machine: "osprey",
		at,
	});
	return asleep;
}

afterEach(() => {
	vi.unstubAllEnvs();
});

describe("a message that reaches a resting session", () => {
	it("lists the presences once where it starts a turn", async () => {
		const { sent } = await resting();

		const { listings } = await counting(async () => {
			fromElsewhere({ intent: "question", to: ["@7M6JKG"], text: "why?" });
			await vi.waitFor(() => expect(sent).toHaveLength(1));
		});

		expect(sent[0]?.options).toEqual({ triggerTurn: true });
		expect(listings).toBe(1);
	});

	it("lists the presences once where it is a line said to a group it hears", async () => {
		const { sent } = await resting();

		const { listings } = await counting(async () => {
			fromElsewhere({ to: ["#harness"], text: "main is 4f1e2d3c" });
			await vi.waitFor(() => expect(sent).toHaveLength(1));
		});

		expect(listings).toBe(1);
	});

	it("reads the one presence a stop names to ask whether its sender is stopped", async () => {
		const { sent, tools } = await resting();
		await stopping(tools, { peer: "WCJQSG" });

		const { listings, statsOf } = await counting(async () => {
			fromElsewhere({
				from: "P9R1KI",
				to: ["@7M6JKG"],
				text: "main is 4f1e2d3c",
			});
			await vi.waitFor(() => expect(sent).toHaveLength(1));
		});

		expect(listings).toBe(1);
		// Once with the listing, and once for each time the stop is asked of.
		expect(statsOf("session-p")).toBe(1);
		expect(statsOf("session-w")).toBeGreaterThan(1);
	});

	it("reads nothing of a parked peer for news carried in to a group both hear", async () => {
		const asleep = besideParked();
		const { sent } = await resting();

		const { listings, statsOf } = await counting(async () => {
			fromElsewhere({
				from: "85PKB2",
				to: ["#harness"],
				text: "main is 4f1e2d3c",
			});
			await vi.waitFor(() => expect(sent).toHaveLength(1));
		});

		expect(listings).toBe(1);
		// With the routing's listing, and never for itself.
		expect(statsOf(asleep)).toBe(1);
	});

	it("lists them no more to keep a group's first bearing, or its keeper's next", async () => {
		const { sent } = await resting();
		const first = bearing("WCJQSG", 1, 0);
		const next = bearing("WCJQSG", 2, 1);

		const { listings } = await counting(async () => {
			fromElsewhere({ to: ["#harness"], text: bearingSaid(first) });
			await vi.waitFor(() => expect(sent).toHaveLength(1));
			fromElsewhere({ to: ["#harness"], text: bearingSaid(next) });
			await vi.waitFor(() => expect(sent).toHaveLength(2));
		});

		expect(kept()).toEqual(next);
		expect(listings).toBe(2);
	});

	it("lists them once more for another peer's bearing, to ask whether the keeper stands", async () => {
		const { sent } = await resting();
		const outcome = layBearing(
			bearingsIn(fixture.paths.mesh),
			{ group: "#harness", by: "WCJQSG", text: "Deliver in small steps." },
			new Date("2026-12-18T12:00:00.000Z"),
			() => true,
		);

		const { listings } = await counting(async () => {
			fromElsewhere({
				from: "P9R1KI",
				to: ["#harness"],
				text: bearingSaid(bearing("P9R1KI", 2, 1)),
			});
			await vi.waitFor(() => expect(sent).toHaveLength(1));
		});

		// WCJQSG's session lives, so its bearing stands.
		expect(kept()).toEqual("laid" in outcome ? outcome.laid : undefined);
		expect(listings).toBe(2);
	});
});
