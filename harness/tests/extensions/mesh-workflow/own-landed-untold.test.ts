/**
 * A change of a quest's found on trunk that nobody said landed is
 * said by the session that reads its host, once: untold where no
 * session kept a line for it, and with that line where one that
 * ended did.
 */

import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	keepFaultRoad,
	LEFT_FOR_MS,
	sayUntold,
	type UntoldPass,
} from "../../../extensions/mesh-workflow/peer/own-landed.ts";
import {
	type Landing,
	SESSION_LANDED,
	sayLanded,
} from "../../../lib/internal/session/landings.ts";
import {
	keepQueuedIn,
	type Queued,
	queuedFile,
	queuedIn,
} from "../../../lib/internal/session/queued-notes.ts";
import { keepLanding, kept } from "../../../lib/mesh/landing-history.ts";
import { keepCarried } from "../../../lib/mesh/looks/carried.ts";
import {
	keepProposed,
	ownChangesBeside,
	saidElsewhereBeside,
} from "../../../lib/mesh/looks/own-changes.ts";
import {
	keepStands,
	ownChanges,
	type Stands,
} from "../../../lib/mesh/looks/own-landed.ts";
import { UNTOLD_LINE } from "../../../lib/mesh/looks/untold.ts";

const QUEST = "QEST-20261201-ABC123";
const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE = 60_000;
const MERGED_AT = NOON - 20 * MINUTE;
const COMMIT = "0123456789abcdef0123456789abcdef01234567";
const PULL = "https://github.com/acme/widgets/pull/7";
const LABEL = "acme/widgets#7";

/** The session that reads the hosts, and one that queued the change. */
const READER = "01a1b240-2928-74b2-80e2-553612fecd1a";
const QUEUER = "01a1b240-2928-74b2-80e2-000000000002";

let root: string;
let dir: string;
let history: string;
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "own-landed-untold-"));
	vi.stubEnv("XDG_STATE_HOME", join(root, "state"));
	dir = ownChangesBeside(join(root, "mesh", "looks"));
	history = join(root, "mesh");
});
afterEach(() => {
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

/** The quest's change, kept in `into`, found merged onto trunk as `stands` says. */
function merged(stands: Partial<Stands> = {}, into = dir): void {
	keepProposed(into, QUEST, [PULL]);
	const [change] = ownChanges(dir, QUEST);
	if (change === undefined) throw new Error("the change is not kept");
	keepStands(change, {
		state: "merged",
		readAt: NOON - MINUTE,
		mergedAt: MERGED_AT,
		onTrunk: true,
		base: "main",
		title: "Count the Widgets Twice",
		commit: COMMIT,
		mergeCommit: true,
		mergeRead: true,
		...stands,
	});
}

/** A pass of the net, with what it said on the bus and told its session. */
function passing(live: readonly string[] = [READER]) {
	const bus = createEventBus();
	const landings: Landing[] = [];
	bus.on(SESSION_LANDED, (landing) => landings.push(landing as Landing));
	const told: string[] = [];
	const pass: UntoldPass = {
		pi: {
			events: bus,
			sendMessage: (message: { content: unknown }) => {
				told.push(String(message.content));
			},
		} as unknown as UntoldPass["pi"],
		dir,
		history,
		quest: QUEST,
		live: async () => new Set(live),
		now: NOON,
		labelOf: () => LABEL,
	};
	return { pass, landings, told, bus };
}

/** The note the queuing session kept of the change. */
const NOTE: Queued = {
	change: {
		provider: "github",
		repo: { key: "github:acme/widgets" },
		id: "7",
		label: LABEL,
	},
	since: "2026-12-16T11:00:00.000Z",
	person: "Try the count on the home page.",
	noticeKind: "important",
};

describe("a change found on trunk that nobody said landed", () => {
	it("is said landed, untold, at the time it merged, and its session told", async () => {
		merged();
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([
			{
				at: new Date(MERGED_AT).toISOString(),
				ref: "widgets#7",
				what: "Count the Widgets Twice",
				person: UNTOLD_LINE,
				undo: `git revert -m 1 ${COMMIT}`,
				untold: true,
				url: PULL,
				commit: COMMIT,
				onto: "main",
			},
		]);
		expect(told).toHaveLength(1);
		expect(told[0]).toContain("nobody said it landed");
	});

	it("is said once, however many passes follow", async () => {
		merged();
		const first = passing();
		await sayUntold(first.pass);
		const second = passing();

		await sayUntold(second.pass);

		expect(second.landings).toEqual([]);
		expect(second.told).toEqual([]);
	});

	// Its own machine says it landed; said from every machine that reads
	// its file, one landing would be told as many times as it has readers.
	it("is never said from here where another machine said it proposed the change", async () => {
		merged({}, saidElsewhereBeside(dir));
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect([
			ownChanges(dir, QUEST).map((one) => [one.url, one.stands?.onTrunk]),
			landings,
			told,
		]).toEqual([[[PULL, true]], [], []]);
	});

	it("is left unsaid until ten minutes have passed since it merged", async () => {
		merged({ mergedAt: NOON - 9 * MINUTE });
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([]);
		expect(told).toEqual([]);
	});

	it("is not said where a session's merge said it landed", async () => {
		merged();
		const said = sayLanded(createEventBus(), {
			ref: "widgets#7",
			what: "Count the Widgets Twice",
			person: "Try the count on the home page.",
			url: `${PULL}/`,
		});
		await keepLanding(history, kept(said, { session: QUEUER }), NOON);
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([]);
		expect(told).toEqual([]);
	});

	it("is not said where review_offer made its merge commit on another machine", async () => {
		merged({ byTool: true });
		const { pass, landings } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([]);
	});
});

// Where review_offer merge failed of a change and the shell let that
// one merge through, the untold landing says so, so a tool that
// fails often is counted as the tool's to mend.
describe("a change merged in the shell after the tool's merge of it failed", () => {
	const paths = () => ({ paths: { looks: join(root, "mesh", "looks") } });

	it("is said untold, by the tool's fault", async () => {
		merged();
		keepFaultRoad(paths() as never, {
			owner: "Acme",
			repo: "widgets",
			number: 7,
		});
		const { pass, landings } = passing();

		await sayUntold(pass);

		expect(landings).toMatchObject([
			{ ref: "widgets#7", untold: true, byFault: true },
		]);
	});

	it("marks no change but the one that was let through", async () => {
		merged();
		keepFaultRoad(paths() as never, {
			owner: "acme",
			repo: "widgets",
			number: 8,
		});
		const { pass, landings } = passing();

		await sayUntold(pass);

		expect(landings).toHaveLength(1);
		expect(landings[0]).not.toHaveProperty("byFault");
	});
});

describe("a queued change whose landing a session kept a line for", () => {
	it("is said with that line where the session has ended, and the note goes", async () => {
		merged();
		keepQueuedIn(queuedFile(QUEUER), [NOTE]);
		const { pass, landings, told } = passing([READER]);

		await sayUntold(pass);

		expect(landings).toEqual([
			{
				at: new Date(MERGED_AT).toISOString(),
				ref: "widgets#7",
				what: "Count the Widgets Twice",
				person: "Try the count on the home page.",
				noticeKind: "important",
				undo: `git revert -m 1 ${COMMIT}`,
				url: PULL,
				commit: COMMIT,
				onto: "main",
			},
		]);
		expect(told, "its own line was said, so nothing is left to tell").toEqual(
			[],
		);
		expect(queuedIn(queuedFile(QUEUER))).toEqual([]);
	});

	it("is left for the session that keeps the note while it still runs", async () => {
		merged();
		keepQueuedIn(queuedFile(QUEUER), [NOTE]);
		const { pass, landings } = passing([READER, QUEUER]);

		await sayUntold(pass);

		expect(landings).toEqual([]);
		expect(queuedIn(queuedFile(QUEUER))).toEqual([NOTE]);
	});

	// Each judging reads the machine's landings and every session's
	// notes, so a change left to a session that still runs isn't read
	// again each tick: that session settles its note every five minutes.
	it("is said by a later pass once that session has ended, five minutes on", async () => {
		merged();
		keepQueuedIn(queuedFile(QUEUER), [NOTE]);
		await sayUntold(passing([READER, QUEUER]).pass);
		const soon = passing([READER]);
		const later = passing([READER]);

		await sayUntold({ ...soon.pass, now: NOON + LEFT_FOR_MS - 1 });
		expect(soon.landings, "not read again so soon").toEqual([]);
		await sayUntold({ ...later.pass, now: NOON + LEFT_FOR_MS });

		expect(later.landings.map((one) => one.person)).toEqual([
			"Try the count on the home page.",
		]);
	});
});

describe("a change a keeper's loop merged for its writer", () => {
	// No note of this machine's is in hand: the line came with the
	// merge commit, so a session of the quest on any machine says it.
	it("is said with the line the loop copied, and its session is told nothing", async () => {
		merged({
			byLoop: { person: "The writer's own line.", noticeKind: "interest" },
		});
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([
			expect.objectContaining({
				person: "The writer's own line.",
				noticeKind: "interest",
				undo: `git revert -m 1 ${COMMIT}`,
			}),
		]);
		expect(landings[0]).not.toHaveProperty("untold");
		expect(told, "nothing is left for its reply to say").toEqual([]);
	});

	it("is said untold as the loop's where no line came with it, and its session told", async () => {
		merged({ byLoop: {} });
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings).toEqual([
			expect.objectContaining({
				person: UNTOLD_LINE,
				untold: true,
				byLoop: true,
			}),
		]);
		expect(told, "its reply says what the line would have").toHaveLength(1);
	});
});

// A done file names a carried change, and a fenced command can write
// one: its title stands on their list only where their own account
// wrote the change in a repository of its own, and its session is
// told its name alone, always.
describe("a change a carry brought here that merged after it came", () => {
	/** The change as `stands` says, carried in a minute before it merged. */
	function carriedIn(stands: Partial<Stands>): void {
		merged(stands);
		const [change] = ownChanges(dir, QUEST);
		keepCarried(change?.file ?? "", MERGED_AT - MINUTE);
	}

	it("is said by its title where it is their own account's own, its session told its name alone", async () => {
		carriedIn({ author: "acme", own: true });
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings.map((one) => one.what)).toEqual([
			"Count the Widgets Twice",
		]);
		expect(told).toHaveLength(1);
		expect(told[0]).toContain("widgets#7, widgets#7 merged, which");
		expect(told[0]).not.toContain("Count the Widgets Twice");
	});

	it("is said by its name alone, to their list and its session, where another account wrote it", async () => {
		carriedIn({ author: "others" });
		const { pass, landings, told } = passing();

		await sayUntold(pass);

		expect(landings.map((one) => one.what)).toEqual(["widgets#7 merged"]);
		expect(told).toHaveLength(1);
		expect(told[0]).toContain("widgets#7, widgets#7 merged, which");
	});
});
