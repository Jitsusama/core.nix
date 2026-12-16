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
 * Killed outright, it asks nothing: the host sees its connection close
 * and closes the session itself. One case is left wrong: killed while
 * no host listens, the session is resumed by the next host with no
 * hold, as any hosted session is today.
 *
 * A key pressed in a window on the hold ends nothing: an interrupt or
 * a quit typed there (SIGINT, SIGQUIT) is answered with a line saying
 * so, since a stray key must not close a session for good.
 *
 * Plain JavaScript on node's own modules, so it starts without the
 * package's loader and stays small: it is all a hold with no screen
 * keeps in memory.
 *
 *   node tender.mjs --socket PATH --session ID
 */
import { randomUUID } from "node:crypto";
import { createConnection } from "node:net";

/** The first wait before a host that didn't answer is asked again. */
const ASKS_AGAIN_FIRST_MS = 200;

/** The longest wait between two asks of a host that doesn't answer. */
const ASKS_AGAIN_MOST_MS = 5_000;

/** How long a stopped hold's tender keeps asking a host to close its session. */
const CLOSE_WITHIN_MS = 20_000;

/** How long one ask of the host may take to be answered. */
const ANSWER_WITHIN_MS = 10_000;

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
 * when the connection has closed, whatever closed it.
 */
function connect(path, request, heard) {
	const socket = createConnection(path);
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
		const socket = connect(path, request, {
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

/** Tend `session` at the host listening on `path` until one of them ends. */
function tend(path, session) {
	let tending = session;
	let wait = ASKS_AGAIN_FIRST_MS;
	let again;
	let stopped = false;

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
		const socket = connect(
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
					if (value?.type === "became" && typeof value.sessionId === "string")
						tending = value.sessionId;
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
}

const socketPath = flag(process.argv, "socket");
const sessionId = flag(process.argv, "session");
if (!socketPath || !sessionId) {
	process.stderr.write("usage: tender.mjs --socket PATH --session ID\n");
	process.exit(2);
}
tend(socketPath, sessionId);
