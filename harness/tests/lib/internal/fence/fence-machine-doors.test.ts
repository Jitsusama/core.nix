/**
 * The doors a machine lays into the agent fence's runtime folder, as its
 * root-only file names them: which names and which folders are taken,
 * and that one wrong entry refuses the file whole.
 */

import { describe, expect, it } from "vitest";
import {
	MACHINE_DOORS,
	machineDoors,
} from "../../../../lib/internal/fence/fence-machine-doors.ts";
import type {
	GrantDisk,
	GrantStat,
} from "../../../../lib/internal/sandbox/machine-grants.ts";

const ROOTS_FILE: GrantStat = { uid: 0, mode: 0o100644, kind: "file" };
const ROOTS_FOLDER: GrantStat = { uid: 0, mode: 0o40755, kind: "folder" };

/** The session the doors are read for. */
const PLACE = { home: "/home/worker", runtimeDir: "/run/user/1001" };

/** The relay's folder in these cases, laid by root's unit. */
const RELAY = "/run/relay-door";

/**
 * A disk whose doors file says `doors`, with root's folders at `/run`,
 * the file's own folder and each of `folders`, and `others` as given.
 */
function disk(
	doors: unknown,
	folders: readonly string[] = [RELAY],
	others: Readonly<Record<string, GrantStat>> = {},
): GrantDisk & { said: string[] } {
	const said: string[] = [];
	const stood = new Set(["/run", "/etc/pi-sandbox", ...folders]);
	return {
		said,
		lstat: (path) =>
			others[path] ??
			(path === MACHINE_DOORS
				? ROOTS_FILE
				: stood.has(path)
					? ROOTS_FOLDER
					: undefined),
		read: (path) =>
			path === MACHINE_DOORS ? JSON.stringify(doors) : undefined,
		say: (why) => said.push(why),
		rootSeenAs: () => 0,
		searchable: () => true,
	};
}

/** The doors read from a file saying `doors`, and what was said of it. */
function read(
	doors: unknown,
	folders?: readonly string[],
	others?: Readonly<Record<string, GrantStat>>,
) {
	const on = disk(doors, folders, others);
	return { doors: machineDoors(PLACE, MACHINE_DOORS, on), said: on.said };
}

describe("the doors a machine's file lays", () => {
	it("takes a name and the folder under /run that root laid for it", () => {
		const { doors, said } = read({ doors: { relay: RELAY } });
		expect(doors).toEqual([{ name: "relay", folder: RELAY }]);
		expect(said).toEqual([]);
	});

	it("lays none, without a word, on a machine with no file", () => {
		const on = disk({});
		const none = machineDoors(PLACE, "/etc/pi-sandbox/absent.json", on);
		expect(none).toEqual([]);
		expect(on.said).toEqual([]);
	});

	it("skips a door whose folder is absent without a word, and keeps the others", () => {
		const { doors, said } = read({
			doors: { relay: RELAY, later: "/run/later-door" },
		});
		expect(doors).toEqual([{ name: "relay", folder: RELAY }]);
		expect(said).toEqual([]);
	});

	it("takes nothing from a file another account could have written", () => {
		const { doors, said } = read({ doors: { relay: RELAY } }, [RELAY], {
			[MACHINE_DOORS]: { uid: 1001, mode: 0o100644, kind: "file" },
		});
		expect(doors).toEqual([]);
		expect(said.join()).toContain("isn't root's");
	});

	it.each([
		["a list", []],
		["a key it doesn't know", { doors: {}, read: [] }],
		["doors that are a list", { doors: [RELAY] }],
		["a folder that is no text", { doors: { relay: 7 } }],
	])("takes nothing from a file that is %s", (_what, given) => {
		const { doors, said } = read(given);
		expect(doors).toEqual([]);
		expect(said).toHaveLength(1);
	});
});

describe("a door's name", () => {
	it.each([
		["two path parts", "relay/inner"],
		["the folder above", ".."],
		["the folder itself", "."],
		["nothing", ""],
		["a hidden name", ".relay"],
		["a comma", "re,lay"],
		["the agent's proxy, which the fence lets through", "pi-agent"],
		["the folder the jobs broker lies in", "daemons"],
		["Nix's door", "nix-untrusted.sock"],
		["the session bus", "bus"],
		["the person's display", "wayland-1"],
		["niri's socket", "niri.wayland-1.4242.sock"],
		["the user manager", "systemd"],
		["the keyring", "keyring"],
		["the folder the GitHub door's sessions lie in", "pi-github"],
		["pi's own folder", "pi-fence"],
	])("is refused when it is %s", (_what, name) => {
		const { doors, said } = read({ doors: { relay: RELAY, [name]: RELAY } });
		expect(doors, "one wrong name refuses the file whole").toEqual([]);
		expect(said.join()).toContain(JSON.stringify(name));
	});
});

describe("a door's folder", () => {
	const refusedFor = (
		folder: string,
		others: Readonly<Record<string, GrantStat>> = {},
	) => read({ doors: { relay: folder } }, [folder], others);

	it.each([
		["relative", "run/relay-door"],
		["not in its plainest form", "/run/relay/../relay-door"],
		["ended with a slash", "/run/relay-door/"],
		["holding a comma", "/run/relay,door"],
		["/run itself", "/run"],
		["outside /run", "/srv/relay-door"],
		["a runtime folder", "/run/user/1001"],
		["in a runtime folder", "/run/user/1001/relay"],
		["in another account's runtime folder", "/run/user/1000/relay"],
		["the folder that holds every runtime folder", "/run/user"],
		["the folder the system bus lies in", "/run/dbus"],
		["a socket the fence keeps out", "/run/dbus/system_bus_socket"],
	])("is refused when it is %s", (_what, folder) => {
		const { doors, said } = refusedFor(folder);
		expect(doors).toEqual([]);
		expect(said.join()).toContain(JSON.stringify(folder));
	});

	it("is refused in a home, wherever the home lies", () => {
		const on = disk({ doors: { relay: "/run/homes/worker/door" } }, [
			"/run/homes",
			"/run/homes/worker",
			"/run/homes/worker/door",
		]);
		const place = { home: "/run/homes/worker", runtimeDir: "/run/user/1001" };
		expect(machineDoors(place, MACHINE_DOORS, on)).toEqual([]);
		expect(on.said.join()).toContain("home");
	});

	it.each([
		["a link", { uid: 0, mode: 0o120777, kind: "link" }],
		["a file", { uid: 0, mode: 0o100644, kind: "file" }],
		["another account's", { uid: 1001, mode: 0o40700, kind: "folder" }],
		["writable by a group", { uid: 0, mode: 0o40775, kind: "folder" }],
		["writable by anyone", { uid: 0, mode: 0o41777, kind: "folder" }],
	] as const)("is refused when it is %s", (_what, stat) => {
		const { doors, said } = refusedFor(RELAY, { [RELAY]: stat });
		expect(doors).toEqual([]);
		expect(said.join()).toContain(JSON.stringify(RELAY));
	});

	it("is refused when a folder above it is another account's", () => {
		const { doors, said } = read(
			{ doors: { relay: "/run/doors/relay" } },
			["/run/doors", "/run/doors/relay"],
			{ "/run/doors": { uid: 1001, mode: 0o40755, kind: "folder" } },
		);
		expect(doors).toEqual([]);
		expect(said.join()).toContain("/run/doors");
	});
});
