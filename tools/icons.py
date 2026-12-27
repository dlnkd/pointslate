#!/usr/bin/env python3
"""Writes the pictures for buttons that come from Lucide (https://lucide.dev): their names into pointslate-core, and their
drawings into pointslate-app. Usage: tools/icons.py <the folder "icons" of the package lucide-static>

The files that it writes are part of the source, so this is only needed to change which pictures there are. The names go into
saved slates: one that is there must stay. Lucide's license is in packaging/lucide.
"""
import re, sys
import xml.etree.ElementTree as xml
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Lucide's name, and what the picture is called in the editing window if that is another one.
ICONS = """
move:Move  minus  x:Cross  check:Check mark  equal:Equals  hash:Hash  percent:Percent  asterisk:Asterisk
arrow-up  arrow-down  arrow-left  arrow-right  chevron-up  chevron-down  chevron-left  chevron-right
chevrons-up  chevrons-down  chevrons-left  chevrons-right  arrow-up-down  arrow-left-right  corner-down-left:Enter key  refresh-cw:Refresh
rotate-cw:Turn right  rotate-ccw:Turn left  repeat  shuffle  maximize  minimize  expand  shrink
house:Home  menu  ellipsis:More  grid-3x3:Grid  layout-grid:Tiles  layout-dashboard:Dashboard  panel-left:Sidebar  columns-2:Two columns
app-window:Window  picture-in-picture:Small window  square  circle  triangle  hexagon  diamond  heart
file  file-plus:New file  file-text:Document  files  folder  folder-open:Open folder  folder-plus:New folder  archive
save  download  upload  share-2:Share  external-link:Open outside  link  unlink  paperclip:Paper clip
copy  clipboard  clipboard-paste:Paste  scissors:Cut  trash-2:Trash  eraser  pencil  pen-tool:Pen
bold  italic  underline  strikethrough  type:Text  text-align-start:Align left  text-align-center:Align center  text-align-end:Align right
list  list-checks:Check list  list-ordered:Numbered list  quote  code  terminal  braces  bug
bookmark  tag  flag  pin  bell  bell-off  calendar  clock
alarm-clock:Alarm  timer  hourglass  history  mail  inbox  send  message-square:Message
message-circle:Chat  phone  phone-off:Hang up  video  video-off  mic:Microphone  mic-off:Microphone off  headphones
volume:Speaker  volume-1:Volume down  volume-2:Volume up  volume-x:Mute  music  disc-3:Record  radio  podcast
pause  square-stop:Stop  fast-forward  rewind  circle-play:Play in circle  circle-pause:Pause in circle  circle-dot:Record button  film
camera  image:Picture  images:Pictures  aperture  palette  brush  paint-bucket:Paint bucket  pipette:Color picker
crop  frame  layers  scan  zoom-in  zoom-out  eye  eye-off
monitor  laptop  smartphone:Phone screen  tablet  tv:TV  printer  mouse  gamepad-2:Game controller
cpu:Processor  hard-drive:Drive  server  database  usb:USB  wifi:Wi-Fi  wifi-off:Wi-Fi off  bluetooth
battery  plug  power  lock  lock-keyhole-open:Unlock  key  shield  user
users  user-plus:Add person  log-in:Log in  log-out:Log out  settings  sliders-horizontal:Sliders  wrench  hammer
sun  moon  cloud  cloud-rain:Rain  snowflake  thermometer  flame  droplet
map  map-pin:Place  navigation  compass  car  plane  train-front:Train  bike
shopping-cart:Shopping cart  credit-card:Card  wallet  coffee  utensils:Food  gift  trophy  crown
book  book-open:Open book  graduation-cap:School  calculator  chart-column:Bar chart  chart-line:Line chart  chart-pie:Pie chart  presentation
smile  frown  thumbs-up:Thumb up  thumbs-down:Thumb down  hand  ghost  rocket  zap:Lightning
sparkles  wand-sparkles:Magic wand  lightbulb:Light bulb  bot:Robot  dice-5:Dice  puzzle  target  crosshair
circle-question-mark:Question  info  triangle-alert:Warning  ban:Forbidden  circle-check:Done  circle-x:Close in circle  git-branch:Git branch  package
"""

# PointSlate's own from before, which are drawn in icon.rs. Files of version 1 have these and no others.
FIRST = """    Plus = "plus",
    NextTab = "next-tab",
    Restore = "restore",
    Search = "search",
    Globe = "globe",
    Play = "play",
    Next = "next",
    Previous = "previous",
    Undo = "undo",
    Redo = "redo",
    Star = "star",
    Keyboard = "keyboard",
"""
# For a button with only words. It has a picture too, for the list to choose from.
NOTHING = '    Nothing = "none",\n'

def number(text): return f"{float(text):g}"

def outline(shape):
    """A shape as SVG's path language has it."""
    at = lambda name, default="0": float(shape.get(name, default))
    kind = shape.tag.split("}")[-1]
    if kind == "path": return shape.get("d")
    if kind == "line": return f"M{at('x1'):g} {at('y1'):g}L{at('x2'):g} {at('y2'):g}"
    if kind in ("polyline", "polygon"):
        points = re.findall(r"-?[\d.]+", shape.get("points"))
        return "M" + "L".join(f"{number(x)} {number(y)}" for x, y in zip(points[::2], points[1::2])) + ("Z" if kind == "polygon" else "")
    if kind in ("circle", "ellipse"):
        x, y = at("cx"), at("cy"); a, b = (at("r"),) * 2 if kind == "circle" else (at("rx"), at("ry"))
        return f"M{x - a:g} {y:g}A{a:g} {b:g} 0 1 1 {x + a:g} {y:g}A{a:g} {b:g} 0 1 1 {x - a:g} {y:g}Z"
    if kind == "rect":
        x, y, w, h = at("x"), at("y"), at("width"), at("height"); r = float(shape.get("rx", shape.get("ry", "0")))
        if not r: return f"M{x:g} {y:g}H{x + w:g}V{y + h:g}H{x:g}Z"
        arc = lambda dx, dy: f"a{r:g} {r:g} 0 0 1 {dx:g} {dy:g}"
        return f"M{x + r:g} {y:g}H{x + w - r:g}{arc(r, r)}V{y + h - r:g}{arc(-r, r)}H{x + r:g}{arc(-r, -r)}V{y + r:g}{arc(r, -r)}Z"
    raise SystemExit(f"a shape that this doesn't know: {kind}")

def absolute(path):
    """The same path with a start that doesn't depend on what is before it: a small m counts from there."""
    start = re.match(r"m\s*(-?[\d.]+?(?=[-\s,]|$))[\s,]*(-?(?:\d+\.?\d*|\.\d+))[\s,]*", path)
    if not start: return path
    rest = path[start.end():]
    # More numbers after the first two are lines, and those stay relative.
    return f"M{start[1]} {start[2]}" + ("l" if re.match(r"[-.\d]", rest) else "") + rest

def main():
    folder = Path(sys.argv[1]); icons = []
    for entry in re.split(r"\s{2,}|\n", ICONS.strip()):
        name, _, shown = entry.partition(":")
        drawing = "".join(absolute(outline(shape)) for shape in xml.parse(folder / f"{name}.svg").getroot())
        icons.append(("".join(part.capitalize() for part in name.split("-")), name, shown or name.replace("-", " ").capitalize(), drawing))
    head = "// Written by tools/icons.py, which says where these come from. Change its list and not this file.\n\n"
    core = head + "use super::named;\n\nnamed!(Icon {\n" + FIRST + NOTHING + "".join(f'    {v} = "{n}",\n' for v, n, _, _ in icons) + "});\n"
    (ROOT / "crates/pointslate-core/src/profile/icons.rs").write_text(core)
    rows = "".join(f"    (Icon::{v}, {s!r}, {d!r}),\n".replace("'", '"') for v, _, s, d in icons)
    app = head + "use pointslate_core::profile::Icon;\n\n/// Each picture with what it is called and its drawing.\npub const LUCIDE: &[(Icon, &str, &str)] = &[\n" + rows + "];\n"
    (ROOT / "crates/pointslate-app/src/icon/lucide.rs").write_text(app)
    print(f"{len(icons)} pictures")

main()
