/**
 * When a Mac's node's word may free a tree. A Mac lays no worker
 * socket, so its node is asked at its own, in the account's cache
 * folder or its temporary one: the word frees only where every socket
 * asked lies in one of the two folders the Mac's fence keeps a command
 * from writing (lib/internal/fence/fence-node-folders.ts), the folder
 * its owner's alone and each a socket and no link.
 */

import { describe, expect, it } from "vitest";
import { freesNothingFor } from "../../../extensions/work-integration/node-word-frees.ts";
import type { SocketDisk } from "../../../lib/internal/fence/fence-worker-socket.ts";

/** The reader the system's own profile holds, in these cases. */
const SEALED = "/nix/store/abc-a-node-1.0/bin/mycelium";

/** The folders a Mac's fence keeps a command from writing, past their links. */
const KEPT = [
	"/private/var/folders/ab/xy/C/a-node",
	"/private/var/folders/ab/xy/T/a-node",
];

/** A node's socket in the account's cache folder, as the system names it. */
const CACHED = "/var/folders/ab/xy/C/a-node/home.sock";

/** The same node's socket in the account's temporary folder. */
const TEMPORARY = "/var/folders/ab/xy/T/a-node/home.sock";

/** Where a path leads on a Mac, whose `/var` is a link. */
const led = (path: string) =>
	path.startsWith("/var/") ? `/private${path}` : path;

/** A Mac's disk: every path a socket in a folder kept well, past that link. */
const mac: SocketDisk = {
	real: led,
	present: () => true,
	isSocket: () => true,
	keptByItsOwner: () => true,
};

/** What a word was asked by on a Mac, sound unless `other` says otherwise. */
function asked(other: Partial<Parameters<typeof freesNothingFor>[0]> = {}) {
	return {
		reader: SEALED,
		sockets: [CACHED],
		folder: "/run/a-node",
		listed: () => [],
		platform: "darwin" as const,
		kept: KEPT,
		disk: mac,
		...other,
	};
}

/** What a socket outside the kept folders is refused with. */
const outside = (socket: string) =>
	`${socket} was asked, and it lies outside ${KEPT[0]} and ${KEPT[1]}, the folders a Mac's fence keeps a command from writing`;

describe("whether a node's word may free a tree, on a Mac", () => {
	it("may at a socket in a folder the Mac's fence keeps, named through the system's link", () => {
		expect(freesNothingFor(asked())).toBeUndefined();
		expect(freesNothingFor(asked({ sockets: [TEMPORARY] }))).toBeUndefined();
		expect(
			freesNothingFor(asked({ sockets: [CACHED, TEMPORARY] })),
		).toBeUndefined();
	});

	// A session names its node's socket by a variable a command can set,
	// so on a Mac the folders the fence keeps are the bound, and a socket
	// the session calls its own outside them frees nothing.
	it("may not at a socket outside those folders, though the session names it its own", () => {
		const elsewhere = "/var/folders/ab/xy/T/another/home.sock";
		const under = "/var/folders/ab/xy/C/a-node/under/home.sock";

		expect(
			freesNothingFor(
				asked({ sockets: [CACHED, elsewhere], own: [elsewhere] }),
			),
		).toBe(outside(elsewhere));
		expect(freesNothingFor(asked({ sockets: [under] }))).toBe(outside(under));
	});

	it("may not where a link stands at a kept folder's name, leading elsewhere", () => {
		const planted: SocketDisk = {
			...mac,
			real: (path) =>
				led(path).replace(KEPT[0] ?? "", "/private/tmp/a-command-made"),
		};

		expect(freesNothingFor(asked({ disk: planted }))).toBe(outside(CACHED));
	});

	it("may not where the socket's folder can't be resolved", () => {
		expect(
			freesNothingFor(asked({ disk: { ...mac, real: () => undefined } })),
		).toBe(outside(CACHED));
	});

	it("may not where others may write the folder", () => {
		expect(
			freesNothingFor(asked({ disk: { ...mac, keptByItsOwner: () => false } })),
		).toBe(`${KEPT[0]} isn't its owner's alone to write`);
	});

	it("may not where what was asked is a link, or no socket", () => {
		expect(
			freesNothingFor(
				asked({
					disk: {
						...mac,
						real: (path) =>
							path === CACHED ? `${KEPT[0]}/another.sock` : led(path),
					},
				}),
			),
		).toBe(`${CACHED} isn't a socket`);
		expect(
			freesNothingFor(asked({ disk: { ...mac, isSocket: () => false } })),
		).toBe(`${CACHED} isn't a socket`);
	});

	it("may not where the system names neither folder", () => {
		expect(freesNothingFor(asked({ kept: [] }))).toBe(
			"the system names neither the account's cache folder nor its temporary folder, so which folders a Mac's fence keeps a command from writing isn't known",
		);
	});

	it("may not where the system's own reader wasn't the one run", () => {
		expect(freesNothingFor(asked({ reader: undefined }))).toBe(
			"the node's reader wasn't the one the system's own profile holds",
		);
	});

	// A Mac that did lay worker sockets would be held to them, as any
	// machine is: its node's own socket is then no socket the word frees by.
	it("is held to the worker sockets where the machine lays them", () => {
		expect(freesNothingFor(asked({ listed: () => ["home-worker.sock"] }))).toBe(
			"the node serving /run/a-node/home-worker.sock wasn't asked",
		);
	});
});
