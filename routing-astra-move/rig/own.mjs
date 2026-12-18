#!/usr/bin/env node
// Arm (a): Astra writes each moment's summary as pi's own summariser would, with the kind
// paragraph added to the focus it is handed, and the kind line is read off what it wrote.
//
//   node --max-old-space-size=12000 own.mjs [workers] [limit] [only-set]
//
// For each picked moment (out/picked.json) the session's log is read up to the compaction,
// pi 1.5.2's own prepareCompaction cuts it with this machine's settings, and pi's own
// compact() writes the summary on Astra 6.3 at high through the relay: the very call the
// harness's `pi` summary provider makes (extensions/compaction-workflow/pi-summary.ts), its
// file lists emptied as the provider empties them. The one difference is the focus, which
// carries the kind paragraph (KIND_ASKED below).
//
// Writes out/sum/<key>.json (the summary's text: session text, never leaves the scratch) and
// one line a moment to out/ans/astra-own.jsonl: the words its kind lines named, the sizes,
// the usage and the dollars. No session text is in that file.
import { createReadStream, existsSync, mkdirSync, readFileSync, appendFileSync, writeFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { loadavg } from "node:os";

const PI = process.env.PI_DIST
	?? "/nix/store/7pjjaryl43qiadxqjr7l0z5is51qq20n-pi-coding-agent-1.5.2/lib/node_modules/pi-monorepo/dist";
const { prepareCompaction, compact } = await import(`${PI}/core/compaction/compaction.js`);
const { migrateSessionEntries } = await import(`${PI}/core/session-manager.js`);

const HOME = dirname(dirname(fileURLToPath(import.meta.url)));
const RELAY = process.env.RELAY ?? "http://127.0.0.1:7427";

// The kinds as lib/roles/kinds.ts says them (KINDS_MEAN), word for word.
export const KINDS_MEAN =
	"build: Change code where what to change is known, write a plan for work to come, or review a change. study: Research whose findings must be right, got by experiment, measurement, audit or comparison, and written up. find: Find the cause of a fault, even where its fix follows, or answer a question about how the code works or what a running system is doing. lead: Lead other cells: put work or questions to several, weigh what they answer, and decide. chore: Make a settings or configuration change, read a screen or page for faults, or say in a few lines where things stand. report: Write up in full what was done or found for a reader who was not there, or find out from documentation or papers how something is done. list: Work through a long list of like items (files, changes, records), each the same way, unattended. watch: Wait on something that moves by itself (a job, a change's checks or review, a channel, other cells) and, when it moves, say so or take a small step already settled; where what follows is building or finding out, say that kind. Where a piece is of two kinds, say the one most of its steps are.";

// The paragraph the harness's own summariser is asked (kindAsked, lib/compaction/summary.ts),
// reworded only where pi's summariser differs: its request holds the stretch as text above
// the instruction, with any earlier summary in tags of its own, so "the messages above" is
// the stretch.
export const KIND_ASKED =
	"After the summary, on a last line of its own, name the kind the work in the messages above has mostly been, judged by where its steps went and not by what the session was started for or what an earlier summary carries, as `Kind of work: <kind>`. The kinds: "
	+ KINDS_MEAN;

// What pi's compaction is set to on this machine (~/.pi/agent/settings.json).
const SETTINGS = { enabled: true, reserveTokens: 64000, keepRecentTokens: 10000 };

// Astra as this machine's models.json names it, asked through the relay.
const ASTRA = {
	id: "gpt-6.3-astra", name: "GPT-6.3 Astra", api: "openai-responses", provider: "openai",
	baseUrl: `${RELAY}/v1`, reasoning: true, input: ["text", "image"],
	cost: { input: 8, output: 40, cacheRead: 0.4, cacheWrite: 10 },
	contextWindow: 272000, maxTokens: 128000,
	thinkingLevelMap: { off: null, minimal: null, low: "low", medium: "medium", high: "high", xhigh: "xhigh", max: "max" },
	// Its compat matters to the price: without supportsExplicitPromptCacheMode pi can't ask for
	// no caching, and the route then bills the whole request as a cache write.
	compat: {
		supportsStrictMode: true, supportsOpenAIGrammarTools: true, supportsAdditionalTools: true,
		supportsToolSearch: true, supportsMidConvoSystemMessages: true,
		supportsExplicitPromptCacheMode: true, supportsMidConvoEffort: true,
	},
};
// The round's prices for Astra, dollars a million tokens: fresh input, output, cached read,
// cache write.
const PRICE = { input: 6.56, output: 32.8, cacheRead: 0.328, cacheWrite: 8.2 };

const KIND_LABEL = /^[^\p{L}\p{N}]{0,16}kind of work[^\p{L}\p{N}:]{0,8}:(.*)$/iu;
const KIND_WORD = /^[`*_ \t]{0,16}([a-z]+)[`*_. \t]{0,16}$/u;
const SPLIT = "\n\n---\n\n**Turn Context (split turn):**\n\n";

/** The word of each kind line in `text`, with the line it stood on, counted from the end. */
function kindLines(text) {
	const lines = text.trimEnd().split("\n");
	const found = [];
	for (const [at, line] of lines.entries()) {
		const labelled = KIND_LABEL.exec(line);
		if (labelled === null) continue;
		found.push({ word: KIND_WORD.exec(labelled[1] ?? "")?.[1] ?? null, fromEnd: lines.length - 1 - at });
	}
	return found;
}

/** Every entry of a session's log up to and with the compaction entries wanted. */
async function entriesOf(log, wanted) {
	const entries = [];
	const left = new Set(wanted);
	const lines = createInterface({ input: createReadStream(log), crlfDelay: Infinity });
	for await (const line of lines) {
		if (!line) continue;
		let entry;
		try { entry = JSON.parse(line); } catch { continue; }
		entries.push(entry);
		if (entry.type === "compaction" && left.delete(entry.id) && left.size === 0) break;
	}
	lines.close();
	migrateSessionEntries(entries);
	return entries;
}

/** The entries from the root to `leafId`, root first. */
function pathTo(byId, leafId) {
	const path = [];
	for (let at = byId.get(leafId); at !== undefined; at = at.parentId ? byId.get(at.parentId) : undefined) path.push(at);
	return path.reverse();
}

async function loadGate() {
	while (loadavg()[0] > 96) await new Promise((done) => setTimeout(done, 20_000));
}

async function name(moment, preparation, real) {
	const started = Date.now();
	let result;
	let fault = null;
	let tries = 0;
	for (let attempt = 0; attempt < 4 && result === undefined; attempt++) {
		tries += 1;
		await loadGate();
		try {
			result = await compact(
				{ ...preparation, fileOps: { read: new Set(), edited: new Set(), written: new Set() } },
				ASTRA, "none", undefined, KIND_ASKED, undefined, "high",
				undefined, undefined, undefined, undefined, `astra-move-${moment.key}`,
			);
		} catch (error) {
			fault = String(error?.message ?? error).slice(0, 300);
			// A request too large for the model, or a summary cut off at its cap, fails the same
			// way each time: the stretch is a Fable session's and outgrows Astra's window.
			if (/context|too large|maximum|exceed|400|413|token cap|incomplete/i.test(fault)) break;
			await new Promise((done) => setTimeout(done, 8000 * (attempt + 1)));
		}
	}
	const split = preparation.isSplitTurn && preparation.turnPrefixMessages.length > 0;
	const line = {
		key: moment.key, split, history: preparation.messagesToSummarize.length,
		prefix: preparation.turnPrefixMessages.length, folded: preparation.previousSummary !== undefined,
		sameCut: preparation.firstKeptEntryId === real.firstKeptEntryId,
		seconds: Math.round((Date.now() - started) / 1000), tries, error: result === undefined ? fault : null,
	};
	if (result !== undefined) {
		const text = result.summary;
		const at = split ? text.lastIndexOf(SPLIT) : -1;
		const parts = at < 0 ? [text] : [text.slice(0, at), text.slice(at + SPLIT.length)];
		const usage = result.usage ?? {};
		Object.assign(line, {
			// The word each part's kind line named, and how far from the part's end it stood.
			kinds: parts.map((part) => kindLines(part)),
			chars: parts.map((part) => part.length),
			usage: { in: usage.input ?? 0, out: usage.output ?? 0, read: usage.cacheRead ?? 0, write: usage.cacheWrite ?? 0 },
			usd: ((usage.input ?? 0) * PRICE.input + (usage.output ?? 0) * PRICE.output + (usage.cacheRead ?? 0) * PRICE.cacheRead
				+ (usage.cacheWrite ?? 0) * PRICE.cacheWrite) / 1e6,
		});
		writeFileSync(join(HOME, "out/sum", `${moment.key}.json`), JSON.stringify({ key: moment.key, split, summary: text }));
	}
	appendFileSync(join(HOME, "out/ans/astra-own.jsonl"), `${JSON.stringify(line)}\n`);
	return line;
}

async function main() {
	const workers = Number(process.argv[2] ?? 8);
	const limit = process.argv[3] ? Number(process.argv[3]) : Infinity;
	const only = process.argv[4];
	for (const dir of ["out/sum", "out/ans"]) mkdirSync(join(HOME, dir), { recursive: true });
	const ans = join(HOME, "out/ans/astra-own.jsonl");
	const done = new Set(existsSync(ans)
		? readFileSync(ans, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line))
			.filter((line) => !line.error || /context|too large|maximum|exceed|token cap|incomplete|no such|prepares no/i.test(line.error))
			.map((line) => line.key)
		: []);
	let picked = JSON.parse(readFileSync(join(HOME, "out/picked.json"), "utf8")).filter((moment) => !done.has(moment.key));
	if (only) picked = picked.filter((moment) => only.split(",").includes(moment.set));
	picked = picked.slice(0, limit);
	const byLog = new Map();
	for (const moment of picked) byLog.set(moment.log, [...(byLog.get(moment.log) ?? []), moment]);
	const flying = new Set();
	let finished = 0;
	let spent = 0;
	let faults = 0;
	for (const [log, moments] of byLog) {
		const entries = await entriesOf(log, moments.map((moment) => moment.entry));
		const byId = new Map(entries.map((entry) => [entry.id, entry]));
		for (const moment of moments) {
			const real = byId.get(moment.entry);
			if (real === undefined || real.type !== "compaction") {
				appendFileSync(ans, `${JSON.stringify({ key: moment.key, error: "no such compaction in the log" })}\n`);
				continue;
			}
			const preparation = prepareCompaction(pathTo(byId, real.parentId), SETTINGS);
			if (preparation === undefined) {
				appendFileSync(ans, `${JSON.stringify({ key: moment.key, error: "pi prepares no compaction here" })}\n`);
				continue;
			}
			while (flying.size >= workers) await Promise.race(flying);
			const flight = name(moment, preparation, real).then((line) => {
				flying.delete(flight);
				finished += 1;
				spent += line.usd ?? 0;
				faults += line.error ? 1 : 0;
				if (finished % 10 === 0) console.log("astra-own", finished, "of", picked.length, `$${spent.toFixed(2)}`, "errors", faults);
			});
			flying.add(flight);
		}
	}
	await Promise.all(flying);
	console.log("astra-own done", finished, `$${spent.toFixed(2)}`, "errors", faults);
}

if (process.argv[1] === fileURLToPath(import.meta.url)) await main();
