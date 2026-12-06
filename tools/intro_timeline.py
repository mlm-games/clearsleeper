#!/usr/bin/env python3
"""Compare the opening storybook's state timeline between retail and the port.

Retail (BlueWake) prints one `[opening-milestone] ... state=N timer=M
retrace=R` line when the state changes; the port's capture prints
`[capture] retrace=R ... intro=Some((N, M))` at every captured frame. Both are
reduced to "retrace the state was entered at" and shown side by side with the
time spent in each state, in retail retraces (60 a second).

    tools/intro_timeline.py /tmp/opencode/bw/route.log /tmp/opencode/cs/full.log
"""

import re
import sys

RETAIL = re.compile(r"\[opening-milestone\].*state=(\d+) timer=(-?\d+) retrace=(\d+)")
PORT = re.compile(r"\[capture\] retrace=(\d+).*intro=Some\(\((\d+), (-?\d+)")


def retail_states(text):
    states = {}
    for line in text.splitlines():
        match = RETAIL.search(line)
        if not match:
            continue
        state, _, retrace = int(match.group(1)), int(match.group(2)), int(match.group(3))
        states.setdefault(state, retrace)
    return states


def port_states(text):
    states = {}
    for line in text.splitlines():
        match = PORT.search(line)
        if not match:
            continue
        retrace, state = int(match.group(1)), int(match.group(2))
        states.setdefault(state, retrace)
    return states


def main(argv):
    retail = retail_states(open(argv[0], errors="replace").read())
    port = port_states(open(argv[1], errors="replace").read())
    order = sorted(set(retail) | set(port))
    print(f"{'state':>5} {'retail':>8} {'port':>8} {'retail s':>9} {'port s':>8}")
    previous = None
    for state in order:
        if state not in retail or state not in port:
            continue
        retail_span = retail[state] - retail[previous] if previous in retail else 0
        port_span = port[state] - port[previous] if previous in port else 0
        print(
            f"{state:>5} {retail[state]:>8} {port[state]:>8} "
            f"{retail_span / 60.0:>9.1f} {port_span / 60.0:>8.1f}"
        )
        previous = state


if __name__ == "__main__":
    main(sys.argv[1:])
