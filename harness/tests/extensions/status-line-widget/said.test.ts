/**
 * The status line says its fields on the bus as it draws them, so a
 * window that frames the session can draw the one line itself. Pi
 * draws its own too, and says so, until every window on the session
 * draws the line and its presence holds the footer that says so.
 */
import { SessionManager } from "@earendil-works/pi-coding-agent";
import { afterEach, expect, it, vi } from "vitest";
import statusLine from "../../../extensions/status-line-widget/index.ts";
import { SAY_EVERY_MS } from "../../../extensions/status-line-widget/parts.ts";
import {
	DRAWS_ITS_LINE,
	type Host,
	installHost,
} from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/identity.ts";
import {
	type FooterSaid,
	onFooter,
	sayFooterLaid,
} from "../../../lib/internal/session/footer.ts";
import { extensionRunner } from "../../support/extension-runner.ts";

vi.mock("../../../extensions/status-line-widget/git.ts", () => ({
	Engine: class {
		ask() {}
		stop() {}
	},
}));
vi.mock(
	"../../../extensions/status-line-widget/where.ts",
	async (original) => ({
		...(await original<object>()),
		readWhere: () => ({
			engine: "fake",
			roots: [],
			marks: {
				branch: "",
				more: "~",
				complete: "c",
				active: "a",
				pending: "p",
				thinking: "",
			},
		}),
	}),
);

interface Footer {
	render(columns: number): string[];
}
type FooterFactory = (tui: unknown, theme: unknown, data: unknown) => Footer;

/** What the screen's theme writes before a text it paints as an error. */
const FAILED = "\u001b[31m";

/** A screen that keeps the footer it's given, drawn with `statuses`. */
function screen(statuses: Map<string, string>) {
	const held: { factory?: FooterFactory } = {};
	// How many frames the footer asked the screen to draw.
	const asked = { frames: 0 };
	const ui = new Proxy(
		{
			setFooter(factory: FooterFactory) {
				held.factory = factory;
			},
		},
		{
			get: (target, name) =>
				name in target ? Reflect.get(target, name) : () => undefined,
		},
	);
	const footer = (): Footer | undefined =>
		held.factory?.(
			{
				requestRender() {
					asked.frames += 1;
				},
			},
			// A theme that paints an error alone, as the case of a status's tone wants.
			{
				fg: (colour: string, text: string) =>
					colour === "error" ? `${FAILED}${text}\u001b[39m` : text,
			},
			{
				onBranchChange: () => () => {},
				getGitBranch: () => "main",
				getExtensionStatuses: () => statuses,
			},
		);
	return { ui, footer, asked };
}

/** A session with the status line, its screen, and what its bus hears of footers. */
async function drawing(statuses = new Map<string, string>()) {
	// The line's own clock and timers alone, moved by hand below.
	vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout", "Date"] });
	const manager = SessionManager.inMemory("/work/a");
	const session = extensionRunner(statusLine, "/work/a", manager);
	const heard: FooterSaid[] = [];
	onFooter(session.events, (said) => heard.push(said));
	const { ui, footer, asked } = screen(statuses);
	session.runner.setUIContext(ui as never, "tui");
	await session.start();
	return {
		session,
		heard,
		footer,
		asked,
		drawn: footer(),
		id: manager.getSessionId(),
	};
}

/** Take the host a case installed out again. */
let unhost: (() => void) | undefined;

afterEach(() => {
	vi.useRealTimers();
	unhost?.();
	unhost = undefined;
});

/**
 * A host whose windows on the session `id`, and on no other, all draw
 * the line themselves while `framed.all` is true, as its screens say.
 */
function framedBy(framed: { all: boolean }, id: string): void {
	unhost = installHost({
		viewersSay: (session: string, feature: string) =>
			framed.all && session === id && feature === DRAWS_ITS_LINE,
	} as unknown as Host);
}

type Drawing = Awaited<ReturnType<typeof drawing>>;

/**
 * A presence that takes each footer said on the bus and says so as
 * the mesh does: inside the saying where pi draws, and where its
 * windows do only after it, once a node was read ({@link read}).
 */
function laying({ session }: Drawing): void {
	onFooter(session.events, (said) => {
		const lay = () =>
			sayFooterLaid(session.events, said.session, said.footer.drawn);
		if (said.footer.drawn) lay();
		else queueMicrotask(lay);
	});
}

/** Lets a node's reading that a saying began be told. */
const read = () => Promise.resolve();

/** One frame of the line, drawn as the session's own. */
const frame = ({ drawn, id }: Drawing, footer = drawn) =>
	withSession(id, () => footer?.render(200));

/** Whether each footer heard says pi draws the line, in order. */
const drawnSaid = ({ heard }: Drawing) =>
	heard.map((said) => said.footer.drawn);

/** What a footer heard says on its right, as words. */
const right = (said: FooterSaid | undefined) =>
	said?.footer.right.map((part) => part.text);

it("says its fields for its session as it draws, and that pi draws the line", async () => {
	const { session, heard, drawn, id } = await drawing(
		new Map([
			["mesh", "a status in words"],
			["checks", `${FAILED}\u2715\u001b[39m`],
		]),
	);

	const line = drawn?.render(200);
	await session.stop();

	expect(line, "the footer drew").toBeDefined();
	expect(heard).toHaveLength(1);
	expect(heard[0]?.session).toBe(id);
	expect(heard[0]?.footer).toMatchObject({ drawn: true });
	expect(heard[0]?.footer.left[0]).toEqual({ text: "/work/a", rank: 0 });
	expect(right(heard[0])).toEqual(
		expect.arrayContaining(["a status in words", "main"]),
	);
	expect(
		heard[0]?.footer.right.filter((part) => part.tone !== undefined),
		"a status painted as an error says so on its part",
	).toEqual([{ text: "\u2715", rank: expect.any(Number), tone: "alert" }]);
	expect(session.errors).toEqual([]);
});

// A node may pass a session's footer, as written, to a viewer on
// another machine, which is not otherwise told the session's fence.
it("draws a status that says the fence on pi's own line, and says none of it", async () => {
	const { session, heard, drawn } = await drawing(
		new Map([
			["mesh", "a status in words"],
			["fence", "fenced, strict"],
		]),
	);

	const line = drawn?.render(200);
	await session.stop();

	expect(line?.join("\n")).toContain("fenced, strict");
	expect(right(heard[0])).toContain("a status in words");
	expect(right(heard[0])).not.toContain("fenced, strict");
	expect(JSON.stringify(heard), "no part says it").not.toContain("fenced");
});

it("stands its line down where every window on it draws the line itself, once its presence holds that", async () => {
	const at = await drawing(new Map([["mesh", "a status in words"]]));
	framedBy({ all: true }, at.id);
	laying(at);

	const asked = frame(at);
	await read();
	const rows = frame(at);
	await at.session.stop();

	expect(asked?.join("\n"), "kept until its node is read").toContain("/work/a");
	expect(rows, "pi draws no row of its own").toEqual([]);
	expect(drawnSaid(at)).toEqual([false]);
	expect(at.heard[0]?.footer.left[0]).toEqual({ text: "/work/a", rank: 0 });
	expect(right(at.heard[0]), "its parts are said all the same").toContain(
		"a status in words",
	);
});

// With no mesh, before its peer is made, or where the presence holds
// another footer still, a window has nothing to draw the line from.
it("keeps its line until its own presence holds the footer that stands it down", async () => {
	const at = await drawing();
	framedBy({ all: true }, at.id);

	const untold = frame(at);
	sayFooterLaid(at.session.events, "another-session", false);
	const others = frame(at);
	sayFooterLaid(at.session.events, at.id, true);
	const own = frame(at);
	const frames = at.asked.frames;
	sayFooterLaid(at.session.events, at.id, false);
	const told = frame(at);
	await at.session.stop();

	expect(untold?.join("\n"), "no presence took it").toContain("/work/a");
	expect(others?.join("\n"), "another's is not its own").toContain("/work/a");
	expect(own?.join("\n"), "its own says pi draws").toContain("/work/a");
	expect(at.asked.frames, "a frame is asked for as it is laid").toBe(
		frames + 1,
	);
	expect(told, "its own presence holds it").toEqual([]);
	expect(drawnSaid(at), "what it asks for is said once").toEqual([false]);
});

it("keeps its line for windows on another session, and under a host that can't say", async () => {
	const at = await drawing();
	framedBy({ all: true }, "another-session");
	laying(at);
	const others = frame(at);
	unhost?.();
	unhost = installHost({} as unknown as Host);
	vi.advanceTimersByTime(SAY_EVERY_MS);
	const older = frame(at);
	await at.session.stop();

	expect(others?.join("\n")).toContain("/work/a");
	expect(older?.join("\n")).toContain("/work/a");
	expect(drawnSaid(at)).toEqual([true]);
});

// A window with no line of its own beside one that draws it would be
// left with none while the saying waits out its pace.
it("draws again the moment a window that draws none joins, and stands down again only once that is laid", async () => {
	const framed = { all: true };
	const at = await drawing();
	framedBy(framed, at.id);
	laying(at);
	frame(at);
	await read();

	framed.all = false;
	const joined = frame(at);
	const saidAtTheJoin = at.heard.length;
	vi.advanceTimersByTime(SAY_EVERY_MS);
	framed.all = true;
	const leaving = frame(at);
	vi.advanceTimersByTime(SAY_EVERY_MS);
	await read();
	const left = frame(at);
	await at.session.stop();

	expect(joined?.join("\n"), "pi's line is back at once").toContain("/work/a");
	expect(saidAtTheJoin, "the turn waits out the pace as any change").toBe(1);
	expect(
		leaving?.join("\n"),
		"kept while the presence says pi draws",
	).toContain("/work/a");
	expect(left, "and stood down once it says otherwise").toEqual([]);
	expect(drawnSaid(at)).toEqual([false, true, false]);
});

it("keeps its line where a status says the fence, which no window is told", async () => {
	const at = await drawing(new Map([["fence", "fenced, strict"]]));
	framedBy({ all: true }, at.id);
	laying(at);

	const line = frame(at);
	sayFooterLaid(at.session.events, at.id, false);
	const told = frame(at);
	await at.session.stop();

	expect(line?.join("\n")).toContain("fenced, strict");
	expect(told?.join("\n"), "whatever its presence holds").toContain(
		"fenced, strict",
	);
	expect(drawnSaid(at)).toEqual([true]);
});

it("says nothing again where a status that says the fence is all that changed", async () => {
	const statuses = new Map([
		["mesh", "a status in words"],
		["fence", "fenced, strict"],
	]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);

	statuses.set("fence", "fenced, read only");
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	const line = drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	await session.stop();

	expect(line?.join("\n")).toContain("fenced, read only");
	expect(heard).toHaveLength(1);
});

it("says nothing again for a line drawn the same, at any width, however long after", async () => {
	const { session, heard, drawn } = await drawing();

	drawn?.render(200);
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	drawn?.render(40);
	vi.advanceTimersByTime(SAY_EVERY_MS * 2);
	drawn?.render(120);
	await session.stop();

	expect(heard).toHaveLength(1);
});

it("says a change drawn soon after a saying once its time is up, as it then stands", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);
	statuses.set("mesh", "three");
	drawn?.render(200);
	const before = heard.length;

	vi.advanceTimersByTime(SAY_EVERY_MS);
	await session.stop();

	expect(before).toBe(1);
	expect(heard).toHaveLength(2);
	expect(right(heard[1])).toContain("three");
	expect(session.errors).toEqual([]);
});

it("says nothing more once its session is shut down, a change that waited included", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);

	await session.stop();
	session.runner.invalidate("This extension ctx is stale.");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);
	statuses.set("mesh", "three");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);

	expect(heard).toHaveLength(1);
	expect(session.errors).toEqual([]);
});

it("draws no row once shut down where its line stood down", async () => {
	const at = await drawing();
	framedBy({ all: true }, at.id);
	laying(at);
	frame(at);
	await read();
	frame(at);

	await at.session.stop();
	at.session.runner.invalidate("This extension ctx is stale.");

	expect(at.drawn?.render(200), "no stale row under the window's").toEqual([]);
	expect(at.session.errors).toEqual([]);
});

// A session started again is a new peer, whose presence holds no
// footer until it is told one.
it("draws its line for a session started again until its presence holds its footer anew", async () => {
	const at = await drawing();
	framedBy({ all: true }, at.id);
	sayFooterLaid(at.session.events, at.id, false);
	const stood = frame(at);

	await at.session.start();
	const again = at.footer();
	const anew = frame(at, again);
	sayFooterLaid(at.session.events, at.id, false);
	const told = frame(at, again);
	await at.session.stop();

	expect(stood).toEqual([]);
	expect(anew?.join("\n"), "its new peer holds none").toContain("/work/a");
	expect(told).toEqual([]);
});

// A reload or a new session on the same screen is a new peer, which
// holds no footer until it is told one.
it("says its footer anew for a session started again, though the line is the same", async () => {
	const { session, heard, footer, drawn } = await drawing();
	drawn?.render(200);

	await session.start();
	footer()?.render(200);
	await session.stop();

	expect(heard).toHaveLength(2);
	expect(heard[1]?.footer).toEqual(heard[0]?.footer);
});

it("says nothing for the session before once started again, a change that waited included", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, footer, drawn } = await drawing(statuses);
	drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);

	await session.start();
	footer()?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS * 3);
	await session.stop();

	expect(heard.map(right)).toEqual([
		expect.arrayContaining(["one"]),
		expect.arrayContaining(["two"]),
	]);
});

// The late saying runs from a timer, with nothing around it to
// catch what a hearer on the bus throws.
it("is not ended by a hearer of its footer that throws, at once or when a change falls due", async () => {
	const statuses = new Map([["mesh", "one"]]);
	const { session, heard, drawn } = await drawing(statuses);
	onFooter(session.events, () => {
		throw new Error("a hearer's own fault");
	});

	const first = drawn?.render(200);
	statuses.set("mesh", "two");
	drawn?.render(200);
	vi.advanceTimersByTime(SAY_EVERY_MS);
	await session.stop();

	expect(first, "the line drew").toBeDefined();
	expect(heard).toHaveLength(2);
});
