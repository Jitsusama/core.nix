/**
 * How a program a test starts reaches a Unix socket whose path may pass
 * what an address holds, when it can't ask the harness for the socket's
 * short name: a node run with `-e` inside a fence that reads none of
 * the harness, or a curl.
 *
 * It goes into the socket's folder and connects by the file's name from
 * there, which is a few bytes however long the folder is. That is the
 * socket's own file in its own folder, so a fence judges the connect as
 * it judges one by the whole path, which a link kept in another folder
 * would not show where a fence hides that folder. A folder the fence
 * hides can't be gone into, and the program then ends as one that
 * couldn't connect.
 *
 * A program of one purpose may change its folder; the harness's own
 * code never does, since a process has one folder for all its work.
 */

import { basename, dirname } from "node:path";

/** What a script opened by `CONNECT_FROM_ITS_FOLDER` ends with when it can't go into the folder. */
const NO_FOLDER_STATUS = 2;

/**
 * The opening of a script for `node -e`: it leaves `s`, a connection to
 * the socket whose path is the script's first word, made by its name
 * from inside its folder. A folder that can't be gone into ends the
 * program with status 2, which is no connect's.
 */
export const CONNECT_FROM_ITS_FOLDER = [
	"const { basename, dirname } = require('node:path');",
	`try { process.chdir(dirname(process.argv[1])); } catch { process.exit(${NO_FOLDER_STATUS}); }`,
	"const s = require('node:net').connect('./' + basename(process.argv[1]));",
].join(" ");

/**
 * The words that run `program` from inside the folder of the socket at
 * `path`, through a shell: `program` is given the socket by its name
 * from there, wherever `{}` stands among `args`. A folder that can't be
 * gone into ends it with `status`.
 */
export function fromItsFolder(
	path: string,
	program: string,
	args: readonly string[],
	status: number,
): string[] {
	const words = args.map((arg) => (arg === "{}" ? `./${basename(path)}` : arg));
	return [
		"sh",
		"-c",
		`cd "$1" || exit ${status}; shift; exec "$@"`,
		"sh",
		dirname(path),
		program,
		...words,
	];
}
