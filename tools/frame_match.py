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


def crop_content(image):
    """Cut the uniform black border a letterboxed cutscene frame carries."""
    pixels = np.asarray(image, dtype=np.int32)
    content = pixels.max(axis=2) > 16
    rows, columns = np.where(content)
    if len(rows) == 0:
        return image
    return image.crop(
        (int(columns.min()), int(rows.min()), int(columns.max()) + 1, int(rows.max()) + 1)
    )


def load(directory, crop=False):
    frames = []
    for name in sorted(os.listdir(directory)):
        match = FRAME.search(name)
        if not match:
            continue
        path = os.path.join(directory, name)
        image = Image.open(path).convert("RGB")
        if crop:
            image = crop_content(image)
        small = np.asarray(image.resize(MATCH_SIZE, Image.BILINEAR), dtype=np.float32)
        frames.append((int(match.group(1)), path, small))
    frames.sort(key=lambda frame: frame[0])
    return frames


def align(retail, port, args):
    """Monotonic alignment: each retail frame to at most one port frame, in order."""
    rows, columns = len(retail), len(port)
    gap = args.gap
    dp = np.full((rows + 1, columns + 1), np.inf, dtype=np.float64)
    move = np.zeros((rows + 1, columns + 1), dtype=np.int8)
    dp[0, 0] = 0.0
    for i in range(1, rows + 1):
        dp[i, 0] = i * gap
        move[i, 0] = 1
    for j in range(1, columns + 1):
        dp[0, j] = j * gap
        move[0, j] = 2
    for i in range(1, rows + 1):
        reference = retail[i - 1][2]
        for j in range(1, columns + 1):
            cost = float(np.mean(np.abs(reference - port[j - 1][2]))) + 1e-4 * j
            options = (dp[i - 1, j - 1] + cost, dp[i - 1, j] + gap, dp[i, j - 1] + gap)
            best = int(np.argmin(options))
            dp[i, j] = options[best]
            move[i, j] = best
    matches = []
    i, j = rows, columns
    while i > 0 and j > 0:
        step = move[i, j]
        if step == 0:
            matches.append((i - 1, j - 1, dp[i, j] - dp[i - 1, j - 1]))
            i, j = i - 1, j - 1
        elif step == 1:
            i -= 1
        else:
            j -= 1
    matches.reverse()
    print(f"{'retail':>8} {'port':>8} {'mae':>8}")
    for ri, pj, cost in matches:
        print(f"{retail[ri][0]:>8} {port[pj][0]:>8} {cost:>8.2f}")
        if args.pairs and cost <= args.max_error:
            left = Image.open(retail[ri][1]).convert("RGB")
            right = Image.open(port[pj][1]).convert("RGB")
            right = right.resize(left.size, Image.BILINEAR)
            pair = Image.new("RGB", (left.width * 2, left.height))
            pair.paste(left, (0, 0))
            pair.paste(right, (left.width, 0))
            pair.save(
                os.path.join(args.pairs, f"pair-{retail[ri][0]:06}-{port[pj][0]:06}.png")
            )


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("retail", help="BlueWake capture directory")
    parser.add_argument("port", help="ClearSleeper capture directory")
    parser.add_argument("--pairs", help="write retail | port pairs here")
    parser.add_argument("--max-error", type=float, default=30.0,
                        help="pair frames whose best match is at most this error")
    parser.add_argument("--align", action="store_true",
                        help="monotonic sequence alignment instead of best match")
    parser.add_argument("--gap", type=float, default=12.0,
                        help="cost of skipping a frame in --align")
    parser.add_argument("--crop", action="store_true",
                        help="cut each frame's black letterbox border before matching")
    args = parser.parse_args(argv)

    retail = load(args.retail, args.crop)
    port = load(args.port, args.crop)
    if not retail or not port:
        raise SystemExit("both directories need at least one NNNN.ppm frame")
    if args.pairs:
        os.makedirs(args.pairs, exist_ok=True)

    print(f"{len(retail)} retail frames, {len(port)} port frames")
    if args.align:
        align(retail, port, args)
        return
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
