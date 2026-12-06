#!/usr/bin/env python3
"""One labelled thumbnail grid for a capture directory.

    tools/contact_sheet.py /tmp/bw/frames /tmp/bw/sheet.png
"""

import os
import re
import sys

from PIL import Image, ImageDraw

FRAME = re.compile(r"(\d+)\.ppm$")
THUMB = (200, 150)
COLUMNS = 6
LABEL = 14


def main(argv):
    directory, out = argv
    frames = sorted(
        (int(match.group(1)), os.path.join(directory, name))
        for name in os.listdir(directory)
        if (match := FRAME.search(name))
    )
    rows = (len(frames) + COLUMNS - 1) // COLUMNS
    sheet = Image.new(
        "RGB", (COLUMNS * THUMB[0], rows * (THUMB[1] + LABEL)), (16, 16, 16)
    )
    draw = ImageDraw.Draw(sheet)
    for index, (retrace, path) in enumerate(frames):
        x = index % COLUMNS * THUMB[0]
        y = index // COLUMNS * (THUMB[1] + LABEL)
        image = Image.open(path).convert("RGB")
        image.thumbnail(THUMB)
        sheet.paste(image, (x, y))
        draw.text((x + 3, y + THUMB[1] + 2), f"r{retrace}", fill=(230, 230, 230))
    sheet.save(out)
    print(f"{len(frames)} frames -> {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
