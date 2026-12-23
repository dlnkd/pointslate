# The tester round (P16) · For dlnkd

Everything a tester needs is in this folder, and the build that goes with it is on the server. Nothing has been sent to anybody, and nothing is published: handing it out is yours.

## What a tester gets

| File | What it is |
|---|---|
| `PointSlate-test-7f1891d.flatpak` | The test build. On the server in `~/claude/pointslate-builds/PointSlate-test-7f1891d/`, with copies of the four pages below. |
| [Consent.md](Consent.md) | What the test is, what installing and PointSlate do on their computer, what you ask for and what happens to it. **To read first.** |
| [Quick-Start.md](Quick-Start.md) | Install, the first minute, and what every part does. |
| [Tasks.md](Tasks.md) | The five tasks from the pilot worksheet, and the short text to send back. |
| [Report.md](Report.md) | How to stop PointSlate, what to tell you at once, and a form for everything else. |

The four pages are plain text and read well as they are.

## Before you send it: four things only you can decide

They are marked in [Consent.md](Consent.md), in square brackets:

1. **How a tester reaches you.** Nothing of yours is in any of these pages, on purpose.
2. **Whether there is a thank-you payment.** The worksheet says: state the amount up front, pay whatever the outcome, cap the total at $100, and never ask testers for money. Depending on how it is sent, a payment can show your real name to a tester, and theirs to you.
3. **Who sees what testers write, and for how long.** The consent note must not promise more than you will do. If you show their answers to Claude, as with the rest of this project, the note has to say so, or you type the results into [P16-Results.md](P16-Results.md) yourself, under letters, and keep the messages to yourself.
4. **Whether you may quote them** without a name.

One more thing is yours to weigh. The pages say that PointSlate is "by dlnkd". The project's commits name an AI assistant as co-author throughout. Whether the pages for testers should say so is your decision.

And one thing to do first, if you can: **P16a**, with a real touchscreen, a real monitor that is unplugged, and the checks on Plasma 6.6. Until then the pages say that touch is untested on real hardware and that this build was only tested on Plasma 6.8. Those are two places in Quick-Start.md: "What you need" and "What doesn't work yet".

## The build

- **File:** `PointSlate-test-7f1891d.flatpak`, SHA-256 `7fd7f07f2d0fefdd3511b28fcf254ab0608250579f2288c308b43d0ddeb68602`.
- **What is in it:** commit `7f1891d`, the same program that passed all 981 checks ([P19's record](../evidence/P19.md)). Only how it is wrapped differs from the file those checks installed: this one knows where its runtime comes from.
- **Why that matters:** a user who never set up Flathub for themselves can't install the file that the checks use, or the test build of P12. This one asks to add Flathub and goes on.
- **What was tried with this very file** is in [the record](../evidence/Tester-kit.md): two first installs by a user that was made for it, and the way from "not installed" to the first shortcut.
- **Not tried:** Kubuntu or Plasma 6.6 with this build, real hardware, and anybody's own computer.

The test build of P12, `PointSlate-f168e9d.flatpak`, is still next to it. Don't hand that one out: it doesn't install where Flathub isn't set up.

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
