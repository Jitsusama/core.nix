/**
 * What the node's word of how a sealed hypha's sessions stand keeps
 * of its temporary folder at the machine's sweep: asked of every
 * sealed hypha's as a pass begins, and again of one hypha's alone as
 * its folder goes, since a pass may run long.
 */

import { describe, expect, it } from "vitest";
import type { Standing } from "../../../../../lib/core/work/node-stands.ts";
import {
	allEnded,
	hypha,
	LATER,
	lies,
	machine,
	named,
	OTHER,
	pass,
	SEALED,
	SESSION,
	session,
	temp,
} from "../support/swept-temps.ts";

/** The id no session bears, which the node is asked of beside the rest. */
const NO_SESSION = "00000000-0000-0000-0000-000000000000";

describe("the node's word, asked as a pass over temporary folders begins", () => {
	it("takes nothing where its node gives no word of how sessions stand, and says so", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asked.push([...ids]);
				return "no node's socket stands on this machine";
			},
		});

		expect(lines).toEqual([
			"temporary folders: this machine took none, since its node gave no word of how sessions stand: no node's socket stands on this machine; a pass once its node gives that word judges them.",
		]);
		expect(lies(folder)).toBe("there");
		expect(
			asked,
			"asked of an id no session bears, so a node with nothing to say still answers",
		).toEqual([[NO_SESSION]]);
	});

	it("leaves it where its node says a session of its hypha is parked, whatever the records here say", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asked.push([...ids]);
				return new Map<string, Standing>([[SESSION, "parked"]]);
			},
		});

		expect(asked[0]).toContain(SESSION);
		expect(lines[0]).toBe(
			`${named(folder)}: stays. This machine's node says session ${SESSION} of its hypha is parked. A pass once no session of its hypha runs or is parked here judges it afresh.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("takes it where its sessions' records are closed and its node says they ended", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		session(at, SEALED);

		const { lines } = await pass(at);

		expect(lines[0]).toBe(`${named(folder)}: taken, 4 bytes.`);
	});
});

describe("the node's word, asked again as a hypha's temporary folder goes", () => {
	it("leaves it where its node says a session of its hypha runs once it was judged, asked of that hypha's alone", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		hypha(at, OTHER, "concluded");
		const folder = temp(at, SEALED);
		const other = temp(at, OTHER);
		session(at, SEALED);
		session(at, OTHER, false, LATER);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			// Ended as the pass begins; running by the time the first goes.
			nodeSays: async (ids) => {
				asked.push([...ids]);
				return new Map(
					ids.map((id): [string, Standing] => [
						id,
						asked.length > 1 && id === SESSION ? "runs" : "ended",
					]),
				);
			},
		});

		expect(lines.slice(0, 2)).toEqual([
			`${named(folder)}: stays. This machine's node says session ${SESSION} of its hypha runs.`,
			`${named(other, OTHER)}: taken, 4 bytes.`,
		]);
		expect(lies(folder)).toBe("there");
		expect(
			asked.map((ids) => [...ids].sort()),
			"of every sealed hypha's as the pass begins, then of each one's alone",
		).toEqual([
			[NO_SESSION, SESSION, LATER],
			[NO_SESSION, SESSION],
			[NO_SESSION, LATER],
		]);
	});

	it("asks of a session whose record names its hypha since the pass began", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		const asked: string[][] = [];

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asked.push([...ids]);
				// A record written once the pass has read them all, of a
				// session this machine's own signs say is gone.
				if (asked.length === 1) session(at, SEALED, false, LATER);
				return new Map(
					ids.map((id): [string, Standing] => [
						id,
						id === LATER ? "parked" : "ended",
					]),
				);
			},
		});

		expect(asked).toEqual([[NO_SESSION], [NO_SESSION, LATER]]);
		expect(lines[0]).toBe(
			`${named(folder)}: stays. This machine's node says session ${LATER} of its hypha is parked.`,
		);
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where its node gives no word then, and goes on to the next", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		hypha(at, OTHER, "concluded");
		const folder = temp(at, SEALED);
		const other = temp(at, OTHER);
		let asks = 0;

		const { lines, logged } = await pass(at, {
			nodeSays: async (ids) => {
				asks += 1;
				return asks === 2
					? "the node at /run/node.sock didn't answer in 20 seconds"
					: allEnded(ids);
			},
		});

		expect(lines.slice(0, 2)).toEqual([
			`${named(folder)}: stays. Its node gave no word of how its hypha's sessions stand as it was to go: the node at /run/node.sock didn't answer in 20 seconds. A pass at which its node gives that word judges it afresh.`,
			`${named(other, OTHER)}: taken, 4 bytes.`,
		]);
		expect(logged[0]).toMatchObject({ tempFolder: folder, did: "stays" });
		expect(lies(folder)).toBe("there");
	});

	it("leaves it where a record written since the pass began names a session of its hypha by no session's id", async () => {
		const at = machine();
		hypha(at, SEALED, "concluded");
		const folder = temp(at, SEALED);
		let asks = 0;

		const { lines } = await pass(at, {
			nodeSays: async (ids) => {
				asks += 1;
				if (asks === 1) session(at, SEALED, false, "not-an-id");
				return allEnded(ids);
			},
		});

		expect(lines[0]).toBe(
			`${named(folder)}: stays. A record on this machine names a session of its hypha by what is no session's id, so its node can't be asked how that session stands.`,
		);
		expect(lies(folder)).toBe("there");
	});
});
