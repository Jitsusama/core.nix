/**
 * `review_offer update` brings the person's own open pull's branch up
 * from its base, and where the host refuses this machine by its
 * address the machine that made this one is asked to.
 *
 * On 17 December a session on such a machine ran the host's CLI for
 * the update in its shell, was refused, and the person's steward ran
 * it by hand from another machine.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { runUpdate } from "../../../../extensions/review-integration/tools/offer-update.ts";
import { updatedWritten } from "../../../../lib/core/review/posting/home/update.ts";
import type { HomeRoad } from "../../../../lib/core/web/at-home.ts";
import {
	activate,
	type ExecAnswers,
	HEADLESS,
	toolNamed,
} from "../../support/review-extension.ts";

const PAGE = "https://github.com/harbour/quay/pull/7";
const HEAD = "0123456789abcdef0123456789abcdef01234567";

/** A host that answers this machine: ada's own open pull, and its update. */
const ANSWERS: ExecAnswers = {
	"update-branch": { stdout: "{}" },
	"harbour/quay/pulls/7": {
		stdout: JSON.stringify({
			number: 7,
			title: "Moor the skiff",
			state: "open",
			user: { login: "ada" },
			base: { ref: "main" },
			head: { ref: "ada/moor", sha: HEAD },
			html_url: PAGE,
		}),
	},
	"api user": { stdout: JSON.stringify({ login: "ada" }) },
};

/** What the host's CLI says where an owner lists the addresses it answers. */
const MACHINE_REFUSED =
	"gh: the `harbour` organization has an IP allow list enabled, and your IP address is not permitted to access this resource. (HTTP 403)";

/** A host that refuses this machine whatever it is asked of the owner. */
const REFUSES: ExecAnswers = {
	"api user": { stdout: JSON.stringify({ login: "ada" }) },
	"harbour/quay": { code: 1, stderr: MACHINE_REFUSED },
};

afterEach(() => vi.unstubAllEnvs());

/** The text a tool answered with. */
function said(answer: unknown): string {
	const { content } = answer as { content: { text?: string }[] };
	return content.map((part) => part.text ?? "").join("\n");
}

/** `review_offer update` of the pull, on a machine whose host says `answers`. */
function session(answers: ExecAnswers) {
	// No worker socket: a case that asks another machine would
	// otherwise ask this machine's real node.
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", "");
	const stub = activate(answers);
	const update = async () =>
		said(
			await toolNamed(stub, "review_offer").execute(
				"x",
				{ action: "update", change: PAGE },
				undefined,
				undefined,
				HEADLESS,
			),
		);
	const puts = () => stub.commands.filter((words) => words.includes("PUT"));
	return { stub, update, puts };
}

describe("review_offer update", () => {
	it("asks the host to bring the branch up, at the head it read", async () => {
		const { update, puts } = session(ANSWERS);

		const answer = await update();

		expect(answer).toContain("is being brought up from its base by the host");
		expect(answer).toContain(`It stood at ${HEAD}`);
		expect(answer).not.toContain("person's own machine");
		expect(puts()).toEqual([
			[
				"gh",
				"api",
				"-X",
				"PUT",
				"repos/harbour/quay/pulls/7/update-branch",
				"-f",
				`expected_head_sha=${HEAD}`,
			],
		]);
	});

	it("asks the host for nothing on a pull another wrote, and says why", async () => {
		const { update, puts } = session({
			...ANSWERS,
			"api user": { stdout: JSON.stringify({ login: "robin" }) },
		});

		const answer = await update();

		expect(answer).toContain("was not brought up: ada wrote");
		expect(answer).toContain("Nothing was changed.");
		expect(puts()).toEqual([]);
	});

	it("asks the machine that made this one where the host refuses this one", async () => {
		const { stub } = session(REFUSES);
		const asked: (readonly string[])[] = [];
		const road: HomeRoad = {
			home: async () => "kestrel",
			acts: async (words) => {
				asked.push(words);
				return {
					code: 0,
					stdout: updatedWritten({ was: HEAD, upToDate: false }),
					stderr: "",
				};
			},
		};

		const answer = said(
			await runUpdate(
				stub.pi as never,
				{ change: PAGE },
				HEADLESS as never,
				undefined,
				{},
				road,
			),
		);

		expect(answer).toContain(
			"asked from the person's own machine (kestrel), since the host refuses this one",
		);
		expect(answer).toContain("no checkout here holds it until it is fetched");
		expect(asked).toEqual([
			["act", "pull-update", "--on", "kestrel", "--", PAGE],
		]);
	});

	it("says there is no road on a machine no machine made", async () => {
		const { update } = session(REFUSES);

		const answer = await update();

		expect(answer).toContain("no machine made this one");
		expect(answer).toContain("Make it from a machine the host answers");
	});

	it("asks no act from a strict session, which is told whom to tell", async () => {
		const { update } = session(REFUSES);
		vi.stubEnv("PI_SANDBOX", "strict");

		const answer = await update();

		expect(answer).toContain("fenced strict");
		expect(answer).toContain("the session that asked for this work");
	});
});
