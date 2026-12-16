/**
 * Whether a machine the person works at runs a change yet, said by the
 * merge and never left to its session to guess.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	machinesAwaiting,
	runsYetSaid,
} from "../../../../lib/mesh/looks/runs-yet.ts";

const TRUNK = { repository: "github.com/quay/world", trunk: "main" };
const BUILT = "a".repeat(40);
const OTHER = "b".repeat(40);

/** A host that knows `BUILT` as a point of quay/world's trunk, and no other commit. */
const gh = async (args: readonly string[]): Promise<string | undefined> =>
	JSON.stringify(
		args.join(" ").includes(BUILT)
			? { status: "ahead", made: "2026-12-15T10:00:00Z" }
			: { status: "404" },
	);

let dir: string;

beforeEach(() => {
	dir = mkdtempSync(join(tmpdir(), "runs-yet-"));
});

afterEach(() => {
	rmSync(dir, { recursive: true, force: true });
});

describe("the machines a merge made now is not on yet", () => {
	it("are those whose build holds the repository's trunk", async () => {
		const awaiting = await machinesAwaiting(TRUNK, {
			trunkHeld: dir,
			built: async () => [
				{ machine: "kestrel", commit: BUILT, since: 1 },
				{ machine: "osprey", commit: OTHER, since: 1 },
			],
			gh,
			now: Date.parse("2026-12-16T10:00:00Z"),
		});

		expect(awaiting, "the machine built from the repository").toEqual([
			"kestrel",
		]);
	});

	it("are none where no machine says a build that holds it", async () => {
		const awaiting = await machinesAwaiting(TRUNK, {
			trunkHeld: dir,
			built: async () => [{ machine: "osprey", commit: OTHER, since: 1 }],
			gh,
			now: 1,
		});

		expect(awaiting, "no machine is built from it").toEqual([]);
	});

	it("are not known where no node answers", async () => {
		const awaiting = await machinesAwaiting(TRUNK, {
			trunkHeld: dir,
			built: async () => undefined,
			gh,
			now: 1,
		});

		expect(awaiting, "nothing answered").toBe("unanswered");
	});

	it("are not asked after for a repository on a host that is never asked", async () => {
		let asked = false;
		const awaiting = await machinesAwaiting(
			{ repository: "example.invalid/quay/world", trunk: "main" },
			{
				trunkHeld: dir,
				built: async () => {
					asked = true;
					return [];
				},
				gh,
				now: 1,
			},
		);

		expect([awaiting, asked], "nobody is asked").toEqual(["unasked", false]);
	});
});

describe("what a merge says of whether their machine runs it yet", () => {
	it("names one machine it is not on", () => {
		expect(runsYetSaid("quay/world", ["kestrel"])).toBe(
			"not yet, since kestrel is built from before this merge and runs it after its next update.",
		);
	});

	it("names each machine it is not on", () => {
		expect(runsYetSaid("quay/world", ["kestrel", "osprey", "tern"])).toBe(
			"not yet, since kestrel, osprey and tern are built from before this merge and run it after their next update.",
		);
	});

	it("says it is not known where no machine is built from the repository", () => {
		expect(runsYetSaid("quay/world", [])).toBe(
			"not known here, since no machine of theirs says it is built from quay/world.",
		);
	});

	it("says it is not known where no node answered", () => {
		expect(runsYetSaid("quay/world", "unanswered")).toBe(
			"not known here, since nothing answered what their machines are built from.",
		);
	});

	it("says it is not known where the repository's host is never asked", () => {
		expect(runsYetSaid("quay/world", "unasked")).toBe(
			"not known here, since quay/world is on a host that is never asked what their machines hold of it.",
		);
	});
});
