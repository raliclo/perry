#!/usr/bin/env python3
"""Pixel check for one bloomview_smoke screenshot (binary PPM, P6).

usage: check_pixels.py SHOT.ppm W H SCALE [--prev-top PX --moved-by PX | --box-only]

W and H are the BloomView's logical size from the smoke host's READY line.
Passes when:
  1. the magenta (engine clear colour) pixels form one W*SCALE x H*SCALE
     rectangle (+-2 px) that is >= 98 % magenta inside,
  2. almost no magenta exists outside that rectangle (<= 0.5 % of its area),
  3. the rows just above it are GTK's green header and the rows just below
     it are GTK's blue footer, i.e. the engine did not paint over GTK.
With --prev-top/--moved-by it also checks the rectangle's top moved down by
MOVED-BY physical px since the previous shot (the SIGUSR1 relayout).
Prints the measured rectangle as "RECT x y w h" and exits non-zero on failure.
No third-party modules: convert screenshots with `convert X ppm:out.ppm` or
`grim -t ppm`.
"""
import sys


def read_ppm(path):
    data = open(path, "rb").read()
    fields, pos = [], 0
    while len(fields) < 4:
        while data[pos:pos + 1].isspace():
            pos += 1
        if data[pos:pos + 1] == b"#":
            pos = data.index(b"\n", pos) + 1
            continue
        end = pos
        while not data[end:end + 1].isspace():
            end += 1
        fields.append(data[pos:end])
        pos = end
    if fields[0] != b"P6" or int(fields[3]) != 255:
        sys.exit(f"{path}: expected an 8-bit binary PPM (P6)")
    w, h = int(fields[1]), int(fields[2])
    return w, h, data[pos + 1:pos + 1 + w * h * 3]


def is_magenta(r, g, b):
    # tolerant: the renderer may tonemap the clear colour
    return r > 150 and b > 150 and g < 80 and abs(r - b) < 60


def is_green(r, g, b):
    return g > 200 and r < 60 and b < 60


def is_blue(r, g, b):
    return b > 200 and r < 60 and g < 60


def main(argv):
    box_only = argv[-1] == "--box-only"
    if box_only:
        argv = argv[:-1]
    if len(argv) not in (5, 9):
        sys.exit(__doc__)
    path, lw, lh, scale = argv[1], int(argv[2]), int(argv[3]), int(argv[4])
    prev_top = moved_by = None
    if len(argv) == 9:
        prev_top, moved_by = int(argv[6]), int(argv[8])
    W, H, px = read_ppm(path)

    def at(x, y):
        i = (y * W + x) * 3
        return px[i], px[i + 1], px[i + 2]

    xs, ys, count = [], [], 0
    for y in range(H):
        for x in range(W):
            if is_magenta(*at(x, y)):
                xs.append(x)
                ys.append(y)
                count += 1
    if not count:
        sys.exit("FAIL no magenta pixels: the engine did not present into the view")
    x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
    bw, bh = x1 - x0 + 1, y1 - y0 + 1
    print(f"RECT {x0} {y0} {bw} {bh}")
    failures = []
    ew, eh = lw * scale, lh * scale
    if abs(bw - ew) > 2 or abs(bh - eh) > 2:
        failures.append(f"magenta box {bw}x{bh}, expected {ew}x{eh}")
    inside = sum(is_magenta(*at(x, y)) for y in range(y0, y1 + 1) for x in range(x0, x1 + 1))
    if inside < 0.98 * bw * bh:
        failures.append(f"box only {inside / (bw * bh):.1%} magenta")
    if count - inside > 0.005 * bw * bh:
        failures.append(f"{count - inside} magenta pixels outside the box")

    def band(y, pred):
        if not 0 <= y < H:
            return 0.0
        return sum(pred(*at(x, y)) for x in range(x0, x1 + 1)) / bw

    above = max(band(y0 - d, is_green) for d in range(1, 6))
    below = max(band(y1 + d, is_blue) for d in range(1, 6))
    if box_only:
        above = below = 1.0
    if above < 0.9:
        failures.append(f"rows above the view are {above:.0%} green (GTK header painted over?)")
    if below < 0.9:
        failures.append(f"rows below the view are {below:.0%} blue (GTK footer painted over?)")
    if prev_top is not None and abs((y0 - prev_top) - moved_by) > 2:
        failures.append(f"top moved {y0 - prev_top} px, expected {moved_by}")
    for f in failures:
        print("FAIL", f)
    if failures:
        return 1
    print("PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
