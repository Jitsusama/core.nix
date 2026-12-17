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
 * - the host says the session left for plain pi, with its log and
 *   folder: this becomes the pi it was handed as it started, on that
 *   log and in that folder, the same process, so the hold sees no exit
 *   and that pi draws on the hold's terminal. Handed no pi, or where
 *   the folder can't be entered, it says so and ends, and the session
 *   is opened again from its log;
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
 * Plain JavaScript on node's own modules and two files of the
 * package's that import none of it, the one that names a socket and
 * the one that replaces a process, so it starts without the package's
 * loader and stays small: it is all a hold with no screen keeps in
 * memory. Node reads those files' types away as it loads them, and is
 * started told not to warn that the package names no module type.
 *
 * Its own flags end at a `--`, and the words after it are the pi to
 * become: its program and flags, to which `--session FILE` is added.
 * `--without` names the variables that pi starts without.
 *
 *   node --disable-warning=MODULE_TYPELESS_PACKAGE_JSON tender.mjs \
 *     --socket PATH --session ID [--node PATH] \
 *     [--without NAME,NAME] [-- PROGRAM FLAG...]
 */
import { spawnSync } from "node:child_process";
import { randomInt, randomUUID } from "node:crypto";
import { createConnection } from "node:net";
import { replaceInPlace } from "../../lib/internal/process/replace-in-place.ts";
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
 * Become the pi `plain` names on the log `file`, in this process and
 * without the variables `without` names, so the hold that kept a
 * tender keeps the pi that draws its session. It returns only where
 * the process couldn't be replaced; that pi is then run under this one,
 * which ends as it does.
 */
function become(plain, file, without) {
	const env = { ...process.env };
	for (const name of without) delete env[name];
	const argv = [process.execPath, ...plain, "--session", file];
	// Node warns that execve is experimental, on the terminal pi draws on.
	process.removeAllListeners("warning");
	replaceInPlace(process.execve, argv, env);
	const ran = spawnSync(argv[0], argv.slice(1), { stdio: "inherit", env });
	process.exit(ran.status ?? 1);
}

/**
 * Tend `session` at the host listening on `path` until one of them
 * ends, telling the node listening on `nodePath`, where one is named,
 * which session that is. `plain` is the pi to become should the session
 * leave its host for plain pi, none where empty, and `without` the
 * variables that pi starts without.
 */
function tend(path, session, nodePath, plain, without) {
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

	// The session left its host for plain pi, its log at `file`: this
	// hold's process becomes the pi that draws it, in the folder it ran in.
	function released(file, cwd) {
		const left = `${tending} left its host for plain pi`;
		const reopened = `the session is opened again from its log, ${file}`;
		// A hold being stopped starts no pi: it ends, as it was told to.
		if (stopped)
			end(0, `${left} as this hold was stopped, so it ends: ${reopened}`);
		if (plain.length === 0)
			end(
				0,
				`${left}, and this hold was handed no pi to become, so it ends: ${reopened}`,
			);
		try {
			process.chdir(cwd);
		} catch (error) {
			end(
				1,
				`${left}, and its folder, ${cwd}, can't be entered (${error?.message ?? error}), so this hold ends: ${reopened}`,
			);
		}
		say(`${left}, so this hold becomes the pi that draws it`);
		become(plain, file, without);
	}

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
					if (
						value?.type === "released" &&
						typeof value.file === "string" &&
						typeof value.cwd === "string"
					)
						released(value.file, value.cwd);
					// One said without its log or folder can only end.
					if (value?.type === "ended" || value?.type === "released") end(0);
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

// Its own flags end at a `--`: what follows is the pi to become.
const ownEnd = process.argv.indexOf("--");
const own = ownEnd >= 0 ? process.argv.slice(0, ownEnd) : process.argv;
const socketPath = flag(own, "socket");
const sessionId = flag(own, "session");
if (!socketPath || !sessionId) {
	process.stderr.write(
		"usage: tender.mjs --socket PATH --session ID [--node PATH] [--without NAME,NAME] [-- PROGRAM FLAG...]\n",
	);
	process.exit(2);
}
tend(
	socketPath,
	sessionId,
	flag(own, "node"),
	ownEnd >= 0 ? process.argv.slice(ownEnd + 1) : [],
	(flag(own, "without") ?? "").split(",").filter((name) => name !== ""),
);
