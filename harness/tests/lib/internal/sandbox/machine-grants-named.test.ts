/**
 * A machine keeps more than one grants file, and a session's launcher
 * names which one its strict commands take; and a grants file may
 * close the network.
 *
 * On 16 December 2026 the one grants file of a worker machine handed
 * every strict command there its person's GitHub login and a second
 * forge's token, with the network open, so a strict session that runs a
 * stranger's code needed a file that grants less. The launcher names
 * it by a word, never a path, and a name that reads wrong or names a
 * file that isn't there grants nothing, never the wider file.
 */

import { describe, expect, it } from "vitest";
import {
	type GrantDisk,
	type GrantStat,
	grantsFile,
	MACHINE_GRANTS,
	machineGrants,
} from "../../../../lib/internal/sandbox/machine-grants.ts";

const FOLDER = "/etc/pi-sandbox";
const STRANGER = "/etc/pi-sandbox/strict-stranger-grants.json";

const ROOTS_FILE: GrantStat = { uid: 0, mode: 0o100644, kind: "file" };
const ROOTS_FOLDER: GrantStat = { uid: 0, mode: 0o40755, kind: "folder" };

/** The session whose grants are read. */
const PLACE = { home: "/home/worker", repositoryHomes: [] };

/** A disk holding each of `files` by its path, root's own, in root's folder. */
function disk(
	files: Readonly<Record<string, string>>,
): GrantDisk & { said: string[] } {
	const said: string[] = [];
	return {
		said,
		lstat: (path) =>
			path in files ? ROOTS_FILE : path === FOLDER ? ROOTS_FOLDER : undefined,
		read: (path) => files[path],
		say: (why) => said.push(why),
		rootSeenAs: () => 0,
		searchable: () => true,
	};
}

/** The machine's own file, which grants a sign-in, and a stranger's, which doesn't. */
const BOTH = {
	[MACHINE_GRANTS]: JSON.stringify({
		read: ["/run/user/1001/github"],
		write: ["/work/trees"],
	}),
	[STRANGER]: JSON.stringify({ read: ["/work/src"], write: [] }),
};

describe("the grants file a session's launcher names", () => {
	it("is the machine's own where it names none", () => {
		expect(grantsFile({})).toBe(MACHINE_GRANTS);
	});

	it("is the file of that name beside the machine's own", () => {
		expect(grantsFile({ PI_STRICT_GRANTS: "stranger" })).toBe(STRANGER);
	});

	it.each([
		["a path", "/etc/passwd"],
		["a way out of the folder", "../shadow"],
		["a name with a dot", "stranger.json"],
		["capitals", "Stranger"],
		["nothing", ""],
		["a name past 32 letters", "a".repeat(33)],
	])("is no file where it names %s", (_what, named) => {
		expect(grantsFile({ PI_STRICT_GRANTS: named })).toEqual({
			unnamed: expect.stringMatching(
				/PI_STRICT_GRANTS names no grants file of this machine's/u,
			),
		});
	});

	it("grants what the named file grants, and nothing of the machine's own", () => {
		const given = disk(BOTH);

		expect(machineGrants(PLACE, STRANGER, given)).toEqual({
			read: ["/work/src"],
			write: [],
		});
	});

	it("grants nothing and closes the network where the named file isn't there, never the machine's own, and says so", () => {
		const given = disk({ [MACHINE_GRANTS]: BOTH[MACHINE_GRANTS] });

		expect(machineGrants(PLACE, STRANGER, given)).toEqual({
			read: [],
			write: [],
			network: false,
		});
		expect(given.said.join(" ")).toMatch(
			/strict-stranger-grants\.json: its launcher named it and it isn't there.*the network is closed/u,
		);
	});

	it("stays silent where the machine's own file isn't there, as a machine with no grants is", () => {
		const given = disk({});

		expect(machineGrants(PLACE, MACHINE_GRANTS, given)).toEqual({
			read: [],
			write: [],
		});
		expect(given.said).toEqual([]);
	});

	it("grants nothing and closes the network where the name read wrong, and says why", () => {
		const given = disk(BOTH);

		expect(
			machineGrants(PLACE, grantsFile({ PI_STRICT_GRANTS: "../x" }), given),
		).toEqual({ read: [], write: [], network: false });
		expect(given.said.join(" ")).toMatch(
			/PI_STRICT_GRANTS names no grants file.*the network is closed/u,
		);
	});
});

describe("a grants file that closes the network", () => {
	it("says so with network false", () => {
		const given = disk({
			[STRANGER]: JSON.stringify({ read: [], write: [], network: false }),
		});

		expect(machineGrants(PLACE, STRANGER, given)).toEqual({
			read: [],
			write: [],
			network: false,
		});
	});

	it("leaves the network as the profile has it with network true or unsaid", () => {
		const given = disk({
			[STRANGER]: JSON.stringify({ read: [], write: [], network: true }),
		});

		expect(machineGrants(PLACE, STRANGER, given)).toEqual({
			read: [],
			write: [],
		});
	});

	it("grants nothing and closes the network where a named file's network is neither true nor false", () => {
		const given = disk({
			[STRANGER]: JSON.stringify({ read: ["/work/src"], network: "no" }),
		});

		expect(machineGrants(PLACE, STRANGER, given)).toEqual({
			read: [],
			write: [],
			network: false,
		});
		expect(given.said.join(" ")).toMatch(
			/network must be true or false.*the network is closed/u,
		);
	});

	it("leaves the network as it was where the machine's own file is refused, which no launcher named", () => {
		const given = disk({
			[MACHINE_GRANTS]: JSON.stringify({ read: ["/work/src"], network: "no" }),
		});

		expect(machineGrants(PLACE, MACHINE_GRANTS, given)).toEqual({
			read: [],
			write: [],
		});
	});
});
