/**
 * The names of a session's own runtime folder a machine lets through the
 * agent fence, as its root-only file gives them: which names are taken,
 * that one the fence can't take refuses the file whole, and that one not
 * there as the fence is laid is passed over and said.
 */

import { describe, expect, it } from "vitest";
import { NEVER_THROUGH } from "../../../../lib/internal/fence/fence.ts";
import { LET_THROUGH } from "../../../../lib/internal/fence/fence-let-through.ts";
import {
	MACHINE_THROUGH,
	machineThrough,
} from "../../../../lib/internal/fence/fence-machine-through.ts";
import type {
	GrantDisk,
	GrantStat,
} from "../../../../lib/internal/sandbox/machine-grants.ts";

const ROOTS_FILE: GrantStat = { uid: 0, mode: 0o100644, kind: "file" };
const ROOTS_FOLDER: GrantStat = { uid: 0, mode: 0o40755, kind: "folder" };
const A_FOLDER: GrantStat = { uid: 1001, mode: 0o40700, kind: "folder" };
const A_SOCKET: GrantStat = { uid: 1001, mode: 0o140600, kind: "other" };
const A_FILE: GrantStat = { uid: 1001, mode: 0o100644, kind: "file" };
const A_LINK: GrantStat = { uid: 1001, mode: 0o120777, kind: "link" };
const A_PIPE: GrantStat = { uid: 1001, mode: 0o010600, kind: "other" };

/** The session's runtime folder, and the session the names are read for. */
const RUNTIME = "/run/user/1001";
const PLACE = { home: "/home/worker", runtimeDir: RUNTIME };

/** A daemon's socket and its folder of records, as an account's unit lays them. */
const SOCKET = "daemons/tideline.sock";
const RECORDS = "tideline";

/**
 * A disk whose file says `given`, with the runtime folder, a daemon's
 * socket in `daemons` and its folder of records standing there, and
 * `others`, paths from the runtime folder, as given.
 */
function disk(
	given: unknown,
	others: Readonly<Record<string, GrantStat | undefined>> = {},
): GrantDisk & { said: string[] } {
	const said: string[] = [];
	const stood: Record<string, GrantStat | undefined> = {
		"/etc/pi-sandbox": ROOTS_FOLDER,
		[MACHINE_THROUGH]: ROOTS_FILE,
		[RUNTIME]: A_FOLDER,
		[`${RUNTIME}/daemons`]: A_FOLDER,
		[`${RUNTIME}/${SOCKET}`]: A_SOCKET,
		[`${RUNTIME}/${RECORDS}`]: A_FOLDER,
	};
	for (const [name, stat] of Object.entries(others)) {
		stood[name.startsWith("/") ? name : `${RUNTIME}/${name}`] = stat;
	}
	return {
		said,
		lstat: (path) => stood[path],
		read: (path) =>
			path === MACHINE_THROUGH ? JSON.stringify(given) : undefined,
		say: (why) => said.push(why),
		rootSeenAs: () => 0,
		searchable: () => true,
	};
}

/** The names read from a file saying `given`, and what was said of it. */
function read(
	given: unknown,
	others?: Readonly<Record<string, GrantStat | undefined>>,
) {
	const on = disk(given, others);
	return { through: machineThrough(PLACE, MACHINE_THROUGH, on), said: on.said };
}

describe("the names of the runtime folder a machine's file lets through", () => {
	it("is /etc/pi-sandbox/fence-through.json", () => {
		expect(MACHINE_THROUGH).toBe("/etc/pi-sandbox/fence-through.json");
	});

	it("takes a socket and a folder that stand in the session's runtime folder", () => {
		const { through, said } = read({ through: [SOCKET, RECORDS] });
		expect(through).toEqual([SOCKET, RECORDS]);
		expect(said).toEqual([]);
	});

	it("lets none through, without a word, on a machine with no file", () => {
		const on = disk({});
		expect(machineThrough(PLACE, "/etc/pi-sandbox/absent.json", on)).toEqual(
			[],
		);
		expect(on.said).toEqual([]);
	});

	it("lets none through, without a word, for a session with no runtime folder", () => {
		const on = disk({ through: [SOCKET] });
		const place = { home: "/home/worker" };
		expect(machineThrough(place, MACHINE_THROUGH, on)).toEqual([]);
		expect(on.said).toEqual([]);
	});

	it("reads the runtime folder in its plainest form", () => {
		const on = disk({ through: [SOCKET] });
		const place = { home: "/home/worker", runtimeDir: "/run//user/1001/" };
		expect(machineThrough(place, MACHINE_THROUGH, on)).toEqual([SOCKET]);
	});

	it("takes nothing from a file another account could have written", () => {
		const { through, said } = read(
			{ through: [SOCKET] },
			{ [MACHINE_THROUGH]: { uid: 1001, mode: 0o100644, kind: "file" } },
		);
		expect(through).toEqual([]);
		expect(said.join()).toContain("isn't root's");
		expect(said.join()).toContain("tell the person");
	});

	it.each([
		["a list", [SOCKET]],
		["a key it doesn't know", { through: [SOCKET], doors: {} }],
		["names that are no list", { through: { tideline: SOCKET } }],
		["a name that is no text", { through: [SOCKET, 7] }],
		["no names at all", {}],
	])("takes nothing from a file that is %s", (_what, given) => {
		const { through, said } = read(given);
		expect(through).toEqual([]);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain(MACHINE_THROUGH);
	});
});

describe("a name the fence can't let through", () => {
	/** One wrong name beside a right one: the file is refused whole. */
	const beside = (
		name: string,
		others?: Readonly<Record<string, GrantStat | undefined>>,
	) => read({ through: [SOCKET, name] }, { [name]: A_FOLDER, ...others });

	it.each([
		["absolute", `${RUNTIME}/${RECORDS}`],
		["the folder above", ".."],
		["a way out through the folder above", "tideline/../bus"],
		["a way through the folder itself", "./tideline"],
		["the runtime folder itself", "."],
		["ended with a slash", "tideline/"],
		["joined by two slashes", "daemons//tideline.sock"],
		["nothing", ""],
		["a hidden name", ".tideline"],
		["holding a comma, which landrun reads as two", "tide,line"],
		["holding a blank", "tide line"],
		["holding a sign no part may", "tide@line"],
		["a part of 65 characters", `t${"i".repeat(64)}`],
	])("is refused when it is %s", (_what, name) => {
		const { through, said } = beside(name);
		expect(through, "one wrong name refuses the file whole").toEqual([]);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain(JSON.stringify(name));
		// The words say what a part may hold, so the person can mend it.
		expect(said.join()).toContain(
			"at most 64 letters, digits, dots, underscores and hyphens",
		);
	});

	it("takes a part of 64 characters", () => {
		const name = `t${"i".repeat(63)}`;
		const { through, said } = beside(name);
		expect(through).toEqual([SOCKET, name]);
		expect(said).toEqual([]);
	});

	it.each([
		...LET_THROUGH.map((name) => [`${name}, which the fence lays`, name]),
		["the folder the jobs broker lies in", "daemons"],
		["a socket in the agent proxy's folder", "pi-agent/agent.sock"],
		["the session bus", "bus"],
		["the person's display", "wayland-1"],
		["niri's socket", "niri.wayland-1.4242.sock"],
		["the user manager", "systemd"],
		["the user manager's private socket", "systemd/private"],
		["the keyring", "keyring"],
		["the agents daemon's socket", "daemons/agents.sock"],
		["the secret asks' socket", "daemons/secret-asks.sock"],
		["the folder a kept-out socket lies in", "eero"],
		["the folder the GitHub door's sessions lie in", "pi-github"],
		["a session of the GitHub door's", "pi-github/sessions/one"],
		["pi's own folder", "pi-fence"],
		["a copy the fence keeps in pi's folder", "pi-fence/npmrc"],
		["the folder pi's hypha locks lie in", "agentic-harness.pi"],
		["the hypha lock folder", "agentic-harness.pi/quest-locks"],
		["a hypha's temporary link", "pi-quest-QEST-20261218-ABCDEF"],
		["a name of pi's the fence may come to lay", "pi-later"],
		["the folder the node serves its full socket in", "mycelium"],
		["the node's full socket", "mycelium/realm.sock"],
		["the socket pi's verbs are asked at", "daemons/pi-verbs.sock"],
		["the to-do desk's socket", "daemons/to-do.sock"],
		["the folder every session's queue lies in", "jobs"],
		["pi's folder of what was typed and what runs behind", "pi"],
		["pi's mark of a typed line", "pi/typed"],
		["the folder a sweep is armed in", "integration"],
	])("is refused when it is %s", (_what, name) => {
		const { through, said } = beside(name);
		expect(through, "one wrong name refuses the file whole").toEqual([]);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain(JSON.stringify(name));
	});

	it("is refused when it is, holds or lies in any name the fence keeps out", () => {
		for (const kept of NEVER_THROUGH.filter((name) => !name.startsWith("/"))) {
			const name = kept.replace("*", "1");
			for (const tried of [name, `${name}/inner`, name.split("/")[0] ?? ""]) {
				const { through, said } = beside(tried);
				expect(through, tried).toEqual([]);
				expect(said.join(), tried).toContain(JSON.stringify(tried));
			}
		}
	});

	it("is refused where the runtime folder lies in the worker socket's folder", () => {
		const on = disk({ through: ["room"] });
		const place = { home: "/home/worker", runtimeDir: "/run/mycelium" };
		expect(machineThrough(place, MACHINE_THROUGH, on)).toEqual([]);
		expect(on.said.join()).toContain("worker socket");
	});

	it.each([
		["is a socket", "summarizer-room.sock", "/run/summarizer-room.sock"],
		["holds a socket", "dbus", "/run/dbus/system_bus_socket"],
	])(
		"is refused where it %s the fence keeps out by its whole path",
		(_what, name, kept) => {
			// Only a runtime folder that holds such a socket lands a name on
			// one; it stands there, so a check that is gone lets it through.
			const on = disk(
				{ through: [name] },
				{ "/run": A_FOLDER, [`/run/${name}`]: A_FOLDER },
			);
			const place = { home: "/home/worker", runtimeDir: "/run" };
			expect(machineThrough(place, MACHINE_THROUGH, on)).toEqual([]);
			expect(on.said.join()).toContain(`${kept}, which the fence keeps out`);
		},
	);

	it.each([
		["a link", A_LINK],
		["a plain file", A_FILE],
		["a pipe", A_PIPE],
	])("is refused when it stands as %s", (_what, stat) => {
		const { through, said } = beside("later", { later: stat });
		expect(through).toEqual([]);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain('"later"');
	});

	it("is refused where a folder on its way is a link, or no folder", () => {
		for (const above of [A_LINK, A_FILE, A_SOCKET]) {
			const { through, said } = beside("led/tideline.sock", {
				led: above,
				"led/tideline.sock": A_SOCKET,
			});
			expect(through).toEqual([]);
			expect(said.join()).toContain(`${RUNTIME}/led`);
		}
	});
});

describe("a name not there as the fence is laid", () => {
	it("is passed over and said, and the others are let through", () => {
		const { through, said } = read({ through: ["later.sock", SOCKET] });
		expect(through).toEqual([SOCKET]);
		expect(said).toEqual([
			`this machine's ${MACHINE_THROUGH} names "later.sock", which isn't in this session's runtime folder as its fence is laid, so no command reaches it yet: a command begun once it stands there does.`,
		]);
	});

	it("is passed over where a folder on its way isn't there", () => {
		const { through, said } = read({
			through: ["later/tideline.sock", RECORDS],
		});
		expect(through).toEqual([RECORDS]);
		expect(said).toHaveLength(1);
		expect(said.join()).toContain('"later/tideline.sock"');
	});

	it("still refuses the file for a wrong name beside it", () => {
		const { through, said } = read({ through: ["later.sock", "bus"] });
		expect(through).toEqual([]);
		expect(said.join()).toContain('"bus"');
	});
});
