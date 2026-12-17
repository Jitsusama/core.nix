import { homedir } from "node:os";
import { describe, expect, it } from "vitest";
import { minted } from "../../../lib/core/web/token.ts";

/** A command that runs `script` in this node. */
const node = (script: string): string[] => [process.execPath, "-e", script];

describe("the token a command prints", () => {
	it("is what it printed, with the blanks around it off", async () => {
		const token = await minted(
			node('process.stdout.write("  abc.DEF-123\\n")'),
		);

		expect(token).toBe("abc.DEF-123");
	});

	it("is none where the command ends other than well", async () => {
		const token = await minted(
			node('process.stdout.write("abc"); process.exit(3)'),
		);

		expect(token).toBeUndefined();
	});

	it("is none where it printed nothing, or two words", async () => {
		expect(await minted(node(""))).toBeUndefined();
		expect(
			await minted(node('process.stdout.write("sign in first")')),
		).toBeUndefined();
	});

	it("leaves out what the command said beside it", async () => {
		const token = await minted(
			node('process.stderr.write("careful\\n"); process.stdout.write("abc")'),
		);

		expect(token).toBe("abc");
	});

	it("is none where no such program is to be run, or none is named", async () => {
		expect(await minted(["/nowhere/no-such-program"])).toBeUndefined();
		expect(await minted([])).toBeUndefined();
	});

	it("is none, and no failure, for a word no command can be started with", async () => {
		const asked = minted([...node('process.stdout.write("abc")'), "a\0b"]);

		await expect(asked).resolves.toBeUndefined();
	});

	it("is what it printed where that comes to 64 KiB with its blanks", async () => {
		const token = await minted(
			node('process.stdout.write("abc" + "\\n".repeat(64 * 1024 - 3))'),
		);

		expect(token).toBe("abc");
	});

	it("is none where what it printed is a character past 64 KiB", async () => {
		const token = await minted(
			node('process.stdout.write("abc" + "\\n".repeat(64 * 1024 - 2))'),
		);

		expect(token).toBeUndefined();
	});

	it("is asked in the person's home folder, wherever the read runs", async () => {
		const token = await minted(node("process.stdout.write(process.cwd())"));

		expect(token).toBe(homedir());
	});

	it("is none where the command runs past its time", async () => {
		const token = await minted(
			node('setTimeout(() => process.stdout.write("abc"), 30000)'),
			undefined,
			200,
		);

		expect(token).toBeUndefined();
	});

	it("is none in its time though the command won't be told to end", async () => {
		const began = Date.now();

		const token = await minted(
			node('process.on("SIGTERM", () => {}); setTimeout(() => {}, 600000)'),
			undefined,
			200,
		);

		expect(token).toBeUndefined();
		// Left to itself the command runs ten minutes. It is killed 2.2
		// seconds in; the minute is room for a machine too loaded to
		// start or end a process sooner, which is no fault of the mint.
		expect(Date.now() - began).toBeLessThan(60_000);
	}, 90_000);

	it("is none where the command says far more than a token beside it", async () => {
		const token = await minted(
			node(
				'process.stderr.write("x".repeat(70000), () => process.stdout.write("abc"))',
			),
		);

		expect(token).toBeUndefined();
	});

	it("is what the command printed, though what it started holds its output", async () => {
		const holds =
			'require("node:child_process").spawn(process.execPath, ["-e", "setTimeout(() => {}, 20000)"], { detached: true, stdio: "inherit" }).unref(); process.stdout.write("abc");';
		let clock: NodeJS.Timeout | undefined;
		const late = new Promise<string>((resolve) => {
			// The bound is what's measured: a mint still asked past it
			// waits on what the command started.
			clock = setTimeout(resolve, 8_000, "still asked");
		});

		const token = await Promise.race([minted(node(holds)), late]);
		clearTimeout(clock);

		expect(token).toBe("abc");
	}, 15_000);

	it("is none where the read was stopped as it asked", async () => {
		const stop = new AbortController();
		const asked = minted(node("setTimeout(() => {}, 30000)"), stop.signal);

		stop.abort();

		expect(await asked).toBeUndefined();
	});

	it("runs the words as written, through no shell", async () => {
		const token = await minted([
			...node("process.stdout.write(String(process.argv.length - 1))"),
			"a b; echo",
			"$(id)",
		]);

		expect(token).toBe("2");
	});
});
