/**
 * A session saying in its presence what its carry leaves where it
 * lies, so whoever moves it off a machine goes by the harness that
 * session runs and not by the one laid beside the mover. That its
 * carry does leave it is carrying-start-folder.test.ts's, which holds
 * the word beside the carry.
 */
import { describe, expect, it } from "vitest";
import { CARRY_LEAVES } from "../../../lib/internal/carry/older-files.ts";
import { ownPresence, startSession } from "./support/mesh.ts";

describe("what a session's presence says its carry leaves", () => {
	// The word a mover outside the harness looks for, letter for letter.
	it("is said by a session as it starts, as the weighing's own file lists it: a file never added older than the session", async () => {
		await startSession();

		expect(ownPresence()?.carryLeaves).toEqual(["older-files"]);
		expect(ownPresence()?.carryLeaves).toEqual(CARRY_LEAVES);
	});
});
