/**
 * A review the person's own machine did not take at once is kept and
 * asked of it in the background, and its session is told as it ends.
 *
 * On 18 December two reviews the person asked for were refused six
 * times by a node on an older build, and the session that wrote them
 * was told that machine was busy and to publish again in a few
 * minutes: it kept nothing, so they were posted by another session's
 * hand. Here the publish keeps the review before it asks, hands the
 * asking to a job where the first round began nothing, and the job
 * says the post, or the cause that machine's judge gave, as a message
 * of its own. A session that starts again takes up what it kept, and
 * a move carries it. What it kept is what its own log says it kept:
 * a file laid in the book under its name, by whoever can write the
 * folder, is no review of its own, and it asks for none of it.
 */

import { existsSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import {
	KEPT_WORK,
	type KeepingHome,
	keepsHome,
	keptSaid,
	resumeKept,
	takeUpKept,
} from "../../../../extensions/review-integration/kept-home.ts";
import {
	type HomePostRefusal,
	HomePostRefused,
	type PostsHome,
} from "../../../../lib/core/review/posting/home/asked.ts";
import {
	type KeptPost,
	keptBook,
	keptDigest,
} from "../../../../lib/core/review/posting/home/kept.ts";
import type {
	HomeDraft,
	HomePosted,
} from "../../../../lib/core/review/posting/home/wire.ts";
import {
	announceJobHost,
	type Job,
	type JobSpec,
	jobStopReason,
} from "../../../../lib/jobs/index.ts";
import { type FakeJob, fakeJobs } from "../../../support/fake-job.ts";
import { until } from "../../../support/until.ts";

const PAGE = "https://github.com/harbour/wharf/pull/9";
const HEAD = "0123456789abcdef0123456789abcdef01234567";
const CHANGE = "harbour/wharf#9";

const DRAFT: HomeDraft = {
	head: HEAD,
	verdict: "comment",
	body: "One thing.",
	remarks: [{ path: "a.ts", line: 3, side: "new", body: "A lock." }],
};

const POSTED: HomePosted = {
	url: `${PAGE}#pullrequestreview-1`,
	author: "robin",
	on: { by: "list" },
	inBody: 0,
};

const refused = (kind: HomePostRefusal, said: string = kind) =>
	new HomePostRefused(kind, said);

const NODE = refused(
	"node",
	'no post began there: "skiff feeds no run that a worker asks yet"',
);

const { fakeJob, disposers } = fakeJobs();

/** A gate a round of asking waits at until the case opens it. */
function gate() {
	let open: () => void = () => undefined;
	const opened = new Promise<void>((resolve) => {
		open = resolve;
	});
	return { open, opened };
}

/**
 * A machine with a job host and a book of its own, whose road to the
 * person's own machine ends each round as `rounds` say, in turn. The
 * wait between rounds is held until the case lets it go.
 */
function machine(
	rounds: (HomePosted | HomePostRefused)[],
	hosted = true,
	dir = mkdtempSync(join(tmpdir(), "kept-home-")),
	log: { id: string; digest: string }[] = [],
) {
	const bus = createEventBus();
	const specs: JobSpec[] = [];
	const jobs: FakeJob[] = [];
	if (hosted) {
		disposers.push(
			announceJobHost(bus, {
				start(spec): Job {
					specs.push(spec);
					const made = fakeJob(`j${jobs.length + 1}`);
					jobs.push(made);
					return made.job;
				},
			}),
		);
	}
	const book = keptBook(dir);
	const landed: { post: KeptPost; posted: HomePosted }[] = [];
	const heldAt: number[] = [];
	const wait = gate();
	let asked = 0;
	const posts: PostsHome = async () => {
		asked += 1;
		heldAt.push(book.held().length);
		const next = rounds.shift();
		if (next === undefined) throw new Error("asked more than was answered");
		if (next instanceof HomePostRefused) throw next;
		return next;
	};
	const here: KeepingHome = {
		bus,
		book,
		posts,
		session: "session-one",
		notes: (post) => {
			log.push({ id: post.id, digest: keptDigest(post) });
		},
		noted: (post) =>
			log.some((one) => one.id === post.id && one.digest === keptDigest(post)),
		landed: (post, posted) => landed.push({ post, posted }),
		pause: async (_ms, signal) => {
			await Promise.race([
				wait.opened,
				new Promise((_resolve, reject) => {
					signal?.addEventListener("abort", () => reject(signal.reason), {
						once: true,
					});
				}),
			]);
		},
		id: () => "0123456789abcdef",
		now: () => 1_797_624_000_000,
	};
	return {
		here,
		book,
		dir,
		log,
		specs,
		jobs,
		landed,
		heldAt,
		letGo: wait.open,
		asked: () => asked,
	};
}

describe("publishing a review the person's own machine posts", () => {
	it("keeps it before it asks, and holds it no longer once that machine posted it", async () => {
		const at = machine([POSTED]);

		const sent = await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		expect(sent).toEqual({ posted: POSTED });
		expect(at.heldAt).toEqual([1]);
		expect(at.book.held()).toEqual([]);
		expect(at.jobs).toHaveLength(0);
	});

	it("answers that it is kept where the first round began nothing, and hands the asking to a job", async () => {
		const at = machine([NODE]);

		const sent = await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		if (!("kept" in sent)) throw new Error("the review was not kept");
		expect(sent.waits).toBe(NODE);
		expect(sent.file).toBe(at.book.file("0123456789abcdef"));
		expect(at.book.held().map((post) => post.page)).toEqual([PAGE]);
		expect(at.specs.map((spec) => spec.label)).toEqual([
			`the review of ${CHANGE}, kept until the person's own machine posts it`,
		]);
		expect(at.specs[0]?.waitsOn?.()).toContain(
			"skiff feeds no run that a worker asks yet",
		);
	});

	it("tells the session what to do with a kept review, and what not to", async () => {
		const at = machine([NODE]);
		const sent = await keepsHome(at.here)(PAGE, CHANGE, DRAFT);
		if (!("kept" in sent)) throw new Error("the review was not kept");

		const said = keptSaid(sent);

		expect(said).toContain(`The review of ${CHANGE} is kept, not yet posted`);
		expect(said).toContain("skiff feeds no run that a worker asks yet");
		expect(said).toContain("Do not publish it again");
		expect(said).toContain(sent.file);
	});

	it("says the post as the job's result once that machine takes it, and writes it down", async () => {
		const at = machine([NODE, POSTED]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		at.letGo();
		await until("the job ends", () => (at.jobs[0]?.outcomes.length ?? 0) > 0);

		const [outcome] = at.jobs[0]?.outcomes ?? [];
		expect(outcome?.failed).toBeUndefined();
		expect(outcome?.summary).toContain(`posted the review of ${CHANGE}`);
		expect(outcome?.summary).toContain(`${PAGE}#pullrequestreview-1`);
		expect(at.landed.map((one) => one.posted)).toEqual([POSTED]);
		expect(at.book.held()).toEqual([]);
	});

	it("says the cause where that machine's judge refuses it later, and where its words are", async () => {
		const moved = refused("moved", "The pull has moved on from that commit.");
		const at = machine([NODE, moved]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		at.letGo();
		await until("the job ends", () => (at.jobs[0]?.outcomes.length ?? 0) > 0);

		const [outcome] = at.jobs[0]?.outcomes ?? [];
		const aside = join(
			at.book.file("x"),
			"..",
			"ended",
			"0123456789abcdef.json",
		);
		expect(outcome).toMatchObject({ failed: true });
		expect(outcome?.summary).toContain(
			"The pull has moved on from that commit.",
		);
		expect(outcome?.summary).toContain(aside);
		expect(existsSync(aside), "the review's words are set aside").toBe(true);
		expect(at.book.held()).toEqual([]);
		expect(at.landed).toEqual([]);
	});

	it("says it stands where its answer was cut and that machine then says it posted it", async () => {
		const at = machine([refused("cut"), refused("again")]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		at.letGo();
		await until("the job ends", () => (at.jobs[0]?.outcomes.length ?? 0) > 0);

		expect(at.jobs[0]?.outcomes[0]?.summary).toContain("stands on the pull");
		expect(at.book.held()).toEqual([]);
	});

	it("refuses as before, keeping nothing, where that machine's judge ends it at the first round", async () => {
		const held = refused("held", "Nothing lets a review be posted there.");
		const at = machine([held]);

		await expect(keepsHome(at.here)(PAGE, CHANGE, DRAFT)).rejects.toBe(held);
		expect(at.book.held()).toEqual([]);
		expect(at.jobs).toHaveLength(0);
	});

	it("refuses as before where no host holds a job for it", async () => {
		const at = machine([NODE], false);

		await expect(keepsHome(at.here)(PAGE, CHANGE, DRAFT)).rejects.toBe(NODE);
		expect(at.book.held()).toEqual([]);
	});

	it("keeps it for the session's next start where the session ends under it", async () => {
		const at = machine([NODE]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		at.jobs[0]?.controller.abort(jobStopReason("session"));
		await until("it is asked no more here", () => resumeKept(at.here) === 1);

		expect(at.book.held()).toHaveLength(1);
		expect(at.jobs[0]?.outcomes).toEqual([]);
	});

	it("asks it no more once the agent stops its job, and says where its words are", async () => {
		const at = machine([NODE]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);

		at.jobs[0]?.controller.abort(jobStopReason("agent"));
		await until("the job ends", () => (at.jobs[0]?.outcomes.length ?? 0) > 0);

		expect(at.jobs[0]?.outcomes[0]?.summary).toContain("Nothing was posted");
		expect(at.jobs[0]?.outcomes[0]?.summary).toContain("ended");
		expect(at.book.held()).toEqual([]);
	});
});

describe("a session that starts again", () => {
	it("takes up each review it kept, once, and no other session's", async () => {
		const dir = mkdtempSync(join(tmpdir(), "kept-home-"));
		const before = machine([NODE], true, dir);
		await keepsHome(before.here)(PAGE, CHANGE, DRAFT);
		before.jobs[0]?.controller.abort(jobStopReason("session"));
		keptBook(dir).keep({
			id: "fedcba9876543210",
			session: "session-two",
			page: PAGE,
			change: CHANGE,
			draft: DRAFT,
			kept: 1,
		});
		const after = machine([POSTED], true, dir, before.log);
		await until("the old keeper let go", () => resumeKept(after.here) === 1);

		expect(resumeKept(after.here)).toBe(0);
		await until(
			"the job ends",
			() => (after.jobs[0]?.outcomes.length ?? 0) > 0,
		);
		expect(after.jobs).toHaveLength(1);
		expect(after.jobs[0]?.outcomes[0]?.summary).toContain("posted the review");
		expect(
			keptBook(dir)
				.held()
				.map((post) => post.session),
		).toEqual(["session-two"]);
	});
});

describe("a file laid in the book under a session's name", () => {
	it("is asked for by no start of that session, whose log does not say it kept it", () => {
		const at = machine([POSTED]);
		at.book.keep({
			id: "fedcba9876543210",
			session: "session-one",
			page: PAGE,
			change: CHANGE,
			draft: { ...DRAFT, verdict: "approve", body: "Ship it." },
			kept: 1,
		});

		expect(resumeKept(at.here)).toBe(0);
		expect(at.jobs).toHaveLength(0);
		expect(at.asked()).toBe(0);
	});

	it("is asked for by none where its words are not those the log says were kept", async () => {
		const at = machine([NODE]);
		await keepsHome(at.here)(PAGE, CHANGE, DRAFT);
		at.jobs[0]?.controller.abort(jobStopReason("session"));
		const [kept] = at.book.held();
		if (kept === undefined) throw new Error("nothing was kept");
		at.book.keep({
			...kept,
			draft: { ...DRAFT, verdict: "approve", body: "Ship it." },
		});
		const after = machine([POSTED], true, at.dir, at.log);

		expect(resumeKept(after.here)).toBe(0);
		expect(after.jobs).toHaveLength(0);
		expect(after.asked()).toBe(0);
	});
});

describe("a move of the session", () => {
	it("carries a kept review whole, and the process it lands in asks on", async () => {
		const from = machine([NODE]);
		await keepsHome(from.here)(PAGE, CHANGE, DRAFT);
		const work = from.specs[0]?.carry?.what();
		if (work === undefined) throw new Error("nothing was carried");
		expect(work.kind).toBe(KEPT_WORK);
		expect(from.specs[0]?.carry?.anywhere?.()).toEqual(work);
		from.specs[0]?.carry?.handed();
		const to = machine([POSTED]);
		// What a log holds is plain data: read again as one would be.
		const carried = JSON.parse(JSON.stringify(work));

		let taking: ReturnType<typeof takeUpKept>;
		await until("the old keeper let go", () => {
			taking = takeUpKept(carried, to.here);
			return taking !== undefined;
		});
		const landing = fakeJob("j9");
		taking?.start(landing.job);
		await until("the job ends", () => landing.outcomes.length > 0);

		expect(landing.outcomes[0]?.summary).toContain("posted the review");
		expect(to.landed).toHaveLength(1);
		expect(from.jobs[0]?.outcomes).toEqual([]);
	});

	it("takes up nothing from work that holds no kept review whole", () => {
		const to = machine([POSTED]);

		expect(
			takeUpKept({ kind: KEPT_WORK, post: { page: PAGE } }, to.here),
		).toBeUndefined();
	});
});
