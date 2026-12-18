/**
 * The two names a fenced command is handed its change host's token and
 * host under are a machine's config's to say, so the fence hands
 * neither where either is a name it goes by itself for that command: a
 * token under a name it keeps out would reach the tool that name is
 * kept from, and one under a name it sets would stand in for what the
 * fence meant there. Judged on the text the fence would run, which no
 * case here runs.
 */

import { mkdirSync, mkdtempSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { wrapFor } from "../../../../lib/internal/sandbox/sandbox.ts";
import { linuxFence } from "./support/fence-stand-ins.ts";

/** Joined only as the tests run, so no scanner reads a token here. */
const TOKEN = ["eyJhbGciOiJSUzI1NiJ9", "eyJleHAiOjF9", "c2lnbmF0dXJl"].join(
	".",
);
const HOST = "changes.tideline.example";

describe("the names a fenced command is handed its change host's token under", () => {
	let root: string;

	beforeAll(() => {
		root = realpathSync(mkdtempSync(join(tmpdir(), "fence-names-")));
		for (const each of ["home", "run", "work"]) mkdirSync(join(root, each));
	});

	afterAll(() => {
		rmSync(root, { recursive: true, force: true });
	});

	/** The text the fence would run `true` by, handing a token under `names`. */
	const textWith = (names: { token: string; host: string }): string => {
		const fence = linuxFence((program) => `/bin/${program}`);
		if (fence.kind !== "fence") throw new Error(`no fence: ${fence.kind}`);
		const wrap = wrapFor(
			{ ...fence, hostToken: () => ({ token: TOKEN, host: HOST, names }) },
			{ cwd: join(root, "work"), env: { XDG_RUNTIME_DIR: join(root, "run") } },
			join(root, "home"),
		);
		return wrap?.("true") ?? "";
	};

	it("are handed where neither is one the fence goes by", () => {
		const text = textWith({ token: "TIDE_TOKEN", host: "TIDE_HOST" });
		expect(text).toContain(`TIDE_TOKEN='${TOKEN}'`);
		expect(text).toContain(`TIDE_HOST='${HOST}'`);
	});

	it("are handed neither where the token's is one the fence keeps out or sets", () => {
		for (const token of [
			"GOOGLE_OAUTH_ACCESS_TOKEN",
			"CLOUDSDK_AUTH_ACCESS_TOKEN",
			"DEV_GITHUB_TOKEN",
		]) {
			const text = textWith({ token, host: "TIDE_HOST" });
			expect(text, `the token under ${token}`).not.toContain(TOKEN);
			expect(text, `the host beside ${token}`).not.toContain("TIDE_HOST=");
		}
	});

	it("are handed neither where the host's is one the fence sets", () => {
		const text = textWith({ token: "TIDE_TOKEN", host: "CLOUDSDK_CONFIG" });
		expect(text, "the token").not.toContain(TOKEN);
		expect(text, "the host under the fence's own name").not.toContain(
			`CLOUDSDK_CONFIG='${HOST}'`,
		);
	});
});
