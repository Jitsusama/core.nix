/**
 * pi-fence's strict run tells what it runs that it is strict.
 *
 * A node may start a whole pi inside pi-fence's strict run, and that
 * pi's mesh reaches its node through the worker socket the run is let
 * through to. A pi told nothing ran each command as it was, in the
 * same fence, so on 16 December 2026 a command of such a pi on a cloud
 * machine connected to that socket, which leads to the mesh and every
 * machine on it. Told `PI_SANDBOX=strict`, the pi lays the strict
 * profile round each command once more, and that profile is let
 * through to no worker socket (`strict-network.test.ts`).
 */

import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { DISK, type Disk } from "../../../../lib/internal/fence/fence-disk.ts";
import { fenceRunText } from "../../../../lib/internal/fence/fence-run.ts";
import {
	type SocketDisk,
	WORKER_SOCKET_FOLDER,
} from "../../../../lib/internal/fence/fence-worker-socket.ts";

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

let base: string;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "fence-run-strict-told-"));
	for (const folder of ["home", "work"]) mkdirSync(join(base, folder));
});

afterEach(() => rmSync(base, { recursive: true, force: true }));

/**
 * The shell text of pi-fence's strict run, started with `env`, as the
 * shell inside its root reads it: that root's own quoting taken off.
 */
function strictRun(env: NodeJS.ProcessEnv): string {
	const made = fenceRunText(
		{ kind: "strict", folder: join(base, "work"), words: ["pi"] },
		{
			env: { MYCELIUM_WORKER_SOCKET: WORKER, ...env },
			home: join(base, "home"),
			platform: "linux",
			disk: NODE,
			sandbox: {
				kind: "fence",
				bwrap: "/bin/bwrap",
				landrun: "/bin/landrun",
				workerSockets: SERVED,
				grants: () => ({ read: [], write: [] }),
			},
		},
	);
	if (!("text" in made)) throw new Error(JSON.stringify(made));
	return made.text.replaceAll("'\\''", "'");
}

describe("what pi-fence's strict run tells its command", () => {
	it("is that it is strict, so a pi started inside fences each command once more", () => {
		const text = strictRun({});

		expect(text).toContain("PI_SANDBOX='strict' ");
		expect(text).toContain("--env PI_SANDBOX ");
	});

	it("is strict whatever fence its starter named", () => {
		const text = strictRun({ PI_SANDBOX: "fence" });

		expect(text).toContain("PI_SANDBOX='strict' ");
	});

	it("still lets the run itself through to the worker socket, which a pi inside asks its node by", () => {
		const text = strictRun({});

		expect(text).toContain("--env MYCELIUM_WORKER_SOCKET");
	});
});
