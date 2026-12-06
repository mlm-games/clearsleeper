#!/usr/bin/env bash
# Replay a BlueWake pad trace through a built ClearSleeper binary and dump
# composed frames for the retail comparison.
#
#   tools/capture_opening.sh BIN DISC TAPE OUT [extra app args...]
#
# BIN is a desktop clearsleeper binary (for example the CI artifact), DISC the
# disc image or an extracted CS_ASSETS tree, TAPE the file tools/opening_tape.py
# writes, and OUT the frame directory. CS_CAPTURE_INTERVAL, CS_CAPTURE_LIMIT,
# CS_WINDOW and CS_SAVE_DIR pass through from the environment.
set -euo pipefail
bin=${1:?usage: capture_opening.sh BIN DISC TAPE OUT}
disc=${2:?usage: capture_opening.sh BIN DISC TAPE OUT}
tape=${3:?usage: capture_opening.sh BIN DISC TAPE OUT}
out=${4:?usage: capture_opening.sh BIN DISC TAPE OUT}
shift 4
mkdir -p "$out"
CS_INPUT="$tape" \
CS_CAPTURE_DIR="$out" \
CS_CAPTURE_ON_CHANGE=1 \
CS_CAPTURE_INTERVAL="${CS_CAPTURE_INTERVAL:-60}" \
CS_CAPTURE_LIMIT="${CS_CAPTURE_LIMIT:-22000}" \
CS_WINDOW="${CS_WINDOW:-640x480}" \
CS_SAVE_DIR="${CS_SAVE_DIR:-$out/save}" \
    "$bin" --disc "$disc" "$@"
