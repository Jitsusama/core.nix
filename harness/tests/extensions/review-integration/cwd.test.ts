/**
 * Hosted review calls resolve the caller's checkout, never the host's,
 * and the checkout a call names before the caller's.
 *
 * A change named by its number alone means "in this repository", so
 * only a checkout says whose it is. A session that starts in a folder
 * of its own, as one on a lent machine does, stands in no checkout, and
 * names the one it works in with `repo`. Until 18 December 2026 that
 * name was read for a range and a stack and dropped for a change: the
 * number was asked of the session's folder, nobody claimed it, and the
 * call was refused with advice to map a shape, which gives a number no
 * checkout. Six calls in five sessions met it in a day, four of them
 * naming the checkout.
 */
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { rememberSession } from "../../../extensions/review-integration/engine.ts";
import {
	clearReviewProviders,
	clearTargetBindings,
	type RepoLocator,
	registerReviewProvider,
} from "../../../lib/core/review/index.ts";
import {
	type Host,
	installHost,
	releaseSession,
	withSession,
} from "../../../lib/core/session/index.ts";
import { ownChanges, stubProvider } from "../../support/stub-provider.ts";
import { activate, HEADLESS, toolNamed } from "../support/review-extension.ts";

let root: string;
let removeHost: () => void;
const open = new Set<string>();
beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "review-cwd-"));
	vi.stubEnv("XDG_STATE_HOME", root);
	open.add("a");
	open.add("b");
	const host: Host = {
		kind: "pi-durable",
		key: "review-test",
		owner: { pid: process.pid, startedAt: 1000 },
		holds: (id) => (open.has(id) ? "idle" : undefined),
		env: () => {
			throw new Error("review resolution needs no environment");
		},
		hints: () => ({}),
		close: (id) => {
			open.delete(id);
			releaseSession(id);
		},
		stamp: () => {},
	};
	removeHost = installHost(host);
});
afterEach(() => {
	releaseSession("a");
	releaseSession("b");
	removeHost();
	open.clear();
	rememberSession(undefined);
	clearReviewProviders();
	clearTargetBindings();
	vi.unstubAllEnvs();
	rmSync(root, { recursive: true, force: true });
});

const calls = [
	{ tool: "review", action: "capabilities" },
	{ tool: "review_see", action: "change" },
	{
		tool: "review_say",
		action: "comment",
		body: "Not sent for a local range.",
	},
	{ tool: "review_draft", action: "open" },
	{ tool: "review_offer", action: "ready" },
	{ tool: "review_ask", action: "runs" },
];

describe("review checkout resolution", () => {
	it.each(calls)(
		"$tool uses each hosted conversation's cwd",
		async (params) => {
			const a = join(root, "a");
			const b = join(root, "b");
			const stub = withSession("a", () =>
				activate({
					[`-C ${a} rev-parse --show-toplevel`]: { stdout: `${a}\n` },
					[`-C ${b} rev-parse --show-toplevel`]: { stdout: `${b}\n` },
				}),
			);
			const tool = toolNamed(stub, params.tool);
			const call = (id: string, cwd: string) =>
				withSession(id, () =>
					tool.execute(
						"cwd",
						{ ...params, base: "main", head: "topic" },
						undefined,
						undefined,
						{
							...HEADLESS,
							cwd,
							sessionManager: { getSessionId: () => id },
						},
					),
				);
			await Promise.all([call("a", a), call("b", b)]);

			const probes = stub.commands.filter((argv) =>
				argv.includes("--show-toplevel"),
			);
			expect(probes).toContainEqual([
				"git",
				"-C",
				a,
				"rev-parse",
				"--show-toplevel",
			]);
			expect(probes).toContainEqual([
				"git",
				"-C",
				b,
				"rev-parse",
				"--show-toplevel",
			]);
			expect(
				probes.some((argv) => argv.includes(process.cwd())),
				"no probe reads the process's own folder, only each conversation's checkout",
			).toBe(false);
			open.delete("a");
			releaseSession("a");
			stub.commands.length = 0;

			await call("b", b);

			expect(stub.commands).toContainEqual([
				"git",
				"-C",
				b,
				"rev-parse",
				"--show-toplevel",
			]);
			expect(
				stub.commands.some((argv) => argv.includes(a)),
				"once a's conversation is released, b's call reads nothing of a's checkout",
			).toBe(false);
		},
	);

	it("an explicitly named checkout outranks the conversation cwd", async () => {
		const elsewhere = join(root, "elsewhere");
		const stub = withSession("a", () =>
			activate({
				[`-C ${elsewhere} rev-parse --show-toplevel`]: {
					stdout: `${elsewhere}\n`,
				},
			}),
		);
		await withSession("b", () =>
			toolNamed(stub, "review").execute(
				"explicit",
				{ action: "capabilities", repo: elsewhere },
				undefined,
				undefined,
				{ ...HEADLESS, cwd: join(root, "b") },
			),
		);

		expect(stub.commands).toContainEqual([
			"git",
			"-C",
			elsewhere,
			"rev-parse",
			"--show-toplevel",
		]);
	});
});

/** The folder the session stands in, which is no checkout. */
const STANDING = "/rooms/skiff/session";
/** The checkout the call names. */
const CHECKOUT = "/rooms/skiff/trees/wharf";
const REMOTE = "https://ridge.example/quay/wharf.git";
const WHARF: RepoLocator = { key: "ridge:quay/wharf", localPath: CHECKOUT };

/** What git answers: only the named checkout is a repository. */
const GIT = {
	[`-C ${STANDING} rev-parse`]: { code: 128, stderr: "not a git repository" },
	[`-C ${CHECKOUT} rev-parse --show-toplevel`]: { stdout: `${CHECKOUT}\n` },
	[`-C ${CHECKOUT} config --get-regexp`]: {
		stdout: `remote.origin.url ${REMOTE}\n`,
	},
};

/** What a host was asked to claim, and the repo it was asked in. */
type Asked = { input: string; repo: string | undefined };

/**
 * Register a host that knows its own checkouts by their remote, and
 * takes a bare number only from one of them; what it is asked is kept
 * in `asked`.
 */
function ridge(asked: Asked[]): void {
	registerReviewProvider(
		stubProvider({
			id: "ridge",
			priority: 40,
			claimRepo: (probe) =>
				probe.remoteUrls?.includes(REMOTE) === true ? WHARF : null,
			claimReference: (input, repo) => {
				asked.push({ input, repo: repo?.key });
				return repo !== undefined && /^\d+$/.test(input)
					? {
							provider: "ridge",
							repo,
							id: input,
							label: `quay/wharf#${input}`,
						}
					: null;
			},
			facets: { changes: ownChanges },
		}),
	);
}

/** What a tool answered, as its first block of text. */
function textOf(answer: unknown): string {
	return (answer as { content: { text: string }[] }).content[0]?.text ?? "";
}

/**
 * Call a review tool from the session standing in no checkout, with
 * the host `ridge` registered, and answer what the tool said and what
 * the host was asked.
 */
async function fromNoCheckout(
	tool: string,
	params: Record<string, unknown>,
): Promise<{ text: string; asked: Asked[] }> {
	const asked: Asked[] = [];
	const stub = withSession("a", () => activate(GIT));
	// After activating, so the extension's own providers don't replace it.
	ridge(asked);
	const answer = await withSession("a", () =>
		toolNamed(stub, tool).execute("number", params, undefined, undefined, {
			...HEADLESS,
			cwd: STANDING,
			sessionManager: { getSessionId: () => "a" },
		}),
	);
	return { text: textOf(answer), asked };
}

describe("a change named by its number alone", () => {
	// Each tool that takes both a change and a checkout.
	it.each([
		{ tool: "review", action: "attach" },
		{ tool: "review_see", action: "change" },
		{ tool: "review_offer", action: "ready" },
		{ tool: "review_draft", action: "open" },
		{ tool: "review_ask", action: "runs" },
	])(
		"$tool $action reads it in the checkout the call names",
		async ({ tool, action }) => {
			const { asked } = await fromNoCheckout(tool, {
				action,
				change: "2820169",
				repo: CHECKOUT,
			});

			expect(asked).toContainEqual({
				input: "2820169",
				repo: "ridge:quay/wharf",
			});
		},
	);

	it("says the change it read, where the session stands in no checkout", async () => {
		const { text } = await fromNoCheckout("review_see", {
			action: "change",
			change: "2820169",
			repo: CHECKOUT,
		});

		expect(text).toContain("quay/wharf#2820169");
		expect(text).not.toContain("No review provider");
	});

	it("is refused with what does name it where no checkout is named, and no advice to map a shape", async () => {
		const { text } = await fromNoCheckout("review_offer", {
			action: "ready",
			change: "2820169",
		});

		expect(text).toContain("2820169 is a number alone");
		expect(text).toContain("its URL or as owner/repo#2820169");
		expect(text).toContain("name its checkout in the call (repo)");
		expect(text).not.toMatch(/review\.references/);
	});
});
