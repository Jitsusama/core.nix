/**
 * A listener stands apart from an account only where the socket and
 * every folder on the way to it are another account's and not for all
 * to write: anything less, and a command of the account could listen
 * there in the node's place.
 */

import { mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { type PathReads, standsApart } from "../../../lib/mesh/stands-apart.ts";

/** The account the cases ask as. */
const OWN = 1001;

/** The node's own account, on a worker machine. */
const NODE = 990;

const SOCKET = "/run/mycelium/tern-worker.sock";

/** Files as a worker machine lays them, `over` laid on each path's own. */
function laid(
	over: Record<string, { uid: number; mode: number }> = {},
): PathReads {
	const files: Record<string, { uid: number; mode: number }> = {
		"/": { uid: 0, mode: 0o755 },
		"/run": { uid: 0, mode: 0o755 },
		"/run/mycelium": { uid: NODE, mode: 0o755 },
		[SOCKET]: { uid: NODE, mode: 0o666 },
		...over,
	};
	return {
		own: () => OWN,
		real: (path) => path,
		stat: (path) => {
			const file = files[path];
			if (file === undefined) throw new Error(`no such file: ${path}`);
			return file;
		},
	};
}

/** Whether the socket stands apart, in words a failure can be read by. */
const said = (socket: string, reads?: PathReads) =>
	standsApart(socket, reads) ? "stands apart" : "can be stood in for";

describe("a socket in a folder of another account's", () => {
	it("stands apart, though everyone may write to the socket itself", () => {
		expect(said(SOCKET, laid())).toBe("stands apart");
	});

	it("stands apart below a folder all may write that is sticky", () => {
		const reads = laid({ "/run": { uid: 0, mode: 0o1777 } });

		expect(said(SOCKET, reads)).toBe("stands apart");
	});

	it.each([
		[
			"the socket is the account's own",
			{ [SOCKET]: { uid: OWN, mode: 0o600 } },
		],
		[
			"its folder is the account's own",
			{ "/run/mycelium": { uid: OWN, mode: 0o700 } },
		],
		[
			"a folder above it is the account's own",
			{ "/run": { uid: OWN, mode: 0o755 } },
		],
		[
			"its folder is for its group to write",
			{ "/run/mycelium": { uid: NODE, mode: 0o775 } },
		],
		[
			"a folder above it is for all to write and not sticky",
			{ "/run": { uid: 0, mode: 0o777 } },
		],
	])("does not where %s", (_what, over) => {
		expect(said(SOCKET, laid(over))).toBe("can be stood in for");
	});

	it("does not for root, which can replace any file", () => {
		const reads = { ...laid(), own: () => 0 };

		expect(said(SOCKET, reads)).toBe("can be stood in for");
	});

	it("does not for an account with no number", () => {
		const reads = { ...laid(), own: () => undefined };

		expect(said(SOCKET, reads)).toBe("can be stood in for");
	});

	it("does not where a link lies on the way", () => {
		const reads = { ...laid(), real: () => "/elsewhere/tern-worker.sock" };

		expect(said(SOCKET, reads)).toBe("can be stood in for");
	});

	it("does not where it can't be read", () => {
		expect(said("/run/mycelium/none.sock", laid())).toBe("can be stood in for");
	});
});

describe("a socket on this disk, in a folder the test made", () => {
	let dir: string;
	beforeEach(() => {
		dir = mkdtempSync(join(tmpdir(), "stands-apart-"));
	});
	afterEach(() => rmSync(dir, { recursive: true, force: true }));

	it("does not stand apart from the account that made it", () => {
		writeFileSync(join(dir, "node.sock"), "");

		expect(said(join(dir, "node.sock"))).toBe("can be stood in for");
	});

	it("does not through a link to it either", () => {
		writeFileSync(join(dir, "node.sock"), "");
		symlinkSync(join(dir, "node.sock"), join(dir, "link.sock"));

		expect(said(join(dir, "link.sock"))).toBe("can be stood in for");
	});
});
