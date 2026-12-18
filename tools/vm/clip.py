"""Records the Reopen tab walkthrough in the VM (see drive.py), with the pointer and captions drawn in afterwards.

Usage: clip.py OUTPUT.webm. Needs ffmpeg and fc-match.
"""
import base64, os, shutil, subprocess, sys, threading

from drive import *
from PIL import ImageDraw, ImageFont

F = f"{OUT}/frames"; shutil.rmtree(F, ignore_errors=True); os.makedirs(F)
pos = [640, 480]; down = [False]; stop = [False]; frames = []; caption = [""]
def glide(x, y, t=.7):
    x0, y0 = pos; n = max(2, int(t/.03))
    for i in range(1, n+1):
        k = i/n; k = k*k*(3-2*k); pos[:] = [x0+(x-x0)*k, y0+(y-y0)*k]; move(*pos); time.sleep(.004)
def tap_at(x, y, t=.7):
    glide(x, y, t); time.sleep(.25); button(True); down[0] = True; time.sleep(.2); button(False); down[0] = False
def record():
    while not stop[0]:
        p = f"{F}/{len(frames):04}.png"; at = time.time(); state = (tuple(pos), down[0], caption[0]); shot(p); frames.append((p, at, *state))
def page(title, body): return f"<!doctype html><title>{title}</title><body style='margin:0;background:#fbfbfd;font-family:sans-serif'><h1 style='margin:36px 40px 12px;font-size:40px'>{title}</h1><textarea autofocus style='width:92vw;height:60vh;margin:0 40px;border:0;outline:0;font:26px/1.5 sans-serif;background:none'>{body}</textarea><script>t=document.querySelector('textarea');t.focus();t.setSelectionRange(999,999)</script>"
sh("pkill -x pointslate; pkill -x receiver; pkill firefox; rm -rf ps/web ps/ffprofile; mkdir -p ps/web ps/ffprofile")
for name, text_ in (("list", page("Shopping list", "Apples\nBread")), ("recipe", page("Pancake recipe", "2 eggs\n200 g flour\n"))):
    sh(f"echo {base64.b64encode(text_.encode()).decode()} | base64 -d > ps/web/{name}.html")
sh("printf 'user_pref(\"browser.aboutwelcome.enabled\",false);user_pref(\"datareporting.policy.dataSubmissionEnabled\",false);user_pref(\"termsofuse.bypassNotification\",true);user_pref(\"browser.startup.page\",0);' > ps/ffprofile/user.js")
start("python3 -m http.server 8098 --bind 127.0.0.1 --directory $HOME/ps/web", "/dev/null"); start("firefox --no-remote --profile $HOME/ps/ffprofile http://127.0.0.1:8098/list.html http://127.0.0.1:8098/recipe.html", "/dev/null"); time.sleep(12)
panel(); time.sleep(1.5); s = where(); click(340, 22); time.sleep(.5)
request("allow"); click(700, 420); click(*s["status"]); time.sleep(.6); move(*pos); time.sleep(.5)
caption[0] = "Two tabs are open. The panel is armed."
t = threading.Thread(target=record); t.start(); time.sleep(2.6)
caption[0] = "Oops: the recipe is closed by mistake."; tap_at(432, 22); time.sleep(2.2)
caption[0] = "One tap on Reopen tab…"; tap_at(*s["reopen"], 1.0); time.sleep(1.4)
caption[0] = "…and the recipe is back, once."; time.sleep(2.2)
caption[0] = "Firefox never lost the keyboard: typing goes straight into the page."; time.sleep(.5)
for ch in "300 ml milk": text(ch); time.sleep(.09)
time.sleep(2.4); stop[0] = True; t.join()
print(len(frames), "frames,", round(frames[-1][1]-frames[0][1], 1), "s"); print(sh("grep -a '^tap\\|access' ps/panel.log"))
sh("pkill firefox; pkill -x pointslate"); sh("pkill -f 'http[.]server 8098'; rm -rf ps/ffprofile ps/web")
font = ImageFont.truetype(subprocess.run(["fc-match", "-f", "%{file}", "Noto Sans:bold"], capture_output=True, text=True).stdout, 30)
shape = [(0,0),(0,17),(4,13),(7,20),(10,19),(7,12),(12,12)]
with open(f"{F}/list.txt", "w") as f:
    for i, (p, at, (x, y), d, c) in enumerate(frames):
        im = Image.new("RGB", (1280, 880), "#142334"); im.paste(Image.open(p).convert("RGB"), (0, 0)); dr = ImageDraw.Draw(im)
        if d: dr.ellipse((x-18, y-18, x+18, y+18), outline="#e0592a", width=5)
        dr.polygon([(x+a*1.4, y+b*1.4) for a, b in shape], fill="black", outline="white"); dr.text((640, 840), c, fill="white", font=font, anchor="mm"); im.save(p)
        f.write(f"file '{p}'\nduration {(frames[i+1][1]-at) if i+1 < len(frames) else 1.5:.3f}\n")
subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "concat", "-safe", "0", "-i", f"{F}/list.txt", "-vf", "fps=15", "-c:v", "libvpx-vp9", "-crf", "34", "-b:v", "0", "-an", sys.argv[1]], check=True)
