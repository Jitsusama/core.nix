/**
 * What a count of a hypha's landings is held against, as a session's
 * own end and its flow reading ask it: the builds the node says the
 * realm's machines run, with the folder that keeps what each build
 * holds of a trunk, or nothing where no node says them.
 */

import { describe, expect, it } from "vitest";
import { reachKept } from "../../../lib/mesh/code-run.ts";

const KESTREL = { machine: "kestrel", commit: "1".repeat(40), since: 1 };

describe("what a count of landings is held against", () => {
	it("is the builds the node says, with the folder kept of them", async () => {
		const reach = await reachKept(async () => [KESTREL], "/kept/trunk-held");

		expect(reach).toEqual({ trunkHeld: "/kept/trunk-held", built: [KESTREL] });
	});

	it("is nothing where no node answers, or the ask of it fails", async () => {
		expect(await reachKept(async () => undefined, "/kept")).toBeUndefined();
		expect(
			await reachKept(async () => {
				throw new Error("no socket");
			}, "/kept"),
		).toBeUndefined();
	});
});
