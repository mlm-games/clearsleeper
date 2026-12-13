#!/usr/bin/env python3
"""Compare the port's opening demo with BlueWake's frame by frame.

Both games run the same authored demo, and the retail timeline places its
play-scene event at retrace 13947 while the port counts demo frames from that
start, so retail_retrace = 13947 + 2 * demo_frame (the demo advances one frame
per 30 Hz tick, retail counts 60 Hz retraces). The anchor: retail closes
message 0x359 at retrace 17,868 = 13947 + 2 * 1960, matching the port's close
at demo frame 1960, and the fine-capture shot cuts land on the authored JCMR
starts (140/390/710/869+19) under this offset.

    tools/demo_compare.py ~/temp/opening/bw/dense ~/temp/opening/cs/full.log ~/temp/opening/cs/full
"""

import argparse
import os
import re

import numpy as np
from PIL import Image

PLAY_SCENE = 13947
FRAME = re.compile(r"\[capture\] retrace=(\d+).*demo_frame=Some\(\((\d+),")


def mean(path):
    return np.asarray(Image.open(path).convert("RGB"), dtype=np.float32).mean(axis=(0, 1))


def band_mean(path):
    """Mean colour of the demo band: retail letterboxes the demo to rows
    80..519 of its 600-line capture; the port renders full height, so the
    matching centre band is rows 64..415 of 480."""
    image = Image.open(path).convert("RGB")
    rows = (80, 520) if image.height == 600 else (64, 416)
    return np.asarray(image.crop((0, rows[0], image.width, rows[1])),
                      dtype=np.float32).mean(axis=(0, 1))


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("retail", help="BlueWake capture directory")
    parser.add_argument("log", help="ClearSleeper capture log")
    parser.add_argument("port", help="ClearSleeper capture directory")
    parser.add_argument("--window", type=int, default=30,
                        help="largest demo-frame distance accepted for a pair")
    args = parser.parse_args(argv)

    port = []
    for line in open(args.log, errors="replace"):
        match = FRAME.search(line)
        if match and int(match.group(2)) > 0:
            port.append((int(match.group(2)), int(match.group(1))))
    port.sort()

    retail = sorted(
        int(re.search(r"(\d+)", name).group(1))
        for name in os.listdir(args.retail)
        if name.endswith(".ppm")
    )
    errors = []
    for retrace in retail:
        if retrace < PLAY_SCENE:
            continue
        demo = (retrace - PLAY_SCENE) / 2.0
        near = min(port, key=lambda entry: abs(entry[0] - demo), default=None)
        if near is None or abs(near[0] - demo) > args.window:
            continue
        retail_path = os.path.join(args.retail, f"f-{retrace}.ppm")
        port_path = os.path.join(args.port, f"frame-{near[1]:06}.ppm")
        if not os.path.exists(retail_path) or not os.path.exists(port_path):
            continue
        delta = float(np.abs(band_mean(retail_path) - band_mean(port_path)).mean())
        errors.append(delta)
        print(f"demo {demo:6.0f} retail {retrace:6d} port {near[1]:6d} dRGB {delta:6.1f}")
    print(f"mean |dRGB| over {len(errors)} pairs: {np.mean(errors):.1f}" if errors else "no pairs")


if __name__ == "__main__":
    main(__import__("sys").argv[1:])
