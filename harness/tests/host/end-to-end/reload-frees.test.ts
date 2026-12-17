/**
 * A hosted conversation that reloads onto its install's new version lets
 * the old version's code go. On 15 November the background host's heap
 * grew by hundreds of MB over evenings of install moves, and an old copy
 * kept alive by each reload would have explained it: every hosted
 * conversation reloads between runs when the install moves, and a copy is
 * about 15 MB. These cases showed it doesn't, and hold it there.
 *
 * The first reloads one conversation onto three new versions and counts,
 * in a snapshot of the sealed host's heap, the scripts each version
 * replaced since the first reload landed still holds
 * (support/held/retainers.ts): none of its own, to pass, past the few
 * modules node loaded itself and keeps for good
 * (support/held/kept-copy.ts). It is what is held that is counted, not
 * the heap's size, which the machine's load moves by megabytes with
 * nothing kept; the heap after each reload is said beside the count and
 * judges nothing. It counts once every timer that gives a reload's
 * turn back has fired, since a version replaced moments after it
 * started holds its own, and the four scripts that timer needs, until
 * then (lib/internal/reload/turn.ts). A count over none is made again,
 * since the rest of an old runtime's teardown ends by nothing a test
 * can wait on and only a copy kept stays held
 * (support/held/falls-under.ts): one let go within those readings
 * passes, and the run says how many it made and what each earlier one
 * found, so a pass that needed more than one is on the record.
 * Failing, it names the scripts held and the chains that hold them,
 * one for the first version and up to four for each later one. The
 * second holds that
 * each old runtime's session_shutdown ends what mesh-workflow leaves
 * running process-wide: its teller in priority's awaited registry, the
 * clock of its minute's look and the clocks of its folder mirrors, put
 * down with their watches, any of which would keep its copy's whole
 * module graph. It waits until one teller and one look clock run, the
 * new copy's, and fails saying what was left where more do. A mirror
 * kept shows only as a second clock, and only for a minute from its
 * last ask, so the reading that ends the wait counts them, a second
 * one fails the case, and the run says how long after its reload each
 * was read and where that judged nothing
 * (support/held/mirror-read.ts).
 *
 * Runs on the host's pi, as support/host-pi.ts finds it, skipped saying
 * why without one.
 */

import { randomUUID } from "node:crypto";
import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { afterEach, beforeEach, expect, it } from "vitest";
import { MIRROR_ON_THE_CLOCK } from "../../../lib/internal/files/folder-mirror.ts";
import { GIVES_TURN_BACK } from "../../../lib/internal/reload/turn.ts";
import { sessionAddress } from "../../../lib/mesh/address.ts";
import { readUntilUnder } from "./support/held/falls-under.ts";
import {
	type Holds,
	keptCopy,
	keptScripts,
	readOf,
} from "./support/held/kept-copy.ts";
import { type MirrorRead, mirrorReadOf } from "./support/held/mirror-read.ts";
import { heapOf, reached, retainersOf } from "./support/held/retainers.ts";
import { type HostProcess, startHost } from "./support/host-process.ts";
import {
	onHostPi,
	ROUND_TRIP_MS,
	steerInbox,
	textOf,
	untilAnswered,
} from "./support/hosted-case.ts";
import {
	INSPECT_LOCALLY,
	type Inspector,
	inspect,
} from "./support/inspector.ts";
import { moveTo, version } from "./support/install.ts";
import { SCRIPTED } from "./support/scripted-model.ts";
import { type Seal, seal } from "./support/seal.ts";

const PI_ENGINE = resolve(import.meta.dirname, "support/pi-engine.ts");

/** Where lib/internal/priority/awaited.ts keeps who tells it who waits. */
const AWAITED_TELLERS = "agentic-harness.priority.awaited.tellers";

/** What the reloaded runtime says, as lifecycle.ts's landedText puts it. */
const FOLLOWED = "Reloaded between runs, because the install moved";

/** The install's versions, in the order the conversation moves onto them. */
const VERSIONS = ["one", "two", "three", "four"];

/**
 * The versions a reload replaced once the first had landed: what the
 * first leaves is the jobs' own code, kept for good by design, so it is
 * said and not judged.
 */
const REPLACED = VERSIONS.slice(1, -1);

/** How long a reload's teardown is given before the host is read or reloaded again. */
const SETTLE_MS = 3_000;

/**
 * How many times what the replaced versions hold is counted while any
 * holds a script of its own, a settle apart. A case that fails after
 * them names what was held at the last.
 */
const MOST_READINGS = 3;

/**
 * How long every timer that gives a reload's turn back is given to
 * fire, found by the name of the function it calls, which
 * lib/internal/reload/turn.ts says and its own test holds it to. Each is set for ten
 * seconds when its runtime starts, so the last one's is the wait; on
 * 16 December five runs at a load of 91 to 148 on 48 cores that counted
 * without waiting on it each found the last version replaced holding
 * its timer's four scripts, and none ten seconds on.
 */
const TURNS_BACK_MS = ROUND_TRIP_MS;

/**
 * How long one count may take: a snapshot of the host's heap, about 190
 * MB, read here. On 16 December one took 15 s on a room at a load of 90
 * on 48 cores. The snapshot is read as one string, about 200 MB of the
 * 512 MB V8 lets a string be: a host whose heap more than doubles fails
 * here saying the string is too long, and is read in parts from then.
 */
const READING_MS = 45_000;

/**
 * How long the counts may add to the first case, so a run that fails
 * says what it read rather than timing out.
 */
const READ_AGAIN_MS = TURNS_BACK_MS + MOST_READINGS * (READING_MS + SETTLE_MS);

/**
 * How long a host is given, once a reload has landed, to run one
 * teller and one look clock. pi awaits the old runtime's
 * session_shutdown before it builds the new one, so the old copy's two
 * are gone, or kept for good, before the reload is said to have
 * landed: what the wait rides out is the new copy's start, which tells
 * and sets its clock only after it has counted who is live. The
 * mirrors are not waited on. One a copy kept stops its own clock a
 * minute after it was last asked, so a wait on the count of them would
 * see a kept one run out and pass, as this one did from 16 December,
 * when it waited on all three, until the next day.
 */
const LEFT_RUNNING_MS = 30_000;

let sealed: Seal;
let host: HostProcess | undefined;
let inspector: Inspector | undefined;
beforeEach(async () => {
	sealed = await seal();
	host = undefined;
	inspector = undefined;
});
afterEach(async () => {
	inspector?.close();
	await host?.kill();
	await sealed.dispose();
});

function said(): string {
	return `The host wrote:\n${host?.errors()}`;
}

/** How many times a conversation's log says it reloaded for the install. */
function reloadsIn(file: string | undefined): number {
	return textOf(file).split(FOLLOWED).length - 1;
}

/** One conversation opened on a host whose install is on version one. */
async function openedOnOne(pi: string) {
	const install = join(sealed.home, "install");
	for (const name of VERSIONS) version(install, name);
	moveTo(install, "one");
	host = await startHost({
		seal: sealed,
		engine: PI_ENGINE,
		env: {
			PI_HOST_PACKAGE_DIR: pi,
			PI_HOST_TEST_HARNESS: join(install, "current"),
		},
		nodeArgs: [INSPECT_LOCALLY],
	});
	const started = host;
	const inspecting = await inspect(() => started.errors());
	inspector = inspecting;
	const folder = join(sealed.home, "work");
	mkdirSync(folder, { recursive: true });
	const conversation = await host.open(folder, { model: SCRIPTED });
	return { install, conversation, inspecting };
}

/**
 * Move the install onto `name` and steer the conversation into a run, so
 * it reloads between runs as a live one does; then give the old runtime's
 * teardown, which runs on after the new one says it landed, time to end.
 * Answers when the reload was seen to have landed, on the clock
 * `performance.now()` reads.
 */
async function reloadOnto(
	install: string,
	conversation: { sessionId: string; file?: string },
	name: string,
	before: number,
): Promise<number> {
	moveTo(install, name);
	await steerInbox(
		sealed,
		sessionAddress(conversation.sessionId),
		`steered-${randomUUID()}`,
	);
	await untilAnswered(
		`the reload onto ${name}`,
		async () => reloadsIn(conversation.file) > before,
	);
	const landed = performance.now();
	// The old runtime's teardown runs on after the new one says it landed,
	// with nothing to wait on from outside, and only what it has let go can
	// be collected or counted.
	await pause(SETTLE_MS);
	return landed;
}

/** What the loaded copies of mesh-workflow leave running in a host, at one reading. */
interface Left {
	/** The tellers, the look clocks and whether a mirror is kept, as said. */
	readonly said: string;
	/**
	 * Whether one teller and one look clock run: after a reload has
	 * landed, the new copy's, with every old copy's ended.
	 */
	readonly ended: boolean;
	/** How many timers call a mirror's clock, whichever copy's. */
	readonly mirrors: number;
}

/** What each loaded copy of mesh-workflow leaves running in the host. */
async function meshLeft(inspecting: Inspector): Promise<Left> {
	const tellers = await inspecting.evaluate(
		`globalThis[Symbol.for("${AWAITED_TELLERS}")]?.size ?? 0`,
	);
	const looks = await inspecting.timersCalling("lookOnTheClock");
	const mirrors = await inspecting.timersCalling(MIRROR_ON_THE_CLOCK);
	// The running copy's mirror stops its own clock once nobody has asked
	// it for a minute, and a session's end rests it: a second is a copy's.
	const kept = mirrors > 1 ? `${mirrors} mirror clocks` : "no mirror kept";
	return {
		said: `${String(tellers)} awaited tellers, ${looks} look clocks, ${kept}`,
		ended: tellers === 1 && looks === 1,
		mirrors,
	};
}

/** What one count of the host's heap read. */
interface Counted {
	/** What each replaced version still holds. */
	readonly holds: readonly Holds[];
	/** What holds the scripts each version left, the first among them. */
	readonly holders: readonly string[];
	/** How many scripts of the version running the walk of the heap reached. */
	readonly running: number;
}

/** Count what each version the host no longer runs still holds, in a snapshot of its heap. */
async function counted(inspecting: Inspector): Promise<Counted> {
	const heap = heapOf(await inspecting.snapshot());
	const left = VERSIONS.slice(0, -1).map((version) => {
		const mark = `/versions/${version}/`;
		return { version, mark, scripts: heap.scriptsNamed(mark) };
	});
	const running = heap.scriptsNamed(`/versions/${VERSIONS.at(-1)}/`);
	return {
		// The version running holds its own code, so a walk from the heap's
		// roots that reaches none of it reached nothing, and would find no
		// copy kept either.
		running: reached(running),
		holds: left
			.filter(({ version }) => REPLACED.includes(version))
			.map(({ version, scripts }) => ({
				version,
				loaded: scripts.loaded,
				kept: scripts.kept.map((script) => script.name),
			})),
		// The first keeps the jobs' own code for good, by one chain, so one
		// is named; a later one holding any is a copy kept at a reload, and
		// its holders are what a failing run is read for. On 12 December a
		// run that failed named five chains of the first and none of the
		// third, whose 207 scripts were the growth.
		holders: left.flatMap(({ mark, scripts }, at) =>
			retainersOf(mark, scripts, at === 0 ? 1 : 4),
		),
	};
}

it(
	"a hosted conversation reloaded onto three new versions lets the old ones go",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { install, conversation, inspecting } = await openedOnOne(pi);
			const heap: number[] = [];
			for (const [moved, name] of VERSIONS.slice(1).entries()) {
				await reloadOnto(install, conversation, name, moved);
				heap.push(await inspecting.heapAfterCollect());
			}
			await untilAnswered(
				"every timer that gives a reload's turn back to have fired",
				async () => (await inspecting.timersCalling(GIVES_TURN_BACK)) === 0,
				TURNS_BACK_MS,
			);
			const counts: Counted[] = [];
			await readUntilUnder(
				async () => {
					const count = await counted(inspecting);
					counts.push(count);
					return keptScripts(count.holds);
				},
				1,
				{
					most: MOST_READINGS,
					// A teardown ends by nothing a test can wait on: count again
					// a settle on, as the first count waits one.
					rest: () => pause(SETTLE_MS),
				},
			);
			const last = counts.at(-1);
			const run = {
				heap,
				holds: last?.holds ?? [],
				running: last?.running ?? 0,
			};
			const read = `${readOf(run)}, at count ${counts.length}`;
			// Said on a pass too: a run that passed only by counting again is
			// the one thing that shows a copy let go late, so it says what
			// each count before the last found held, and by what.
			process.stdout.write(`reload frees proof: ${read}\n`);
			for (const [at, count] of counts.slice(0, -1).entries()) {
				const { holds, holders, running } = count;
				const found = keptCopy({ heap, holds, running });
				process.stdout.write(
					`reload frees count ${at + 1} found: ${found}\n${holders.join("\n")}\n`,
				);
			}
			expect(
				keptCopy(run),
				`${read}; ${last?.holders.join("\n")}`,
			).toBeUndefined();
		});
	},
	ROUND_TRIP_MS * 4 + READ_AGAIN_MS,
);

/** What a reload left mesh-workflow running, and what was read of its mirrors. */
interface LeftRunning {
	/** The tellers, the look clocks and whether a mirror is kept, as said. */
	readonly said: string;
	/** The mirror clocks counted, and how long after the reload landed. */
	readonly mirrors: MirrorRead;
}

/**
 * What mesh-workflow leaves running at the first reading, after a
 * reload seen to land at `landed`, that finds one teller and one look
 * clock, or what it still left when the wait for that ran out.
 */
async function leftRunning(
	inspecting: Inspector,
	landed: number,
): Promise<LeftRunning> {
	let left: (Left & { readonly afterMs: number }) | undefined;
	let unread: { why: unknown } | undefined;
	await untilAnswered(
		"one copy of mesh-workflow to be left running",
		async () => {
			try {
				const read = await meshLeft(inspecting);
				// Once the count is back: a kept mirror's minute ran while it
				// was asked for too.
				left = { ...read, afterMs: performance.now() - landed };
			} catch (why) {
				// An inspector that can't be asked ends the wait, and is said
				// below as itself, not as a copy left running.
				unread = { why };
				return true;
			}
			return left.ended;
		},
		LEFT_RUNNING_MS,
	).catch(() => {
		// The wait ran out: the case fails on what was still left, which
		// says more than that a wait ended.
	});
	if (unread) throw unread.why;
	// The wait asks at once, so only a failed reading leaves none.
	if (left === undefined) throw new Error("the host was never read");
	const { said, mirrors, afterMs } = left;
	return { said, mirrors: { clocks: mirrors, afterMs } };
}

it(
	"a hosted conversation reloaded onto new versions leaves one copy of mesh-workflow running",
	async ({ skip }) => {
		await onHostPi(skip, said, async (pi) => {
			const { install, conversation, inspecting } = await openedOnOne(pi);
			const opened = (await meshLeft(inspecting)).said;
			const ONE = "1 awaited tellers, 1 look clocks, no mirror kept";
			expect(opened, "one conversation, one copy running").toBe(ONE);
			const left: string[] = [];
			const mirrors: { name: string; read: MirrorRead }[] = [];
			for (const [moved, name] of VERSIONS.slice(1, 3).entries()) {
				const landed = await reloadOnto(install, conversation, name, moved);
				const running = await leftRunning(inspecting, landed);
				left.push(`onto ${name}: ${running.said}`);
				mirrors.push({ name, read: running.mirrors });
			}
			const read = mirrors
				.map((one) => `onto ${one.name} ${mirrorReadOf(one.read)}`)
				.join("; ");
			// Said on a pass too: a mirror kept shows for a minute, so a pass
			// read later than that judged nothing of them, and says so here.
			process.stdout.write(`reload leaves one copy proof: ${read}\n`);
			// What was left is in the words too: the host's own lines follow a
			// failure here, and the comparison's two lists are cut from it.
			const ended =
				"each old runtime's session_shutdown ended its copy's teller and clocks";
			expect(left, `${ended}; left ${left.join(", ")}; read ${read}`).toEqual([
				`onto two: ${ONE}`,
				`onto three: ${ONE}`,
			]);
		});
	},
	// An open and two reloads, as long as the case above's open and three
	// reloads: at three round trips it took 255 to 259 s of its 270 s on
	// passing runs, and timed out at 272 s on a lent builder 12% slower.
	// Each reload's wait for what it left running is its own on top, so
	// a run that waits them out says what was left, not that it timed out.
	ROUND_TRIP_MS * 4 + 2 * LEFT_RUNNING_MS,
);
