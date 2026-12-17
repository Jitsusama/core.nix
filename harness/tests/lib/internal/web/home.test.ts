import { chmod, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	asksHome,
	homeRoad,
	madeBy,
} from "../../../../lib/internal/web/home.ts";

/**
 * A read's road to the person's own machine: the machine that made
 * this one, as its node lists it, and no road for a strict session.
 */

const LISTING = JSON.stringify({
	Ok: {
		Machines: [
			{ name: "kestrel", state: "ready" },
			{ name: "skiff", state: "ready", made_by: "kestrel" },
			{ name: "tern", state: "ready", made_by: "not a name" },
		],
	},
});

describe("the machine that made this one", () => {
	it("is the one its node's listing names for it", () => {
		expect(madeBy(LISTING, "skiff")).toBe("kestrel");
	});

	it("is none for a machine no machine made, or one not listed", () => {
		expect(madeBy(LISTING, "kestrel")).toBeUndefined();
		expect(madeBy(LISTING, "osprey")).toBeUndefined();
	});

	it("is none where the listing names it in no shape a machine goes by", () => {
		expect(madeBy(LISTING, "tern")).toBeUndefined();
		expect(madeBy("not json", "skiff")).toBeUndefined();
		expect(madeBy('{"Err":"why"}', "skiff")).toBeUndefined();
	});
});

describe("what an act is handed on its standard input", () => {
	let bin: string | undefined;

	/** A `mycelium` found first on the path, which runs `script`. */
	async function standIn(script: string): Promise<void> {
		bin = await mkdtemp(join(tmpdir(), "stand-in-node-"));
		await writeFile(join(bin, "mycelium"), `#!/bin/sh\n${script}\n`);
		await chmod(join(bin, "mycelium"), 0o755);
		vi.stubEnv("PATH", `${bin}:${process.env.PATH ?? ""}`);
	}

	afterEach(async () => {
		vi.unstubAllEnvs();
		if (bin !== undefined) await rm(bin, { recursive: true, force: true });
	});

	it("is the input whole, after the words, and then its end", async () => {
		await standIn('echo "$*"; cat');
		const draft = JSON.stringify({ body: "a review\nof two lines" });

		const ran = await homeRoad({}).acts(
			["act", "review-post", "--on", "kestrel"],
			undefined,
			draft,
		);

		expect(ran).toEqual({
			code: 0,
			stdout: `act review-post --on kestrel\n${draft}`,
			stderr: "",
		});
	});

	it("is bytes as they are, where the act is fed more than text", async () => {
		await standIn("od -An -tx1 | tr -d ' \\n'");

		const ran = await homeRoad({}).acts(
			["act"],
			undefined,
			Uint8Array.from([0x7b, 0x7d, 0x0a, 0x00, 0xff, 0x50]),
		);

		expect(ran).toMatchObject({ code: 0, stdout: "7b7d0a00ff50" });
	});

	it("says how a run ended that read none of it", async () => {
		await standIn("echo refused >&2; exit 5");

		const ran = await homeRoad({}).acts(
			["act"],
			undefined,
			"a".repeat(300_000),
		);

		expect(ran).toMatchObject({ code: 5, stderr: "refused\n" });
	});
});

describe("how a session's reads ask the person's own machine", () => {
	it("is a way to ask, for a session under the fence or none", () => {
		expect(asksHome({})).toBeTypeOf("function");
		expect(asksHome({ PI_SANDBOX: "fence" })).toBeTypeOf("function");
	});

	it("is none for a strict session, the kind that reads a stranger's text", () => {
		expect(asksHome({ PI_SANDBOX: "strict" })).toBeUndefined();
	});

	it("asks nothing on a machine that names no worker socket, which none made", async () => {
		expect(await asksHome({})?.("https://pages.example/a")).toBeUndefined();
	});
});
