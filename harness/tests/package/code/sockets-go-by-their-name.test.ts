/**
 * Every Unix socket the package binds or connects to goes by its short
 * name.
 *
 * A socket's path may be as long as its folder makes it, and node
 * refuses one past a Unix address's length: on a Mac a host's child lay
 * at 114 bytes, so no host there ever set its children up, and under a
 * quest session's temp folder the tests' own sockets lay further out
 * still. `socketName` (lib/internal/socket-name.ts) gives each a name
 * that fits, and it only helps where it is asked: one call left on a
 * bare path is a socket that works on the machine it was written on and
 * nowhere a folder is longer. So each call of node's `listen`,
 * `connect` and `createConnection` in the package's own code is read
 * here, and one whose first word isn't `socketName(` fails, unless it
 * takes no path: a descriptor, a port, or nothing. A call the formatter
 * broke after its paren is read by the line that follows.
 *
 * Only a file that imports `node:net` is read, and only code: a program
 * written in a string, as the fence's pre-flight sends two to run
 * elsewhere, is named below with what its path is. So is a program node
 * runs as it stands, which can import no TypeScript and is handed the
 * short name by the code that runs it.
 *
 * It runs under `pnpm check`, a full `pnpm test` and the merge gate,
 * which run tests/package whole. The name's own file is imported so
 * that a change to it reaches this file among its own tests too.
 */

import { readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";
import "../../../lib/internal/socket-name.ts";
import { packageFiles } from "./package-files.ts";

const ROOT = join(import.meta.dirname, "..", "..", "..");

/** The package's own code: what runs, not what tests it. */
const CODE = /^(?:lib|host|extensions|scripts|packs)\/.*\.(?:ts|mjs)$/;

/** A file that reaches node's sockets. */
const NET = /from "node:net"|require\("node:net"\)/;

/** A call that binds or connects, up to its first argument. */
const CALL = /(?:\bcreateConnection|\bconnect|\.listen)\(\s*/g;

/**
 * A first argument that names no path: none, a descriptor handed over,
 * or a port. Any other options may name one, as `{ path }` does.
 */
const NO_PATH = /^(?:\)|\{\s*fd\b|\d)/;

/** The files whose programs in strings connect, and what each connects to. */
const IN_STRINGS: ReadonlyMap<string, string> = new Map([
	[
		"lib/internal/fence/fence-preflight-desktop.ts",
		"X's display, /tmp/.X11-unix/X0 and its abstract twin, 17 bytes",
	],
	[
		"lib/internal/fence/fence-preflight-sockets.ts",
		"the path it is given, by the file's name from inside its folder",
	],
]);

/** The programs handed a short name by their runner, and who hands it. */
const NAMED_BY_ITS_RUNNER: ReadonlyMap<string, string> = new Map([
	[
		"lib/mesh/nodes-program-asks.mjs",
		"lib/mesh/nodes-program.ts, which runs it with socketName's answer",
	],
]);

/** How long a read of every file may take on a busy machine. */
const WALK = { timeout: 60_000 };

/**
 * The lines of `text`, counted from 1, that bind or connect by a bare
 * path: a comment's and a string's are passed by.
 */
function bare(text: string): number[] {
	const lines = text.split("\n").map((line) => line.trimStart());
	return lines
		.map((line, at) => ({ line, next: lines[at + 1] ?? "", at: at + 1 }))
		.filter(({ line }) => !/^(?:\/\/|\*|\/\*|["'`])/.test(line))
		.filter(({ line, next }) =>
			[...line.matchAll(CALL)].some((call) => {
				// A call broken after its paren has its first argument below.
				const first = line.slice(call.index + call[0].length) || next;
				return !(first.startsWith("socketName(") || NO_PATH.test(first));
			}),
		)
		.map(({ at }) => at);
}

/** The lines of `text` that are a string holding a call that connects. */
function inStrings(text: string): number[] {
	return text
		.split("\n")
		.map((line, at) => ({ line: line.trimStart(), at: at + 1 }))
		.filter(({ line }) => /^["'`]/.test(line) && /\.connect\(/.test(line))
		.map(({ at }) => at);
}

describe("the package's binds and connects", () => {
	it("tell a bare path from a short name, a port and a word about one", () => {
		// A matcher that finds nothing passes everything. This is the check
		// that it finds what it is meant to and lets the rest by.
		expect(bare("const s = createConnection(path);\n")).toEqual([1]);
		expect(bare("\tserver.listen(serve.socket, begin);\n")).toEqual([1]);
		expect(bare("const asking = connect(socket);\n")).toEqual([1]);
		expect(bare("const s = net.connect({ path });\n")).toEqual([1]);
		expect(bare("server.listen({ path: socket }, done);\n")).toEqual([1]);
		expect(
			bare("server.listen(\n\tserve.socket,\n\tbegin,\n);\n"),
			"broken after its paren",
		).toEqual([1]);
		expect(
			bare(
				[
					"const s = createConnection(socketName(path));",
					"server.listen(socketName(socket), () => done());",
					"server.listen({ fd: FIRST_HANDED }, () => done());",
					"server.listen(",
					"\tsocketName(join(folder, name)),",
					"\t() => done(),",
					");",
					'server.listen(0, "127.0.0.1", done);',
					"connection.listen();",
					"disconnect(reason);",
					"// A stale one: createConnection(path) is refused.",
					" * as `server.listen(path)` would.",
					"'const s = require(\"node:net\").connect(process.argv[1]);',",
				].join("\n"),
			),
			"none of these is a bare path",
		).toEqual([]);
		expect(
			inStrings("'const s = require(\"node:net\").connect(process.argv[1]);',"),
		).toEqual([1]);
	});

	it("go by the socket's short name, whatever folder it lies in", WALK, () => {
		const files = packageFiles(ROOT)
			.filter((file) => CODE.test(file))
			.map((file) => ({ file, text: readFileSync(join(ROOT, file), "utf8") }))
			.filter(({ text }) => NET.test(text));
		expect(files.length, "the files that reach node's sockets").toBeGreaterThan(
			10,
		);

		const found = files
			.filter(({ file }) => !NAMED_BY_ITS_RUNNER.has(file))
			.flatMap(({ file, text }) => bare(text).map((line) => `${file}:${line}`));
		expect(
			found,
			"each binds or connects by a bare path: wrap it in socketName (lib/internal/socket-name.ts)",
		).toEqual([]);

		const named = files
			.filter(({ text }) => bare(text).length > 0)
			.map(({ file }) => file)
			.filter((file) => NAMED_BY_ITS_RUNNER.has(file));
		expect(
			named.sort(),
			"a program named as handed a short name still connects by what it is handed",
		).toEqual([...NAMED_BY_ITS_RUNNER.keys()].sort());

		const strings = files
			.filter(({ text }) => inStrings(text).length > 0)
			.map(({ file }) => file);
		expect(
			strings.sort(),
			"a program in a string that connects is named here, with what it connects to",
		).toEqual([...IN_STRINGS.keys()].sort());
	});
});
