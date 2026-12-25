#!/usr/bin/env python3
"""Cuts the pictures of the project page's draft and of P24's record out of the screenshots that tools/vm/p24.py and
"tray" of tools/vm/p22.py leave behind.
Usage: tools/pictures.py <the folder with those screenshots>     Needs Pillow and the DejaVu Sans font.

The screenshots are of the test VM's screen, 1280 by 800, with Plasma's bar in its lowest 48 rows. They show the build
that was installed when the checks ran, so run this after the checks on the build that the pages name.
"""
import os, sys

from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
GAP, TOP, INK = 18, 34, (30, 30, 30)

def main(shots):
    cut = lambda name, box: Image.open(os.path.join(shots, name)).convert("RGB").crop(box)
    def keep(picture, path):
        picture.save(os.path.join(ROOT, path), optimize=True); print(f"{path}: {picture.width} by {picture.height}")
    # The project page: the panel over a browser, without Plasma's bar, and the editor's window.
    keep(cut("p24-site-panel.png", (0, 0, 1280, 752)), "docs/site/panel.png")
    keep(cut("p24-site-editor.png", (214, 102, 1066, 652)), "docs/site/editor.png")
    # P24's record: the menu's entry and the desktop's question on the left, the third task on the right.
    font = ImageFont.truetype(FONT, 17)
    menu, ask = cut("p24-1-menu.png", (0, 237, 656, 440)), cut("p24-2-question.png", (380, 282, 902, 474))
    back = cut("p24-3-reopened.png", (0, 0, 1280, 752)).resize((852, 501), Image.LANCZOS)
    left = max(menu.width, ask.width)
    out = Image.new("RGB", (left + back.width + 3 * GAP, max(menu.height + ask.height + TOP + GAP, back.height) + TOP + GAP), (255, 255, 255))
    draw = ImageDraw.Draw(out)
    draw.text((GAP, 8), "The desktop's menu: the test build under its label", fill=INK, font=font); out.paste(menu, (GAP, TOP))
    draw.text((GAP, TOP + menu.height + 12), "The desktop's question names it so too", fill=INK, font=font); out.paste(ask, (GAP, TOP + menu.height + TOP + 6))
    draw.text((left + 2 * GAP, 8), "Task 3: the closed tab is back, and the panel says what it sent", fill=INK, font=font); out.paste(back, (left + 2 * GAP, TOP))
    keep(out, "docs/evidence/P24-test-build.png")
    # And Plasma's tray under the panel, with the menu of PointSlate's icon.
    keep(cut("p22-3-tray-menu.png", (760, 380, 1280, 800)), "docs/evidence/P24-tray.png")

if __name__ == "__main__":
    if len(sys.argv) != 2 or not os.path.isdir(sys.argv[1]): raise SystemExit(__doc__)
    main(sys.argv[1])
