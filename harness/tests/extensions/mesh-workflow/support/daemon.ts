/**
 * A mycelium node's daemon socket for a test session to ask: it says
 * which sessions it holds, and serves the messages a test says it
 * took, on the socket the realm `work` is found by under a runtime
 * folder of its own. It ends with the test that started it. With it,
 * the name a test's machine goes by, as its node records it.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { onTestFinished } from "vitest";
import type { Message } from "../../../../lib/mesh/message.ts";
import { nodeGroupOf } from "../../../../lib/mesh/node-group.ts";
import type { Said } from "../../../../lib/mesh/receptor.ts";
import { SOCKET_ROOT } from "../../../setup/temp-root.ts";
import { fixture } from "./mesh.ts";

/** What a stand-in daemon answers from, read afresh at each ask. */
interface Holding {
	/** The sessions it lists, each as the node writes one. */
	readonly sessions?: readonly object[];
	/** The messages it serves, by id; with none, it answers no `get`. */
	readonly served?: ReadonlyMap<string, Said>;
	/** Where it notes each line asked of it, for a test that counts them. */
	readonly asks?: unknown[];
}

/** What a node holds of `message`, as it serves one it took. */
export function servedAs(message: Message): Said {
	return {
		from: message.from,
		text: message.text,
		at: message.at,
		intent: message.intent,
		groups: message.to.map(nodeGroupOf),
	};
}

/**
 * `env`, on a machine its node named `machine`: the test's own record
 * of it, so no case reads the name of the machine it happens to run on.
 */
export function onMachine(
	env: NodeJS.ProcessEnv,
	machine: string,
): NodeJS.ProcessEnv {
	const state = join(fixture.root, "state");
	mkdirSync(join(state, "mycelium"), { recursive: true });
	writeFileSync(join(state, "mycelium", "machine"), `${machine}\n`, "utf8");
	return { ...env, XDG_STATE_HOME: state };
}

/**
 * A node answering `Sessions` with `holding.sessions`, and `get` with
 * what `holding.served` holds of the ids asked, and the environment a
 * session reaches it by. It answers nothing else, as a test reads
 * nothing else of it, and no `get` while it is given nothing to serve.
 */
export async function daemon(holding: Holding): Promise<NodeJS.ProcessEnv> {
	// The run's short folder for sockets, where it names one: a socket's
	// path past 108 bytes, as under a quest's scratch, can't be listened on.
	const runtime = mkdtempSync(
		join(process.env[SOCKET_ROOT] ?? tmpdir(), "daemon-"),
	);
	mkdirSync(join(runtime, "mycelium"), { recursive: true });
	const clients: Socket[] = [];
	const server = createServer((client) => {
		clients.push(client);
		client.setEncoding("utf8");
		// A session that gave up on its ask hangs up before the answer is
		// written; the node has nothing to do about that but stop writing.
		client.on("error", () => client.destroy());
		let heard = "";
		client.on("data", (chunk: string) => {
			heard += chunk;
			for (let end = heard.indexOf("\n"); end >= 0; end = heard.indexOf("\n")) {
				const reply = answered(JSON.parse(heard.slice(0, end)), holding);
				heard = heard.slice(end + 1);
				if (reply === undefined) client.end();
				else client.write(`${JSON.stringify(reply)}\n`);
			}
		});
	});
	onTestFinished(async () => {
		for (const client of clients) client.destroy();
		await new Promise((done) => server.close(done));
		rmSync(runtime, { recursive: true, force: true });
	});
	await new Promise<void>((listening) =>
		server.listen(join(runtime, "mycelium", "work.sock"), listening),
	);
	return { MYCELIUM_REALM: "work", XDG_RUNTIME_DIR: runtime };
}

/** The node's answer to one line asked of it, or nothing where it has none. */
function answered(ask: unknown, holding: Holding): object | undefined {
	holding.asks?.push(ask);
	if (ask === "Sessions") {
		return { Ok: { Sessions: holding.sessions ?? [] } };
	}
	if (typeof ask !== "object" || ask === null) return undefined;
	const { id, ask: what, keys } = ask as Record<string, unknown>;
	if (what === "hello") return { id, version: 1 };
	const { served } = holding;
	if (what !== "get" || !Array.isArray(keys) || !served) return undefined;
	const records = keys.flatMap((key: unknown) => {
		const held = served.get(String(key).replace(/^message:/, ""));
		return held ? [{ key, kind: "message", ...held }] : [];
	});
	return { id, records };
}
