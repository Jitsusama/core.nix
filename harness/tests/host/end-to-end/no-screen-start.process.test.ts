/**
 * E16: a pi a hold starts to run with no screen of pi's, as a node
 * starts one (`PI_SCREEN=none`, its first words in its environment),
 * hands its session to the realm's background host before it draws and
 * leaves its tender in its terminal, the same process, so its hold
 * lasts as long as the session. Here that pi starts in a terminal of
 * its own, as a hold gives it one. The host lists a conversation in its
 * folder that is told the words and answers, while the terminal's
 * process runs on, showing only the tender's lines: what it tends, and
 * that no node listens in the case's realm to be told so.
 *
 * Then, each way the two end together: the host closing the session
 * ends the terminal's process cleanly; the terminal hanging up, as a
 * stopped hold's does, has the tender ask the host to close the
 * session; and the tender killed outright, which asks nothing, has the
 * host close the session by itself.
 *
 * And the way back to pi's screen: told by its person to move to plain
 * pi, the session leaves its host, and its tender becomes the pi that
 * draws it, on the same log and in the same process, so the hold never
 * sees an exit.
 *
 * Runs on the host's pi, as support/host-pi.ts finds it, skipped saying
 * why without one.
 */

import { randomUUID } from "node:crypto";
import {
	mkdirSync,
	readdirSync,
	readFileSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { expect, onTestFinished } from "vitest";
import type { SessionIdentity } from "../../../host/service/protocol.ts";
import { TENDED_NOW } from "../../../host/service/tended.ts";
import { SCREEN_VARIABLE } from "../../../lib/internal/session/screen-variable.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { inboxOf } from "../../../lib/mesh/steer.ts";
import { folders } from "./support/folders.ts";
import { type HostProcess, startPiHost } from "./support/host-process.ts";
import {
	answeredLast,
	onHostPi,
	presencesIn,
	ROUND_TRIP_MS,
	textOf,
	untilAnswered,
} from "./support/hosted-case.ts";
import { itOnlyOn } from "./support/only-on.mts";
import { type Seal, seal } from "./support/seal.ts";
import { type EndedTerminalPi, runTerminalPi } from "./support/terminal-pi.ts";

/** How long the pi may take to load the harness and hand itself on. */
const HAND_MS = 120_000;

/** How long the two may take to end together, once one of them is told to. */
const END_MS = 30_000;

/** What the running case's host and terminal wrote, for a failure. */
let wrote: () => string = () => "";
const said = () => wrote();

/** A session started with no screen, its terminal's process still running. */
interface Started {
	readonly sealed: Seal;
	readonly host: HostProcess;
	readonly listed: SessionIdentity;
	/** How the terminal's process ended, once it has. */
	readonly ended: Promise<EndedTerminalPi>;
	/**
	 * Hang its terminal up, as a stopped hold's does: once it shows
	 * `shown`, where that is given.
	 */
	hangUp(shown?: string): void;
}

/**
 * Start a pi with no screen in a trusted folder under a background host,
 * answering once the host's conversation there was told its words and
 * answered.
 */
async function started(pi: string): Promise<Started> {
	const sealed = await seal();
	onTestFinished(() => sealed.dispose());
	const host = await startPiHost(sealed, pi, { kind: "background" });
	// Before the seal goes, since what finishes a case runs last first.
	onTestFinished(() => host.kill());
	let ran = "";
	wrote = () =>
		`The host wrote:\n${host.errors()}\nThe terminal's process wrote:\n${ran}`;
	const cwd = folders(sealed).trusted();
	const words = `Say hello. ${randomUUID()}`;
	let hangUp: (shown?: string) => void = () => {};
	const ended = runTerminalPi({
		seal: sealed,
		packageDir: pi,
		cwd,
		// No flag, as its node starts it: its host is told all it was given.
		bare: true,
		env: { [SCREEN_VARIABLE]: "none", QUEST_WORKFLOW_FIRST_TEXT: words },
		withinMs: HAND_MS + ROUND_TRIP_MS + END_MS,
		hangUp: new Promise<string | undefined>((hung) => {
			hangUp = hung;
		}),
	});
	// Read at the end, or sooner should it end before the host lists it.
	ended.then(
		(one) => {
			ran = one.errors;
		},
		(error) => {
			ran = String(error);
		},
	);
	let listed: SessionIdentity | undefined;
	await untilAnswered(
		"the host lists a conversation in the pi's folder",
		async () => {
			listed = (await host.list()).find((one) => one.cwd === cwd);
			return listed !== undefined;
		},
		HAND_MS,
	);
	if (!listed) throw new Error("the host listed nothing");
	const { file } = listed;
	await untilAnswered(
		"the hosted conversation is told the first words and answers them",
		async () => textOf(file).includes(words) && answeredLast(file),
		ROUND_TRIP_MS,
	);
	// A conversation can answer before its tender has started, and until
	// its tender tends it nothing ties the two: neither ends the other.
	await untilAnswered(
		"the host says the session's tender tends it",
		async () => host.errors().includes(TENDED_NOW),
		HAND_MS,
	);
	return { sealed, host, listed, ended, hangUp };
}

/** Wait until `host` lists `listed` no longer, as one it closed. */
function heldNoLonger(
	host: HostProcess,
	listed: SessionIdentity,
): Promise<void> {
	return untilAnswered(
		"the host holds the session no longer",
		async () =>
			!(await host.list()).some((one) => one.sessionId === listed.sessionId),
		END_MS,
	);
}

/** The process tending `sessionId`, by its command line as /proc gives it. */
function tenderOf(sessionId: string): number | undefined {
	for (const name of readdirSync("/proc")) {
		if (!/^\d+$/.test(name)) continue;
		try {
			const words = readFileSync(`/proc/${name}/cmdline`, "utf8").split("\0");
			const tends = words.some((word) => word.endsWith("/tender.mjs"));
			if (tends && words.includes(sessionId)) return Number(name);
		} catch {
			// Gone, or another account's: not the process asked about.
		}
	}
	return undefined;
}

/** A case a Mac can't yet run, as BSD script gives its pi no terminal there. */
const onLinux = itOnlyOn(
	"linux",
	"on a Mac, BSD script refuses a socket as its terminal's input (#2481)",
);

onLinux(
	"E16: a pi started with no screen hands its session to the background host and tends it until the host closes it",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { host, listed, ended } = await started(pi);

			await host.close(listed.sessionId);
			const terminal = await ended;

			expect(terminal.code, "the tender ends cleanly with its session").toBe(0);
			// Two lines, which its terminal wraps: what it tends, and that no
			// node of the case's realm listens to be told so, said once.
			const unspaced = (text: string) => text.replace(/\s+/g, "");
			expect(
				unspaced(terminal.screen.join("")),
				"its terminal shows the tender's two lines and no frame of pi's",
			).toBe(
				unspaced(
					`pi tender: ${listed.sessionId} runs in its realm's host with no screen of pi's; this hold lasts as long as it does, and stopping the hold closes it` +
						`pi tender: this machine's node took no word that this hold tends ${listed.sessionId}; the session runs on, and the node is told again, 1 s to 30 s apart`,
				),
			);
		});
	},
	HAND_MS + ROUND_TRIP_MS * 2,
);

onLinux(
	"E16: a session with no screen is closed by its host once its terminal hangs up, as a stopped hold's does",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { host, listed, ended, hangUp } = await started(pi);

			hangUp();
			await ended;

			await heldNoLonger(host, listed);
			// script(1) ends what it ran with a SIGTERM as its terminal hangs up.
			expect(host.errors(), "the host's journal says who closed it").toMatch(
				/asked by what named itself its hold, stopped \(SIG(HUP|TERM)\)/,
			);
		});
	},
	HAND_MS + ROUND_TRIP_MS * 2,
);

onLinux(
	"E16: a session with no screen whose tender was killed outright is closed by its host, which runs on",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { host, listed, ended } = await started(pi);
			const tender = tenderOf(listed.sessionId);
			if (tender === undefined)
				throw new Error("no tender runs for the session");

			process.kill(tender, "SIGKILL");
			await ended;

			await heldNoLonger(host, listed);
			expect(host.errors(), "the host's journal says why").toContain(
				"its tender's connection closed while the host runs",
			);
			expect(host.errors()).toContain(
				"asked by what named itself the host, its tender gone",
			);
		});
	},
	HAND_MS + ROUND_TRIP_MS * 2,
);

/** Tell the session `sessionId` under `sealed` to move to plain pi, as its person. */
function moveToPlain(sealed: Seal, sessionId: string): void {
	const inbox = inboxOf(
		join(sealed.env.XDG_STATE_HOME ?? "", "pi", "agentic-harness.pi", "steer"),
		sessionAddress(sessionId),
	);
	mkdirSync(inbox, { recursive: true });
	const writing = join(inbox, "move.tmp");
	writeFileSync(
		writing,
		JSON.stringify({
			text: "",
			act: "move",
			to: "pi",
			at: new Date().toISOString(),
			from: "joel",
		}),
	);
	renameSync(writing, join(inbox, "move.json"));
}

onLinux(
	"E16: a session with no screen told to move to plain pi leaves its host, and its tender becomes the pi that draws it",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { sealed, host, listed, ended, hangUp } = await started(pi);
			const tender = tenderOf(listed.sessionId);
			if (tender === undefined)
				throw new Error("no tender runs for the session");

			moveToPlain(sealed, listed.sessionId);

			await heldNoLonger(host, listed);
			await untilAnswered(
				"the session runs in plain pi, in the process that tended it",
				async () => {
					const now = presencesIn(sealed).of(listed.sessionId);
					return now?.owner?.pid === tender && !now?.hosted;
				},
				HAND_MS,
			);
			expect(host.errors(), "the host's journal says what it told").toContain(
				"left for plain pi, so its tender is told to become it",
			);
			// pi's frame took the tender's lines' place: it names the session by
			// its address, which a tender's line, naming its id, never does. A
			// pi is there before its frame names it, so the hang-up waits on it.
			const address = sessionAddress(listed.sessionId);
			hangUp(address);
			const terminal = await ended;
			expect(
				terminal.screen.join("\n"),
				"its terminal shows pi's frame for the session",
			).toContain(address);
		});
	},
	HAND_MS * 2 + ROUND_TRIP_MS * 2,
);
