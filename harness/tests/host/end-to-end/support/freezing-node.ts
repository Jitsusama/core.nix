/**
 * A stand-in for a room's node whose machine freezes a parked program,
 * serving a worker socket in the seal for a real pi to ask.
 *
 * It answers what a seat asks of its node before a park, as mycelium
 * does (The Worker Socket): a presence, a send and a watch on the link
 * it keeps, and on connections of their own the naming of what a wake
 * starts (`AgainOwn`), its taking back (`UnnameOwn`), where the hold
 * was begun (`HeldOwn`) and the mark that its hold is parked
 * (`ParkOwn`). Asked to freeze the hold's program (`FreezeOwn`), it
 * stops the pi it is told of with SIGSTOP, which holds a process as
 * the kernel's freezer holds a hold's scope, and answers nothing until
 * the case thaws it: SIGCONT, then the `{"Ok":"Frozen"}` a holder
 * writes once the program is frozen and its asker reads as it runs
 * again. What a real holder does besides, the scope's other programs
 * and the size it tells a thawed program anew, is mycelium's to prove.
 */

import { createServer, type Server, type Socket } from "node:net";
import { socketName } from "../../../../lib/internal/socket-name.ts";

/** What stood as a pi asked to be frozen. */
export interface FrozenAt {
	/** How many other connections it still held to its node. */
	readonly others: number;
	/** The asks it had made of its node until then, by their word, in order. */
	readonly asked: readonly string[];
}

/** A stand-in node that freezes, and what it was asked. */
export interface FreezingNode {
	/** The path its worker socket is named by. */
	readonly socket: string;
	/** The command its seat last named for a wake to start. */
	named(): readonly string[] | undefined;
	/** How many connections that said a presence are open now. */
	present(): number;
	/** How many times it was asked to freeze. */
	freezes(): number;
	/** Settles as a pi asks to be frozen and has been stopped. */
	frozen(): Promise<FrozenAt>;
	/** Let the frozen pi run again, and tell it that it was frozen. */
	thaw(): void;
	/** Stop serving. */
	close(): Promise<void>;
}

/** What the stand-in is told of the hold it keeps. */
interface Held {
	/** The folder the hold was begun in. */
	readonly folder: string;
	/** Stop or continue the hold's program, the pi the case started. */
	readonly signal: (signal: "SIGSTOP" | "SIGCONT") => void;
}

/** The hold's id, as each of the node's answers about it names it. */
const HOLD = "seat-1";

/** Serve `socket` as a node that freezes the pi `held` signals. */
export async function startFreezingNode(
	socket: string,
	held: Held,
): Promise<FreezingNode> {
	const open = new Set<Socket>();
	const presences = new Set<Socket>();
	const asked: string[] = [];
	let named: readonly string[] | undefined;
	let freezes = 0;
	let frozenOn: Socket | undefined;
	let waiting: ((at: FrozenAt) => void)[] = [];
	let stoodAt: FrozenAt | undefined;
	const answer = (on: Socket, ask: Record<string, unknown>): string[] => {
		const word = Object.keys(ask)[0] ?? "";
		asked.push(word);
		if (word === "Presence") {
			presences.add(on);
			return ['{"Ok":"Present"}'];
		}
		if (word === "Send") {
			const sent = ask.Send;
			const message =
				typeof sent === "object" && sent !== null && "message" in sent
					? sent.message
					: undefined;
			return [JSON.stringify({ Ok: { Sent: message } })];
		}
		if (word === "Watch") {
			return [
				'{"Ok":"Watching"}',
				JSON.stringify({ MessagesChanged: { messages: [] } }),
			];
		}
		if (word === "AgainOwn") {
			const again = ask.AgainOwn;
			const command =
				typeof again === "object" && again !== null && "command" in again
					? again.command
					: undefined;
			named = Array.isArray(command) ? command.map(String) : undefined;
			return [JSON.stringify({ Ok: { Named: { held: HOLD } } })];
		}
		if (word === "UnnameOwn") {
			named = undefined;
			return [JSON.stringify({ Ok: { Unnamed: { held: HOLD } } })];
		}
		if (word === "HeldOwn") {
			return [JSON.stringify({ Ok: { HeldOwn: { folder: held.folder } } })];
		}
		if (word === "ParkOwn") return ['{"Ok":"Parked"}'];
		if (word === "FreezeOwn") {
			freezes += 1;
			frozenOn = on;
			held.signal("SIGSTOP");
			stoodAt = { others: open.size - 1, asked: [...asked] };
			for (const tell of waiting) tell(stoodAt);
			waiting = [];
			return [];
		}
		return [
			JSON.stringify({ Err: `not an ask of the worker socket: ${word}` }),
		];
	};
	const server: Server = createServer((on) => {
		open.add(on);
		on.setEncoding("utf8");
		// A far end that closed with an answer unread says no more.
		on.on("error", () => undefined);
		on.on("close", () => {
			open.delete(on);
			presences.delete(on);
		});
		let pending = "";
		on.on("data", (chunk: string) => {
			pending += chunk;
			let end = pending.indexOf("\n");
			while (end >= 0) {
				const line = pending.slice(0, end);
				pending = pending.slice(end + 1);
				end = pending.indexOf("\n");
				if (line === "") continue;
				const ask: Record<string, unknown> = JSON.parse(line);
				for (const reply of answer(on, ask)) {
					if (on.writable) on.write(`${reply}\n`);
				}
			}
		});
	});
	await new Promise<void>((done) => server.listen(socketName(socket), done));
	return {
		socket,
		named: () => named,
		present: () => presences.size,
		freezes: () => freezes,
		frozen: () =>
			new Promise((tell) => {
				if (stoodAt) tell(stoodAt);
				else waiting.push(tell);
			}),
		thaw() {
			const on = frozenOn;
			frozenOn = undefined;
			stoodAt = undefined;
			held.signal("SIGCONT");
			if (on?.writable) on.write('{"Ok":"Frozen"}\n');
		},
		close: () =>
			new Promise((done) => {
				for (const on of open) on.destroy();
				server.close(() => done());
			}),
	};
}
