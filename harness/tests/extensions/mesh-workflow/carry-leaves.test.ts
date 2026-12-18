/**
 * A session saying in its presence what its carry leaves where it
 * lies, so whoever moves it off a machine goes by the harness that
 * session runs and not by the one laid beside the mover. That its
 * carry does leave each is carrying-start-folder.test.ts's, which
 * holds the words beside the carry.
 */
import { describe, expect, it } from "vitest";
import { CARRY_LEAVES } from "../../../lib/internal/carry/older-files.ts";
import { WORKER_SOCKET_VARIABLE } from "../../../lib/mesh/worker-socket.ts";
import { ownPresence, startSession } from "./support/mesh.ts";

describe("what a session's presence says its carry leaves", () => {
	// The word a mover outside the harness looks for, letter for letter.
	it("is said by a session as it starts, as the weighing's own file lists it: a file never added older than the session, and one read as a credential", async () => {
		await startSession();

		expect(ownPresence()?.carryLeaves).toEqual([
			"older-files",
			"credential-files",
		]);
		expect(ownPresence()?.carryLeaves).toEqual(CARRY_LEAVES);
	});

	// A room's carry reads no file for a credential, so its session
	// doesn't say it leaves one.
	it("names the older files alone on a room, whose carry reads none for a credential", async () => {
		await startSession({ [WORKER_SOCKET_VARIABLE]: "/run/node/worker.sock" });

		expect(ownPresence()?.carryLeaves).toEqual(["older-files"]);
	});
});
