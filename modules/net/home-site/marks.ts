// The drawings: each device in the house as itself, and the small marks of
// its controls. A thermostat is a dial, its ring the span a set point may
// take, a dot where the house is now and a tick at each set point, the arc
// between the house and where it heads lit while it heats or cools. A TV is
// a screen, aglow while it's on and dark with its standby light while it
// waits; a box net drives as a TV is a screen too, neither, as its power
// is never read. A game console is a pad, lit while it's on the network.
// A printer is a printer with its sheet. A lock is a padlock, its shackle
// shut while locked and lifted open while unlocked, lit, since an open
// door is the one state worth a glance. One that stopped answering, or a
// console away, is drawn in outline alone, dashed, so it reads as last
// known. No word is drawn on a drawing: its words are the
// row's. Nothing here touches the page, so each is proven in node.

import type { ControlKind, Doing } from "./outline.ts";

/**
 * The dial's centre, its ring's radius, and the span of degrees Celsius its ring takes. The
 * centre stands its radius in, so the ring's ink starts at the drawing's left edge, the page's
 * one left edge its title's ink keeps too; a cold set point's tick or the dot reaching past it
 * draws into the margin, as the sheet lets a drawing.
 */
const DIAL = { x: 19, y: 27, r: 19, coldest: 5, hottest: 35 } as const;
/** How far round the ring runs, in degrees of a turn, its gap at the bottom. */
const SWEEP = 270;
/** Where the ring starts, in degrees from three o'clock, clockwise: down and to the left. */
const START = 135;
const HALF_TURN = 180;
/** How far a set point's tick reaches either side of the ring. */
const TICK = 4.5;

/** A figure to two places at most, as a drawing's coordinates are written. */
function at(n: number): number {
  return Number(n.toFixed(2));
}

/** The angle a temperature stands at on the ring, held to its span, in radians. */
function angleOf(c: number): number {
  const held = Math.min(DIAL.hottest, Math.max(DIAL.coldest, c));
  const share = (held - DIAL.coldest) / (DIAL.hottest - DIAL.coldest);
  return ((START + share * SWEEP) * Math.PI) / HALF_TURN;
}

/** The point at `angle` on a circle of radius `r` round the dial's centre. */
function point(angle: number, r: number = DIAL.r): readonly [number, number] {
  return [at(DIAL.x + r * Math.cos(angle)), at(DIAL.y + r * Math.sin(angle))];
}

/** The ring's arc from `from` to `to`, both in °C, drawn clockwise from the colder. */
function arc(from: number, to: number): string {
  const [low, high] = from <= to ? [from, to] : [to, from];
  const [a, b] = [angleOf(low), angleOf(high)];
  const [x1, y1] = point(a);
  const [x2, y2] = point(b);
  const large = b - a > Math.PI ? 1 : 0;
  return `M${x1} ${y1}A${DIAL.r} ${DIAL.r} 0 ${large} 1 ${x2} ${y2}`;
}

/** A set point's tick across the ring. */
function tick(c: number): string {
  const angle = angleOf(c);
  const [x1, y1] = point(angle, DIAL.r - TICK);
  const [x2, y2] = point(angle, DIAL.r + TICK);
  return `<path class="tick" d="M${x1} ${y1}L${x2} ${y2}"/>`;
}

/** What a thermostat's dial is drawn from. */
interface Dialled {
  readonly doing: Doing;
  readonly temperatureC: number | undefined;
  /** Its set points: one, or two while it keeps a range. */
  readonly points: readonly number[];
}

/**
 * The set point the house heads for: heating, the lowest, and cooling, the highest, which in
 * auto are the heat-below and cool-above ends. A thermostat runs on a little past its point, so
 * where the house is now never picks the other end: a house heating already past its point
 * draws its short arc back to that point, as it is, rather than on to the cooling end.
 */
function heading(points: readonly number[], doing: Doing): number | undefined {
  if (doing === "heating") {
    return points[0];
  }
  return doing === "cooling" ? points.at(-1) : undefined;
}

/** A thermostat drawn as a dial, named for a screen reader by what its row says. */
function dial({ doing, temperatureC, points }: Dialled): string {
  const parts = [`<path class="ring" d="${arc(DIAL.coldest, DIAL.hottest)}"/>`];
  const toward = heading(points, doing);
  if (temperatureC !== undefined && toward !== undefined) {
    parts.push(`<path class="run ${doing}" d="${arc(temperatureC, toward)}"/>`);
  }
  parts.push(...points.map(tick));
  if (temperatureC !== undefined) {
    const [x, y] = point(angleOf(temperatureC));
    parts.push(`<circle class="now" cx="${x}" cy="${y}" r="3"/>`);
  }
  return `<svg class="drawing dial ${doing}" viewBox="0 0 52 52" aria-hidden="true">${parts.join("")}</svg>`;
}

/** A TV drawn as a screen on its stand, aglow while on, its standby light while it waits. */
function screen(doing: Doing): string {
  const light = doing === "standby" ? '<circle class="light" cx="41" cy="33" r="1.3"/>' : "";
  // The glass starts at the drawing's left edge, as the dial's ring does.
  return `<svg class="drawing screen ${doing}" viewBox="0 0 52 52" aria-hidden="true"><rect class="glass" x="0" y="9" width="46" height="28" rx="2.5"/><path class="stand" d="M23 37v6M15 44h16"/>${light}</svg>`;
}

/**
 * A game console drawn as a pad held in two hands, its cross to the left and two keys to the
 * right, lit while it's on; one away is dashed as a silent TV is. Its body starts at the
 * drawing's left edge, as the dial's ring does.
 */
function pad(doing: Doing): string {
  const body =
    "M12 13h22c6 0 10 4 11 10l1 8c.8 5-2.6 8-6 8-2.5 0-4-1.6-5.5-4l-2-3h-19l-2 3c-1.5 2.4-3 4-5.5 4-3.4 0-6.8-3-6-8l1-8c1-6 5-10 11-10z";
  return `<svg class="drawing pad ${doing}" viewBox="0 0 52 52" aria-hidden="true"><path class="body" d="${body}"/><path class="keys" d="M12 18.5v7M8.5 22h7"/><circle class="keys" cx="33" cy="20" r="1.6"/><circle class="keys" cx="37" cy="24" r="1.6"/></svg>`;
}

/** A printer drawn with its sheet coming out, its body starting at the drawing's left edge. */
function printer(doing: Doing): string {
  return `<svg class="drawing printer ${doing}" viewBox="0 0 52 52" aria-hidden="true"><path class="sheet" d="M11 19V8h24v11"/><rect class="body" x="0" y="19" width="46" height="16" rx="2.5"/><path class="sheet" d="M11 31v10h24V31"/></svg>`;
}

/**
 * A lock drawn as a padlock, its shackle shut into its body while locked, or jammed, which
 * holds the door as locked does, and lifted and turned open while unlocked. Its body starts at
 * the drawing's left edge, as the dial's ring does.
 */
function padlock(doing: Doing): string {
  const shackle =
    doing === "unlocked" ? "M10 22v-9a10 10 0 0 1 19-4" : "M10 22v-7a10 10 0 0 1 20 0v7";
  return `<svg class="drawing padlock ${doing}" viewBox="0 0 52 52" aria-hidden="true"><path class="shackle" d="${shackle}"/><rect class="body" x="0" y="22" width="40" height="22" rx="3"/><path class="keyhole" d="M20 30v6"/></svg>`;
}

/** The small marks of a control, one shape for what it is. */
const CONTROLS: { readonly [kind in ControlKind]: string } = {
  mode: '<circle cx="8" cy="8" r="5.5"/><path d="M8 2.5v11"/>',
  heat: '<path d="M8 14.5c-2.9 0-4.6-2-4.6-4.5 0-2.6 2-3.8 2.6-6.5 1.3 1 1.7 2.4 1.6 3.6 1-0.6 1.6-1.6 1.7-2.8 1.9 1.5 3.3 3.5 3.3 5.7 0 2.5-1.7 4.5-4.6 4.5z"/>',
  cool: '<path d="M8 1.5v13M2.4 4.75l11.2 6.5M2.4 11.25l11.2-6.5"/>',
  power: '<path d="M8 2v6"/><path d="M4.6 4.4a5.2 5.2 0 1 0 6.8 0"/>',
  apps: '<rect x="2" y="2" width="5" height="5" rx="1"/><rect x="9" y="2" width="5" height="5" rx="1"/><rect x="2" y="9" width="5" height="5" rx="1"/><rect x="9" y="9" width="5" height="5" rx="1"/>',
  remote:
    '<rect x="5" y="1.5" width="6" height="13" rx="2"/><circle cx="8" cy="5" r="1"/><path d="M6.5 9h3M6.5 11.5h3"/>',
  bolt: '<rect x="2.5" y="7" width="11" height="7.5" rx="1.5"/><path d="M5 7V5a3 3 0 0 1 6 0v2"/>',
};

/** A control's mark. */
function control(kind: ControlKind): string {
  return `<svg class="mk" viewBox="0 0 16 16" aria-hidden="true">${CONTROLS[kind]}</svg>`;
}

/** The dot a value wears where its control stands now, said aloud as where it stands. */
const CHOSEN =
  '<svg class="mk chosen" viewBox="0 0 16 16" role="img" aria-label="where it stands"><title>where it stands</title><circle cx="8" cy="8" r="3.5"/></svg>';

export { CHOSEN, control, dial, pad, padlock, printer, screen };
