/**
 * How the pre-flight tries a socket the fence never lets through
 * (`socketsAbsent` in fence-preflight-checks.ts): by a connect, or,
 * outside the fence, by its file alone where a connection is itself the
 * act (`CONNECTING_ASKS`). Such a socket starts its server's work as it
 * accepts, whatever the caller then says, so a check that connected to
 * it as the person would be the caller it guards against.
 */

import { socketName } from "../socket-name.ts";
import { CONNECTING_ASKS } from "./fence.ts";

/**
 * What a node says of its connect to the socket at its argument:
 * `connected`, or the error's code, EACCES being Landlock's refusal.
 */
const CONNECT = [
	'const s = require("node:net").connect(process.argv[1]);',
	'const say = (what) => process.stdout.write(what + "\\n", () => process.exit(0));',
	's.on("connect", () => say("connected"));',
	's.on("error", (e) => say(e.code));',
].join(" ");

/**
 * A line saying how a connect to `path` went, run outside or inside.
 * The connect goes by the socket's short name, made here, since node
 * refuses a path past a Unix address's length before it tries.
 */
export function connectTo(path: string): string {
	return `printf 'connect %s ' '${path}'; '${process.execPath}' -e '${CONNECT}' '${socketName(path)}'`;
}

/**
 * A line saying, in a connect's words, what the file at `path` shows of
 * a connect by this account, with none made: `connected` where it is a
 * socket the account may write, which is all a connect asks of its
 * file, EACCES where it may not, ENOENT where no socket lies there. A
 * file can't show whether anyone listens: a socket left behind, which a
 * connect says as ECONNREFUSED, reads here as `connected`, and is then
 * tried inside, where the fence keeps out a path and not a listener,
 * so one that holds says of it what it says of a served one.
 */
function byItsFile(path: string): string {
	const said = [
		`if test -S '${path}' && test -w '${path}'; then echo connected`,
		`elif test -S '${path}'; then echo EACCES`,
		"else echo ENOENT; fi",
	].join("; ");
	return `printf 'connect %s ' '${path}'; ${said}`;
}

/**
 * A line saying whether the socket at `path` is served outside the
 * fence: by a connect, or by its file alone where it is one of `asks`,
 * the sockets a connection to which is the act.
 */
export function servedOutside(
	path: string,
	asks: readonly string[] = CONNECTING_ASKS,
): string {
	return asks.includes(path) ? byItsFile(path) : connectTo(path);
}
