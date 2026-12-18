// A stand-in for a machine's node, as far as the read of its program asks one, run by node for tests/lib/mesh/nodes-program.process.test.ts.
//
// It serves the socket named first and answers every line with how a
// take stood, naming the build given second as the one it runs; with
// no build it refuses, as a node from before the word does. Each
// request it took is appended to the file named third. It says `ready`
// once it serves, and ends when it is killed.

import { appendFileSync } from "node:fs";
import { createServer } from "node:net";

const [name = "", build = "", asked = ""] = process.argv.slice(2);

const answer = build
	? { Ok: { Stood: { machine: "kestrel", path: build, since: "then" } } }
	: { Err: "not an ask of the worker socket: unknown variant `Stood`" };

createServer((asking) => {
	asking.setEncoding("utf8");
	asking.on("data", (line: string) => {
		appendFileSync(asked, line);
		asking.end(`${JSON.stringify(answer)}\n`);
	});
}).listen(name, () => process.stdout.write("ready\n"));
