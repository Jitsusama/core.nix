/**
 * How a host claims the path it listens on: a folder only this user
 * enters, a bind that takes over only a socket nothing answers, and the
 * socket made private. The folder is checked before the bind, so a
 * connection made between the bind and the socket being made private
 * is this user's, which is why server.ts holds one rather than ending
 * it. The bind and the probe go by the socket's name
 * (lib/internal/socket-name.ts), which fits a Unix address where the
 * path may not; the folder, the unlink and the mode keep the path.
 */
import { chmod, lstat, mkdir, unlink } from "node:fs/promises";
import { createConnection, type Server } from "node:net";
import { dirname, isAbsolute } from "node:path";
import { socketName } from "../../lib/internal/socket-name.ts";

const SOCKET_MODE = 0o600;
const DIRECTORY_MODE = 0o700;

async function privateDirectory(path: string) {
	await mkdir(path, { mode: DIRECTORY_MODE, recursive: true });
	const info = await lstat(path);
	if (
		!info.isDirectory() ||
		info.isSymbolicLink() ||
		info.uid !== process.getuid?.() ||
		(info.mode & 0o777) !== DIRECTORY_MODE
	)
		throw new Error(
			"Host socket directory must be owned by this user with mode 0700",
		);
}

function errorCode(error: unknown): unknown {
	return error instanceof Error && "code" in error ? error.code : undefined;
}

function bind(server: Server, path: string) {
	return new Promise<void>((resolve, reject) => {
		server.once("error", reject);
		server.listen(socketName(path), () => {
			server.off("error", reject);
			resolve();
		});
	});
}

/**
 * Whether the path is this user's socket with nothing answering it: what a
 * host killed with SIGKILL, or lost with the machine, leaves behind. A live
 * socket, another user's, or anything that is not a socket is never stale.
 */
async function abandoned(path: string): Promise<boolean> {
	const info = await lstat(path);
	if (!info.isSocket() || info.uid !== process.getuid?.()) return false;
	return new Promise((resolve) => {
		const probe = createConnection(socketName(path));
		probe.once("connect", () => {
			probe.destroy();
			resolve(false);
		});
		probe.once("error", (error) => {
			resolve(errorCode(error) === "ECONNREFUSED");
		});
	});
}

/**
 * Have `server` listen at `path`, in a folder only this user enters, as
 * a socket only this user opens, taking over only a socket nothing
 * answers. The caller must hold the key's roster lock first, so no
 * other host can bind between the probe and the unlink. The server
 * takes connections from the bind on, before this settles.
 */
export async function claimSocket(server: Server, path: string): Promise<void> {
	if (!isAbsolute(path)) throw new Error("Host socket path must be absolute");
	await privateDirectory(dirname(path));
	try {
		await bind(server, path);
	} catch (error) {
		if (errorCode(error) !== "EADDRINUSE" || !(await abandoned(path)))
			throw error;
		await unlink(path);
		await bind(server, path);
	}
	await chmod(path, SOCKET_MODE);
}
