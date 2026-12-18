/**
 * Where each realm's node on this machine is asked how its sessions
 * stand, and the realm its reader is told it is asked in, for a
 * program that asks from inside a session or from outside every one,
 * as the machine's own sweep does.
 *
 * A session's environment names its realm and a runtime folder, and
 * the nodes' own sockets are found by those (`node.ts`). A sweep the
 * machine's timer runs is given neither. On 18 December 2026 a cloud
 * machine's timed sweep had said «no node's socket stands on this
 * machine» at each of 220 runs, though its node's worker socket stood
 * in the folder the machine lays them in, and a run given a runtime
 * folder found the socket and had its reader refused for naming no
 * realm. So no session's folder there was ever read as ended, and
 * none was taken.
 *
 * So every worker socket the machine laid is asked, whether or not the
 * environment names its realm: the same sockets a word that frees is
 * held to (`extensions/work-integration/node-word-frees.ts`). And
 * where the environment names no realm the reader is told the realm
 * of the socket it is asked at, read from the socket's name. Where it
 * names one the reader reads that, as it always did.
 */

import { existsSync, readdirSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { WORKER_SOCKET_FOLDER } from "../internal/fence/fence-worker-socket.ts";
import { isRealmName } from "../internal/machine/realm.ts";

/** What a worker socket's name ends with, after its realm's. */
const WORKER_ENDING = "-worker.sock";

/**
 * The realm of the node asked at `socket`, as the socket is named: a
 * worker socket in `folder`, the one the machine lays them in, is its
 * realm's name and `-worker`, and a node's own is its realm's name
 * whole, which may itself end so.
 */
export function realmAt(
	socket: string,
	folder: string = WORKER_SOCKET_FOLDER,
): string {
	const name = basename(socket, ".sock");
	return dirname(socket) === folder ? name.replace(/-worker$/, "") : name;
}

/**
 * The worker sockets `folder` lists, in the order of their names: each
 * name that is a realm's and then `-worker.sock`. None where the folder
 * isn't there or can't be listed, as on a machine that lays none.
 */
function laidIn(folder: string): string[] {
	let names: string[];
	try {
		names = readdirSync(folder);
	} catch {
		// No such folder, or not this account's to list: it names no
		// socket to ask, and a word that frees says so for itself.
		return [];
	}
	return names
		.filter(
			(name) =>
				name.endsWith(WORKER_ENDING) &&
				isRealmName(name.slice(0, -WORKER_ENDING.length)),
		)
		.sort()
		.map((name) => join(folder, name));
}

/**
 * The socket to ask each node at, given each realm's own socket: its
 * worker socket in `folder` where one stands there, else its own where
 * that stands, and none for a realm with neither; then each worker
 * socket `folder` lists besides, so a caller whose environment names no
 * realm's socket still asks the nodes the machine laid one for.
 */
export function socketsToAsk(
	own: readonly string[],
	folder: string = WORKER_SOCKET_FOLDER,
): string[] {
	const named = own.flatMap((socket) => {
		const worker = join(folder, `${basename(socket, ".sock")}-worker.sock`);
		if (existsSync(worker)) return [worker];
		return existsSync(socket) ? [socket] : [];
	});
	const besides = laidIn(folder).filter((socket) => !named.includes(socket));
	return [...named, ...besides];
}

/**
 * The words that tell a reader asked at `socket` its realm: the
 * socket's own, as one word whose value no reader takes for an option,
 * where `env` names no realm, and none where it names one or the
 * socket's name is no realm's.
 */
export function realmSaid(
	env: NodeJS.ProcessEnv,
	socket: string,
	folder: string = WORKER_SOCKET_FOLDER,
): string[] {
	if (env.MYCELIUM_REALM?.trim()) return [];
	const realm = realmAt(socket, folder);
	return isRealmName(realm) ? [`--realm=${realm}`] : [];
}
