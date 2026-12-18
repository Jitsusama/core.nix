/**
 * One ask of a node's socket, made by a process of its own.
 *
 * `nodes-program.ts` reads which `mycelium` a machine's node runs from
 * where a command's words are put together, which can wait for nothing,
 * so it runs this to its end: the socket's name and one request as its
 * two words, the node's one line on its output. It ends 0 where a line
 * came, and 1 with the cause on its error output where none did. Its
 * runner gives it the socket's short name (`socketName`), since this
 * file is run by node as it stands and can import no TypeScript.
 *
 *   node nodes-program-asks.mjs NAME REQUEST
 */

import { connect } from "node:net";

const [name, request] = process.argv.slice(2);

if (name === undefined || request === undefined) {
	process.stderr.write("usage: nodes-program-asks.mjs NAME REQUEST\n");
	process.exit(64);
}

/**
 * Asks the node at the socket named `name` and ends on its one line.
 *
 * @param {string} name
 * @param {string} request
 */
function asks(name, request) {
	let heard = "";
	const asking = connect(name);
	asking.setEncoding("utf8");
	asking.on("connect", () => asking.write(`${request}\n`));
	asking.on("data", (said) => {
		heard += said;
		const end = heard.indexOf("\n");
		if (end < 0) return;
		process.stdout.write(`${heard.slice(0, end)}\n`, () => process.exit(0));
	});
	asking.on("error", (error) => {
		const code = "code" in error ? error.code : error.message;
		process.stderr.write(`no node took the ask there: ${code}\n`);
		process.exitCode = 1;
	});
	asking.on("close", () => {
		if (process.exitCode === undefined) {
			process.stderr.write("the node hung up before it answered\n");
			process.exitCode = 1;
		}
	});
}

asks(name, request);
