// A program that asks its node to freeze it, run by node for tests/lib/mesh/own-freeze.process.test.ts.
//
// It asks the worker socket named first, reading a beat as late as the
// milliseconds given second as having stood stopped, and first sets a
// timer due a quarter second on. It says `asking` as it asks, `timer`
// and how late the timer fired, and `answer` and how the ask ended,
// each a line of its own, then ends.

import { askFreeze } from "../../../../lib/mesh/own-freeze.ts";

const [socket = "", stoppedFor = ""] = process.argv.slice(2);

/** How long after the ask the timer is due. */
const DUE_MS = 250;

const set = performance.now();
setTimeout(() => {
	const late = Math.round(performance.now() - set - DUE_MS);
	process.stdout.write(`timer ${late}\n`);
}, DUE_MS);

process.stdout.write("asking\n");
const answer = await askFreeze(
	{ MYCELIUM_WORKER_SOCKET: socket },
	{ stoppedForMs: Number(stoppedFor) },
);
process.stdout.write(`answer ${JSON.stringify(answer)}\n`);
