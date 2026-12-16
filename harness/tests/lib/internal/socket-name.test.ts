import {
	chmodSync,
	existsSync,
	lstatSync,
	mkdirSync,
	mkdtempSync,
	readdirSync,
	readlinkSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { createConnection, createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	MAX_SOCKET_PATH_BYTES,
	shortFolders,
	socketFits,
	socketName,
} from "../../../lib/internal/socket-name.ts";

/** A conversation's id, the longest name a host's child gives its socket. */
const SLOT = "00000000-0000-4000-8000-000000000000.sock";

/**
 * Where a Mac's host keeps its children: its cache folder, 48 bytes,
 * then the host's folder and its key's.
 */
const MAC_CHILDREN =
	"/var/folders/xb/0123456789abcdefghijklmnopqrst/C/pi-host/work-attended.d";

/**
 * Whether this run may write /tmp, where the cases keep their links:
 * the run's own temp folder is as long as its session made it, so a link
 * under it may name nothing shorter. Only a refusal counts; any other
 * error fails the file.
 */
function mayWriteTmp(): boolean {
	let probe: string;
	try {
		// In /tmp itself, since the question is whether it may be written.
		probe = mkdtempSync("/tmp/sn-");
	} catch (error) {
		const code = (error as NodeJS.ErrnoException).code ?? "";
		if (["EACCES", "EPERM", "EROFS"].includes(code)) return false;
		throw error;
	}
	rmSync(probe, { recursive: true, force: true });
	return true;
}

let root: string;
let short: string;
const servers: Server[] = [];

/** A folder under the test's own whose sockets pass the limit by far. */
function longFolder(letter = "x"): string {
	const folder = join(root, letter.repeat(MAX_SOCKET_PATH_BYTES));
	mkdirSync(folder);
	return folder;
}

/** A server at `name` that answers every connection with `word`. */
function listening(name: string, word: string): Promise<void> {
	return new Promise((done, fail) => {
		const server = createServer((connection) => connection.end(word));
		servers.push(server);
		server.once("error", fail);
		server.listen(name, done);
	});
}

/** What the server at `name` says. */
function heard(name: string): Promise<string> {
	return new Promise((done, fail) => {
		const connection = createConnection(name);
		let said = "";
		connection.on("data", (chunk) => {
			said += chunk;
		});
		connection.on("end", () => done(said));
		connection.on("error", fail);
	});
}

describe.skipIf(!mayWriteTmp())("a socket's name", () => {
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "socket-name-"));
		// In /tmp, since a short folder under a session's temp folder is none.
		short = mkdtempSync("/tmp/sn-");
	});

	afterEach(async () => {
		await Promise.all(
			servers.splice(0).map(
				(server) =>
					new Promise<void>((done) => {
						server.close(() => done());
					}),
			),
		);
		rmSync(root, { recursive: true, force: true });
		rmSync(short, { recursive: true, force: true });
	});

	it("is its path where the path fits a Unix address", () => {
		const path = `/${"x".repeat(MAX_SOCKET_PATH_BYTES - 1)}`;

		expect(socketFits(path), "103 bytes fit").toBe(true);
		expect(socketFits(`${path}x`), "104 bytes don't").toBe(false);
		expect(socketName(path, [short])).toBe(path);
		expect(readdirSync(short), "no link is made for it").toEqual([]);
	});

	it("binds and reaches a socket whose path passes the limit, where the path says it lies", async () => {
		const path = join(longFolder(), SLOT);
		await expect(
			listening(path, "unreached"),
			"node refuses the path itself",
		).rejects.toThrow("EINVAL");

		await listening(socketName(path, [short]), "reached");

		expect(lstatSync(path).isSocket(), "the socket lies at its path").toBe(
			true,
		);
		expect(await heard(socketName(path, [short]))).toBe("reached");
	});

	it("fits a Mac's host's child, whose path is 114 bytes", () => {
		const path = join(MAC_CHILDREN, SLOT);
		expect(Buffer.byteLength(path)).toBe(114);

		const name = socketName(path, [short]);

		expect(socketFits(name), name).toBe(true);
		expect(basename(name)).toBe(SLOT);
		expect(readlinkSync(dirname(name)), "its link leads to its folder").toBe(
			MAC_CHILDREN,
		);
	});

	it("is the same for every socket of a folder, at every asking", () => {
		const folder = longFolder();

		const first = socketName(join(folder, "a.sock"), [short]);
		const again = socketName(join(folder, "a.sock"), [short]);
		const beside = socketName(join(folder, "b.sock"), [short]);

		expect(again).toBe(first);
		expect(dirname(beside)).toBe(dirname(first));
		expect(readdirSync(short), "one link serves the folder").toHaveLength(1);
	});

	it("is reached by a process that keeps its links elsewhere", async () => {
		const path = join(longFolder(), SLOT);
		// In /tmp as `short` is, so the other process's names fit too.
		const others = mkdtempSync("/tmp/sn-");
		try {
			await listening(socketName(path, [short]), "reached");

			expect(await heard(socketName(path, [others]))).toBe("reached");
		} finally {
			rmSync(others, { recursive: true, force: true });
		}
	});

	it("makes its link again once something has cleared it away", async () => {
		const path = join(longFolder(), SLOT);
		await listening(socketName(path, [short]), "reached");
		rmSync(short, { recursive: true, force: true });

		expect(await heard(socketName(path, [short]))).toBe("reached");
	});

	it("takes over a link whose folder has gone", () => {
		const path = join(longFolder(), SLOT);
		const held = dirname(socketName(path, [short]));
		rmSync(held);
		symlinkSync(join(root, "gone"), held);

		const name = socketName(path, [short]);

		expect(dirname(name)).toBe(held);
		expect(readlinkSync(held)).toBe(dirname(path));
		expect(readdirSync(short), "nothing is left beside it").toHaveLength(1);
	});

	it("tells two folders apart whose links would share a name", () => {
		const path = join(longFolder(), SLOT);
		const other = longFolder("o");
		const taken = dirname(socketName(path, [short]));
		rmSync(taken);
		symlinkSync(other, taken);

		const name = socketName(path, [short]);

		expect(dirname(name)).not.toBe(taken);
		expect(basename(dirname(name)), "the taken name, grown").toMatch(
			new RegExp(`^${basename(taken)}[0-9a-f]+$`),
		);
		expect(readlinkSync(dirname(name))).toBe(dirname(path));
		expect(readlinkSync(taken), "the other folder keeps its link").toBe(other);
	});

	it("passes over a short folder that isn't the account's alone, for the next", () => {
		const path = join(longFolder(), SLOT);
		const shared = join(short, "shared");
		mkdirSync(shared);
		chmodSync(shared, 0o777);
		const linked = join(short, "linked");
		symlinkSync(root, linked);
		const own = join(short, "own");

		const name = socketName(path, [shared, linked, own]);

		expect(dirname(dirname(name))).toBe(own);
		expect(lstatSync(own).mode & 0o777, "made the account's alone").toBe(0o700);
		expect(readdirSync(shared), "nothing is linked where others write").toEqual(
			[],
		);
	});

	it("passes over a short folder too long to name the socket from, making nothing there", () => {
		const path = join(longFolder(), SLOT);
		const long = join(root, "y".repeat(MAX_SOCKET_PATH_BYTES));

		const name = socketName(path, [long, short]);

		expect(dirname(dirname(name))).toBe(short);
		expect(existsSync(long), "a folder too long is never made").toBe(false);
	});

	it("refuses only where no short folder gives a name, saying what it tried", () => {
		const path = join(longFolder(), SLOT);
		const long = join(root, "y".repeat(MAX_SOCKET_PATH_BYTES));
		const shared = join(short, "shared");
		mkdirSync(shared);
		chmodSync(shared, 0o777);

		expect(() => socketName(path, [long, shared])).toThrow(
			new RegExp(
				`^No name of ${MAX_SOCKET_PATH_BYTES} bytes or fewer could be made for the socket ${path}: ${long} would name it in \\d+ bytes; ${shared} may be written by other accounts$`,
			),
		);
		expect(() => socketName(path, [])).toThrow("no short folder");
	});
});

describe("the short folders links are kept in", () => {
	it("are the runtime folder's, the account's in the shared temp folder, then the temp folder's", () => {
		expect(shortFolders({ XDG_RUNTIME_DIR: "/run/user/1000" })).toEqual([
			"/run/user/1000/pi-sock",
			`/tmp/pi-sock-${process.geteuid?.()}`,
			join(tmpdir(), "pi-sock"),
		]);
		expect(
			shortFolders({
				AGENTS_RUNTIME_DIR: "/var/folders/xb/cache/C/",
				XDG_RUNTIME_DIR: "/run/user/1000",
			})[0],
			"a Mac's host names its cache folder",
		).toBe("/var/folders/xb/cache/C/pi-sock");
	});
});
