#!/usr/bin/env python3
"""Compare two PPM frames from the BlueWake / ClearSleeper capture pair.

Both sides write binary PPM (P6), so the only work here is resampling the
smaller image up to the larger one and reporting how far apart the pictures
are. Exit status is 1 when the mean absolute error is over --max-mae, so the
tool can gate a run.

    tools/compare_frames.py retail.ppm port.ppm
    tools/compare_frames.py retail.ppm port.ppm --diff /tmp/diff.ppm --side-by-side /tmp/pair.ppm
"""

import argparse
import sys


def read_ppm(path):
    with open(path, "rb") as file:
        data = file.read()
    if not data.startswith(b"P6"):
        raise SystemExit(f"{path}: not a binary PPM (P6)")
    fields = []
    at = 2
    while len(fields) < 3:
        while at < len(data) and data[at : at + 1].isspace():
            at += 1
        if data[at : at + 1] == b"#":
            while at < len(data) and data[at] != 0x0A:
                at += 1
            continue
        start = at
        while at < len(data) and not data[at : at + 1].isspace():
            at += 1
        fields.append(int(data[start:at]))
    at += 1
    width, height, maxval = fields
    if maxval != 255:
        raise SystemExit(f"{path}: only 8-bit PPM is supported (maxval={maxval})")
    pixels = data[at : at + width * height * 3]
    if len(pixels) != width * height * 3:
        raise SystemExit(f"{path}: truncated pixel data")
    return width, height, pixels


def write_ppm(path, width, height, pixels):
    with open(path, "wb") as file:
        file.write(b"P6\n%d %d\n255\n" % (width, height))
        file.write(bytes(pixels))


def resample(width, height, pixels, want_w, want_h):
    """Nearest-neighbour resize; the captures differ only in resolution."""
    if (width, height) == (want_w, want_h):
        return pixels
    out = bytearray(want_w * want_h * 3)
    for y in range(want_h):
        sy = min(height - 1, y * height // want_h)
        for x in range(want_w):
            sx = min(width - 1, x * width // want_w)
            src = (sy * width + sx) * 3
            dst = (y * want_w + x) * 3
            out[dst : dst + 3] = pixels[src : src + 3]
    return out


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("retail", help="BlueWake capture (PPM)")
    parser.add_argument("port", help="ClearSleeper capture (PPM)")
    parser.add_argument("--max-mae", type=float, default=255.0,
                        help="exit 1 when the mean absolute error is above this")
    parser.add_argument("--diff", help="write the amplified absolute difference here")
    parser.add_argument("--side-by-side", help="write retail | port here")
    args = parser.parse_args(argv)

    rw, rh, retail = read_ppm(args.retail)
    pw, ph, port = read_ppm(args.port)
    width, height = max(rw, pw), max(rh, ph)
    retail = resample(rw, rh, retail, width, height)
    port = resample(pw, ph, port, width, height)

    total = 0
    over = {8: 0, 16: 0, 32: 0}
    diff = bytearray(width * height * 3)
    pair = bytearray(width * 2 * height * 3)
    for i in range(width * height):
        base = i * 3
        pixel_max = 0
        for channel in range(3):
            delta = abs(retail[base + channel] - port[base + channel])
            total += delta
            pixel_max = max(pixel_max, delta)
            diff[base + channel] = min(255, delta * 4)
        for threshold in over:
            if pixel_max > threshold:
                over[threshold] += 1
        pair[i * 3 : i * 3 + 3] = retail[base : base + 3]
        dst = (i // width * width * 2 + width + i % width) * 3
        pair[dst : dst + 3] = port[base : base + 3]

    mae = total / (width * height * 3)
    print(f"size retail={rw}x{rh} port={pw}x{ph} compared at {width}x{height}")
    print(f"mean absolute error: {mae:.2f}")
    for threshold, count in over.items():
        share = 100.0 * count / (width * height)
        print(f"pixels over {threshold:2d}: {count} ({share:.1f}%)")
    if args.diff:
        write_ppm(args.diff, width, height, diff)
    if args.side_by_side:
        write_ppm(args.side_by_side, width * 2, height, pair)
    return 0 if mae <= args.max_mae else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
