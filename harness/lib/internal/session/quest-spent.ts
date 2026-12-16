/**
 * What a quest's sessions spent since a moment, asked over pi's bus so
 * the asker imports none of the extension that keeps the ledger.
 *
 * A session's own reading (lib/mesh/own-reading.ts) says what its
 * quest spent in seven days beside what it landed, and the extension
 * that says the reading is not the one that reads the ledger. Whoever
 * keeps the ledger hands the ask its answer before `emit` returns, as
 * a promise, since a ledger is read from a file. An ask nobody takes
 * has no answer, and neither has one whose answer is late or is no
 * pair of amounts: a reading then says nothing of spend, never nought.
 */

/** Asked on the bus; the payload is a {@link QuestSpentAsk}. */
export const QUEST_SPENT_ASK = "session:quest-spent-ask:v1";

/** What a quest's sessions spent, in dollars. */
export interface QuestSpent {
	/** In this machine's own logs. */
	readonly here: number;
	/** As sessions on other machines said they took. */
	readonly said: number;
}

/** What {@link QUEST_SPENT_ASK} carries, answered by whoever keeps the ledger. */
export interface QuestSpentAsk {
	readonly quest: string;
	/** The moment the spend is counted from, in milliseconds. */
	readonly since: number;
	/** The answer on its way: nothing where the ledger can't say. */
	spent?: Promise<unknown>;
}

/** Whether a payload is a {@link QuestSpentAsk}. */
export function isQuestSpentAsk(data: unknown): data is QuestSpentAsk {
	return (
		typeof data === "object" &&
		data !== null &&
		"quest" in data &&
		typeof data.quest === "string" &&
		"since" in data &&
		typeof data.since === "number"
	);
}

/** An amount as an answer gives one: a finite number, nought or more. */
const isAmount = (value: unknown): value is number =>
	typeof value === "number" && Number.isFinite(value) && value >= 0;

/** The pair of amounts `answer` holds, or nothing where it holds none. */
function spentIn(answer: unknown): QuestSpent | undefined {
	if (typeof answer !== "object" || answer === null) return undefined;
	const here: unknown = Reflect.get(answer, "here");
	const said: unknown = Reflect.get(answer, "said");
	return isAmount(here) && isAmount(said) ? { here, said } : undefined;
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/**
 * Ask the bus what `quest` spent since `since`, waiting `wait`
 * milliseconds at the most: nothing where nobody that keeps a ledger
 * took the ask, where its answer failed or came late, or where it is
 * no pair of amounts. A late answer is nobody's to hear.
 */
export async function askQuestSpent(
	bus: Bus,
	quest: string,
	since: number,
	wait: number,
): Promise<QuestSpent | undefined> {
	const ask: QuestSpentAsk = { quest, since };
	bus.emit(QUEST_SPENT_ASK, ask);
	if (!(ask.spent instanceof Promise)) return undefined;
	let timer: ReturnType<typeof setTimeout> | undefined;
	const late = new Promise<undefined>((resolve) => {
		timer = setTimeout(() => resolve(undefined), wait);
	});
	try {
		return spentIn(
			await Promise.race([ask.spent.catch(() => undefined), late]),
		);
	} finally {
		clearTimeout(timer);
	}
}
