/**
 * This machine's name as an asker of a carry's records reads it
 * (lib/internal/carry/machine-here.ts): thrown by its own record
 * where that is there and can't be read, or names no machine.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	MachineUnread,
	machineNameHere,
} from "../../../../lib/internal/carry/machine-here.ts";
import { thisMachineRead } from "../../../../lib/internal/machine/machine.ts";

let state: string;
beforeEach(() => {
	state = mkdtempSync(join(tmpdir(), "machine-here-"));
	mkdirSync(join(state, "mycelium"));
});
afterEach(() => {
	rmSync(state, { recursive: true, force: true });
});

/** Where the machine's record lies under the case's state. */
const record = (): string => join(state, "mycelium", "machine");

/** What reading the name throws, or nothing where it reads. */
function thrown(): unknown {
	try {
		machineNameHere({ XDG_STATE_HOME: state });
	} catch (error) {
		return error;
	}
	return undefined;
}

describe("this machine's name, for an asker of a carry's records", () => {
	it("is the name its record holds", () => {
		writeFileSync(record(), "kestrel\n");

		expect(machineNameHere({ XDG_STATE_HOME: state })).toBe("kestrel");
	});

	it("reads where no node has named the machine, as the read does", () => {
		const env = { XDG_STATE_HOME: state };

		expect(machineNameHere(env)).toBe(thisMachineRead(env));
	});

	it("throws its record's place and the kernel's code where it can't be read", () => {
		mkdirSync(record());

		const error = thrown();

		expect(error).toBeInstanceOf(MachineUnread);
		expect(error).toMatchObject({
			name: "MachineUnread",
			path: record(),
			code: "EISDIR",
			unnamed: false,
			message: "this machine's record of its name can't be read: EISDIR",
		});
	});

	it("throws that its record names no machine, in words that hold no path", () => {
		writeFileSync(record(), "two words\n");

		expect(thrown()).toMatchObject({
			name: "MachineUnread",
			path: record(),
			code: "no error code",
			unnamed: true,
			message: "this machine's record of its name names no machine",
		});
	});

	it("keeps no code that isn't shaped as the kernel's", () => {
		const error = new MachineUnread("/state/mycelium/machine", "EIO\nforged");

		expect(error).toMatchObject({ code: "no error code", unnamed: false });
		expect(error.message).toBe(
			"this machine's record of its name can't be read: no error code",
		);
	});
});
