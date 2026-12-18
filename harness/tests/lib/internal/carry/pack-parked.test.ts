/**
 * A parked session packed where it lies, with no pi started: its log
 * and trees go as a resting session's do, its done file says it lands
 * parked and names what its park kept, and a session that isn't
 * parked, or that can't go whole, is refused with nothing written.
 */

import {
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	truncateSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	addPendingWarm,
	writeWarmingCarry,
} from "../../../../lib/internal/cache/warming-carry.ts";
import { doneFileOf } from "../../../../lib/internal/carry/handover.ts";
import {
	type PackingParked,
	packParked,
} from "../../../../lib/internal/carry/pack-parked.ts";
import type { ParkedFrom } from "../../../../lib/internal/carry/parked-along.ts";
import type { QuestHere } from "../../../../lib/internal/carry/quest-here.ts";
import type { RestLine } from "../../../../lib/internal/carry/rest.ts";
import { stagingOf } from "../../../../lib/internal/carry/stage.ts";
import type { Parked } from "../../../../lib/internal/session/park-marker.ts";
import {
	bareOrigin,
	cloneAt,
	commit,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";
import { QUEST, questHere, restingHome, written } from "./support/resting.ts";

const PARKED = "01a19111-parked";
const OTHER = "01a19111-resting";
const PARKED_AT = "2026-12-18T14:40:00.000Z";
const NOW = Date.parse("2026-12-18T15:00:00.000Z");

const made: string[] = [];
afterEach(() => removeAll(made));

/** A session's log in a folder of its own, a line long. */
function logOf(id: string): string {
	const file = join(folder(made, "sessions"), `2026-12-18_${id}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id })}\n`);
	return file;
}

/** The marker a parking pi left for {@link PARKED}. */
function marker(file: string, cwd: string): Parked {
	return {
		session: PARKED,
		sessionFile: file,
		cwd,
		addresses: ["PARKD1"],
		quest: QUEST,
		parkedAt: PARKED_AT,
		afterMs: 120_000,
		pid: 4242,
		wake: "/run/held/abc.wake",
		boot: "boot-1",
	};
}

/** Lays {@link PARKED}'s cache carry saying `request`, written ten minutes ago. */
function warmed(from: ParkedFrom, request: string): string {
	writeWarmingCarry(from.warming, {
		sessionId: PARKED,
		payload: { messages: [request] },
		headers: {},
		provider: "anthropic",
		modelId: "claude",
		at: NOW - 660_000,
		refreshedAt: NOW - 600_000,
		warms: 1,
		drawsOn: null,
	});
	const lay = join(from.warming, `${PARKED}.json.gz`);
	utimesSync(lay, (NOW - 600_000) / 1000, (NOW - 600_000) / 1000);
	return lay;
}

/**
 * A home where {@link PARKED} rests parked holding the tree `app`,
 * with a cache carry and a warm sent while it slept, {@link OTHER}
 * rests holding `lib`, and the hypha lists `docs` as its own; `over`
 * changes what the pack is given.
 */
async function parkedHome(over: Partial<PackingParked> = {}) {
	const { home, trees, into } = await restingHome(made, "app", "lib", "docs");
	const [app, lib, docs] = [trees.app ?? "", trees.lib ?? "", trees.docs ?? ""];
	const file = logOf(PARKED);
	const state = folder(made, "state");
	const from: ParkedFrom = {
		warming: join(state, "warming"),
		pending: join(state, "warming-pending"),
		claims: join(state, "warming-claims"),
		flow: join(state, "fallow"),
		now: () => NOW,
	};
	const lay = warmed(from, "the last request, as sent");
	addPendingWarm(from.pending, PARKED, { warm: 2, sentAt: NOW - 1000 });
	const here: QuestHere = questHere({
		resting: [
			{ id: PARKED, cwd: app, file },
			{ id: OTHER, cwd: lib, file: logOf(OTHER) },
		],
		sessions: new Set([PARKED, OTHER]),
		held: [
			{ path: app, sessions: [PARKED] },
			{ path: lib, sessions: [OTHER] },
		],
		trees: [docs],
	});
	const said: RestLine[] = [];
	const packing: PackingParked = {
		exec,
		into,
		home,
		here,
		session: PARKED,
		hypha: false,
		marker: marker(file, app),
		from,
		fence: "fence",
		say: (line) => said.push(line),
		clock: { now: () => 0 },
		timed: () => undefined,
		trees: join(home, "trees"),
		...over,
	};
	const scratch = join(into, "..", "..");
	return { packing, into, said, app, lib, docs, from, lay, scratch };
}

/** Leaves a done file under {@link PARKED}'s name in `into`, saying `said` of itself. */
function doneLeft(into: string, said: Record<string, unknown>): void {
	mkdirSync(into, { recursive: true });
	writeFileSync(
		doneFileOf(into, PARKED),
		JSON.stringify({
			session: PARKED,
			quest: QUEST,
			cwd: "~",
			trees: [],
			...said,
		}),
	);
}

/** What `into` holds, or nothing where it was never made. */
const held = (into: string): string[] =>
	existsSync(into) ? readdirSync(into).sort() : [];

/** Each line the pack said it failed by. */
const failures = (said: readonly RestLine[]): string[] =>
	said.flatMap((line) => (line.kind === "failed" ? [line.why] : []));

/** The done file's `parked`, as it names the park's files. */
const parkOf = (into: string) =>
	written(doneFileOf(into, PARKED)).parked as {
		warm: string;
		warmBytes: number;
		pendingWarms: string;
	};

describe("a parked session packed with no pi", () => {
	it("goes with its log, its tree and its scratch, its done file saying it lands parked", async () => {
		const { packing, into, scratch, lay } = await parkedHome();
		mkdirSync(scratch, { recursive: true });
		writeFileSync(join(scratch, "notes.md"), "read it\n");

		const whole = await packParked(packing);

		const done = written(doneFileOf(into, PARKED));
		expect(whole, "the pack was whole").toBe(true);
		expect(done.landsParked, "the landing parks it").toBe(true);
		expect(done.parked, "with what its park kept").toEqual({
			addresses: ["PARKD1"],
			parkedAt: PARKED_AT,
			afterMs: 120_000,
			wake: "/run/held/abc.wake",
			warm: `${PARKED}.warm.json.gz`,
			warmBytes: readFileSync(lay).length,
			pendingWarms: `${PARKED}.warms-pending.jsonl`,
			pendingWarmsBytes: expect.any(Number),
		});
		expect(done.sessionFile, "its log is named").toBeTypeOf("string");
		expect(done.fence, "it lands in the fence it ran in").toBe("fence");
		expect(
			(done.scratch as { files?: number }).files,
			"its hypha's scratch goes with it, the one file in it",
		).toBe(1);
		expect(
			(done.trees as readonly unknown[]).length,
			"and the tree it holds",
		).toBe(1);
	});

	it("places its cache carry and its pending warms beside the done file, as they lay", async () => {
		const { packing, into, lay, from } = await parkedHome();

		await packParked(packing);

		const park = parkOf(into);
		expect(
			readFileSync(join(into, park.warm)).equals(readFileSync(lay)),
			"the carry byte for byte",
		).toBe(true);
		expect(
			readFileSync(join(into, park.pendingWarms), "utf8"),
			"and each warm sent while it slept",
		).toBe(readFileSync(join(from.pending, `${PARKED}.jsonl`), "utf8"));
		expect(existsSync(lay), "the pack removes nothing here").toBe(true);
	});

	it("stages beside the scratches as every carry does, and leaves nothing staged", async () => {
		const { packing, into, scratch } = await parkedHome();

		const whole = await packParked(packing);

		expect(whole, "the pack was whole").toBe(true);
		expect(held(stagingOf(into)), "no staging folder is left").toEqual([]);
		expect(
			existsSync(join(scratch, "tmp")),
			"and nothing was made in the hypha's temporary folder",
		).toBe(false);
	});

	it("leaves the hypha's other session, its own trees and its earlier done file where the hypha's work isn't asked for", async () => {
		const { packing, into } = await parkedHome({ hypha: false });
		mkdirSync(into, { recursive: true });
		const earlier = JSON.stringify({
			session: QUEST,
			quest: QUEST,
			cwd: "~",
			trees: [{ path: "~/src/docs", bundle: "docs.bundle" }],
			at: "2026-12-18T14:00:00.000Z",
		});
		writeFileSync(doneFileOf(into, QUEST), earlier);
		writeFileSync(join(into, "docs.bundle"), "an earlier carry's\n");

		await packParked(packing);

		expect(
			existsSync(doneFileOf(into, OTHER)),
			"the session resting beside it stays",
		).toBe(false);
		expect(
			readFileSync(doneFileOf(into, QUEST), "utf8"),
			"the hypha's earlier done file stands as it was",
		).toBe(earlier);
		expect(
			existsSync(join(into, "docs.bundle")),
			"with the bundle it names",
		).toBe(true);
	});

	it("takes the hypha's other session and its own trees where the hypha's work is asked for", async () => {
		const { packing, into } = await parkedHome({ hypha: true });

		const whole = await packParked(packing);

		expect(whole, "the carry was whole").toBe(true);
		expect(
			written(doneFileOf(into, OTHER)).landsParked,
			"the resting session goes, and says nothing of a park",
		).toBeUndefined();
		expect(
			(written(doneFileOf(into, QUEST)).trees as readonly unknown[]).length,
			"the hypha's own tree goes under its own done file",
		).toBe(1);
	});

	it("writes the hypha's own done file before the session's, which its node's wait ends on", async () => {
		const { packing, into } = await parkedHome({ hypha: true });
		const sessionsWasThere: boolean[] = [];
		const files: string[] = [];

		const whole = await packParked({
			...packing,
			say: (line) => {
				// Said once the hypha's own done file is written.
				if (line.kind === "tree" && line.under === QUEST) {
					sessionsWasThere.push(existsSync(doneFileOf(into, PARKED)));
				}
				if (line.kind === "done") files.push(...line.files);
			},
		});

		expect(whole, "all of it went").toBe(true);
		expect(
			sessionsWasThere,
			"the session's done file wasn't there when the hypha's own was written",
		).toEqual([false]);
		expect(files.at(-1), "and the session's is the last written").toBe(
			doneFileOf(into, PARKED),
		);
	});

	it("packs again when asked again, taking what its cache carry and its scratch hold since", async () => {
		const { packing, into, from, scratch } = await parkedHome();
		await packParked(packing);
		const placed = readFileSync(join(into, parkOf(into).warm));
		const lay = warmed(from, "a later request, warmed since");
		writeFileSync(join(scratch, "since.md"), "written since\n");

		const again = await packParked(packing);

		expect(again, "the second ask is whole too").toBe(true);
		expect(
			readFileSync(join(into, parkOf(into).warm)).equals(placed),
			"the carry beside the done file is no longer the first's",
		).toBe(false);
		expect(
			readFileSync(join(into, parkOf(into).warm)).equals(readFileSync(lay)),
			"it is the carry as it lies now",
		).toBe(true);
		expect(
			(written(doneFileOf(into, PARKED)).scratch as { files?: number }).files,
			"and its scratch goes with what was written since",
		).toBe(1);
	});

	// A fenced command of the hypha writes the handover and reads the
	// marker: a done file saying this very park may be nobody's pack.
	it("believes no done file that says this very park, and packs the session over it", async () => {
		const { packing, into } = await parkedHome();
		doneLeft(into, {
			landsParked: true,
			parked: { addresses: ["FORGED"], parkedAt: PARKED_AT },
		});

		const whole = await packParked(packing);

		const done = written(doneFileOf(into, PARKED));
		expect(whole, "it was packed").toBe(true);
		expect(
			done.sessionFile,
			"its log went, which the file named none of",
		).toBeTypeOf("string");
		expect(
			(done.trees as readonly unknown[]).length,
			"with the tree it holds",
		).toBe(1);
		expect(
			(done.parked as { addresses: string[] }).addresses,
			"and the done file is the pack's own",
		).toEqual(["PARKD1"]);
	});

	it("takes a hidden name below its scratch's top, which every machine that lands a session parked lays", async () => {
		const { packing, into, scratch, said } = await parkedHome();
		mkdirSync(join(scratch, "notes"), { recursive: true });
		writeFileSync(join(scratch, "notes", ".keep"), "");
		writeFileSync(join(scratch, "notes", "read.md"), "read it\n");

		const whole = await packParked(packing);

		expect(whole, `the pack was whole: ${failures(said).join("; ")}`).toBe(
			true,
		);
		expect(
			(written(doneFileOf(into, PARKED)).scratch as { files?: number }).files,
			"both files go, the hidden one among them",
		).toBe(2);
	});

	it("goes over a done file an earlier carry left under its name", async () => {
		const { packing, into } = await parkedHome();
		doneLeft(into, { at: "2026-12-17T09:00:00.000Z" });

		const whole = await packParked(packing);

		expect(whole, "it was packed, not passed over").toBe(true);
		expect(
			parkOf(into),
			"and the done file there is this park's",
		).toMatchObject({ parkedAt: PARKED_AT });
	});

	it("goes over a done file of an earlier park of its own", async () => {
		const { packing, into } = await parkedHome();
		const earlier = marker(packing.marker?.sessionFile ?? "", "/work");
		await packParked({
			...packing,
			marker: { ...earlier, parkedAt: "2026-12-18T09:00:00.000Z" },
		});

		const whole = await packParked(packing);

		expect(whole, "it was packed again").toBe(true);
		expect(parkOf(into), "under this park's moment").toMatchObject({
			parkedAt: PARKED_AT,
		});
	});

	it("goes over a file of its done file's name that reads as none", async () => {
		const { packing, into } = await parkedHome();
		mkdirSync(into, { recursive: true });
		writeFileSync(doneFileOf(into, PARKED), '{"session":');

		const whole = await packParked(packing);

		expect(whole, "it was packed").toBe(true);
		expect(
			written(doneFileOf(into, PARKED)).landsParked,
			"and its own done file stands there",
		).toBe(true);
	});
});

describe("a session that can't be packed where it lies", () => {
	it("is refused, with nothing written, where no marker of this boot says it is parked", async () => {
		const { packing, into, said } = await parkedHome({ marker: undefined });

		const whole = await packParked(packing);

		expect(whole, "nothing was packed").toBe(false);
		expect(failures(said), "and it says why, once").toEqual([
			expect.stringMatching(/isn't parked here/u),
		]);
		expect(held(into), "the handover holds nothing").toEqual([]);
	});

	it("is refused where its marker is another session's", async () => {
		const home = await parkedHome();
		const theirs = { ...marker("/store/x.jsonl", "/work"), session: OTHER };

		const whole = await packParked({ ...home.packing, marker: theirs });

		expect(whole, "nothing was packed").toBe(false);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});

	it("is refused where its marker says no moment it parked, which no retiring could tell from a later park", async () => {
		const home = await parkedHome();
		const { parkedAt: _none, ...undated } = marker("/store/x.jsonl", "/work");

		const whole = await packParked({
			...home.packing,
			marker: undated as Parked,
		});

		expect(whole, "nothing was packed").toBe(false);
		expect(failures(home.said), "and it says why").toEqual([
			expect.stringMatching(/says no moment it parked/u),
		]);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});

	it("is refused, with nothing written, where it doesn't rest: a host keeps it, or it is no session of the hypha's", async () => {
		const home = await parkedHome();
		const awake = questHere({
			...home.packing.here,
			resting: home.packing.here.resting.filter((one) => one.id !== PARKED),
		});

		const whole = await packParked({ ...home.packing, here: awake });

		expect(whole, "nothing was packed").toBe(false);
		expect(failures(home.said), "and it says why").toEqual([
			expect.stringMatching(/doesn't rest here/u),
		]);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});

	it("is refused, with nothing written, where its hypha's scratch holds more than one archive carries", async () => {
		const home = await parkedHome();
		mkdirSync(home.scratch, { recursive: true });
		// Sixty-five mebibytes of nothing: past what one archive takes of a file.
		writeFileSync(join(home.scratch, "heavy.bin"), "");
		truncateSync(join(home.scratch, "heavy.bin"), 65 * 1024 * 1024);

		const whole = await packParked(home.packing);

		expect(whole, "nothing was packed").toBe(false);
		expect(failures(home.said), "one line, naming what would stay").toEqual([
			expect.stringContaining("heavy.bin"),
		]);
		expect(held(home.into), "and nothing lies in the handover").toEqual([]);
	});

	it("is refused, with nothing written, while a neighbour sends the warm of its cache carry", async () => {
		const home = await parkedHome();
		mkdirSync(home.from.claims, { recursive: true });
		const claim = join(
			home.from.claims,
			`${PARKED}.json.gz.${NOW - 600_000}._`,
		);
		writeFileSync(claim, "");
		utimesSync(claim, (NOW - 5_000) / 1000, (NOW - 5_000) / 1000);

		const whole = await packParked(home.packing);

		expect(whole, "the session stays").toBe(false);
		expect(failures(home.said), "one line of why").toEqual([
			expect.stringMatching(/a neighbour is sending the warm/u),
		]);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
		expect(held(stagingOf(home.into)), "and nothing is left staged").toEqual(
			[],
		);
	});

	it("goes whole or not at all: one tree refused and nothing of it is placed", async () => {
		const home = await parkedHome();
		const loose = folder(made, "no-checkout");
		const here = questHere({
			...home.packing.here,
			held: [...home.packing.here.held, { path: loose, sessions: [PARKED] }],
		});

		const whole = await packParked({ ...home.packing, here });

		expect(whole, "the session stays").toBe(false);
		expect(failures(home.said).length, "one line of why").toBe(1);
		expect(
			held(home.into),
			"no done file, no log, no bundle and nothing of its park",
		).toEqual([]);
	});

	it("leaves nothing of its park in the handover where its carry doesn't go", async () => {
		const home = await parkedHome();
		const doubted = questHere({
			...home.packing.here,
			doubt: "a host's roster here couldn't be read",
		});

		const whole = await packParked({ ...home.packing, here: doubted });

		expect(whole, "the session stayed").toBe(false);
		expect(held(home.into), "the handover holds nothing").toEqual([]);
	});
});

describe("a parked session started in a checkout no record of the work tool names", () => {
	/** A checkout of its own under the home's src, the session started in it. */
	async function startedIn(home: Awaited<ReturnType<typeof parkedHome>>) {
		const started = await cloneAt(
			await bareOrigin(made),
			join(home.packing.home, "src", "started"),
		);
		const marked = marker(home.packing.marker?.sessionFile ?? "", started);
		return { started, packing: { ...home.packing, marker: marked } };
	}

	it("is refused, with nothing written, where that checkout holds a commit no remote has, which its own carry would take", async () => {
		const home = await parkedHome();
		const { started, packing } = await startedIn(home);
		await commit(started, "made.txt", "made where it was started\n");

		const whole = await packParked(packing);

		expect(whole, "the session stays for its own carry").toBe(false);
		expect(failures(home.said), "one line, naming the checkout").toEqual([
			expect.stringContaining("holds work of its own"),
		]);
		expect(held(home.into), "and the handover holds nothing").toEqual([]);
	});

	it("is refused where what that checkout holds can't be told without git started in it", async () => {
		const home = await parkedHome();
		// Under home, outside the folders the fence keeps a repository's settings in.
		const loose = await cloneAt(
			await bareOrigin(made),
			join(home.packing.home, "elsewhere", "started"),
		);
		const marked = marker(home.packing.marker?.sessionFile ?? "", loose);

		const whole = await packParked({ ...home.packing, marker: marked });

		expect(whole, "the session stays for its own carry").toBe(false);
		expect(failures(home.said), "one line of why").toEqual([
			expect.stringContaining("can't be told without git started in it"),
		]);
		expect(held(home.into), "and the handover holds nothing").toEqual([]);
	});

	it("is packed where that checkout holds nothing of its own, as its own carry would leave it", async () => {
		const home = await parkedHome();
		const { packing } = await startedIn(home);

		const whole = await packParked(packing);

		expect(whole, JSON.stringify(home.said)).toBe(true);
		expect(
			written(doneFileOf(home.into, PARKED)).landsParked,
			"its done file says it lands parked",
		).toBe(true);
	});
});

describe("a pack asked for its hypha's work from in a fence", () => {
	it("isn't whole where it can't ask whether a pi runs another session of the hypha, and says which", async () => {
		const home = await parkedHome({ hypha: true, unseen: ["01a19111-far"] });

		const whole = await packParked(home.packing);

		expect(whole, "the hypha's rest is left for its own carry").toBe(false);
		expect(failures(home.said), "one line, naming the session").toEqual([
			expect.stringMatching(/session 01a19111-far of this hypha stays here/u),
		]);
		expect(
			written(doneFileOf(home.into, PARKED)).landsParked,
			"the session named still went",
		).toBe(true);
	});

	it("is whole without the hypha's work, whatever else it couldn't ask after", async () => {
		const home = await parkedHome({ hypha: false, unseen: ["01a19111-far"] });

		const whole = await packParked(home.packing);

		expect(whole, "nothing of the hypha's rest was asked of it").toBe(true);
		expect(failures(home.said), "and it says nothing failed").toEqual([]);
	});
});
