/**
 * pi-fence's strict run where the machine's grants close the network.
 *
 * A session's own strict command is given a network namespace by
 * bubblewrap laid around landrun (`strict-network.test.ts`). pi-fence's
 * strict run already lays a root with bubblewrap, so that root is the
 * one given the namespace, which holds a loopback and nothing else.
 * Its Landlock lets TCP through inside it, so the run serves and dials
 * itself, and is told of no worker socket and no name lookups' socket,
 * as the session's is: each leads out of the namespace.
 */

import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { DISK, type Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import {
	type SocketDisk,
	WORKER_SOCKET_FOLDER,
} from "../../../../lib/internal/fence/fence-worker-socket.ts";
import type { MachineGrants } from "../../../../lib/internal/sandbox/machine-grants.ts";

const WORKER = `${WORKER_SOCKET_FOLDER}/work-worker.sock`;

/** A disk where the node serves its worker socket. */
const SERVED: SocketDisk = {
	real: (path) => path,
	present: (path) => path === WORKER,
	isSocket: (path) => path === WORKER,
	keptByItsOwner: () => true,
};

/** This machine's disk, with the worker socket's folder on it. */
const NODE: Disk = {
	kind: (path) => (path === WORKER_SOCKET_FOLDER ? "folder" : DISK.kind(path)),
	entries: (folder) => DISK.entries(folder),
};

const OPEN: MachineGrants = { read: [], write: [] };
const CLOSED: MachineGrants = { read: [], write: [], network: false };

let base: string;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "fence-run-network-"));
	for (const folder of ["home", "work"]) mkdirSync(join(base, folder));
});

afterEach(() => rmSync(base, { recursive: true, force: true }));

/**
 * What pi-fence's strict run is under `grants`: the shell text, and
 * the root's arguments, which sit in a file bubblewrap reads, NUL
 * between each, or with no runtime folder to hold one, in the text.
 */
function run(grants: MachineGrants): { text: string; root: string } {
	const made = fenceRunText(
		{ kind: "strict", folder: join(base, "work"), words: ["true"] },
		{
			env: { MYCELIUM_WORKER_SOCKET: WORKER },
			home: join(base, "home"),
			platform: "linux",
			disk: NODE,
			sandbox: {
				kind: "fence",
				bwrap: "/bin/bwrap",
				landrun: "/bin/landrun",
				workerSockets: SERVED,
				grants: () => grants,
			},
		},
	);
	if (!("text" in made)) throw new Error(JSON.stringify(made));
	const file = /--args 3 3<'([^']+)'/u.exec(made.text)?.[1];
	const root = file
		? readFileSync(file, "utf8").split("\0").join(" ")
		: made.text.replaceAll("'", "");
	return { text: made.text, root };
}

describe("pi-fence's strict run and the network", () => {
	it("leaves the network open where the machine's grants say nothing of it", () => {
		const { text, root } = run(OPEN);

		expect(text).toContain("--unrestricted-network");
		expect(root).not.toContain("--unshare-net");
	});

	it("gives its root a network of its own where the grants close it, and lets TCP through inside it", () => {
		const { text, root } = run(CLOSED);

		expect(root).toContain("--unshare-net");
		expect(text).toContain("--unrestricted-network");
	});

	it("is let through to name lookups' socket only where the network is open", () => {
		expect(run(OPEN).text).toContain("/run/nscd/socket");
		expect(run(CLOSED).text).not.toContain("/run/nscd");
	});

	it("is let through to the worker socket where the network is open", () => {
		const { text, root } = run(OPEN);

		expect(text).toContain("--env MYCELIUM_WORKER_SOCKET");
		expect(root).toContain(
			`--ro-bind ${WORKER_SOCKET_FOLDER} ${WORKER_SOCKET_FOLDER}`,
		);
	});

	it("is let through to no worker socket where the grants close the network", () => {
		const { text, root } = run(CLOSED);

		expect(text).not.toContain("MYCELIUM_WORKER_SOCKET");
		expect(text).not.toContain(WORKER_SOCKET_FOLDER);
		expect(root).not.toContain(`--ro-bind ${WORKER_SOCKET_FOLDER}`);
	});
});
