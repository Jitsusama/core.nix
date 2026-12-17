// The map painted whole, for a web of more marks than the page can keep an
// element each for. At ten thousand cells a drawing that wrote each mark's
// element and stroked each line again took a second for each key: the
// browser alone spends a tenth of a second or more each time every mark's
// element moves, steps back or is shown, and the lines are twenty thousand
// strokes. So past that size the lines and the marks are each painted once
// into a layer of their own (layer.ts), kept for as long as the web stands
// as it was painted, and a drawing lays the layers on the canvas: the lit
// lines are few, and painted over a layer once for each cell they are of.
// The keys walking the marks paint nothing again.
//
// A glide moves the layer it began on and, once the layer of where it is
// going is painted, fades the one into the other, so each mark and line is
// exactly as it stands at both ends and never jumps between. A layer is
// painted in slices, a few milliseconds a frame, so no frame waits on it;
// until one is whole the last whole one stands in its place, moved to the
// view. What is painted is scene.ts's and dots.ts's to say; this keeps it.

import { type DotInks, dotsOf } from "./dots.ts";
import {
  type Ground,
  Layer,
  layOn,
  lightOn,
  type Over,
  type Size,
  sameGround,
  sameView,
  unlitOf,
} from "./layer.ts";
import type { Box as Room } from "./layout.ts";
import type { Box as Plate } from "./lines.ts";
import { clear, clipOut, type Inks, sized } from "./paint.ts";
import { linesOf, type Scene, type Shown, shownOf } from "./scene.ts";
import type { View } from "./view.ts";

/**
 * How long the painting of a layer may run in one frame, in milliseconds:
 * beside a drawing, and in a frame at rest that does nothing else.
 */
const SLICE_MS = 8;
const ALONE_MS = 12;
/** How many layers are kept: the view he has and the one a cell opens to, or the one before. */
const KEPT = 2;
/** How many of a glide's drawings the first frame he sees takes: one unlaid, and the one laid. */
const FIRST = 2;

/** What one drawing of the painted map is of. */
interface Picture {
  readonly scene: Scene;
  readonly shown: ReadonlyMap<string, Shown>;
  /** The names' plates, which every line is knocked out round. */
  readonly plates: readonly Plate[];
  /** Where the ground clears softly: under an opened cell's outline and the head. */
  readonly clearings: readonly Room[];
  readonly inks: Inks;
  readonly dotInks: DotInks;
  /** How far the ring of a mark that needs him or is stuck stands off it, in px. */
  readonly out: number;
}

/** The glide under way: where it goes, and how far along it was as its layer came whole. */
interface Going {
  readonly to: View;
  frames: number;
  since: number | undefined;
}

/** The layers a view on the move is laid from: one, or `share` of the way from one into another. */
interface Fade {
  readonly from: Layer;
  readonly to?: Layer;
  readonly share?: number;
}

/** The map's lines and marks, painted on `canvas` from layers kept. */
class Painted {
  readonly #canvas: HTMLCanvasElement;
  readonly #whole: () => void;
  /** The layers kept, the newest first. */
  #layers: Layer[] = [];
  /** The layer last shown whole, which stands in for one still being painted. */
  #from: Layer | undefined;
  #last: Picture | undefined;
  #frame: number | undefined;
  #going: Going | undefined;
  /** The clearings as one painting, and what they are of, as one word. */
  #cleared: { readonly of: string; readonly canvas: HTMLCanvasElement } | undefined;

  /** Paints on `canvas`, and tells `whole` once a drawing left unfinished is whole. */
  constructor(canvas: HTMLCanvasElement, whole: () => void) {
    this.#canvas = canvas;
    this.#whole = whole;
  }

  /**
   * Draws `picture`, and answers whether it is drawn whole: at rest, each
   * line and mark exactly as it stands. Where it is not, what is kept
   * stands in, the painting goes on a slice a frame, and `whole` is told
   * as it ends.
   */
  draw(picture: Picture): boolean {
    this.#last = picture;
    if (this.#frame !== undefined) {
      cancelAnimationFrame(this.#frame);
      this.#frame = undefined;
    }
    return picture.scene.settled ? this.#rest(picture) : this.#glide(picture);
  }

  /** Forgets every layer, as when the map goes back to an element a mark. */
  forget(): void {
    for (const layer of this.#layers) {
      layer.drop();
    }
    [this.#layers, this.#from, this.#last, this.#going] = [[], undefined, undefined, undefined];
  }

  /**
   * Draws `picture` at rest: its own layer once that is whole, till then
   * what stands in, which is laid once and left while the painting goes on.
   */
  #rest(picture: Picture, again = false): boolean {
    if (this.#going !== undefined) {
      this.#going = undefined;
      for (const layer of this.#layers) {
        layer.rest();
      }
    }
    const size = sized(this.#canvas);
    const want = this.#layerOf(picture, picture.scene.view, size);
    want.more(performance.now() + (again ? ALONE_MS : SLICE_MS));
    if (want.done) {
      this.#from = want;
      this.#lay(picture, size, want);
      return true;
    }
    // With nothing whole to stand in, as on a first visit, the web comes as it is painted.
    if (!again || this.#from === undefined) {
      this.#lay(picture, size, this.#from ?? want);
    }
    this.#frame = requestAnimationFrame(() => {
      this.#frame = undefined;
      if (this.#last === picture && this.#rest(picture, true)) {
        this.#whole();
      }
    });
    return false;
  }

  /**
   * Draws `picture` with its view on the move: the layer it moved off,
   * moved to the view, and in a glide faded into the layer of where it is
   * going once that is painted. A glide's first frame paints nothing new,
   * so a key is answered at once.
   */
  #glide(picture: Picture): boolean {
    const size = sized(this.#canvas);
    const { glide, view } = picture.scene;
    const from = this.#from ?? this.#layers[0] ?? this.#layerOf(picture, view, size);
    if (!from.done) {
      // Nothing is whole yet, as on a first visit: what is painted so far is laid as it is.
      this.#lay(picture, size, from);
      return false;
    }
    if (glide === undefined) {
      this.#going ??= { to: view, frames: 0, since: undefined };
      this.#moved(picture, size, { from });
      return false;
    }
    if (this.#going === undefined || !sameView(this.#going.to, glide.to)) {
      this.#going = { to: glide.to, frames: 0, since: undefined };
    }
    const going = this.#going;
    going.frames += 1;
    if (going.frames === 1) {
      // A glide draws its first frame as it is asked for, in the key's own turn, and its
      // second before the screen is next painted: only that one is seen, so only it is laid.
      return false;
    }
    const ground = this.#groundOf(picture, glide.to, size);
    const kept = this.#layers.find((each) => sameGround(each.ground, ground));
    const to = kept ?? (going.frames > FIRST ? this.#layerOf(picture, glide.to, size) : undefined);
    // Working out what a layer holds is a frame's work by itself at ten thousand cells, so
    // the frame that makes one paints none of it.
    if (kept !== undefined && !kept.done && going.frames > FIRST) {
      kept.more(performance.now() + SLICE_MS);
    }
    // The first frame seen lays the one layer, so it is as light as a frame can be.
    if (to?.done !== true || to === from || going.frames <= FIRST) {
      this.#moved(picture, size, { from });
      return false;
    }
    going.since ??= glide.share;
    const share = (glide.share - going.since) / Math.max(1e-6, 1 - going.since);
    this.#moved(picture, size, { from, to, share: Math.min(1, Math.max(0, share)) });
    return false;
  }

  /** The ground `picture` stands on in `view`. */
  #groundOf(picture: Picture, view: View, size: Size): Ground {
    const { web, places, open, found } = picture.scene;
    const ids = found === null ? [] : [...found].sort((one, other) => (one < other ? -1 : 1));
    return {
      ...size,
      web,
      places,
      view,
      open,
      found: found === null ? "" : `:${ids.join(" ")}`,
      look: [...Object.values(picture.inks), ...Object.values(picture.dotInks)].join(" "),
    };
  }

  /** The layer of `picture` in `view`: the one kept, else a new one with nothing painted yet. */
  #layerOf(picture: Picture, view: View, size: Size): Layer {
    const ground = this.#groundOf(picture, view, size);
    const kept = this.#layers.find((each) => sameGround(each.ground, ground));
    if (kept !== undefined) {
      return kept;
    }
    const { web, places, frame, open, cursor, found } = picture.scene;
    const scene: Scene = { web, places, frame, view, open, cursor, found, settled: true };
    const shown = sameView(view, picture.scene.view) ? picture.shown : shownOf(scene);
    // An opened cell's own lines are lit whatever the keys are on, so its layer holds them
    // and the rings with the rest; a layer of none holds every line unlit.
    const lines = open === null ? undefined : linesOf(scene, shown);
    const layer = new Layer(
      ground,
      {
        scene,
        shown,
        strokes: lines?.strokes ?? unlitOf(scene, shown),
        rings: lines?.rings ?? [],
        dots: dotsOf(shown.values()),
        inks: picture.inks,
        dotInks: picture.dotInks,
        out: picture.out,
      },
      () => this.#canvas.ownerDocument.createElement("canvas"),
    );
    const layers = [layer, ...this.#layers];
    // The layer that stands in is kept however old, since nothing else may be whole.
    const keep = layers.filter((each, at) => at < KEPT || each === this.#from);
    for (const each of layers.filter((one) => !keep.includes(one))) {
      each.drop();
    }
    this.#layers = keep;
    return layer;
  }

  /**
   * Lays `picture` on the canvas from `layer` as it stands at rest: its
   * lines with the lit ones and the rings over them, knocked out round the
   * names; then its marks; and the ground cleared softly last. A layer
   * that stands in for the picture's own is moved to the view.
   */
  #lay(picture: Picture, size: Size, layer: Layer): void {
    const pen = this.#canvas.getContext("2d");
    if (pen === null) {
      return;
    }
    const on = { size, view: picture.scene.view };
    this.#upright(pen, size);
    pen.save();
    clipOut(pen, picture.plates, size.width, size.height);
    layOn(pen, layer.lit(...this.#litOf(picture, layer)), layer.ground, on);
    pen.restore();
    layOn(pen, layer.dots, layer.ground, on);
    this.#clear(pen, size, picture.clearings);
  }

  /**
   * What `layer`'s lit lines are of, as one word, and what paints them:
   * the lines of the cell the keys of `picture` are on, and the rings,
   * each as it stands on the layer's own ground.
   */
  #litOf(picture: Picture, layer: Layer): [string, Over] {
    const { cursor } = picture.scene;
    const of = { scene: { ...layer.scene, cursor }, shown: layer.shown };
    return [cursor ?? "", (pen) => lightOn(pen, of, picture.inks)];
  }

  /**
   * Clears the ground softly under each of `rooms`. A soft edge is a blur,
   * a millisecond a room each time it is painted, so the rooms are painted
   * once, on a canvas kept for as long as they stand where they do, and
   * each drawing is cleared with that.
   */
  #clear(pen: CanvasRenderingContext2D, size: Size, rooms: readonly Room[]): void {
    if (rooms.length === 0) {
      return;
    }
    const said = rooms.map((room) => [room.x0, room.y0, room.x1, room.y1].join(" "));
    const of = [size.width, size.height, size.scale, ...said].join(" ");
    if (this.#cleared?.of !== of) {
      const canvas = this.#cleared?.canvas ?? this.#canvas.ownerDocument.createElement("canvas");
      // Sizing a canvas wipes it, the same size too.
      [canvas.width, canvas.height] = [this.#canvas.width, this.#canvas.height];
      const on = canvas.getContext("2d");
      if (on !== null) {
        on.setTransform(size.scale, 0, 0, size.scale, 0, 0);
        for (const room of rooms) {
          clear(on, room, size.scale, true);
        }
      }
      this.#cleared = { of, canvas };
    }
    pen.setTransform(1, 0, 0, 1, 0, 0);
    pen.globalAlpha = 1;
    pen.globalCompositeOperation = "destination-out";
    pen.drawImage(this.#cleared.canvas, 0, 0);
    pen.globalCompositeOperation = "source-over";
  }

  /**
   * Lays `picture` on the canvas with its view on the move: the layer
   * `from` as one painting, its lit lines in it, moved to the view; and,
   * where a layer `to` is given, `share` of the way into that one, each
   * added by its share, so what both hold stays as bright as it is, where
   * one laid over the other would dip half way. A frame so laid strokes no
   * line and paints no mark: a cell that talks with hundreds would else
   * have each of its lit lines stroked again in every frame.
   */
  #moved(picture: Picture, size: Size, { from, to, share = 0 }: Fade): void {
    const pen = this.#canvas.getContext("2d");
    if (pen === null) {
      return;
    }
    const { view } = picture.scene;
    const oneOf = (layer: Layer): HTMLCanvasElement => layer.one(...this.#litOf(picture, layer));
    this.#upright(pen, size);
    layOn(pen, oneOf(from), from.ground, { size, view, alpha: to === undefined ? 1 : 1 - share });
    if (to !== undefined) {
      pen.globalCompositeOperation = "lighter";
      layOn(pen, oneOf(to), to.ground, { size, view, alpha: share });
    }
    this.#clear(pen, size, picture.clearings);
  }

  /** Wipes the canvas, and sets `pen` to paint in the window's px, whole, over what is there. */
  #upright(pen: CanvasRenderingContext2D, { width, height, scale }: Size): void {
    pen.setTransform(scale, 0, 0, scale, 0, 0);
    pen.globalAlpha = 1;
    pen.globalCompositeOperation = "source-over";
    pen.setLineDash([]);
    pen.clearRect(0, 0, width, height);
  }
}

export type { Picture };
export { Painted };
