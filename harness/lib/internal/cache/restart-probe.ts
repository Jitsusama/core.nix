/**
 * What a session sends its provider before and after a restart onto
 * another tree of the package, asked of pi itself.
 *
 * What leads a request is put together by pi and by every extension
 * that answers one of its events, so no reading of the source says what
 * a restart onto a new tree does to it: the tool hidden on 16 December
 * 2026 was one line of one extension, and what it moved was pi's to
 * filter. So a session is begun on one tree and restarted on the other,
 * each in a pi of its own in RPC mode with nothing but the package
 * loaded (as `reload/load-check.ts` loads one), against a provider that
 * stands here, keeps each request it is sent and answers a word. The
 * last request before the restart and the first after it are what a
 * running session's cache is read by (`lay-cost.ts`).
 *
 * Both pis share one sandbox, so the second finds the first's session
 * and what it kept on disk, as a restart does, and neither reads the
 * machine's state, the person's settings or this session's words: a
 * cache life the environment names would hide the one the package asks
 * for. They run the same pi, the one handed in, so a pi the new tree
 * would bring is not weighed. A request an extension sends beside the
 * session's own, last before the restart or first after it, would be
 * read as the session's and said as a cost; none is sent in a first
 * turn as the package stands. Each cold load of the whole package took
 * 5 to 47 seconds on a cloud machine, by how busy it was.
 */

import { type ChildProcess, spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { createServer, type Server } from "node:http";
import type { AddressInfo } from "node:net";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { tidyTree } from "../files/remove-tree.ts";
import { isRecord } from "../record.ts";
import {
	loadCheckEnvironment,
	loadFailures,
	type PiToRun,
} from "../reload/load-check.ts";

/** How long one pi may take to load a tree and settle a turn. */
export const RESTART_WAITS_MS = 180_000;

/** What a session sent last before a restart and first after it. */
export interface AcrossRestart {
	readonly before: unknown;
	readonly after: unknown;
}

/** Why a restart could not be read. */
export interface NoRestart {
	readonly problem: string;
}

/** The provider pi is pointed at, by the name pi knows it under. */
const PROVIDER = "anthropic";

/** The id the prompt is sent under, which pi's answer to it carries. */
const PROMPT_ID = "restart-probe";

/** What the standing provider answers every request with: one word. */
const ANSWER = [
	{
		type: "message_start",
		message: {
			id: "msg_restart_probe",
			type: "message",
			role: "assistant",
			model: "restart-probe",
			content: [],
			stop_reason: null,
			stop_sequence: null,
			usage: { input_tokens: 1, output_tokens: 1 },
		},
	},
	{
		type: "content_block_start",
		index: 0,
		content_block: { type: "text", text: "" },
	},
	{
		type: "content_block_delta",
		index: 0,
		delta: { type: "text_delta", text: "ok" },
	},
	{ type: "content_block_stop", index: 0 },
	{
		type: "message_delta",
		delta: { stop_reason: "end_turn", stop_sequence: null },
		usage: { output_tokens: 1 },
	},
	{ type: "message_stop" },
]
	.map((event) => `event: ${event.type}\ndata: ${JSON.stringify(event)}\n\n`)
	.join("");

/** A provider standing on this machine that keeps each request's body. */
async function standingProvider(): Promise<{
	readonly server: Server;
	readonly url: string;
	readonly sent: unknown[];
}> {
	const sent: unknown[] = [];
	const server = createServer((request, response) => {
		// Only what pi sends a provider for a turn is a request to keep. pi
		// asks for the path with a query after it, which names no other.
		const path = (request.url ?? "").split("?")[0] ?? "";
		if (request.method !== "POST" || !path.endsWith("/v1/messages")) {
			response.writeHead(404).end();
			return;
		}
		let body = "";
		request.on("data", (chunk: Buffer) => {
			body += chunk.toString();
		});
		request.on("end", () => {
			try {
				sent.push(JSON.parse(body));
			} catch {
				// Not a request a session sends: kept as it came, to be read as nothing.
				sent.push(body);
			}
			response.writeHead(200, { "content-type": "text/event-stream" });
			response.end(ANSWER);
		});
	});
	await new Promise<void>((listening) => {
		server.listen(0, "127.0.0.1", listening);
	});
	const { port } = server.address() as AddressInfo;
	return { server, url: `http://127.0.0.1:${port}`, sent };
}

/**
 * The environment each probing pi starts with: the load check's, with
 * its settings and its agent folder under `sandbox` too, and none of
 * the parent's own `PI_` words, so what the package asks for where the
 * environment names nothing is what is sent. Nor is it a fleet's
 * subagent where the writer's session is one.
 */
function probeEnvironment(
	parent: Readonly<Record<string, string | undefined>>,
	sandbox: string,
): Record<string, string> {
	const plain = Object.fromEntries(
		Object.entries(parent).filter(
			([name]) => !name.startsWith("PI_") && !name.startsWith("SUBAGENT_"),
		),
	);
	return {
		...loadCheckEnvironment(plain, sandbox),
		XDG_CONFIG_HOME: join(sandbox, "config"),
		PI_CODING_AGENT_DIR: join(sandbox, "agent"),
		ANTHROPIC_API_KEY: "restart-probe",
	};
}

/** The arguments that have pi run one session on `tree` and nothing else. */
function probeArgs(
	tree: string,
	sandbox: string,
	continued: boolean,
): string[] {
	return [
		"--mode",
		"rpc",
		"--session-dir",
		join(sandbox, "sessions"),
		"--offline",
		"--no-extensions",
		"--no-skills",
		"--no-prompt-templates",
		"--no-context-files",
		"--extension",
		tree,
		...(continued ? ["--continue"] : []),
	];
}

/** Answer each question pi's extensions ask of a person with no answer. */
function answerNobody(child: ChildProcess, record: unknown): void {
	if (!isRecord(record) || record.type !== "extension_ui_request") return;
	const { id } = record;
	if (typeof id !== "string") return;
	child.stdin?.write(
		`${JSON.stringify({ type: "extension_ui_response", id, cancelled: true })}\n`,
	);
}

/** How one pi's turn ended. */
interface Ended {
	/** It was stopped still unsettled. */
	readonly hung: boolean;
	/** Why it refused its prompt, where it did. */
	readonly refused?: string;
	/** What it wrote of errors. */
	readonly stderr: string;
}

/** Why pi refused the prompt, where `record` is its answer saying so. */
function refusal(record: unknown): string | undefined {
	if (!isRecord(record) || record.type !== "response") return undefined;
	if (record.id !== PROMPT_ID || record.success !== false) return undefined;
	return typeof record.error === "string" ? record.error : "it said no reason";
}

/** Stop a pi and what it started, which share the group it leads. */
function stop(child: ChildProcess): void {
	try {
		if (child.pid !== undefined) process.kill(-child.pid, "SIGKILL");
	} catch {
		// No group left to stop, or none led: the pi alone is stopped.
		child.kill("SIGKILL");
	}
}

/**
 * Give one pi on `tree` one prompt and wait for it to settle and end.
 * Answers with what it wrote of an error, why it refused the prompt,
 * or `hung` where it never settled.
 */
function oneTurn(
	pi: PiToRun,
	run: { tree: string; sandbox: string; continued: boolean; text: string },
	waitMs: number,
): Promise<Ended> {
	return new Promise((settle) => {
		const env: NodeJS.ProcessEnv = probeEnvironment(process.env, run.sandbox);
		if (pi.packageDir) env.PI_PACKAGE_DIR = pi.packageDir;
		const child = spawn(
			pi.node,
			[pi.entry, ...probeArgs(run.tree, run.sandbox, run.continued)],
			{
				cwd: join(run.sandbox, "work"),
				env,
				stdio: ["pipe", "pipe", "pipe"],
				// A group of its own, so stopping it stops what it started.
				detached: true,
			},
		);
		let unread = "";
		let stderr = "";
		let hung = false;
		let refused: string | undefined;
		const timer = setTimeout(() => {
			hung = true;
			stop(child);
		}, waitMs);
		child.stderr.on("data", (chunk: Buffer) => {
			stderr += chunk.toString();
		});
		child.stdout.on("data", (chunk: Buffer) => {
			const lines = (unread + chunk.toString()).split("\n");
			unread = lines.pop() ?? "";
			for (const line of lines) {
				let record: unknown;
				try {
					record = JSON.parse(line);
				} catch {
					// A line that is not a whole record says nothing to wait on.
					continue;
				}
				answerNobody(child, record);
				// A refused prompt starts no turn, so nothing would settle.
				refused ??= refusal(record);
				if (refused !== undefined) stop(child);
				// Settled, pi starts nothing more by itself: closing stdin ends it.
				if (isRecord(record) && record.type === "agent_settled") {
					child.stdin.end();
				}
			}
		});
		child.stdin.on("error", () => {
			// pi ended before reading its prompt; what it wrote says why.
		});
		child.on("error", (error) => {
			clearTimeout(timer);
			settle({ hung: false, stderr: `pi would not start: ${error.message}` });
		});
		child.on("close", () => {
			clearTimeout(timer);
			settle({ hung: hung && refused === undefined, refused, stderr });
		});
		child.stdin.write(
			`${JSON.stringify({ id: PROMPT_ID, type: "prompt", message: run.text })}\n`,
		);
	});
}

/** The first line of what a pi wrote of an error, or nothing where it wrote none. */
function firstSaid(stderr: string): string {
	return stderr.trim().split("\n")[0] ?? "";
}

/**
 * Why a pi's turn says nothing of what a session sends, or nothing
 * where it sent a request with the whole package loaded. A pi that
 * loaded less still answers, and what the lost extension adds to a
 * request would be in neither of the two compared.
 */
function unfit(ended: Ended, sentNone: boolean, waitMs: number): string {
	const said = firstSaid(ended.stderr);
	if (ended.hung) {
		return `had not settled after ${Math.ceil(waitMs / 1000)}s${said && `: ${said}`}`;
	}
	if (ended.refused !== undefined) {
		return `refused its prompt: ${ended.refused}`;
	}
	const [failed] = loadFailures(ended.stderr);
	if (failed) {
		return `did not load the whole package: ${failed.extension}: ${failed.error}`;
	}
	if (sentNone) {
		return `sent no request: ${said || "it said nothing of why"}`;
	}
	return "";
}

/**
 * Begin a session on the tree `from` and restart it on `to`, each in
 * the pi `pi` names, and answer with the request it sent last before
 * the restart and the one it sent first after, or why they can't be
 * read. Each pi is given `waitMs` to load its tree and settle a turn.
 */
export async function sentAcrossRestart(
	pi: PiToRun,
	trees: { readonly from: string; readonly to: string },
	waitMs = RESTART_WAITS_MS,
): Promise<AcrossRestart | NoRestart> {
	const sandbox = mkdtempSync(join(tmpdir(), "restart-probe-"));
	const provider = await standingProvider();
	try {
		mkdirSync(join(sandbox, "work"), { recursive: true });
		mkdirSync(join(sandbox, "agent"), { recursive: true });
		writeFileSync(
			join(sandbox, "agent", "models.json"),
			JSON.stringify({ providers: { [PROVIDER]: { baseUrl: provider.url } } }),
		);
		writeFileSync(
			join(sandbox, "agent", "settings.json"),
			JSON.stringify({ defaultProvider: PROVIDER }),
		);
		const runs = [
			// Each pi runs in the sandbox, where a path said from here names nothing.
			{
				tree: resolve(trees.from),
				continued: false,
				text: "first",
				as: "begun",
			},
			{
				tree: resolve(trees.to),
				continued: true,
				text: "second",
				as: "restarted",
			},
		];
		const sentBy: unknown[] = [];
		for (const run of runs) {
			const had = provider.sent.length;
			const ended = await oneTurn(pi, { ...run, sandbox }, waitMs);
			const why = unfit(ended, provider.sent.length === had, waitMs);
			if (why) return { problem: `The pi ${run.as} on ${run.tree} ${why}` };
			// The first run's last request and the second's first.
			sentBy.push(run.continued ? provider.sent[had] : provider.sent.at(-1));
		}
		return { before: sentBy[0], after: sentBy[1] };
	} finally {
		provider.server.close();
		tidyTree(sandbox);
	}
}
