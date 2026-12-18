/**
 * Sweep ended sessions' trees once, in a process of its own, as a user
 * timer does every hour: the sweep each pi host otherwise runs on its one
 * thread, whose git calls and folder listings held a host's thread for up
 * to 262 s on 19 November, freezing every conversation in it.
 *
 * At each start, before it finds whether it may sweep, it says beside
 * the sweep's lock that it starts here, naming the providers it loaded,
 * and while that word is under a week old a session whose providers it
 * names stands its own sweeps down. So a run that stands down for an
 * armed act, fails, finds no room or is never started hands no session
 * its work, which a session would do on its own thread and under none
 * of this unit's bounds: the next run does it. Only a timer taken away
 * hands sweeping back, within the week. Until 8 December only a stamp
 * stood the hosts down, left by a run that reached its end and two
 * hours long: that night a switch stood armed for most of an hour, each
 * run stood down for it, and a session swept for 14 minutes with a
 * person at the keys. The stamp is still left, naming the providers
 * whose trees the run judged, for a session on code from before the
 * word. It takes
 * its turn at the same lock as every other sweep, waiting up to half an
 * hour for a host's to end rather than standing down, and rests ninety
 * minutes after any sweep's end as a session's does, by the one mark
 * every sweep leaves beside the lock, saying so in its unit's journal
 * (a run by hand, which a person asked for, rests after none):
 * so it sweeps at every second of its hourly runs where a sweep ends
 * within half an hour, and never straight after a session's that it
 * waited on. It is owed its sweep, and rests after none, once no sweep
 * of its own has reached its end in two hours: a session that still
 * sweeps leaves the same mark, and only this sweeper finishes the
 * removals a sweep stopped at. The lock, the stamp and the
 * log are found by the same XDG folders as the hosts', so its timer sets
 * none of them.
 *
 * A quest's trees are read from every realm's quests on disk, held until
 * spent as a host holds them, and a tree it takes is dropped from every
 * live quest that listed it. Only quests claim trees here: a host hears
 * claims from whatever answers it on the bus, but quest-workflow is the
 * only claimant today, and one in this package or any other must be read
 * here too, or the trees it claims go as nobody's while the hosts stand
 * down. Its git holds to
 * the fence's guard in every repository, as a fenced session's does,
 * since it runs in every session's trees with no sandbox of its own; a
 * host's git refuses the same trees, as each is cut under the trees
 * folder, so the two judge alike. It fails before sweeping where a
 * sweep's answers couldn't be trusted: git that won't run, processes it
 * can't all see, a config it can't read, or a realm or quest it can't
 * read, either of the last two having it claim by the wrong quests.
 * That guards only its own sweep: a host with a provider this run
 * doesn't load sweeps on, and a host's claims read the same quests
 * without this check, so such a quest's trees can still go there.
 *
 * Providers other than git come from the modules PI_SWEEP_PROVIDERS
 * names, colon-separated and absolute, each one's default export a
 * function giving the providers to load. What a module imports from
 * this package by its name is this install's ({@link harnessFromHere}),
 * not the copy its own package installed. A module that won't load, or
 * gives anything but providers, is passed over whole. A module runs with
 * the account's own rights, outside the fence, as it does in a host, so
 * one in a work tree or a quest's scratch, two of the places a sandboxed
 * command writes, is passed over too. Those two are all it checks, so
 * the setting must name a module no sandboxed command can write. A
 * provider that
 * took past fifteen minutes to judge a tree is told to stop, asked
 * nothing more that run, and left out of the stamp, as is one whose
 * judging or taking failed for every tree it tried. Its trees wait for a
 * run of this sweeper that can judge them, and the unit's state says so:
 * a session would judge them on a thread a person waits on, with no
 * clock at all, and that thread is worth more than those trees. One that failed for only some keeps them and stays in the
 * stamp. Taking a tree has no clock, as in a host, since
 * one cut off may still be removing it while the sweep's lock stands,
 * and a take that fails leaves its mark stopped, for the next sweep or
 * ask to finish before anybody has the tree again; the unit's own two
 * hours end a take that never settles, leaving the mark stopped too. Trees from
 * a provider loaded nowhere here are kept. Pacing its removals, it
 * also takes back the trees set aside whole once they are past their
 * days, which a host's sweep only counts unless it paces its own
 * (extensions/work-integration/sweep-set-aside.ts). Last in a run that
 * had its turn, it ends each owner row whose process it sees gone, so
 * a session in a fence, which can't see that, is no longer refused
 * the tree; it takes no tree by it that run
 * (extensions/work-integration/sweep-rows.ts).
 *
 * It writes its sweep's line to the sweep's log, as a host's does, and
 * says each sweep that had its turn in its unit's journal, in one line
 * of counts. A line for any module it passed over, provider that
 * failed, stamp it couldn't write or reason it didn't sweep goes to
 * both. It exits 0 after a tree a release refused saying why, and 1
 * after any of those or a sweep that failed or left trees unjudged, so
 * its unit shows it. Such a sweep, and a run that wouldn't sweep, is in
 * the machine's count of its pains (extensions/work-integration/sweep-pain.ts).
 * At every run that swept it also marks the host engine's folders
 * no roster holds and, at a moment that may carry a pass, removes
 * the ones long let go, a bounded pass at a time; and it says, in
 * the journal alone, what that pass took or why it took none, what
 * those folders hold and what each bounded pass last took
 * (extensions/work-integration/sweep-passes.ts). Then it takes the
 * temporary folder, where those lie apart from the scratches, of
 * each hypha that is sealed and that no session here runs or is
 * parked on, a day after its last write
 * (pi-sweep-temps.ts). Last, on a cloud
 * machine, it lists the folders a start made sessions under the
 * trees, takes an ended session's that nobody stands in after its
 * capture, sets one aside whole with a note where it holds more than
 * a capture keeps, keeps whole the git work of those set aside, takes
 * them once it's kept and their quiet days have passed, tells a living
 * session of its own once, and of a folder no record speaks for,
 * unwritten seven days with nothing standing in it, says in a line
 * of its own that it would set it aside, and sets it aside whole
 * with a note at a pass on a later day, where the node answered
 * (extensions/quest-workflow/sessions/lanes-swept.ts).
 * Then it lists each tree of a hypha that is sealed or seven days without
 * a live cell, and asks that hypha's own release of those listed a day
 * before (pi-sweep-hypha-trees.ts), and each tree a carry brought, giving
 * back those listed a day before whose sessions have ended and that
 * hold nothing their remote lacks (pi-sweep-carried-trees.ts).
 *
 * Long because it is the one program the unit runs: every pass of the
 * machine's sweep is wired here in the order it runs, and this opening
 * says what each does and how it is asked for alone.
 *
 * Node runs it as it stands, stripping the types:
 *
 *   PI_SWEEP_PROVIDERS=/path/to/providers.ts node scripts/pi-sweep.ts
 *
 * Run by hand, set PI_SWEEP_BY_HAND too: a run without it says a
 * sweeper starts here, which stands every session's own sweeps down for
 * a week, on a machine with no timer as well. Removing
 * `sweep.lock.sweeper` from the work state folder hands them back at
 * once. A run by hand rests after no sweep and, where it can stand
 * down, judges past a run's minutes (`sweepMinutes`) to take a backlog.
 *
 * Given `--folders` it sweeps nothing, takes no turn at the lock and
 * lists every folder under the trees (work-integration/sweep-folders.ts).
 * Given `--session-folders` it makes that last pass alone, and given
 * `--session-folders=list` the pass lists and takes none, saying
 * which folders a pass would set aside and counting none as said. Given
 * `--temp-folders` it makes the pass over sealed hyphae's temporary
 * folders alone, and given `--temp-folders=list` that pass lists
 * and takes none. Given
 * `--session-folders-back=NAME` it sweeps nothing and gives the
 * folder of that name, set aside by a pass, back to where it stood,
 * for the living session its PI_SESSION_ID names. `--hypha-trees` and
 * `--hypha-trees=list` ask of the pass over hyphae's trees what the
 * first two ask of that one, and `--carried-trees` and
 * `--carried-trees=list` of the pass over the trees a carry brought.
 */

import { readFileSync } from "node:fs";
import { registerHooks } from "node:module";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import {
	forgetTrees,
	liveQuestClaims,
	whyQuestsUnread,
} from "../extensions/quest-workflow/claims.ts";
import { questsRootNow } from "../extensions/quest-workflow/config.ts";
import {
	lanesAlone,
	lanesTold,
} from "../extensions/quest-workflow/sessions/lanes-swept.ts";
import { livingHyphae } from "../extensions/quest-workflow/sessions/living-hyphae.ts";
import { sessionlessHyphaTrees } from "../extensions/quest-workflow/sessions/sessionless-claims.ts";
import {
	judgedProviders,
	logSweep,
	type SweepEnd,
	sweepAndLog,
	sweepLockPath,
} from "../extensions/work-integration/sweep.ts";
import {
	ON_A_CALL,
	readsAsked,
	runByHand,
	standsDownNow,
	sweepCallWatch,
	sweepMinutes,
} from "../extensions/work-integration/sweep-call.ts";
import { foldersFor } from "../extensions/work-integration/sweep-folders.ts";
import {
	noteAsides,
	takeKeptWorkAndLog,
} from "../extensions/work-integration/sweep-kept-work.ts";
import { saySweepPain } from "../extensions/work-integration/sweep-pain.ts";
import {
	lanesAsking,
	passesAfterSweep,
} from "../extensions/work-integration/sweep-passes.ts";
import { moduleAt } from "../extensions/work-integration/sweep-provider-modules.ts";
import { endRowsAndLog } from "../extensions/work-integration/sweep-rows.ts";
import type { TreeProvider } from "../lib/core/work/broker.ts";
import {
	listsFirstProcess,
	seesEveryProcess,
} from "../lib/core/work/busy-among.ts";
import {
	isTreeProvider,
	registerTreeProvider,
} from "../lib/core/work/register.ts";
import { armedAct } from "../lib/core/work/sweep-armed.ts";
import { walkedLine } from "../lib/core/work/sweep-light.ts";
import {
	markSweeperHere,
	markSweptOutside,
	SWEEP_REST_MS,
	sweptOutsideSince,
	unmarkSweeperHere,
} from "../lib/core/work/sweep-rest.ts";
import {
	note,
	type ProviderCalls,
	watched,
	within,
} from "../lib/core/work/watched-provider.ts";
import { unattendedExec } from "../lib/internal/sandbox/unattended-exec.ts";
import {
	carriedTreesAsked,
	carriedTreesRun,
} from "./pi-sweep-carried-trees.ts";
import { hyphaTreesAsked, hyphaTreesRun } from "./pi-sweep-hypha-trees.ts";
import { questStatusesNow, tempsAsked, tempsRun } from "./pi-sweep-temps.ts";

/** The setting that names the modules giving providers other than git. */
const PROVIDER_MODULES = "PI_SWEEP_PROVIDERS";

/** This package's name, as a provider module imports it. */
const HARNESS = "agentic-harness.pi";

/** The part of node's resolve context the hook reads and replaces. */
interface ResolveContext {
	parentURL?: string | undefined;
}

/**
 * A resolve hook for `module.registerHooks` that resolves this package,
 * imported by its name from outside the install at `packageDir`, as that
 * install: a provider module then runs on the harness that runs the
 * sweep. Left to node, the name leads to what the module's own package
 * holds in its node_modules. pi-packages puts a link to this install
 * there in place of pnpm's copy (core.nix, `share_neighbours`), but only
 * in a run whose config names both packages; the copy is a second
 * harness, and one node can't load, since node strips no types under
 * node_modules. On 4 December an install of the work pi package alone left
 * the copy, and each run after passed one provider over and failed.
 * Every other import is left to node. Shown for an `import` on the
 * sweep's own thread, which is how a provider module is loaded; what a
 * module brings in by `require`, in a worker or in a node of its own
 * wasn't looked at. A host still rests on the link: with the copy there
 * its sessions load both, and this no longer says so.
 */
export function harnessFromHere(packageDir: string) {
	const root = pathToFileURL(join(packageDir, "package.json")).href;
	const inside = pathToFileURL(join(packageDir, "/")).href;
	return <Context extends ResolveContext, Result>(
		specifier: string,
		context: Context,
		next: (specifier: string, context?: Context) => Result,
	): Result =>
		(specifier === HARNESS || specifier.startsWith(`${HARNESS}/`)) &&
		!context.parentURL?.startsWith(inside)
			? next(specifier, { ...context, parentURL: root })
			: next(specifier, context);
}

/**
 * How long one provider module may take to load and give its providers:
 * a module that never settles would otherwise hold the run until its
 * unit's two hours ran out, and every hourly run after it with it.
 */
const LOAD_WITHIN_MS = 60 * 1000;

/**
 * How many idle snapshots a live session holds one run may take. The
 * sweep's own 20 keeps a host's thread free, and holds no thread here:
 * on 21 November about 1,690 waited behind it while some 20 more came
 * each hour, so the count of trees never fell. Runs that took 20 were
 * no slower than those that took none, all between 80 and 360 seconds.
 */
const OUTSIDE_IDLE_TAKES = 200;

/**
 * How long, from when it reaches them, a run may go on judging them past
 * a host's 20, so a loaded machine gets fewer rather than a longer idle
 * phase. The ended trees and the search for settled branches before it
 * don't count, and a host's 20 are taken whatever the time, so a run
 * lasts as long as those took, then the other providers' share
 * (`sweep-call.ts`), then the longer of the 20 and this
 * and one take more, then the rest of the other providers' trees and
 * the dev shells' roots;
 * the run's 80 minutes end judging past them, and the unit's two hours
 * whatever still runs. It stops new
 * judging only: a judgement or take begun runs to its end. On 21
 * November, with a host's sessions all starting at once, the 05:00 run
 * took 21 minutes for 20 takes, as Joel's windows stalled on the same
 * disk. Half an hour rather than ten minutes: on 30 November, with
 * about 1,500 trees against a goal of 800, takes cost about 30 s each,
 * so ten minutes held about 20, a host's own share, and runs two or
 * three hours apart, each waiting for room, could not bring the count
 * down within days. The unit's read cap limits reads alone, and its
 * I/O weight can't be counted on for a removal's metadata writes,
 * which btrfs commits partly on its own threads, so the pause between
 * takes is what leaves the disk to Joel: it waits longer while tasks
 * stall on the disk. Since a run judges for five minutes from its turn
 * (`sweep-call.ts`), that binds first, and this only where it is lifted.
 */
const OUTSIDE_IDLE_WITHIN_MS = 30 * 60 * 1000;

/**
 * The pause before each idle take but the first. A take removes a tree's
 * folders under the disk's directory locks, the locks Joel's windows
 * stalled on through the morning of 21 November, so many in a row would
 * hold them with no gap for his.
 */
const OUTSIDE_IDLE_PAUSE_MS = 2 * 1000;

/**
 * The share of the last ten seconds in which every task waiting on the
 * disk stalled, as /proc/pressure/io's full line gives it, past which
 * the pause between idle takes goes on. It is the bar the run's unit
 * waits under before it starts, over five minutes there, so a run that
 * met room stops taking while it has used that room up.
 */
const OUTSIDE_STALL_BAR = 1.4;

/**
 * How often a pause the disk's stall stretches looks again, and the
 * most it adds to one pause. Bounded so a disk stalled by something
 * else still sees a take a minute or so, at under half the time, rather
 * than none, and the run's half hour of judging still ends.
 */
const OUTSIDE_STALL_STEP_MS = 5 * 1000;
const OUTSIDE_STALL_WAIT_MS = 30 * 1000;

/**
 * How long a run that finds a host's sweep running waits its turn for
 * the lock, as a host with a provider this run doesn't load may hold
 * it. On 25 November, when a stamp two hours long was all that stood the
 * hosts down, the 09:00 and 10:00 runs each stood down for a host's
 * sweep in about 20 seconds and never stamped, so the hosts went on
 * sweeping on their threads, and removals only this runner finishes
 * waited. Half an hour leaves the unit's two hours room for the sweep.
 */
const OUTSIDE_LOCK_WAIT_MS = 30 * 60 * 1000;

/**
 * How long a provider may take to judge one tree before the run goes on
 * without it: past a heavy checkout's ten minutes for one command, and
 * short of the unit's two hours, which one call that never settled
 * would otherwise spend with the lock held fresh, turning every host's
 * sweep away.
 */
const CALL_WITHIN_MS = 15 * 60 * 1000;

/**
 * When, on the clock `performance.now` reads from this process's start, a
 * run takes no more ended worktrees, idle trees or other providers' trees,
 * so it ends inside its unit's two hours, logged and stamped, and the next
 * run goes on from what is left. The unit's clock starts before this process does, while its
 * condition waits up to 15 minutes for room, and a call judged just before
 * this moment may take {@link CALL_WITHIN_MS}, so 80 minutes leaves ten to
 * spare. On 29 November the 03:00 run met about 600 ended shareable trees
 * and was stopped at two hours, writing neither. Since a run judges for
 * five minutes from its turn (`sweep-call.ts`), that binds first; this
 * still ends one whose wait for its turn was long, and it alone ends
 * the judging of a run by hand whose minutes are lifted.
 */
const OUTSIDE_STOPS_JUDGING_AT_MS = 80 * 60 * 1000;

/** What one run outside every host was given. */
export interface SweepOutsideOptions {
	/** Where PI_SWEEP_PROVIDERS is read from. */
	env?: NodeJS.ProcessEnv;
	/** How long one provider module may take to load. */
	loadWithinMs?: number;
	/** How long one provider may take to judge one tree. */
	callWithinMs?: number;
	/**
	 * The disk's stall as /proc/pressure/io gives it, read between idle
	 * takes; undefined when it can't be read.
	 */
	ioPressure?: () => string | undefined;
}

/** How one run outside every host ended, and what went wrong beside. */
export interface SweptOutside {
	/** How its sweep ended. */
	end: SweepEnd;
	/** What else went wrong: a module passed over, a stamp unwritten. */
	troubles: string[];
}

/**
 * One sweep outside every host: providers loaded from the modules the
 * environment names, its start said for the sessions, the machine
 * checked, then the sweep, stamped only when it ran to its end, naming
 * the providers that judged every tree they were asked about.
 */
export async function sweepOutside({
	env = process.env,
	loadWithinMs = LOAD_WITHIN_MS,
	callWithinMs = CALL_WITHIN_MS,
	ioPressure = ioPressureNow,
}: SweepOutsideOptions = {}): Promise<SweptOutside> {
	const calls: ProviderCalls = {
		hung: new Set(),
		threw: new Map(),
		answered: new Map(),
	};
	const troubles = await loadProviders(
		env[PROVIDER_MODULES],
		loadWithinMs,
		callWithinMs,
		calls,
	);
	if (troubles.length > 0) logSweep({ passedOver: troubles });
	let saidHere = false;
	const refused = async (why: string, hostsToo = "") => {
		logSweep({ ms: 0, failed: why });
		const left = saidHere
			? "no session sweeps in its place while it starts here, so mend that"
			: "it says nothing of starting here, so sessions sweep as they did";
		tell(`didn't sweep: ${why}; ${left}${hostsToo}`);
		// A sweep that failed, as one that threw is, said once the journal
		// has its line and in fixed words, never `why` (sweep-pain.ts).
		await saySweepPain("failed");
		return { end: "failed" as const, troubles };
	};
	// A sweeper that can't work in this place silences no session that
	// can: a host on a Mac sweeps by other means, and this one never will.
	const untrusted = await whyUntrusted();
	if (untrusted !== undefined) {
		unmarkSweeperHere(sweepLockPath());
		return refused(untrusted);
	}
	if (runByHand(env)) {
		tell("run by hand, so it says nothing of starting here");
	} else {
		// Said before it finds whether it may sweep: a run that stands
		// down, fails or is never started by its timer hands no session
		// its work. A module passed over this once keeps its providers in
		// the word, where an earlier start named them.
		const unsaid = markSweeperHere(
			sweepLockPath(),
			Date.now(),
			judgedProviders(),
			{ keeping: troubles.length > 0 },
		);
		if (unsaid !== undefined) {
			logSweep({ unsaid });
			tell(`couldn't say it starts here: ${unsaid}`);
			troubles.push(`couldn't say it starts here: ${unsaid}`);
		}
		saidHere = unsaid === undefined;
	}
	// A switch or a node's take waits on a quiet disk, and this run would
	// read it hard for most of an hour. Nothing is stamped, and no session
	// sweeps in its place: the next run asks the same.
	const armed = armedAct(env, Date.now());
	if (armed !== undefined) {
		logSweep({ ms: 0, stoodDownFor: armed });
		tell(`didn't sweep: stood down for ${armed}; a run after it sweeps`);
		return { end: "skipped", troubles };
	}
	// Nor through a call: asked before it begins, and every few seconds
	// while it runs, so one begun since stands it down at its next tree.
	let unasked = false;
	const call = sweepCallWatch((trouble) => {
		if (unasked) return;
		unasked = true;
		tell(
			`can't ask whether the person is on a call (${trouble.why}), so this run sweeps through one`,
		);
	}, env);
	if (await call.look()) {
		logSweep({ ms: 0, stoodDownFor: ON_A_CALL });
		tell(`didn't sweep: stood down for ${ON_A_CALL}; a run after it sweeps`);
		return { end: "skipped", troubles };
	}
	// Read once the first look for a call has said whether it can ask.
	const minutes = sweepMinutes(env, unasked);
	if (minutes.says !== undefined) tell(minutes.says);
	let questsRoot: string;
	try {
		questsRoot = await questsRootNow();
	} catch (error) {
		return refused(`the hyphae can't be found: ${said(error)}`);
	}
	// A quests root that isn't there claims nothing, as a wrong one would,
	// and a store, this realm's or another's, that can't be listed claims
	// nothing it holds.
	const unseen = whyQuestsUnread(questsRoot);
	if (unseen !== undefined) {
		return refused(
			unseen,
			"; a host that sweeps beside it misses the same hyphae's claims",
		);
	}
	call.start();
	const end = await sweepAndLog({
		claimed: async () => ({
			held: [],
			...liveQuestClaims(questsRoot),
			idleMayTakePinned: await sessionlessHyphaTrees(questsRoot),
		}),
		swept: (paths, branchesGone, asides) => {
			noteAsides(asides);
			return forgetTrees(questsRoot, paths, branchesGone, asides);
		},
		fencedGit: true,
		...readsAsked(env, { told: (why) => tell(`sweep ${why}`) }),
		...(restsAfterASweep(env) ? { restMs: SWEEP_REST_MS } : {}),
		rested: (why) =>
			tell(
				`didn't sweep: ${why}, and every sweep rests ${SWEEP_REST_MS / 60_000} minutes after one; a run after the rest sweeps`,
			),
		idleTakes: OUTSIDE_IDLE_TAKES,
		idleWithinMs: OUTSIDE_IDLE_WITHIN_MS,
		stopsJudgingAt: OUTSIDE_STOPS_JUDGING_AT_MS,
		standsDownFor: () => standsDownNow(call, env),
		...minutes.bounds,
		betweenTrees: () => waitOutStall(ioPressure),
		walked: (tree) => {
			if (tree.stoodFor) note(calls.answered, tree.stoodFor, "judge");
			tell(walkedLine(tree));
		},
		betweenIdleTakes: () => pauseBetweenIdleTakes(ioPressure),
		lockWaitMs: OUTSIDE_LOCK_WAIT_MS,
		listsMerged: true,
		told: (why) => tell(`sweep ${why}`),
	}).catch((error: unknown) => {
		call.stop();
		throw error;
	});
	const hadItsTurn = end === "ran" || end === "partly";
	// Work kept for ended sessions goes once past its days, paced as an
	// idle take is and under the same watch for a call, which stops
	// only after it (sweep-kept-work.ts), however it ends.
	const kept = hadItsTurn
		? await takeKeptWorkAndLog({
				living: () => livingHyphae(questsRoot),
				between: () => pauseBetweenIdleTakes(ioPressure),
				standsDownFor: () => standsDownNow(call, env),
			}).finally(() => call.stop())
		: [];
	call.stop();
	for (const line of kept) tell(line);
	// Last, once every take of a run that had its turn is made, so no
	// tree goes by a row ended this run (sweep-rows.ts).
	if (hadItsTurn) {
		const rows = await endRowsAndLog();
		for (const line of rows.lines) tell(line);
		if (rows.trouble !== undefined) troubles.push(rows.trouble);
	}
	// Any call that failed shows in the unit's state; a release that said
	// why it left its tree answered (tree-ended.ts). A tree whose call
	// threw is kept, and asked about again next run, so its provider is
	// stamped still where the same kind of call answered for another
	// tree. One that hung, or whose judging or taking failed every time,
	// as a provider that can't reach its tools here would, is left out of
	// it, and its trees wait for a run that can judge them.
	const failed = new Set([...calls.hung, ...calls.threw.keys()]);
	for (const id of failed) {
		const trouble = `${id} couldn't judge or take every tree`;
		troubles.push(trouble);
		tell(
			`${trouble}${unjudgedOf(calls, id) ? ", so they wait for a run of it that can" : ""}; sweep.log counts the commonest reasons kept and names each tree refused`,
		);
	}
	const unjudged = [...failed].filter((id) => unjudgedOf(calls, id));
	if (failed.size > 0) {
		logSweep({ failedCalls: [...failed], unjudgedBy: unjudged });
	}
	// A sweep that left trees unjudged stands no host down for them.
	if (end !== "ran") return { end, troubles };
	const judged = judgedProviders().filter((id) => !unjudged.includes(id));
	const unstamped = markSweptOutside(sweepLockPath(), Date.now(), judged);
	if (unstamped !== undefined) {
		logSweep({ unstamped });
		tell(`unstamped: ${unstamped}`);
		return { end, troubles: [...troubles, `unstamped: ${unstamped}`] };
	}
	return { end, troubles };
}

/**
 * Whether provider `id`'s trees went unjudged this run: it hung, or a
 * kind of call it threw for never answered for any tree.
 */
/**
 * The pause before an idle take: its two seconds, then five more at a
 * time while the disk's stall stays past the bar, up to half a minute.
 */
async function pauseBetweenIdleTakes(
	ioPressure: () => string | undefined,
): Promise<void> {
	await waitFor(OUTSIDE_IDLE_PAUSE_MS);
	await waitOutStall(ioPressure);
}

/**
 * Wait, five seconds at a time and half a minute at most, while the
 * disk's stall stays past the bar; not at all on a disk with room.
 */
async function waitOutStall(
	ioPressure: () => string | undefined,
): Promise<void> {
	for (
		let waited = 0;
		waited < OUTSIDE_STALL_WAIT_MS && stalledPast(ioPressure());
		waited += OUTSIDE_STALL_STEP_MS
	) {
		await waitFor(OUTSIDE_STALL_STEP_MS);
	}
}

/**
 * Whether the full line's ten-second share passes the bar. A reading
 * that can't be had or parsed waits no longer than the plain pause, as
 * every run did before the stall was read.
 */
function stalledPast(pressure: string | undefined): boolean {
	const share = /^full avg10=([0-9.]+)/m.exec(pressure ?? "")?.[1];
	return share !== undefined && Number(share) > OUTSIDE_STALL_BAR;
}

/**
 * /proc/pressure/io as it stands. A kernel without pressure stall
 * information, or one that refuses the read, gives nothing to wait on,
 * and the pause stays its two seconds.
 */
function ioPressureNow(): string | undefined {
	try {
		return readFileSync("/proc/pressure/io", "utf8");
	} catch {
		return undefined;
	}
}

function waitFor(ms: number): Promise<void> {
	return new Promise((done) => setTimeout(done, ms));
}

function unjudgedOf(calls: ProviderCalls, id: string): boolean {
	return (
		calls.hung.has(id) ||
		[...(calls.threw.get(id) ?? [])].some(
			(kind) => calls.answered.get(id)?.has(kind) !== true,
		)
	);
}

/** Say `line` in the unit's journal, where its runs and failures are read. */
function tell(line: string): void {
	process.stderr.write(`pi-sweep: ${line}\n`);
}

/**
 * Why this machine's sweep couldn't be trusted here, or nothing: git
 * that won't run would keep every tree as unreadable, and processes it
 * can't all see would keep every tree as perhaps in use, each stamped as
 * though judged.
 */
async function whyUntrusted(): Promise<string | undefined> {
	const git = await unattendedExec()("git", ["--version"]);
	if (git.code !== 0) {
		return `git won't run: ${git.stderr.trim() || `exit ${git.code}`}`;
	}
	// As the walk for who works in a tree checks: a /proc mounted to hide
	// other users' processes lists no first process, and a reading that
	// misses them keeps every claimed tree while its word still stands
	// the sessions down.
	if (!(await seesEveryProcess()) || !(await listsFirstProcess())) {
		return "it can't see every process on the machine";
	}
	return undefined;
}

/**
 * Register the providers each module in `modules`, colon-separated,
 * gives, each watched for a judgement that fails, and say each module
 * passed over and why.
 */
async function loadProviders(
	modules: string | undefined,
	withinMs: number,
	callWithinMs: number,
	calls: ProviderCalls,
): Promise<string[]> {
	const passedOver: string[] = [];
	for (const path of (modules ?? "").split(":")) {
		if (path === "") continue;
		try {
			for (const provider of await providersOf(path, withinMs)) {
				registerTreeProvider(watched(provider, calls, callWithinMs));
			}
		} catch (error) {
			passedOver.push(`${path}: ${said(error)}`);
			tell(`passed over ${path}: ${said(error)}`);
		}
	}
	return passedOver;
}

/** The providers the module at `path` gives, all of them or none. */
async function providersOf(
	path: string,
	withinMs: number,
): Promise<TreeProvider[]> {
	const give = (await moduleAt(path, withinMs)).default;
	if (typeof give !== "function") {
		throw new Error("its default export gives no providers");
	}
	const given: unknown = await within(withinMs, Promise.resolve(give()));
	if (!Array.isArray(given)) {
		throw new Error("its default export gave no list of providers");
	}
	const providers: TreeProvider[] = [];
	for (const provider of given) {
		if (!isTreeProvider(provider)) {
			throw new Error("it gave something that is no tree provider");
		}
		providers.push(provider);
	}
	return providers;
}

/**
 * Whether this run keeps the rest every sweep keeps. A run by hand is
 * one a person asked for, and rests after none. Nor does a run that is
 * owed its sweep, none of its own having reached its end, judging
 * every provider it loads, within the two hours its stamp stands
 * sessions down for: sessions that still sweep, as one on older code
 * or with a provider this sweeper doesn't load does hourly, leave the
 * mark every sweep rests after, and resting on theirs each time it
 * would never sweep again, its unit green throughout.
 */
function restsAfterASweep(env: NodeJS.ProcessEnv): boolean {
	if (runByHand(env)) return false;
	const own = sweptOutsideSince(sweepLockPath(), Date.now(), judgedProviders());
	return own !== undefined;
}

/** What an error says, whatever was thrown. */
function said(error: unknown): string {
	return error instanceof Error ? error.message : String(error);
}

/** The quests' claims as a sweep here reads them; throws why a store can't be read. */
async function claimsNow(): Promise<ReadonlyMap<string, readonly string[]>> {
	const questsRoot = await questsRootNow();
	const unseen = whyQuestsUnread(questsRoot);
	if (unseen !== undefined) throw new Error(unseen);
	return liveQuestClaims(questsRoot).claimedBy;
}

/**
 * The code a run exits with: 1 after a sweep that failed or left trees
 * unjudged, or any trouble beside it, so its unit shows it, and 0
 * otherwise. Another sweep holding the lock is no failure, since a
 * host's sweep ran.
 */
export function exitCodeOf({ end, troubles }: SweptOutside): number {
	const whole = end === "ran" || end === "skipped" || end === "rested";
	return whole && troubles.length === 0 ? 0 : 1;
}

if (import.meta.main) {
	const listing = foldersFor(process.argv.slice(2), claimsNow, tell);
	if (listing !== undefined) process.exit(await listing);
	/** What the pass over the session folders under a cloud machine's trees is asked with. */
	const asking = (listOnly = false) => lanesAsking(process.env, listOnly);
	// Asked for alone, or to give a folder back, its failing is the run's.
	const alone = lanesAlone(process.argv.slice(2), asking, tell);
	if (alone !== undefined) process.exit(await alone);
	const temps = tempsAsked(process.argv.slice(2));
	if (temps !== undefined) process.exit(await tempsRun(temps.listOnly, tell));
	// Before any provider module loads, which is all it binds.
	registerHooks({ resolve: harnessFromHere(dirname(import.meta.dirname)) });
	/** The pass over the trees of hyphae nobody will come back to. */
	const hyphaTrees = (listOnly = false) =>
		hyphaTreesRun({
			env: process.env,
			listOnly,
			loadWithinMs: LOAD_WITHIN_MS,
			tell,
			between: () => pauseBetweenIdleTakes(ioPressureNow),
		});
	const trees = hyphaTreesAsked(process.argv.slice(2));
	if (trees !== undefined) process.exit(await hyphaTrees(trees.listOnly));
	/** The pass over the trees a carry brought whose sessions have ended. */
	const carried = (listOnly = false) =>
		carriedTreesRun({
			env: process.env,
			listOnly,
			tell,
			between: () => pauseBetweenIdleTakes(ioPressureNow),
		});
	const brought = carriedTreesAsked(process.argv.slice(2));
	if (brought !== undefined) process.exit(await carried(brought.listOnly));
	// Exits outright, so a handle a provider module left open can't keep
	// the run going until its unit's clock stops it.
	const began = Date.now();
	const swept = await sweepOutside();
	// At every run but one stood down for a quiet disk: the passes over
	// what no session can age (sweep-passes.ts), then the session
	// folders under a cloud machine's trees.
	if (swept.end !== "skipped") {
		await passesAfterSweep(began, process.env, tell, questStatusesNow);
		await tempsRun(false, tell);
		await lanesTold(asking(), tell);
		await hyphaTrees();
		await carried();
	}
	process.exit(exitCodeOf(swept));
}
