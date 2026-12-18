/**
 * A prototype hand-over tool, for measuring only: it gives a parent session one way
 * to pass a bounded piece of work to another model and get the answer back, so the
 * parent's own cost of writing the hand-over and reading the answer is a real count
 * in its own event stream. Nothing here lands anywhere; it is loaded with `-e` into a
 * run's private session.
 *
 * The road and the way of handing over are fixed by the run, not chosen by the parent:
 *
 *   HANDOVER_ROAD      bare | dressed | oneshot
 *   HANDOVER_MODE      brief | verbatim | askback
 *   HANDOVER_MODEL     fable | opus | sonnet | haiku | astra
 *   HANDOVER_THINKING  low | medium | high
 *   HANDOVER_DIR       where each hand-over's record is kept
 *   HANDOVER_CWD       the folder the helper works in
 *   HANDOVER_RIG       the folder holding delegate.py
 */
import { execFile } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { isAbsolute, join, resolve } from "node:path";
import { Type } from "typebox";

const road = process.env.HANDOVER_ROAD ?? "";
const mode = process.env.HANDOVER_MODE ?? "brief";
const model = process.env.HANDOVER_MODEL ?? "";
const thinking = process.env.HANDOVER_THINKING ?? "high";
const dir = process.env.HANDOVER_DIR ?? "";
const helperCwd = process.env.HANDOVER_CWD ?? process.cwd();
const rig = process.env.HANDOVER_RIG ?? "";

const FILE_CAP = 120_000;
const RESULT_CAP = 20_000;

function textOf(content: unknown): string {
	if (typeof content === "string") return content;
	if (!Array.isArray(content)) return "";
	return content
		.map((part) => {
			if (part?.type === "text") return part.text ?? "";
			if (part?.type === "toolCall")
				return `[tool call ${part.name}] ${JSON.stringify(part.arguments ?? {})}`;
			return "";
		})
		.filter((s) => s.length > 0)
		.join("\n");
}

/**
 * The parent's last exchanges, word for word, as the helper is given them: its last
 * `turns` messages before the one making this call, each with what the person said
 * just before it and with its tool calls and their results, and what the person said
 * since. The message making the call is left out: its `ask` is given apart.
 *
 * Until 16:20Z on 17 December the count took in the calling message itself, so a parent
 * that asked for one exchange passed only its own call and none of the person's words.
 */
function lastTurns(ctx: any, turns: number): string {
	const entries = ctx.sessionManager.getBranch() as any[];
	const said = (entry: any, role: string) => entry.type === "message" && entry.message?.role === role;
	const assistants = entries.map((entry, index) => ({ entry, index })).filter(({ entry }) => said(entry, "assistant"));
	const last = assistants[assistants.length - 1];
	const calling =
		last && Array.isArray(last.entry.message?.content) &&
		last.entry.message.content.some((part: any) => part?.type === "toolCall" && part.name === "hand_over");
	const until = calling ? last.index : entries.length;
	const prior = calling ? assistants.slice(0, -1) : assistants;
	let from = prior.length > turns ? prior[prior.length - turns].index : 0;
	while (from > 0 && (said(entries[from - 1], "user") || entries[from - 1].type === "custom_message")) from -= 1;
	const lines: string[] = [];
	for (const entry of entries.slice(from, until)) {
		if (entry.type === "message") {
			const role = entry.message?.role;
			let text = textOf(entry.message?.content);
			if (role === "toolResult") {
				if (text.length > RESULT_CAP) text = `${text.slice(0, RESULT_CAP)}\n[... cut at ${RESULT_CAP} characters]`;
				lines.push(`--- result of ${entry.message?.toolName ?? "tool"} ---\n${text}`);
			} else if (role === "assistant") {
				if (text) lines.push(`--- the session ---\n${text}`);
			} else if (role === "user") {
				lines.push(`--- the person ---\n${text}`);
			}
		} else if (entry.type === "custom_message") {
			const text = textOf(entry.content);
			if (text) lines.push(`--- a note from the harness ---\n${text}`);
		}
	}
	return lines.join("\n\n");
}

function filesText(paths: readonly string[] | undefined, cwd: string): string {
	const parts: string[] = [];
	for (const raw of paths ?? []) {
		const path = raw.replace(/^@/, "");
		const whole = isAbsolute(path) ? path : resolve(cwd, path);
		try {
			let text = readFileSync(whole, "utf-8");
			if (text.length > FILE_CAP) text = `${text.slice(0, FILE_CAP)}\n[... cut at ${FILE_CAP} characters]`;
			parts.push(`===== FILE ${path} =====\n${text}`);
		} catch (error) {
			parts.push(`===== FILE ${path} =====\n[could not be read: ${(error as Error).message}]`);
		}
	}
	return parts.join("\n\n");
}

function run(args: string[], signal?: AbortSignal): Promise<any> {
	return new Promise((done, fail) => {
		execFile(
			"python3",
			[join(rig, "delegate.py"), ...args],
			{ maxBuffer: 64 * 1024 * 1024, signal, env: { ...process.env, PATH: process.env.PATH } },
			(error, stdout, stderr) => {
				if (error) return fail(new Error(`${error.message}\n${stderr.slice(-2000)}`));
				try {
					done(JSON.parse(stdout.trim().split("\n").pop() ?? "{}"));
				} catch {
					fail(new Error(`delegate said: ${stdout.slice(-2000)} ${stderr.slice(-2000)}`));
				}
			},
		);
	});
}

export default function handover(pi: any) {
	if (!road || !dir) return;
	let count = 0;
	let waiting: string | undefined;

	const common = ["--road", road, "--model", model, "--thinking", thinking, "--cwd", helperCwd];

	async function send(text: string, signal: AbortSignal | undefined, record: Record<string, unknown>) {
		count += 1;
		const at = join(dir, String(count));
		mkdirSync(at, { recursive: true });
		writeFileSync(join(at, "handover.md"), text);
		writeFileSync(join(at, "params.json"), JSON.stringify(record, null, 1));
		const got = await run([at, ...common, ...(mode === "askback" ? ["--may-ask"] : [])], signal);
		if (got.question) {
			waiting = at;
			return {
				content: [
					{
						type: "text",
						text: `The helper has not started. It asks one question first:\n\n${got.question}\n\nAnswer it with hand_over_answer; it then does the work and its answer comes back.`,
					},
				],
				details: got,
			};
		}
		return { content: [{ type: "text", text: got.text || "[the helper returned nothing]" }], details: got };
	}

	if (road === "oneshot" && mode !== "gateshot") {
		pi.registerTool({
			name: "side_call",
			label: "Side Call",
			description:
				"Put one question to another model in a single call and get its answer as text. It has no tools and no memory of this session: it reads only what this call gives it, which is the whole text of the files you name, any excerpt you write out, and your question. Blocks until it answers.",
			promptSnippet: "Put one question, with the files it turns on, to another model and get text back",
			parameters: Type.Object({
				question: Type.String({ description: "The question, and the form the answer should take." }),
				files: Type.Optional(
					Type.Array(Type.String(), { description: "Paths of files whose whole text it should read." }),
				),
				excerpt: Type.Optional(
					Type.String({ description: "Any other text it needs: output you hold, lines you found, what is ruled out." }),
				),
			}),
			async execute(_id: string, params: any, signal: AbortSignal | undefined, _update: unknown, ctx: any) {
				const material = [filesText(params.files, ctx.cwd), params.excerpt ? `===== EXCERPT =====\n${params.excerpt}` : ""]
					.filter((s) => s.length > 0)
					.join("\n\n");
				return send(`${material}\n\n===== QUESTION =====\n${params.question}`, signal, params);
			},
		});
		return;
	}

	if (mode === "gate" || mode === "gateshot") {
		// A gate run, handed over in a fixed form so the parent writes no brief. `gate`:
		// a bare helper session runs the command and reports. `gateshot`: the tool runs
		// the command itself (no model while it runs), keeps the whole output in a file,
		// and one call of the small model, with no tools, writes the report from it.
		const REPORT =
			"at most 300 tokens: on the first line PASS or FAIL with the exit code and the counts of tests passed and failed; then, on a failure, each failing test or error by its file and name with its message, and where to look (file and line). Nothing else.";
		pi.registerTool({
			name: "run_gate",
			label: "Run Gate",
			description:
				"Have a build, test or gate command run for you and get a short report back in place of its output: pass or fail, each failing test or error with its message, and where to look, in at most 300 tokens. Blocks until the command ends.",
			promptSnippet: "Have a gate command run and get a short report back in place of its output",
			parameters: Type.Object({
				command: Type.String({ description: "The command, exactly as it is to be run." }),
				folder: Type.String({ description: "The folder to run it in." }),
			}),
			async execute(_id: string, params: any, signal: AbortSignal | undefined) {
				if (mode === "gate") {
					const brief = `Run one command and report its result. Change no files.\n\nFolder: ${params.folder}\n\nCommand, exactly:\n\n    ${params.command}\n\nWait for it to end and read its whole output; do not pipe it through tail or head. Hand back ${REPORT}`;
					return send(brief, signal, params);
				}
				const began = Date.now();
				const ran = await new Promise<{ code: number; text: string }>((done) => {
					execFile(
						"bash",
						["-c", `cd ${JSON.stringify(params.folder)} && ( ${params.command} ) 2>&1`],
						{ maxBuffer: 256 * 1024 * 1024, signal, timeout: 30 * 60 * 1000 },
						(error, stdout) =>
							done({ code: error ? (typeof (error as any).code === "number" ? (error as any).code : 1) : 0, text: stdout }),
					);
				});
				// biome-ignore lint/suspicious/noControlCharactersInRegex: colour codes are control characters
				const plain = ran.text.replace(/\u001b\[[0-9;]*m/g, "");
				mkdirSync(dir, { recursive: true });
				const kept = join(dir, `gate-output-${count + 1}.txt`);
				writeFileSync(kept, plain);
				const shown = plain.length > 60_000 ? `${plain.slice(0, 8_000)}\n[... ${plain.length - 60_000} characters left out ...]\n${plain.slice(-52_000)}` : plain;
				const text = `Below is the exit code and the whole output of a gate command run in ${params.folder}:\n\n    ${params.command}\n\nReport it in ${REPORT}\n\n===== EXIT CODE =====\n${ran.code}\n\n===== OUTPUT =====\n${shown}`;
				const got = await send(text, signal, { ...params, exit: ran.code, seconds: (Date.now() - began) / 1000, chars: plain.length });
				got.content[0].text += `\n\nThe whole output (${plain.split("\n").length} lines) is kept at ${kept}.`;
				return got;
			},
		});
		return;
	}

	const who =
		"a helper: a fresh session on another model, working in the folder you are in, with tools to read files and run commands. It has no memory of this session";

	if (mode === "verbatim") {
		pi.registerTool({
			name: "hand_over",
			label: "Hand Over",
			description: `Hand a bounded piece of work to ${who}. It is given, word for word, the last \`turns\` exchanges of this session before this call (each is what the person said, then one message of yours with its tool calls and their results), and what the person has said since, then the whole text of the files you name, then your \`ask\`. You write no brief: the exchanges and files carry what it needs. Blocks until the helper is done and returns its answer.`,
			promptSnippet: "Hand a piece of work to a helper on another model, passing your last turns and files word for word",
			parameters: Type.Object({
				ask: Type.String({ description: "One or two sentences: which piece of the work is the helper's, and what it sends back." }),
				turns: Type.Integer({ description: "How many of your last exchanges it is given, word for word.", minimum: 1, maximum: 40 }),
				files: Type.Optional(
					Type.Array(Type.String(), { description: "Paths of files whose whole text it is given." }),
				),
			}),
			async execute(_id: string, params: any, signal: AbortSignal | undefined, _update: unknown, ctx: any) {
				const text = [
					"You are handed a piece of another session's work. Below are that session's last exchanges, word for word, then files it passed you, then what it asks of you. What the person said in those exchanges was said to that session, not to you: do what is asked of you at the end.",
					`===== THE SESSION'S LAST ${params.turns} EXCHANGES =====\n${lastTurns(ctx, params.turns)}`,
					filesText(params.files, ctx.cwd),
					`===== WHAT IS ASKED OF YOU =====\n${params.ask}`,
				]
					.filter((s) => s.length > 0)
					.join("\n\n");
				return send(text, signal, params);
			},
		});
		return;
	}

	pi.registerTool({
		name: "hand_over",
		label: "Hand Over",
		description: `Hand a bounded piece of work to ${who} and holds only the brief you write, so the brief must carry everything it needs.${mode === "askback" ? " Before it starts it may put one question back to you." : ""} Blocks until the helper is done and returns its answer.`,
		promptSnippet: "Hand a piece of work to a helper on another model with a brief you write",
		parameters: Type.Object({
			brief: Type.String({ description: "The brief: all the helper starts with." }),
		}),
		async execute(_id: string, params: any, signal: AbortSignal | undefined) {
			return send(params.brief, signal, {});
		},
	});

	if (mode === "askback") {
		pi.registerTool({
			name: "hand_over_answer",
			label: "Hand Over Answer",
			description:
				"Answer the one question a helper put back to you before starting. Blocks until the helper is done and returns its answer.",
			parameters: Type.Object({ answer: Type.String({ description: "Your answer to the helper's question." }) }),
			async execute(_id: string, params: any, signal: AbortSignal | undefined) {
				if (!waiting) throw new Error("No helper is waiting on an answer.");
				const at = waiting;
				waiting = undefined;
				writeFileSync(join(at, "answer-to-question.md"), params.answer);
				const got = await run([at, ...common, "--answer"], signal);
				return { content: [{ type: "text", text: got.text || "[the helper returned nothing]" }], details: got };
			},
		});
	}
}
