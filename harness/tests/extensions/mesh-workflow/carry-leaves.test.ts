/**
 * A session saying in its presence what its carry leaves where it
 * lies, so whoever moves it off a machine goes by the harness that
 * session runs and not by the one laid beside the mover.
 */
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	byAge,
	CARRY_LEAVES,
} from "../../../lib/internal/carry/older-files.ts";
import {
	folder,
	removeAll,
} from "../../lib/internal/carry/support/machines.ts";
import { ownPresence, startSession } from "./support/mesh.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

describe("what a session's presence says its carry leaves", () => {
	it("is said by a session as it starts: a file never added older than the session", async () => {
		await startSession();

		expect(ownPresence()?.carryLeaves).toEqual(["older-files"]);
	});

	// The word is the list the carry's own file gives, and that file
	// does what the word says: one isn't taken out without the other.
	it("is the list the weighing's own file gives, which leaves such a file", async () => {
		await startSession();
		const top = folder(made, "checkout");
		writeFileSync(join(top, "lain.txt"), "lain there");
		const later = Date.now() + 60_000;

		expect(ownPresence()?.carryLeaves).toEqual(CARRY_LEAVES);
		expect(byAge(top, ["lain.txt"], later), "begun after it").toMatchObject({
			going: [],
			older: ["lain.txt"],
		});
		expect(byAge(top, ["lain.txt"], 0), "begun before it").toMatchObject({
			going: ["lain.txt"],
			older: [],
		});
	});
});
