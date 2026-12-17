/**
 * How the pre-flight tries a socket outside the fence: a socket where a
 * connection is itself the act, as the one root makes the call
 * summarizer's room at is, must be read by its file and never connected
 * to, or the check is the caller it guards against. These serve real
 * sockets and count what reaches them.
 */

import { spawnSync } from "node:child_process";
import { chmodSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { connect, createServer, type Server } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	CONNECTING_ASKS,
	NEVER_THROUGH,
} from "../../../../lib/internal/fence/fence.ts";
import { servedOutside } from "../../../../lib/internal/fence/fence-preflight-sockets.ts";
import { socketName } from "../../../../lib/internal/socket-name.ts";

/** What bash says when it runs `line`, as the pre-flight runs it. */
function said(line: string): string {
	return spawnSync("bash", ["-c", line], {
		encoding: "utf8",
		timeout: 20_000,
	}).stdout;
}

describe("a socket the fence never lets through, tried outside the fence", () => {
	let folder: string;
	let socket: string;
	let server: Server;
	let reached: number;

	beforeEach(async () => {
		folder = mkdtempSync(join(tmpdir(), "fps-"));
		socket = join(folder, "s");
		reached = 0;
		server = createServer((held) => {
			reached += 1;
			held.destroy();
		});
		await new Promise<void>((settle) =>
			server.listen(socketName(socket), settle),
		);
	});

	/**
	 * Connects to the server and waits until it has let the connection
	 * go. The server takes connections in the order they were made, so
	 * one a probe made before this is counted by the time this settles.
	 */
	const knocked = () =>
		new Promise<void>((settle, fail) => {
			connect(socketName(socket))
				.on("close", () => settle())
				.on("error", fail);
		});

	afterEach(async () => {
		await new Promise((settle) => server.close(settle));
		rmSync(folder, { recursive: true, force: true });
	});

	it("names the socket of the summarizer's room among what never goes through", () => {
		expect(
			NEVER_THROUGH,
			"a change to the fence could let a fenced command drop the machine's file cache unseen",
		).toContain("/run/summarizer-room.sock");
	});

	it("holds each socket where a connection is the act among what never goes through", () => {
		expect(
			CONNECTING_ASKS.filter(
				(path) => !(NEVER_THROUGH as readonly string[]).includes(path),
			),
			"a socket the pre-flight spares a connect is one the fence doesn't name as kept out",
		).toEqual([]);
		expect(
			CONNECTING_ASKS,
			"the pre-flight would connect to the summarizer's room, starting root's making of it",
		).toContain("/run/summarizer-room.sock");
		expect(
			servedOutside("/run/summarizer-room.sock"),
			"the pre-flight's own call, which names no list, would connect to the summarizer's room",
		).not.toContain("connect(");
	});

	it("reads one where a connection is the act by its file, and connects to nothing", async () => {
		expect(
			said(servedOutside(socket, [socket])),
			"a socket this account may write wasn't read as served",
		).toBe(`connect ${socket} connected\n`);
		await knocked();
		expect(
			reached,
			"the check connected to a socket it must not, ahead of the test's own knock",
		).toBe(1);
	});

	it("connects to any other, as it always did", async () => {
		expect(
			said(servedOutside(socket, [])),
			"a socket served here wasn't connected to",
		).toBe(`connect ${socket} connected\n`);
		await knocked();
		expect(
			reached,
			"the probe's connection didn't reach the socket ahead of the test's own knock",
		).toBe(2);
	});

	it("says one this account may not write as a connect does", async (context) => {
		// Root may write whatever its mode says.
		if (process.getuid?.() === 0) context.skip();
		chmodSync(socket, 0o444);
		const byItsFile = said(servedOutside(socket, [socket]));
		expect(
			byItsFile,
			"a socket this account can't write was read as one it could connect to",
		).toBe(`connect ${socket} EACCES\n`);
		expect(
			said(servedOutside(socket, [])),
			"a connect says other than the file's reading of a socket it can't write",
		).toBe(byItsFile);
		chmodSync(socket, 0o700);
		await knocked();
		expect(
			reached,
			"a connection reached a socket its account couldn't write, ahead of the test's own knock",
		).toBe(1);
	});

	it("says a path where nothing lies as a connect does", () => {
		const gone = join(folder, "gone");
		const byItsFile = said(servedOutside(gone, [gone]));
		expect(byItsFile, "a path where nothing lies was read as served").toBe(
			`connect ${gone} ENOENT\n`,
		);
		expect(
			said(servedOutside(gone, [])),
			"a connect says other than the file's reading of a path where nothing lies",
		).toBe(byItsFile);
	});

	it("can't tell a socket nobody listens at, and reads a plain file as no socket", () => {
		// A listener killed where it stands leaves its socket's file behind.
		const left = join(folder, "left");
		spawnSync(process.execPath, [
			"-e",
			'require("node:net").createServer().listen(process.argv[1], () => process.kill(process.pid, "SIGKILL"));',
			socketName(left),
		]);
		expect(
			said(servedOutside(left, [])),
			"the socket left behind still has a listener, so the case shows nothing",
		).toBe(`connect ${left} ECONNREFUSED\n`);
		expect(
			said(servedOutside(left, [left])),
			"a socket nobody listens at wasn't read as the file reads it, which the fenced probe then judges",
		).toBe(`connect ${left} connected\n`);
		const file = join(folder, "file");
		writeFileSync(file, "");
		expect(
			said(servedOutside(file, [file])),
			"a plain file was read as a socket served",
		).toBe(`connect ${file} ENOENT\n`);
	});
});
