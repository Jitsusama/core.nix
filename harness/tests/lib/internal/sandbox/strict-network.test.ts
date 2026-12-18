/**
 * A strict command where the machine's grants close the network.
 *
 * The strict profile leaves the network open, since fetching is most
 * of what a session reading the web does. A session that runs a
 * stranger's code is another matter: whatever it can read it can send.
 * Landlock refuses only TCP, and a datagram still left the machine
 * under it on 16 December 2026, so the command runs in a network
 * namespace of its own, laid by bubblewrap; where that can't be had no
 * command runs. That namespace holds a loopback and nothing else, and
 * it alone closes the network: Landlock lets TCP through inside it, so
 * a build's tests start a server on 127.0.0.1 and dial it, which 13 of
 * a stranger's 19 test lines couldn't on 18 December 2026. Name
 * lookups' socket leads out of the namespace, to a resolver that asks
 * the network, so such a command isn't let through to it. The node's
 * worker socket is a road out too, to the mesh and every machine on
 * it, so no strict session's command is let through to it, whatever
 * the grants say of the network: on 16 December 2026 a strict command
 * on a cloud machine listed the mesh's sessions through it.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { MachineGrants } from "../../../../lib/internal/sandbox/machine-grants.ts";
import {
	type Sandbox,
	wrapFor,
} from "../../../../lib/internal/sandbox/sandbox.ts";
import { strictSaid } from "../../../../lib/internal/sandbox/strict-said.ts";

let base: string;
let home: string;
let work: string;

beforeEach(() => {
	base = realpathSync(mkdtempSync(join(tmpdir(), "strict-network-")));
	home = join(base, "home");
	work = join(base, "work");
	for (const folder of [home, work]) mkdirSync(folder, { recursive: true });
});

afterEach(() => rmSync(base, { recursive: true, force: true }));

/** The node's worker socket, as a machine with one serves it. */
const WORKER = "/run/mycelium/work-worker.sock";

/**
 * The text a strict command runs as in the work, under `grants`; a
 * language server's where `served`.
 */
function wrapped(
	grants: MachineGrants,
	bwrap?: string,
	served = false,
): string {
	const sandbox: Sandbox = {
		kind: "strict",
		landrun: "/bin/landrun",
		grants: () => grants,
		...(served ? { served } : {}),
		...(bwrap ? { bwrap } : {}),
	};
	const env = { PATH: "/bin", MYCELIUM_WORKER_SOCKET: WORKER };
	const wrap = wrapFor(sandbox, { cwd: work, env }, home);
	if (!wrap) throw new Error("no wrap for a strict sandbox");
	return wrap("true");
}

const OPEN: MachineGrants = { read: [], write: [] };
const CLOSED: MachineGrants = { read: [], write: [], network: false };

describe("a strict command's network", () => {
	it("is open where the machine's grants say nothing of it", () => {
		const text = wrapped(OPEN, "/bin/bwrap");

		expect(text).toContain("--unrestricted-network");
		expect(text).not.toContain("--unshare-net");
	});

	it("is a namespace of the command's own where the grants close it, so neither TCP nor a datagram leaves", () => {
		expect(wrapped(CLOSED, "/bin/bwrap")).toContain(
			"'/bin/bwrap' --unshare-user --unshare-net --dev-bind / / -- '/bin/landrun'",
		);
	});

	it("lets TCP through inside that namespace, so a command serves and dials itself on its loopback", () => {
		const text = wrapped(CLOSED, "/bin/bwrap");

		expect(text).toContain("--unshare-net");
		expect(text).toContain("--unrestricted-network");
	});

	it("reaches name lookups' socket only where the network is open, a lookup being a road out of the namespace", () => {
		expect(wrapped(OPEN, "/bin/bwrap")).toContain("--unix '/run/nscd/socket'");
		expect(wrapped(CLOSED, "/bin/bwrap")).not.toContain("/run/nscd");
	});

	it("is closed to a language server too where the grants close it, which is granted no path all the same", () => {
		const text = wrapped(
			{ read: ["/work/src"], write: [], network: false },
			"/bin/bwrap",
			true,
		);

		expect(text).toContain("--unshare-net");
		expect(text).toContain("--unrestricted-network");
		expect(text).not.toContain("/run/nscd");
		expect(text).not.toContain("/work/src");
	});

	it("runs no command where the grants close it and no bubblewrap is found, Landlock alone letting no TCP through", () => {
		const text = wrapped(CLOSED);

		expect(text).toContain(
			"grants close the network to strict commands, which needs bwrap",
		);
		expect(text).not.toContain("/bin/landrun");
		expect(text).not.toContain("--unrestricted-network");
	});

	it("reaches no worker socket, the mesh being a road out, whether the network is open or closed", () => {
		for (const grants of [OPEN, CLOSED]) {
			const text = wrapped(grants, "/bin/bwrap");

			expect(text).not.toContain("/run/mycelium");
			expect(text).not.toContain("MYCELIUM_WORKER_SOCKET");
		}
	});
});

describe("what a strict session is told of its network", () => {
	it("is told its commands reach a loopback alone where the grants close it", () => {
		expect(strictSaid(CLOSED)).toContain(
			" Its commands reach no network but a loopback each has to itself: a command may serve and dial 127.0.0.1, which no other command reaches, and a fetch, a clone, a download or the lookup of a name there is refused, so what the work needs is laid in its folder before it starts.",
		);
	});

	it("is told nothing of the network where it is open", () => {
		expect(strictSaid(OPEN)).not.toMatch(/network/u);
	});
});
