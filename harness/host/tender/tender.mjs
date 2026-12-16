#!/usr/bin/env node
/**
 * The tender of one session that runs with no screen of pi's.
 *
 * Such a session runs in its realm's host, and the hold its node
 * started it in keeps only this process, in the place of the pi that
 * handed the session over (extensions/quest-workflow/starts/no-screen-start.ts).
 * It keeps one connection to the host (host/service/tended.ts), and by
 * it the hold lives as long as the session and no longer:
 *
 * - the host says the session ended: this ends, and its hold with it;
 * - the host says the session became another: this tends that one;
 * - the hold is stopped (SIGTERM, SIGHUP): this asks the host to close
 *   the session, then ends;
 * - the host stops or restarts: this asks again, more slowly each
 *   time, until a host answers, since a host's restart ends no session.
 *
 * It tells its machine's mycelium node, too, which session it tends, on
 * a second connection it keeps (mycelium's PROTOCOL.md, A Session's
 * Tender): a hosted session's process is its host's, so nothing else
 * says which hold a session with no screen is in. The node reads the
 * hold from the kernel, never from this, and keeps the word only while
 * the connection stands, so a node that starts again is told again.
 * That word ends nothing: a node that refuses it, or isn't there,
 * leaves the session running and only unnamed, which is said once.
 *
 * Killed outright, it asks nothing: the host sees its connection close
 * and closes the session itself. One case is left wrong: killed while
 * no host listens, the session is resumed by the next host with no
 * hold, as any hosted session is today.
 *
 * A key pressed in a window on the hold ends nothing: an interrupt or
 * a quit typed there (SIGINT, SIGQUIT) is answered with a line saying
 * so, since a stray key must not close a session for good.
 *
 * Plain JavaScript on node's own modules and the one file that names a
 * socket, so it starts without the package's loader and stays small:
 * it is all a hold with no screen keeps in memory. Node reads that
 * file's types away as it loads it, and is started told not to warn
 * that the package names no module type.
 *
 *   node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON tender.mjs \
 *     --socket PATH --session ID [--node PATH]
 */
import { randomInt, randomUUID } from "node:crypto";
import { createConnection } from "node:net";
import { socketName } from "../../lib/internal/socket-name.ts";

/** The first wait before a host that didn't answer is asked again. */
const ASKS_AGAIN_FIRST_MS = 200;

/** The longest wait between two asks of a host that doesn't answer. */
const ASKS_AGAIN_MOST_MS = 5_000;

/** How long a stopped hold's tender keeps asking a host to close its session. */
const CLOSE_WITHIN_MS = 20_000;

/** How long one ask of the host may take to be answered. */
const ANSWER_WITHIN_MS = 10_000;

/** The first wait before a node that closed the tender's word is told again. */
const TOLD_AGAIN_FIRST_MS = 1_000;

/** The longest wait between two tellings of a node that keeps closing. */
const TOLD_AGAIN_MOST_MS = 30_000;

/** How long a node must have kept the word for the next wait to be the first again. */
const KEPT_LONG_MS = 45_000;

/** How long after a node refused the word it is told again. */
const REFUSED_AGAIN_MS = 300_000;

/** The bound under which a tender draws, once, how long it puts off each telling. */
const SPREAD_MOST_MS = 1_000;

// The most one line of the host's is kept while it is read: a list of
// every session a host holds fits many times over.
const MOST_LINE_BYTES = 8 * 1024 * 1024;

const NOT_HELD = "not-held";

/** The value after `--name` in `argv`, or undefined. */
function flag(argv, name) {
	const at = argv.indexOf(`--${name}`);
	return at >= 0 ? argv[at + 1] : undefined;
}

/**
 * Connect to the host at `path`, send `request`, and hand each line it
 * sends to `heard.line`, read as JSON; `heard.closed` is called once,
 * when the connection has closed, whatever closed it. The socket is
 * reached by its short name, worked out at each call, since whatever
 * clears a runtime folder may take the link a long path is named by.
 */
function reach(path, request, heard) {
	const socket = createConnection(socketName(path));
	let kept = "";
	socket.setEncoding("utf8");
	socket.on("connect", () => socket.write(`${JSON.stringify(request)}\n`));
	socket.on("data", (chunk) => {
		kept += chunk;
		for (let at = kept.indexOf("\n"); at >= 0; at = kept.indexOf("\n")) {
			const line = kept.slice(0, at).trim();
			kept = kept.slice(at + 1);
			if (line === "") continue;
			let value;
			try {
				value = JSON.parse(line);
			} catch {
				socket.destroy();
				return;
			}
			heard.line(value);
		}
		if (kept.length > MOST_LINE_BYTES) socket.destroy();
	});
	// The close that follows an error says all this needs.
	socket.on("error", () => {});
	socket.on("close", () => heard.closed());
	return socket;
}

/** The host's one answer to `request`; rejects where none came in time. */
function ask(path, request) {
	return new Promise((resolve, reject) => {
		let answered = false;
		const socket = reach(path, request, {
			line(value) {
				if (answered) return;
				answered = true;
				clearTimeout(late);
				resolve(value);
				socket.destroy();
			},
			closed() {
				clearTimeout(late);
				if (!answered) reject(new Error("the host closed before it answered"));
			},
		});
		const late = setTimeout(() => socket.destroy(), ANSWER_WITHIN_MS);
	});
}

/**
 * Tell the node listening on `path` that this hold tends `tending()`,
 * on a connection kept until the node closes it, and again after each
 * close: a node keeps the word only while it runs. Answers `retell`,
 * which says the session anew, at once, when it became another.
 */
function tellNode(path, tending, say) {
	let wait = TOLD_AGAIN_FIRST_MS;
	let again;
	let current;
	let lastSaid;
	// Drawn once: a node that starts again is told by every tender on its
	// machine, and each tells at its own point in the second.
	const spread = randomInt(SPREAD_MOST_MS);
	// Each reason once: a node away for an hour is one line, not hundreds.
	const once = (line) => {
		if (line !== lastSaid) say(line);
		lastSaid = line;
	};

	function dial() {
		clearTimeout(again);
		let keptAt;
		let refused = false;
		const socket = reach(
			path,
			{ Tends: { session: tending() } },
			{
				line(value) {
					if (keptAt !== undefined || refused) return;
					if (value?.Ok === "Tends") {
						keptAt = Date.now();
						lastSaid = undefined;
						return;
					}
					refused = true;
					const why =
						typeof value?.Err === "string"
							? value.Err
							: "it answered neither yes nor no";
					once(
						`this machine's node names no hold for ${tending()} (${why}); the session runs on, and the node is told again every ${REFUSED_AGAIN_MS / 1000} s`,
					);
					socket.destroy();
				},
				closed() {
					if (current !== socket) return;
					if (refused) {
						again = setTimeout(dial, REFUSED_AGAIN_MS + spread);
						return;
					}
					if (keptAt === undefined)
						once(
							`this machine's node took no word that this hold tends ${tending()}; the session runs on, and the node is told again, ${TOLD_AGAIN_FIRST_MS / 1000} s to ${TOLD_AGAIN_MOST_MS / 1000} s apart`,
						);
					else if (Date.now() - keptAt >= KEPT_LONG_MS)
						wait = TOLD_AGAIN_FIRST_MS;
					again = setTimeout(dial, wait + spread);
					wait = Math.min(wait * 2, TOLD_AGAIN_MOST_MS);
				},
			},
		);
		current = socket;
	}

	dial();
	return {
		retell() {
			const earlier = current;
			current = undefined;
			earlier?.destroy();
			wait = TOLD_AGAIN_FIRST_MS;
			dial();
		},
	};
}

/**
 * Tend `session` at the host listening on `path` until one of them
 * ends, telling the node listening on `nodePath`, where one is named,
 * which session that is.
 */
function tend(path, session, nodePath) {
	let tending = session;
	let wait = ASKS_AGAIN_FIRST_MS;
	let again;
	let stopped = false;
	let node;

	const say = (line) => process.stderr.write(`pi tender: ${line}\n`);
	const end = (code, line) => {
		if (line) say(line);
		process.exit(code);
	};
	const later = (what) => {
		again = setTimeout(what, wait);
		wait = Math.min(wait * 2, ASKS_AGAIN_MOST_MS);
	};

	function dial() {
		let answered = false;
		const socket = reach(
			path,
			{ v: 1, id: randomUUID(), op: "tend", sessionId: tending },
			{
				line(value) {
					if (!answered) {
						answered = true;
						if (value?.ok === true) {
							wait = ASKS_AGAIN_FIRST_MS;
							return;
						}
						if (value?.error?.code === NOT_HELD)
							end(0, `${tending} is held by no host now, so its hold ends`);
						// A host that can't tend yet, as one started before this
						// code: asked again, since its next start can.
						say(
							`the host wouldn't tend ${tending} (${value?.error?.message ?? "no reason given"}); asking again`,
						);
						socket.destroy();
						return;
					}
					if (value?.type === "ended") end(0);
					if (value?.type === "replaced")
						end(0, `another hold tends ${tending} now, so this one ends`);
					if (value?.type === "became" && typeof value.sessionId === "string") {
						tending = value.sessionId;
						node?.retell();
					}
				},
				closed() {
					if (!stopped) later(dial);
				},
			},
		);
	}

	// The hold was stopped: its session is closed for good, by asking, so
	// the host's journal says who ended it. While the connection stands
	// the host's `ended` ends this; with none, the close's answer does.
	function stop(signal) {
		if (stopped) return;
		stopped = true;
		clearTimeout(again);
		wait = ASKS_AGAIN_FIRST_MS;
		const until = Date.now() + CLOSE_WITHIN_MS;
		const close = async () => {
			try {
				const list = await ask(path, { v: 1, id: randomUUID(), op: "list" });
				const held = list?.result?.sessions;
				if (
					Array.isArray(held) &&
					!held.some((one) => one?.sessionId === tending)
				)
					end(0);
				const closed = await ask(path, {
					v: 1,
					id: randomUUID(),
					op: "close",
					sessionId: tending,
					by: `its hold, stopped (${signal})`,
					expectedHost: list?.result?.host,
				});
				if (closed?.ok === true) end(0);
				say(
					`the host wouldn't close ${tending} (${closed?.error?.message ?? "no reason given"})`,
				);
			} catch (error) {
				say(`no host closed ${tending} (${error?.message ?? error})`);
			}
			if (Date.now() >= until)
				end(
					1,
					`${tending} is left to its host, which closed nothing in ${CLOSE_WITHIN_MS / 1000} s: it runs on there with no hold, so end it by its address once a host answers`,
				);
			later(close);
		};
		void close();
	}

	// A hold's terminal that hung up takes no more lines, and a line that
	// can't be written must not end the tender before it has asked.
	process.stderr.on("error", () => {});
	for (const signal of ["SIGTERM", "SIGHUP"])
		process.on(signal, () => stop(signal));
	for (const signal of ["SIGINT", "SIGQUIT"])
		process.on(signal, () =>
			say(`a key ends nothing here: stop this hold to close ${tending}`),
		);
	say(
		`${tending} runs in its realm's host with no screen of pi's; this hold lasts as long as it does, and stopping the hold closes it`,
	);
	dial();
	if (nodePath) node = tellNode(nodePath, () => tending, say);
}

const socketPath = flag(process.argv, "socket");
const sessionId = flag(process.argv, "session");
if (!socketPath || !sessionId) {
	process.stderr.write(
		"usage: tender.mjs --socket PATH --session ID [--node PATH]\n",
	);
	process.exit(2);
}
tend(socketPath, sessionId, flag(process.argv, "node"));
