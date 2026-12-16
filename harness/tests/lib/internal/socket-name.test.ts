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
	noSocketName,
	SOCKET_NAMES_ENV,
	shortFolders,
	socketFits,
	socketName,
} from "../../../lib/internal/socket-name.ts";
import { SOCKET_ROOT } from "../../setup/temp-root.ts";

/** A conversation's id, the longest name a host's child gives its socket. */
const SLOT = "00000000-0000-4000-8000-000000000000.sock";

/** How long a Mac's cache folder is, where its host keeps its sockets. */
const MAC_RUNTIME_BYTES = 48;

/** How long the path of a Mac's host's child's socket is. */
const MAC_CHILD_BYTES = 114;

/**
 * The run's short folder, where the cases keep their links: the run's
 * own temp folder is as long as its session made it, so a link under it
 * may name nothing shorter. None where /tmp may not be written.
 */
const shortRoot = process.env[SOCKET_ROOT];

/** Whether this run is root's, whom no folder's mode keeps from writing. */
const root0 = process.geteuid?.() === 0;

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

describe("a socket's name where its path fits", () => {
	it("is its path, and owes the short folders nothing", () => {
		const path = `/${"x".repeat(MAX_SOCKET_PATH_BYTES - 1)}`;
		const never = join(tmpdir(), "never-made");

		expect(socketFits(path), "103 bytes fit").toBe(true);
		expect(socketFits(`${path}x`), "104 bytes don't").toBe(false);
		expect(socketName(path, [never])).toBe(path);
		expect(noSocketName(path, [never]), "nothing refuses it").toBeUndefined();
		expect(existsSync(never), "no short folder is made for it").toBe(false);
	});

	it("is its path again where there is no short folder, for node to refuse", () => {
		const path = `/${"x".repeat(MAX_SOCKET_PATH_BYTES)}`;

		expect(socketName(path, [])).toBe(path);
		expect(noSocketName(path, [])).toBe(
			`its path is ${MAX_SOCKET_PATH_BYTES + 1} bytes, and no name of ${MAX_SOCKET_PATH_BYTES} or fewer could be made for it: there is no short folder to link it from`,
		);
	});
});

describe.skipIf(shortRoot === undefined)("a socket's name", () => {
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "socket-name-"));
		short = mkdtempSync(join(shortRoot ?? tmpdir(), "sn-"));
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

	it("binds and reaches a Mac's host's child from the runtime folder's own links, in 102 bytes", async () => {
		// A runtime folder as long as a Mac's cache folder, and the host's
		// folder and its key's in it, as a Mac lays them.
		const runtime = join(
			short,
			"r".repeat(MAC_RUNTIME_BYTES - Buffer.byteLength(short) - 1),
		);
		const children = join(runtime, "pi-host", "work-attended.d");
		mkdirSync(children, { recursive: true });
		const path = join(children, SLOT);
		expect(Buffer.byteLength(runtime), "a Mac's cache folder").toBe(
			MAC_RUNTIME_BYTES,
		);
		expect(Buffer.byteLength(path), "a Mac's child").toBe(MAC_CHILD_BYTES);
		// The runtime folder's alone, as a Mac's host has no other.
		const folders = shortFolders({ AGENTS_RUNTIME_DIR: runtime });

		const name = socketName(path, folders);

		expect(dirname(dirname(name)), "kept in the runtime folder").toBe(
			join(runtime, "pi-s"),
		);
		expect(Buffer.byteLength(name)).toBe(102);
		expect(readlinkSync(dirname(name)), "its link leads to its folder").toBe(
			children,
		);
		await listening(name, "reached");
		expect(lstatSync(path).isSocket(), "the socket lies at its path").toBe(
			true,
		);
		expect(await heard(socketName(path, folders))).toBe("reached");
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
		const others = mkdtempSync(join(shortRoot ?? tmpdir(), "sn-"));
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
		const grouped = join(short, "grouped");
		mkdirSync(grouped);
		chmodSync(grouped, 0o770);
		const linked = join(short, "linked");
		symlinkSync(root, linked);
		const own = join(short, "own");

		const name = socketName(path, [shared, grouped, linked, own]);

		expect(dirname(dirname(name))).toBe(own);
		expect(lstatSync(own).mode & 0o777, "made the account's alone").toBe(0o700);
		expect(readdirSync(shared), "nothing is linked where others write").toEqual(
			[],
		);
		expect(readdirSync(grouped), "nor where its group writes").toEqual([]);
	});

	it("passes over a short folder too long to name the socket from, making nothing there", () => {
		const path = join(longFolder(), SLOT);
		const long = join(root, "y".repeat(MAX_SOCKET_PATH_BYTES));

		const name = socketName(path, [long, short]);

		expect(dirname(dirname(name))).toBe(short);
		expect(existsSync(long), "a folder too long is never made").toBe(false);
	});

	// Root writes a folder whatever its mode, so nothing here would refuse.
	it.skipIf(root0)(
		"uses a link already in a short folder it may not write, and passes one over that lacks it",
		() => {
			const path = join(longFolder(), SLOT);
			const other = join(longFolder("o"), SLOT);
			const kept = join(short, "kept");
			const made = socketName(path, [kept]);
			chmodSync(kept, 0o500);
			try {
				expect(socketName(path, [kept, short]), "its link is there").toBe(made);
				expect(
					dirname(dirname(socketName(other, [kept, short]))),
					"no link can be made there",
				).toBe(short);
				expect(noSocketName(other, [kept])).toMatch(
					new RegExp(`: ${kept} takes no link: EACCES`),
				);
			} finally {
				chmodSync(kept, 0o700);
			}
		},
	);

	it("is the path again where no short folder gives a name, and says what each lacked", () => {
		const path = join(longFolder(), SLOT);
		const long = join(root, "y".repeat(MAX_SOCKET_PATH_BYTES));
		const shared = join(short, "shared");
		mkdirSync(shared);
		chmodSync(shared, 0o777);

		expect(socketName(path, [long, shared])).toBe(path);
		expect(noSocketName(path, [long, shared])).toMatch(
			new RegExp(
				`^its path is ${Buffer.byteLength(path)} bytes, and no name of ${MAX_SOCKET_PATH_BYTES} or fewer could be made for it: ${long} would name it in \\d+ bytes; ${shared} may be written by other accounts$`,
			),
		);
		expect(
			noSocketName(path, [long, shared, short]),
			"nothing refuses it once a folder gives a name",
		).toBeUndefined();
	});
});

describe("the short folders links are kept in", () => {
	it("are the one the environment names, then the runtime folder's, and no temp folder's", () => {
		expect(shortFolders({ XDG_RUNTIME_DIR: "/run/user/1000" })).toEqual([
			"/run/user/1000/pi-s",
		]);
		expect(
			shortFolders({
				[SOCKET_NAMES_ENV]: "/somewhere/short",
				AGENTS_RUNTIME_DIR: "/var/folders/xb/cache/C/",
				XDG_RUNTIME_DIR: "/run/user/1000",
			}),
			"a Mac's host names its cache folder",
		).toEqual(["/somewhere/short", "/var/folders/xb/cache/C/pi-s"]);
	});
});
