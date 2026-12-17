/**
 * A tone in a session's footer, said only as a try read back from
 * its own node: what a cell's answer says of the footer, which node
 * stands behind a socket, and the try itself.
 */

import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { SaidFooter } from "../../../lib/internal/session/footer.ts";
import { socketName } from "../../../lib/internal/socket-name.ts";
import {
	type CellFooter,
	cellFooterAt,
	cellFooterFrom,
	isToned,
	socketMade,
	TONE_READ_EVERY_MS,
	TONE_READ_PATIENCE_MS,
	TONE_READS,
	TONE_WAITS,
	toneTrier,
	untoned,
} from "../../../lib/mesh/footer-tone.ts";

const quiet: SaidFooter = {
	drawn: true,
	left: [{ text: "~/work", rank: 0 }],
	right: [{ text: "45.2k", rank: 10 }],
};
const warns: SaidFooter = {
	drawn: true,
	left: [{ text: "~/work", rank: 0 }],
	right: [{ text: "182k", rank: 10, tone: "warning" }],
};
const alerts: SaidFooter = {
	...warns,
	right: [{ text: "197k", rank: 10, tone: "alert" }],
};

describe("a footer's tones", () => {
	it("are there where any part says one", () => {
		expect(isToned(warns), "a part warns").toBe(true);
		expect(isToned(quiet), "no part says a tone").toBe(false);
	});

	it("are taken out with each part's words and rank left as they were", () => {
		expect(untoned(warns)).toEqual({
			drawn: true,
			left: [{ text: "~/work", rank: 0 }],
			right: [{ text: "182k", rank: 10 }],
		});
		expect(
			untoned({ ...warns, drawn: false }).drawn,
			"whether pi draws the line stays as said",
		).toBe(false);
	});

	it("are taken out with what its person set by hand still said so", () => {
		// A footer said plain while a try waits is held by its words as any
		// other, so a part set by hand still has to say it was.
		const set = { text: "opus", rank: 110, byHand: true as const };

		expect(untoned({ ...warns, left: [set] }).left).toEqual([set]);
	});
});

describe("what a node's answer says a cell holds of its footer", () => {
	const answer = (...records: object[]) => JSON.stringify({ id: 2, records });
	const cell = (address: string, footer?: object, id = "own") => ({
		key: `cell:${address}`,
		kind: "cell",
		id,
		...(footer ? { footer } : {}),
	});

	it("is a toned footer where a part says a tone", () => {
		expect(
			cellFooterFrom(answer(cell("AAAAAA", warns)), ["AAAAAA"], "own"),
		).toBe("toned");
	});

	it("is a plain footer where no part says one", () => {
		expect(
			cellFooterFrom(answer(cell("AAAAAA", quiet)), ["AAAAAA"], "own"),
		).toBe("plain");
	});

	it("takes a tone it doesn't know for none", () => {
		const odd = { ...quiet, right: [{ text: "x", rank: 1, tone: "loud" }] };

		expect(cellFooterFrom(answer(cell("AAAAAA", odd)), ["AAAAAA"], "own")).toBe(
			"plain",
		);
	});

	it("is no footer where the cell has none, or no cell is there", () => {
		expect(cellFooterFrom(answer(cell("AAAAAA")), ["AAAAAA"], "own")).toBe(
			"none",
		);
		expect(cellFooterFrom(answer(), ["AAAAAA"], "own")).toBe("none");
		expect(
			cellFooterFrom(answer(cell("BBBBBB", warns)), ["AAAAAA"], "own"),
		).toBe("none");
	});

	// A name a session lists can be one another session's cell is kept
	// by, and a node answers in the order asked.
	it("reads the session's own cell among its keys, by its id", () => {
		const keys = ["AAAAAA", "BBBBBB"];
		const other = cell("AAAAAA", warns, "another");

		expect(
			cellFooterFrom(answer(other, cell("BBBBBB", quiet)), keys, "own"),
		).toBe("plain");
		expect(cellFooterFrom(answer(other), keys, "own")).toBe("none");
		expect(
			cellFooterFrom(
				answer({ key: "cell:AAAAAA", footer: warns }),
				keys,
				"own",
			),
			"a record that says no id is no session's own",
		).toBe("none");
		expect(cellFooterFrom(answer(cell("BBBBBB", warns)), keys, "own")).toBe(
			"toned",
		);
	});

	it("is nothing where the line is no answer that lists records", () => {
		expect(cellFooterFrom("not json", ["AAAAAA"], "own")).toBeUndefined();
		expect(
			cellFooterFrom(
				JSON.stringify({ id: 2, error: "no such ask" }),
				["AAAAAA"],
				"own",
			),
		).toBeUndefined();
	});
});

describe("a node asked for a session's cell", () => {
	let root: string;
	let servers: Server[];
	beforeEach(() => {
		root = mkdtempSync(join(tmpdir(), "footer-tone-"));
		servers = [];
	});
	afterEach(async () => {
		await Promise.all(
			servers.map((server) => new Promise((done) => server.close(done))),
		);
		rmSync(root, { recursive: true, force: true });
	});

	/** A node at a socket in the test's folder, answering each ask it reads. */
	async function serving(answer: (ask: Record<string, unknown>) => object) {
		const socket = join(root, "work.sock");
		const server = createServer((client) => {
			client.setEncoding("utf8");
			client.on("data", (line: string) => {
				const ask: Record<string, unknown> = JSON.parse(line.trim());
				client.write(`${JSON.stringify({ id: ask.id, ...answer(ask) })}\n`);
			});
		});
		servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		return socket;
	}

	it("gets the cell of each address after its hello, and reads the footer", async () => {
		const asked: Record<string, unknown>[] = [];
		const socket = await serving((ask) => {
			asked.push(ask);
			return ask.ask === "hello"
				? { version: 1 }
				: {
						records: [
							{ key: "cell:BBBBBB", kind: "cell", id: "own", footer: alerts },
						],
					};
		});

		expect(await cellFooterAt(socket, ["AAAAAA", "BBBBBB"], "own")).toBe(
			"toned",
		);
		expect(asked).toEqual([
			{ id: 1, ask: "hello" },
			{ id: 2, ask: "get", keys: ["cell:AAAAAA", "cell:BBBBBB"] },
		]);
	});

	// What a failed try costs counts how long its read is waited on: a
	// node that drops the footer is told the plain one a read's wait
	// after the read was due.
	it("gives up a node that takes the ask and says nothing, within half a second", async () => {
		const socket = join(root, "work.sock");
		const server = createServer((client) => {
			client.on("error", () => client.destroy());
			client.resume();
		});
		servers.push(server);
		await new Promise<void>((listening) =>
			server.listen(socketName(socket), listening),
		);
		const asked = Date.now();

		const cell = await cellFooterAt(socket, ["AAAAAA"], "own");

		expect(cell).toBeUndefined();
		expect(TONE_READ_PATIENCE_MS).toBe(500);
		expect(Date.now() - asked).toBeLessThan(TONE_READ_PATIENCE_MS + 300);
	});

	it("is nothing where no node is there, or no address is given", async () => {
		expect(await cellFooterAt(join(root, "none.sock"), ["AAAAAA"], "own")).toBe(
			undefined,
		);
		expect(await cellFooterAt(undefined, ["AAAAAA"], "own")).toBeUndefined();
		expect(
			await cellFooterAt(join(root, "none.sock"), [], "own"),
		).toBeUndefined();
	});

	it("tells one making of a socket from the next at the same path", async () => {
		const socket = join(root, "made.sock");
		writeFileSync(socket, "");
		const first = socketMade(socket);
		// any time: longer than the kernel's clock tick, which stamps a
		// file, so one made anew under the same number is stamped later.
		await new Promise((done) => setTimeout(done, 40));
		expect(socketMade(socket), "the same making, read again").toBe(first);
		rmSync(socket);
		writeFileSync(socket, "");

		expect(first).toBeDefined();
		expect(socketMade(socket)).not.toBe(first);
		expect(socketMade(join(root, "none.sock"))).toBeUndefined();
		expect(socketMade(undefined)).toBeUndefined();
	});

	// A runtime folder hands a freed number out again, so the number
	// alone would take the next node for the last.
	it("tells a making by when it was stamped, not by its number alone", async () => {
		const socket = join(root, "made.sock");
		writeFileSync(socket, "");
		const first = socketMade(socket);
		// any time: longer than the kernel's clock tick, as above.
		await new Promise((done) => setTimeout(done, 40));
		chmodSync(socket, 0o600);

		expect(socketMade(socket)).not.toBe(first);
	});
});

describe("a tone said as a try", () => {
	/** What was said to the presence, in order. */
	let said: SaidFooter[];
	/** What each read of the cell answers, in order; the last stands. */
	let cells: (CellFooter | undefined | Error)[];
	let reads: number;
	/** What waits to run, each with how long it was told to wait. */
	let waits: { afterMs: number; run: () => void }[];
	let node: string | undefined;
	beforeEach(() => {
		said = [];
		cells = [];
		reads = 0;
		waits = [];
		node = "1:1";
	});

	const trier = (passes?: Set<string>) =>
		toneTrier({
			passes,
			say: (footer) => said.push(footer),
			read: () => {
				const cell = cells.length > 1 ? cells.shift() : cells[0];
				reads += 1;
				return cell instanceof Error
					? Promise.reject(cell)
					: Promise.resolve(cell);
			},
			node: () => node,
			later: (afterMs, run) => {
				const wait = { afterMs, run };
				waits.push(wait);
				return () => {
					waits = waits.filter((one) => one !== wait);
				};
			},
		});

	/** Let every read answered so far be heard. */
	const heard = () => new Promise<void>((done) => setImmediate(done));

	/** Run what waits, one after another, hearing each read, until nothing does. */
	const passed = async (): Promise<number> => {
		let waited = 0;
		await heard();
		for (let next = waits.shift(); next; next = waits.shift()) {
			waited += next.afterMs;
			next.run();
			await heard();
		}
		return waited;
	};

	// A host is one process for every session it holds, and a try has
	// pi draw its line again until it is over.
	it("says tones at once, untried, at a node another trier of its process passed, and at no other", async () => {
		const passes = new Set<string>();
		cells = ["plain", "toned"];
		trier(passes).offer(warns);
		await passed();
		said = [];
		reads = 0;
		const next = trier(passes);

		next.offer(alerts);
		await passed();
		const there = { said: [...said], reads };
		node = "2:2";
		next.offer(warns);

		expect(there).toEqual({ said: [alerts], reads: 0 });
		expect(said.at(-1), "another node is tried for itself").toEqual(
			untoned(warns),
		);
	});

	// A try may fail for a node's slowness alone, so no failure is kept.
	it("tries again at a node another trier of its process failed at", async () => {
		const passes = new Set<string>();
		cells = ["plain", "none"];
		trier(passes).offer(warns);
		await passed();
		said = [];

		trier(passes).offer(alerts);

		expect(said).toEqual([untoned(alerts)]);
	});

	it("says the footer with no tone before any try has passed", async () => {
		cells = ["none"];
		const tones = trier();

		tones.offer(warns);

		expect(said).toEqual([untoned(warns)]);
	});

	it("reads nothing for a footer that says no tone", async () => {
		const tones = trier();

		tones.offer(quiet);
		await passed();

		expect(said).toEqual([quiet]);
		expect(reads).toBe(0);
	});

	it("tries once its cell holds the plain footer, and says tones once the cell holds one", async () => {
		cells = ["none", "plain", "plain", "toned"];
		const tones = trier();

		tones.offer(warns);
		await passed();
		tones.offer(alerts);

		expect(said).toEqual([untoned(warns), warns, warns, alerts]);
		expect(reads).toBe(4);
	});

	// The failed try's cost on this side: the plain footer is said in
	// the pass that read the cell to hold none, half a second after the
	// toned one and however long that read was waited on.
	it("says the footer plain in the pass that reads the cell to hold none, and no tone after", async () => {
		cells = ["plain", "none"];
		const tones = trier();

		tones.offer(warns);
		const waited = await passed();
		const before = reads;
		tones.offer(alerts);
		await passed();

		expect(said).toEqual([
			untoned(warns),
			warns,
			untoned(warns),
			untoned(alerts),
		]);
		expect(waited).toBe(TONE_READ_EVERY_MS);
		expect(reads, "a failed try is not made again").toBe(before);
	});

	it("fails a try whose cell still holds the plain footer at the last of its reads", async () => {
		cells = ["plain"];
		const tones = trier();

		tones.offer(warns);
		const waited = await passed();

		expect(said).toEqual([untoned(warns), warns, untoned(warns)]);
		expect(reads).toBe(1 + TONE_READS);
		expect(waited).toBe(TONE_READS * TONE_READ_EVERY_MS);
	});

	it("makes no try while its cell never holds the plain footer, and waits again at the next footer", async () => {
		cells = ["none"];
		const tones = trier();

		tones.offer(warns);
		await passed();
		expect(said).toEqual([untoned(warns)]);
		expect(reads).toBe(TONE_READS);

		cells = ["plain", "toned"];
		tones.offer(alerts);
		await passed();

		expect(said).toEqual([untoned(warns), untoned(alerts), alerts, alerts]);
	});

	// A node that keeps no footer at all never shows the plain one, and
	// a session whose bar warns for hours would read its cell twice a
	// second for as long.
	it("stops waiting on a node that never holds the plain footer, until another stands there", async () => {
		cells = ["none"];
		const tones = trier();

		for (let offer = 0; offer < TONE_WAITS + 3; offer += 1) {
			tones.offer(warns);
			await passed();
		}
		expect(reads).toBe(TONE_WAITS * TONE_READS);

		node = "2:2";
		cells = ["plain", "toned"];
		tones.offer(warns);
		await passed();

		expect(said.at(-1)).toEqual(warns);
	});

	it("takes a read nobody answers, or one that fails, as no verdict yet", async () => {
		cells = ["plain", undefined, new Error("gone"), "toned"];
		const tones = trier();

		tones.offer(warns);
		await passed();

		expect(said.at(-1)).toEqual(warns);
		expect(reads).toBe(4);
	});

	it("holds a footer offered during a try, and says it as the try ends", async () => {
		cells = ["plain", "plain", "none"];
		const tones = trier();

		tones.offer(warns);
		await heard();
		tones.offer(alerts);
		await passed();

		expect(said).toEqual([untoned(warns), warns, untoned(alerts)]);
	});

	it("says no tone and reads nothing where no socket is there", async () => {
		node = undefined;
		const tones = trier();

		tones.offer(warns);
		await passed();

		expect(said).toEqual([untoned(warns)]);
		expect(reads).toBe(0);
	});

	it("takes its tones back at once where another node stands behind the socket, and tries that one", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		await passed();

		node = "2:2";
		tones.look();
		expect(said.at(-1)).toEqual(untoned(warns));

		cells = ["plain", "none"];
		tones.offer(alerts);
		await passed();

		expect(said.slice(-3)).toEqual([untoned(alerts), alerts, untoned(alerts)]);
	});

	// A read asked of the last node and answered after the next one
	// stands there says nothing of the next.
	it("takes no verdict from a read asked before another node stood there", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		await heard();
		waits.shift()?.run();

		node = "2:2";
		tones.look();
		await passed();

		expect(said).toEqual([untoned(warns), warns, untoned(warns)]);
	});

	// A read answered by, or after, a node that has gone says nothing
	// of the one that stands there now, look or no look.
	it("takes no verdict from a read answered once another node stands there, before any look", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		await heard();
		waits.shift()?.run();

		node = "2:2";
		await passed();

		expect(said).toEqual([untoned(warns), warns, untoned(warns)]);

		cells = ["plain", "none"];
		tones.offer(alerts);
		await passed();

		expect(said.slice(-3), "the node that stands is tried").toEqual([
			untoned(alerts),
			alerts,
			untoned(alerts),
		]);
	});

	it("makes no try on a node that came to stand there while its plain footer was waited on", async () => {
		cells = ["plain"];
		const tones = trier();
		tones.offer(warns);

		node = "2:2";
		await passed();

		expect(said).toEqual([untoned(warns)]);
	});

	it("changes nothing at a look while the same node stands", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		await passed();
		const before = said.length;

		tones.look();

		expect(said).toHaveLength(before);
	});

	it("tries a node met after one that failed", async () => {
		cells = ["plain", "none"];
		const tones = trier();
		tones.offer(warns);
		await passed();

		node = "2:2";
		cells = ["plain", "toned"];
		tones.offer(warns);
		await passed();

		expect(said.at(-1)).toEqual(warns);
	});

	it("says and reads nothing more once stopped", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		tones.stop();
		await passed();
		tones.offer(alerts);
		tones.look();

		expect(said).toEqual([untoned(warns)]);
	});

	it("reads nothing more once stopped in the middle of a try", async () => {
		cells = ["plain", "toned"];
		const tones = trier();
		tones.offer(warns);
		await heard();
		expect(waits, "the try's read waits").toHaveLength(1);

		tones.stop();
		await passed();

		expect(said).toEqual([untoned(warns), warns]);
		expect(reads).toBe(1);
	});
});
