#!/usr/bin/env python3
"""What a picture of a page's first screen holds, as the research cell's measures.md asks
(M12, M14, M15, M17, M18), and the five-second stimuli for a glance (M5, M28).

  picture.py <comm> [name ...]      needs numpy and Pillow

For each measured page (m/<name>.json and shots/<name>-{desk,phone}-first.png) it writes
pic/<name>.json and glance/<name>-{desk,phone}.png. The phone's picture is taken at two
picture pixels a CSS pixel and is halved first, so every measure reads one pixel a CSS pixel.

  M12  blur masses: each pixel's distance in CIE Lab from the ground colour, blurred with a
       Gaussian of sigma 12; a mass is a joined region over 6 holding at least 0.3% of the
       picture (joined on a grid of every fourth pixel, which a blur that wide loses nothing
       by); its loudness is the 99th percentile inside it; competing masses are those at
       least half as loud as the loudest; the leader is named by the box it overlaps most
       (title, lede, first figure, chrome) or "other".
  M14  contour density: grey, Gaussian sigma 2, Canny at 28.05 and 68.85 (50 and 50 on the
       phone), edge pixels over all pixels. The Canny here is written out in numpy (Sobel
       3 by 3, |gx| + |gy|, thinning along the gradient, hysteresis) as OpenCV's is
       described, not OpenCV's own code, so a value near a band's edge may differ in the
       third decimal place.
  M15  bytes of the picture as a 24-bit PNG over its pixels.
  M17  Hasler and Suesstrunk's colourfulness.
  M18  hue clusters: pixels over 5 from the ground in Lab with HSV saturation at least 0.25
       and value at least 0.2, in 24 bands of hue, neighbours joined; clusters holding at
       least 0.5% of all pixels; the share of the largest.
  M5   the 20 and the 40 largest words on the first screen, largest first, then top to
       bottom, then left to right.
  M28  the first screen reduced by 4, so the title can be read and the body cannot.
"""
import io
import json
import sys
from collections import deque
from pathlib import Path

import numpy as np
from PIL import Image


def lab_of(rgb):
    c = rgb.astype(np.float64) / 255.0
    lin = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    m = np.array([[0.4124564, 0.3575761, 0.1804375], [0.2126729, 0.7151522, 0.0721750], [0.0193339, 0.1191920, 0.9503041]])
    xyz = lin @ m.T / np.array([0.95047, 1.0, 1.08883])
    f = np.where(xyz > 0.008856, np.cbrt(xyz), 7.787 * xyz + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], axis=-1)


def blur(a, sigma):
    radius = int(3 * sigma + 0.5)
    x = np.arange(-radius, radius + 1)
    k = np.exp(-x * x / (2 * sigma * sigma))
    k /= k.sum()
    for axis in (0, 1):
        pad = [(0, 0), (0, 0)]
        pad[axis] = (radius, radius)
        p = np.pad(a, pad, mode="reflect")
        out = np.zeros_like(a, dtype=np.float64)
        n = a.shape[axis]
        for i, w in enumerate(k):
            out += w * (p[i:i + n, :] if axis == 0 else p[:, i:i + n])
        a = out
    return a


def regions(mask):
    """Joined regions of a mask (8 neighbours): a list of lists of (y, x)."""
    h, w = mask.shape
    seen = np.zeros_like(mask, dtype=bool)
    found = []
    for y0, x0 in zip(*np.nonzero(mask)):
        if seen[y0, x0]:
            continue
        seen[y0, x0] = True
        queue, cells = deque([(y0, x0)]), []
        while queue:
            y, x = queue.popleft()
            cells.append((y, x))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < h and 0 <= xx < w and mask[yy, xx] and not seen[yy, xx]:
                        seen[yy, xx] = True
                        queue.append((yy, xx))
        found.append(cells)
    return found


def ground_of(rgb):
    q = (rgb >> 3).astype(np.int32)
    key = (q[..., 0] << 10) | (q[..., 1] << 5) | q[..., 2]
    top = np.bincount(key.ravel()).argmax()
    return np.array([((top >> 10) & 31) << 3, ((top >> 5) & 31) << 3, (top & 31) << 3], dtype=np.uint8) + 4


def overlap(a, b):
    return max(0, min(a[2], b[2]) - max(a[0], b[0])) * max(0, min(a[3], b[3]) - max(a[1], b[1]))


def masses(d, boxes, sigma=12.0, cut=6.0, least=0.003, step=4):
    soft = blur(d, sigma)[::step, ::step]
    found = []
    for cells in regions(soft > cut):
        if len(cells) < least * soft.size:
            continue
        ys, xs = np.array([c[0] for c in cells]), np.array([c[1] for c in cells])
        found.append({"box": [int(xs.min()) * step, int(ys.min()) * step, (int(xs.max()) + 1) * step, (int(ys.max()) + 1) * step],
                      "loudness": round(float(np.percentile(soft[ys, xs], 99)), 2), "share": round(len(cells) / soft.size, 4)})
    found.sort(key=lambda m: -m["loudness"])
    top = found[0]["loudness"] if found else 0.0
    leader = "none"
    if found:
        best = max(boxes.items(), key=lambda kv: max((overlap(found[0]["box"], b) for b in kv[1]), default=0), default=None)
        leader = best[0] if best and max((overlap(found[0]["box"], b) for b in best[1]), default=0) > 0 else "other"
    return {"masses": len(found), "competing": sum(m["loudness"] >= 0.5 * top for m in found), "leader_is": leader, "all": found[:12]}


def canny(grey, low, high):
    g = np.rint(blur(grey, 2.0)).astype(np.float64)
    p = np.pad(g, 1, mode="edge")
    gx = (p[:-2, 2:] + 2 * p[1:-1, 2:] + p[2:, 2:]) - (p[:-2, :-2] + 2 * p[1:-1, :-2] + p[2:, :-2])
    gy = (p[2:, :-2] + 2 * p[2:, 1:-1] + p[2:, 2:]) - (p[:-2, :-2] + 2 * p[:-2, 1:-1] + p[:-2, 2:])
    mag = np.abs(gx) + np.abs(gy)
    ax, ay = np.abs(gx), np.abs(gy)
    m = np.pad(mag, 1, mode="constant")
    centre = m[1:-1, 1:-1]
    flat = ay <= ax * 0.41421356           # the gradient runs across: compare left and right
    steep = ay >= ax * 2.41421356          # it runs up and down: compare above and below
    rising = (gx * gy) > 0                 # else a diagonal, by the signs
    keep = np.where(flat, (centre > m[1:-1, :-2]) & (centre >= m[1:-1, 2:]),
                    np.where(steep, (centre > m[:-2, 1:-1]) & (centre >= m[2:, 1:-1]),
                             np.where(rising, (centre > m[:-2, :-2]) & (centre > m[2:, 2:]),
                                      (centre > m[:-2, 2:]) & (centre > m[2:, :-2]))))
    weak, strong = keep & (mag > low), keep & (mag > high)
    edges = strong.copy()
    while True:
        e = np.pad(edges, 1, mode="constant")
        near = (e[:-2, :-2] | e[:-2, 1:-1] | e[:-2, 2:] | e[1:-1, :-2] | e[1:-1, 2:] | e[2:, :-2] | e[2:, 1:-1] | e[2:, 2:])
        grown = edges | (weak & near)
        if grown.sum() == edges.sum():
            return grown
        edges = grown


def colourful(rgb):
    r, g, b = (rgb[..., i].astype(np.float64) for i in range(3))
    rg, yb = r - g, 0.5 * (r + g) - b
    return float(np.hypot(rg.std(), yb.std()) + 0.3 * np.hypot(rg.mean(), yb.mean()))


def hues(rgb, d):
    c = rgb.astype(np.float64) / 255.0
    top, low = c.max(axis=-1), c.min(axis=-1)
    span = top - low
    sat = np.where(top > 0, span / np.maximum(top, 1e-9), 0)
    chromatic = (d > 5) & (sat >= 0.25) & (top >= 0.2)
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    safe = np.maximum(span, 1e-9)
    hue = np.where(top == r, ((g - b) / safe) % 6, np.where(top == g, (b - r) / safe + 2, (r - g) / safe + 4)) * 60
    bands = np.bincount((hue[chromatic] // 15).astype(int) % 24, minlength=24)
    total = rgb.shape[0] * rgb.shape[1]
    clusters, start = [], next((i for i in range(24) if bands[i] == 0), None)
    if start is None:
        clusters = [int(bands.sum())]
    else:
        run = 0
        for i in range(1, 25):
            n = bands[(start + i) % 24]
            if n:
                run += int(n)
            elif run:
                clusters.append(run)
                run = 0
    kept = [n for n in clusters if n / total >= 0.005]
    return {"hue_clusters": len(kept), "chromatic_share": round(float(chromatic.sum()) / total, 4),
            "accent_share": round(max(kept, default=0) / total, 4)}


def glance_words(window, most):
    words = []
    for run in sorted((r for r in window["runs"] if r["first"]), key=lambda r: (-round(r["size"]), r["top"], r["left"])):
        for word in run["words"].split():
            if any(ch.isalnum() for ch in word):
                words.append((round(run["size"]), word))
    out, last = [], None
    for size, word in words[:most]:
        if last is not None and size != last:
            out.append("/")
        out.append(word)
        last = size
    return " ".join(out)


def one(comm, name):
    got = json.loads((comm / "m" / f"{name}.json").read_text())
    out = {"name": name, "windows": {}}
    for where, window in got.get("windows", {}).items():
        shot = comm / "shots" / f"{name}-{where}-first.png"
        if not shot.exists():
            continue
        image = Image.open(shot).convert("RGB")
        if where == "phone":
            image = image.reduce(2)
        rgb = np.asarray(image)
        ground = ground_of(rgb)
        d = np.sqrt(((lab_of(rgb) - lab_of(ground.reshape(1, 1, 3))[0, 0]) ** 2).sum(axis=-1))
        first = (window.get("extra") or {}).get("first") or {}
        boxes = {"h1": [first["h1"]] if first.get("h1") else [], "lede": [first["lede"]] if first.get("lede") else [],
                 "figure": [first["figure"]] if first.get("figure") else [], "chrome": first.get("chrome") or []}
        grey = 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]
        low, high = (28.05, 68.85) if where == "desk" else (50, 50)
        packed = io.BytesIO()
        image.save(packed, format="PNG")
        fold = d[-24:, :]
        out["windows"][where] = {
            "ground": [int(v) for v in ground], "M12": masses(d, boxes),
            "M14": {"contour_density": round(float(canny(grey, low, high).mean()), 4)},
            "M15": {"png_bpp": round(packed.tell() / (rgb.shape[0] * rgb.shape[1]), 4)},
            "M17": {"colourfulness": round(colourful(rgb), 1)}, "M18": hues(rgb, d),
            "fold_band_ink": round(float((fold > 10).mean()), 4),
            "glance_20": glance_words(window, 20), "glance_40": glance_words(window, 40)}
        (comm / "glance").mkdir(exist_ok=True)
        image.reduce(4).save(comm / "glance" / f"{name}-{where}.png")
    (comm / "pic").mkdir(exist_ok=True)
    (comm / "pic" / f"{name}.json").write_text(json.dumps(out))
    desk = out["windows"].get("desk", {})
    print(name, desk.get("M12", {}).get("masses"), desk.get("M12", {}).get("competing"), desk.get("M12", {}).get("leader_is"),
          desk.get("M14"), desk.get("M17"), desk.get("M18"), flush=True)


def main():
    comm = Path(sys.argv[1])
    names = sys.argv[2:] or sorted(p.stem for p in (comm / "m").glob("*.json"))
    for name in names:
        if (comm / "pic" / f"{name}.json").exists() and not sys.argv[2:]:
            continue
        one(comm, name)


if __name__ == "__main__":
    main()
