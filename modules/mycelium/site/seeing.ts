// How the map is seen: the view his hands give it, the glide that takes it to
// another, and the follow that keeps the keys' mark in sight. The page says
// what it holds each time; this draws that on the stage in the view it has,
// and says how near that is at the map's edge.

import { bare } from "./bare.ts";
import { Owed } from "./follow.ts";
import { writeNear } from "./footing.ts";
import { Gestures } from "./gestures.ts";
import { Glide } from "./glide.ts";
import { actedOn, type Pointer } from "./held.ts";
import type { Now } from "./model.ts";
import type { Placing } from "./placing.ts";
import { asked, reachOf } from "./reach.ts";
import { Scale } from "./scale.ts";
import type { Stage } from "./stage.ts";
import { type View, viewOf } from "./view.ts";
import type { Reached } from "./walk.ts";
import type { Web } from "./web.ts";

/** What the page holds as the map is drawn. */
interface Held {
  readonly now: Now | undefined;
  readonly web: Web | undefined;
  /** The cell opened, and the one the keys hold. */
  readonly open: string | null;
  readonly cursor: string | null;
  /**
   * The marks that stand while the rest step back, none while every mark stands: asked
   * as a draw reads them, since they are worked out of the whole web at each ask.
   */
  readonly found: () => ReadonlySet<string> | null;
  /** Whether the outline stands in the map's place. */
  readonly outlined: boolean;
}

/** Where the view is drawn and said, and what places and points at its marks. */
interface Parts {
  readonly map: HTMLDivElement;
  /** The ways closer and back out, at the map's edge, and the scale of the view's steps. */
  readonly ways: readonly [HTMLButtonElement, HTMLButtonElement];
  readonly scale: HTMLElement;
  readonly stage: Stage;
  readonly placing: Placing;
  readonly pointer: Pointer;
}

/** The view the map is seen in. */
class Seeing {
  /** The view he has of the web with nothing open: the whole of it until his hands go closer. */
  readonly hands: Gestures;
  readonly #parts: Parts;
  readonly #held: () => Held;
  // A reading or a resized window that lands in a glide moves no view; the follow it would
  // have had is owed, where the keys' mark was in sight as the glide began (follow.ts), and
  // taken up as the glide comes to rest.
  readonly #owed = new Owed();
  readonly #glide: Glide;
  readonly #scale: Scale;

  /**
   * Sees what `held` gives on `parts`. The scale of the view's steps goes where a press or
   * a key on it says, `stepped` told by how much, and a press on it leaves the keys with
   * the map.
   */
  constructor(parts: Parts, held: () => Held, stepped: (by: number) => void) {
    this.#parts = parts;
    this.#held = held;
    this.#glide = new Glide((settled) => {
      this.#draw(settled);
      if (settled && this.#owed.taken()) {
        this.hands.hold(held().cursor);
      }
    });
    this.hands = new Gestures(
      parts.map,
      () => (held().open === null ? parts.placing : undefined),
      (glided) => this.show(glided),
    );
    this.#scale = new Scale(parts.scale, stepped, () => parts.map.focus({ preventScroll: true }));
    // A web that is painted may come to rest before its painting is whole (painted.ts):
    // it says it has settled only once it is.
    parts.stage.whenWhole(() => {
      parts.map.dataset["state"] = "settled";
    });
  }

  /** The mark `id`, else the one a key acts on, as last drawn, where a person can see it there. */
  inSight(id?: string | null): Reached | undefined {
    const { cursor, web } = this.#held();
    const on = id === undefined ? actedOn(this.#parts.pointer.on, cursor, web) : id;
    return this.#parts.stage.walked.find((each) => each.id === on && each.unseen !== true);
  }

  /**
   * Says how near the map is seen: the foot's words for the view, and the scale of its steps
   * at the map's edge, which a cell that is open hides, the view being in on that cell until
   * it is stepped out of. The outline has no view, so there none of them shows.
   */
  sayNear(): void {
    const { open, outlined } = this.#held();
    const seen = { open: open !== null, closer: this.hands.closer, last: this.hands.closest };
    writeNear(this.#parts.ways, { ...seen, outline: outlined });
    this.#scale.say(seen.open || outlined ? undefined : this.hands.view.z);
  }

  /**
   * Draws the map after a reading, a walk or a resized window. The view follows the keys
   * (follow.ts) where they have just `arrived` out of sight, and where a reading or a
   * resized window took their mark out of it: never where his hands did, nor while it
   * glides, when a reading would aim again a view a hand has since moved.
   */
  follow(arrived: boolean): void {
    const { cursor } = this.#held();
    const moving = this.#glide.moving;
    const seen = arrived || !(moving || this.inSight(cursor) === undefined);
    if (moving && !arrived) {
      this.#owed.lands();
    }
    const followed = seen && this.hands.hold(cursor);
    if (!(followed || this.#glide.moving)) {
      this.show(false);
    }
  }

  /** Draws the map in the view it now has: glided there where `glided`, else at once. */
  show(glided: boolean): void {
    if (glided) {
      this.#owed.begins(this.inSight(this.#held().cursor) !== undefined);
      this.#glide.to(this.#view());
    } else {
      // A view set at once, as his hands set it, owes the keys no follow.
      this.#owed.taken();
      this.#glide.set(this.#view());
      this.#draw(true);
    }
  }

  /** The view of what is open now: in on the open cell, or the view he has of the web. */
  #view(): View {
    const { places, frame } = this.#parts.placing;
    const { open } = this.#held();
    const at = open === null ? undefined : places?.get(open);
    return at === undefined || frame === undefined ? this.hands.view : viewOf(frame, at);
  }

  /** Draws the map as it stands, `settled` once the view has come to rest. */
  #draw(settled: boolean): void {
    const { map, stage, placing, pointer } = this.#parts;
    const { places, frame } = placing;
    const { now, web, open, cursor, found } = this.#held();
    if (web === undefined || places === undefined || frame === undefined) {
      return;
    }
    const scene = { web, places, frame, view: this.#glide.view, open, found: found(), settled };
    const going = settled ? undefined : this.#glide.going;
    const whole = stage.draw({
      ...scene,
      cursor: pointer.shown(cursor),
      bare: bare(),
      ...(going === undefined ? {} : { glide: going }),
    });
    // At rest and not yet whole, it is settling: nothing moves, and the painting goes on.
    const rested = whole ? "settled" : "settling";
    map.dataset["state"] = settled ? rested : "gliding";
    map.dataset["marks"] = String(stage.shown.size);
    this.sayNear();
    if (asked(location.search) && now !== undefined) {
      document.documentElement.dataset["reach"] = JSON.stringify(
        reachOf(now, { web, placed: new Set(stage.shown.keys()) }),
      );
    }
  }
}

export { Seeing };
