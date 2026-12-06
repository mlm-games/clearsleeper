#!/usr/bin/env python3
"""Turn a BlueWake pad trace into a ClearSleeper input tape.

BlueWake prints one `[pad-trace] retrace=N button=... stick=...` line on every
pad change when run with BLUEWAKE_PAD_TRACE=1. The port's tape holds the same
fields, so a run on either side sees the same input. Retrace numbers are
absolute in BlueWake (they count from boot), while ClearSleeper starts its own
frame counter at launch, so --offset shifts the tape onto the port's timeline
(for the opening, the title-ready retrace is the shared origin).

    tools/opening_tape.py run.log tape.txt --offset 328 --end 22000
"""

import argparse
import re

LINE = re.compile(
    r"\[pad-trace\]\s+retrace=(\d+)\s+button=0x([0-9A-Fa-f]+)\s+"
    r"stick=(-?\d+),(-?\d+)\s+c=(-?\d+),(-?\d+)\s+l=(\d+)\s+r=(\d+)"
)


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", help="BlueWake stdout/stderr with BLUEWAKE_PAD_TRACE=1")
    parser.add_argument("out", help="ClearSleeper tape to write")
    parser.add_argument("--offset", type=int, default=0,
                        help="subtract from every retrace (e.g. the title-ready retrace)")
    parser.add_argument("--start", type=int, default=None,
                        help="drop lines before this retrace, after the offset")
    parser.add_argument("--end", type=int, default=None,
                        help="drop lines after this retrace, after the offset")
    args = parser.parse_args(argv)

    lines = []
    with open(args.log, errors="replace") as log:
        for text in log:
            match = LINE.search(text)
            if not match:
                continue
            retrace = int(match.group(1)) - args.offset
            if retrace < 0:
                continue
            if args.start is not None and retrace < args.start:
                continue
            if args.end is not None and retrace > args.end:
                break
            lines.append(
                f"retrace={retrace} button=0x{int(match.group(2), 16):04X} "
                f"stick={match.group(3)},{match.group(4)} c={match.group(5)},{match.group(6)} "
                f"l={match.group(7)} r={match.group(8)}"
            )
    with open(args.out, "w") as tape:
        tape.write("\n".join(lines))
        if lines:
            tape.write("\n")
    print(f"{len(lines)} lines -> {args.out}")


if __name__ == "__main__":
    main(__import__("sys").argv[1:])
