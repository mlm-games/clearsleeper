#!/usr/bin/env python3
"""Match captured frames across the BlueWake and ClearSleeper runs by content.

The two games do not reach a screen on the same retrace: menus take their own
time to settle. This compares every port frame against every retail frame at a
small size (so it stays fast) and reports the best counterpart and its mean
absolute error. A low error means the same picture; a high error on the best
match means the port draws that moment differently.

    tools/frame_match.py /tmp/bw/frames /tmp/cs/frames
    tools/frame_match.py /tmp/bw/frames /tmp/cs/frames --pairs /tmp/pairs
"""

import argparse
import os
import re

import numpy as np
from PIL import Image

MATCH_SIZE = (160, 120)
FRAME = re.compile(r"(\d+)\.ppm$")


def load(directory):
    frames = []
    for name in sorted(os.listdir(directory)):
        match = FRAME.search(name)
        if not match:
            continue
        path = os.path.join(directory, name)
        image = Image.open(path).convert("RGB")
        small = np.asarray(image.resize(MATCH_SIZE, Image.BILINEAR), dtype=np.float32)
        frames.append((int(match.group(1)), path, small))
    return frames


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("retail", help="BlueWake capture directory")
    parser.add_argument("port", help="ClearSleeper capture directory")
    parser.add_argument("--pairs", help="write retail | port pairs here")
    parser.add_argument("--max-error", type=float, default=30.0,
                        help="pair frames whose best match is at most this error")
    args = parser.parse_args(argv)

    retail = load(args.retail)
    port = load(args.port)
    if not retail or not port:
        raise SystemExit("both directories need at least one NNNN.ppm frame")
    if args.pairs:
        os.makedirs(args.pairs, exist_ok=True)

    print(f"{len(retail)} retail frames, {len(port)} port frames")
    print(f"{'port':>8} {'retail':>8} {'mae':>8}")
    for retrace, path, frame in port:
        errors = [float(np.mean(np.abs(reference - frame))) for _, _, reference in retail]
        best = int(np.argmin(errors))
        error = errors[best]
        print(f"{retrace:>8} {retail[best][0]:>8} {error:>8.2f}")
        if args.pairs and error <= args.max_error:
            left = Image.open(retail[best][1]).convert("RGB")
            right = Image.open(path).convert("RGB")
            right = right.resize(left.size, Image.BILINEAR)
            pair = Image.new("RGB", (left.width * 2, left.height))
            pair.paste(left, (0, 0))
            pair.paste(right, (left.width, 0))
            pair.save(os.path.join(args.pairs, f"pair-{retrace:06}-{retail[best][0]:06}.png"))


if __name__ == "__main__":
    main(__import__("sys").argv[1:])
