# The tester round (P16) · For dlnkd

Everything a tester needs is in this folder, and the build that goes with it is on the server. Nothing has been sent to anybody, and nothing is published: handing it out is yours.

## What a tester gets

| File | What it is |
|---|---|
| `PointSlate-test-0.1.0-e679289.flatpak` | The test build. On the server in `~/claude/pointslate-builds/PointSlate-test-0.1.0-e679289/`, with its SHA-256 and copies of the five pages below. `tools/kit.py make` puts that folder together, and stops if a page names another build. While the consent note has places to fill in, the folder also has a file `NOT-READY.txt` that lists them. Fill them in here, in `docs/tester/`, and then make the folder anew: in a new folder, or after the old one is removed. |
| [Consent.md](Consent.md) | What the test is, what installing and PointSlate do on their computer, what you ask for and what happens to it. **To read first.** |
| [Quick-Start.md](Quick-Start.md) | The setup guide: what is needed, install, the first minute, what every part does, the known issues, a newer build, and how to remove it. |
| [Tasks.md](Tasks.md) | The five tasks from the pilot worksheet, and the short text to send back. |
| [Report.md](Report.md) | How to stop PointSlate, what to tell you at once, and a form for everything else. |
| `Third-Party.md` | What PointSlate is built from, with each part's license: a copy of [docs/third-party.md](../third-party.md). The license texts themselves are in the package. |

The pages are plain text and read well as they are.

## Before you send it: four things only you can decide

They are marked in [Consent.md](Consent.md), in square brackets:

1. **How a tester reaches you.** Nothing of yours is in any of these pages, on purpose.
2. **Whether there is a thank-you payment.** The worksheet says: state the amount up front, pay whatever the outcome, cap the total at $100, and never ask testers for money. Depending on how it is sent, a payment can show your real name to a tester, and theirs to you.
3. **Who sees what testers write, and for how long.** The consent note must not promise more than you will do. If you show their answers to Claude, as with the rest of this project, the note has to say so, or you type the results into [P16-Results.md](P16-Results.md) yourself, under letters, and keep the messages to yourself.
4. **Whether you may quote them** without a name.

One more thing is yours to weigh. The pages say that PointSlate is "by dlnkd". The project's commits name an AI assistant as co-author throughout. Whether the pages for testers should say so is your decision.

And one thing to do first, if you can: **P16a**, with a real touchscreen, a real monitor that is unplugged, and the checks on Plasma 6.6. Until then the pages say that touch is untested on real hardware and that this build was only tested on Plasma 6.8. Those are two places in Quick-Start.md: "What you need" and "Known issues".

## The build

- **File:** `PointSlate-test-0.1.0-e679289.flatpak`, SHA-256 `38d29231a50e944e154743cba8761763937818c9a5026aa807f107b9a66b1ab4`.
- **It is labeled as a test build** where a tester meets it: in the file's name, in the desktop's menu ("PointSlate (test build)"), in the desktop's question about the keyboard, which names it so, and at the top of the four pages that a tester reads. The program in it is the same as in a build of that commit without the label. `flatpak run com.dlnkd.PointSlate --version` says which commit it is.
- **How it was made:** `tools/build-flatpak.sh --test`, on a clean runner, with the program built without the network. The license texts of everything in the program are in the package.
- **What was tried with this very file** is in [P24's record](../evidence/P24.md): a first install by a user that was made for it, with the commands taken from the quick start as they are written there, the first minute, the tasks, removing it, and every earlier check.
- **Not tried:** Kubuntu or Plasma 6.6 with this build, real hardware, and anybody's own computer.

Older test builds are next to it on the server. Don't hand those out: the one of commit `7f1891d` is from before the editor could be used with the keyboard, and `PointSlate-f168e9d.flatpak` doesn't install where Flathub isn't set up. A tester who has one of those should remove it first, as its own quick start says: it is on another branch, and both would be installed.

## Running the round

From the pilot worksheet ([Research-Worksheet.md](../kit/delivery/Research-Worksheet.md), "Week 8"):

- **The same tasks for everybody,** from the written pages alone. Don't coach during the measured task. If somebody asks for help, write down the step, and then help.
- **A tester who doesn't give the permission** and only tries the preview is useful evidence, but not a successful live restore.
- **Count separately:** installs that worked, permission refused, tasks not finished, and people who didn't answer.
- **Go on when** at least four of five got the tab back, made an edit and found it after a restart, within five minutes each, without help. If not, fix the most common failure before adding features.
- **Whatever the count:** a button that sent something unexpected, or a panel that was lost, comes first.
- **Keep names and payment details out of the results.** [P16-Results.md](P16-Results.md) has the table, with letters for the testers.

Two things about the tasks:

- **Task 2 asks what the tester expects,** and the quick start says where a shortcut goes. So the answers tell you whether the page and the panel together are understood, not the panel alone. To test the panel alone, send the tasks and ask for task 2 before the quick start's "first minute" is read.
- **The worksheet has an invitation to post** ("Week 2"), written for a post with a clip. There is a clip from P04, [of an early build with one button](../evidence/P04-reopen-tab.webm). A walkthrough of the program as it is now is P29.

## Afterwards

Fill in [P16-Results.md](P16-Results.md), or tell Claude the results: under letters, without names, and only as far as your consent note allows. P20 fixes what the round finds. Since 2026-12-23 the work on the release goes on meanwhile, and what waits for the round is freezing a candidate (P28).
