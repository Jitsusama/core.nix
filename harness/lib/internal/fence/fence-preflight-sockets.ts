/**
 * How the pre-flight tries a socket the fence never lets through
 * (`socketsAbsent` in fence-preflight-checks.ts): by a connect, or,
 * outside the fence, by its file alone where a connection is itself the
 * act (`CONNECTING_ASKS`). Such a socket starts its server's work as it
 * accepts, whatever the caller then says, so a check that connected to
 * it as the person would be the caller it guards against.
 */

import { CONNECTING_ASKS } from "./fence.ts";

/**
 * What a node says of its connect to the socket at its argument:
 * `connected`, or the error's code, EACCES being Landlock's refusal.
 * It goes into the socket's folder and connects by the file's name from
 * there, which fits a Unix address however long the folder's path is,
 * and is the socket's own file wherever the line runs: a short name
 * made outside the fence would be a link the fence hides, and a hidden
 * link would read as a socket kept out. A folder that can't be gone
 * into says its own code, as a connect by the whole path would.
 */
const CONNECT = [
	'const { basename, dirname } = require("node:path");',
	'const say = (what) => process.stdout.write(what + "\\n", () => process.exit(0));',
	"try {",
	"process.chdir(dirname(process.argv[1]));",
	'const s = require("node:net").connect("./" + basename(process.argv[1]));',
	's.on("connect", () => say("connected"));',
	's.on("error", (e) => say(e.code));',
	"} catch (e) { say(e.code); }",
].join(" ");

/** A line saying how a connect to `path` went, run outside or inside. */
export function connectTo(path: string): string {
	return `printf 'connect %s ' '${path}'; '${process.execPath}' -e '${CONNECT}' '${path}'`;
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
