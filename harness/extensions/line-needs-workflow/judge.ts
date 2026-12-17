/**
 * The two models that judge a line, and how they are asked.
 *
 * The light model of the session's provider reads every line; only a
 * line it would send is put to the session's own model, and both must
 * say it asks beyond (lib/mesh/line-judge.ts has the measure). Where
 * the session's own model is the light one, or its provider lists no
 * other, or the light one gives no verdict, it judges alone. Each is
 * asked off the session's own loop and held to a bound, so a provider
 * that has gone leaves a line unjudged and counted, never a prompt
 * waiting.
 */

import type {
	CompletionRegistry,
	SideCompletionRequest,
	SideCompletionResult,
} from "../../lib/completion/index.ts";
import {
	JUDGE_SYSTEM,
	type Judged,
	judgePrompt,
	type Verdict,
	verdictIn,
} from "../../lib/mesh/line-judge.ts";
import {
	deriveRoles,
	ROLE_PROVIDER,
	type RoleModel,
} from "../../lib/roles/index.ts";

/** How long one model may take over one line. */
export const JUDGE_WITHIN_MS = 30_000;

/** A model, as a provider and an id. */
export interface JudgeModel {
	readonly provider: string;
	readonly id: string;
}

/** Runs one completion off the session's loop. */
export type Complete = (
	registry: CompletionRegistry,
	request: SideCompletionRequest,
) => Promise<SideCompletionResult>;

/** What the judging of a line came to. */
export type Judgement =
	| {
			readonly judged: true;
			readonly verdict: Verdict;
			/** The models that answered, in the order asked. */
			readonly by: readonly string[];
	  }
	| { readonly judged: false; readonly why: string };

/** Whether `model` has what a role is derived from. */
function isRoleModel(model: unknown): model is RoleModel {
	const cost = (model as { cost?: { cacheRead?: unknown; input?: unknown } })
		?.cost;
	return typeof cost?.cacheRead === "number" && typeof cost.input === "number";
}

/**
 * The model that reads every line first: the one `named`, else the
 * cheapest of the session's provider as the registry lists it, else
 * none, where the session's own model then judges alone. A session
 * still on a kind of work has none either: its provider lists the
 * kinds alone, which price nothing and would each rank as the lightest.
 */
export function lightModel(
	available: readonly unknown[],
	current: JudgeModel,
	named?: { readonly provider: string; readonly model: string },
): JudgeModel | undefined {
	if (named !== undefined) return { provider: named.provider, id: named.model };
	if (current.provider === ROLE_PROVIDER) return undefined;
	const own = available
		.filter(isRoleModel)
		.filter((model) => model.provider === current.provider);
	const light = deriveRoles(own)[0]?.light;
	return light === undefined || light === current.id
		? undefined
		: { provider: current.provider, id: light };
}

/** One model's verdict on a line, or why it gave none. */
async function ask(
	model: JudgeModel,
	judged: Judged,
	registry: CompletionRegistry,
	complete: Complete,
): Promise<Verdict | string> {
	const name = `${model.provider}/${model.id}`;
	let result: SideCompletionResult;
	try {
		result = await complete(registry, {
			provider: model.provider,
			model: model.id,
			systemPrompt: JUDGE_SYSTEM,
			prompt: judgePrompt(judged),
			reasoning: "low",
			// The prompt holds the person's line: it goes to this model or
			// to none.
			exact: true,
			signal: AbortSignal.timeout(JUDGE_WITHIN_MS),
		});
	} catch (error) {
		return `${name} failed: ${error instanceof Error ? error.message : String(error)}`;
	}
	if (!result.ok) return `${name} gave no answer: ${result.error ?? "unknown"}`;
	// A completion that fell to another model would be a judge nobody
	// measured, and its verdict is not taken for the one asked.
	if (result.model !== model.id || result.provider !== model.provider) {
		return `${name} could not be asked`;
	}
	return verdictIn(result.text) ?? `${name} answered with no verdict`;
}

/**
 * Judge `judged`: the light model first, where there is one, and the
 * session's own for a line the light one would send or gave no verdict
 * on. The words of what the need is about are the session's own
 * model's, which read it last.
 */
export async function judgeLine(
	judged: Judged,
	models: { readonly light?: JudgeModel; readonly own: JudgeModel },
	registry: CompletionRegistry,
	complete: Complete,
): Promise<Judgement> {
	const by: string[] = [];
	if (models.light !== undefined) {
		const first = await ask(models.light, judged, registry, complete);
		if (typeof first !== "string") {
			by.push(`${models.light.provider}/${models.light.id}`);
			if (!first.beyond) return { judged: true, verdict: first, by };
		}
	}
	const last = await ask(models.own, judged, registry, complete);
	if (typeof last === "string") return { judged: false, why: last };
	by.push(`${models.own.provider}/${models.own.id}`);
	return { judged: true, verdict: last, by };
}
