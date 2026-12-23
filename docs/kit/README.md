# Pinrow planning kit

Pinrow is a working name for a standalone floating shortcut panel on KDE Plasma 6 with Wayland. This kit contains a development plan, design references, tasks, tests and a reference data checker. It does not contain an installable app. The desktop app and proposed site are unbuilt. No account or contribution is required for any planned feature.

## Start here

1. Open [the illustrated plan](Pinrow-Development-Plan-v2.pdf). Page 2 links to each topic. Page 17 gives the first two hours of work. The [editable plan](Pinrow-Development-Plan-v2.md) contains the text, tables and source links.
2. Compare the [panel and editor](design/Interaction-Spec.md) with the [Browser preset](spec/examples/valid-browser.json). In the PDF, click Edit on the example panel to see the editor. Click Save panel or Cancel to return.
3. Read [the first engineering experiment](spec/Engineering-Notes.md) and take [P01](delivery/issues/P01.md) through [P04](delivery/issues/P04.md) in order. Limit the first experiment to 20 hours using equipment on hand.
4. Record T01 through T04 in a copy of the [release tests](delivery/Release-Tests.md). Confirm a browser shortcut lands once while the intended app retains focus. If it fails, resolve the cause before investing in the full editor.
5. Follow the [build checklist](delivery/Build-Checklist.md) and [pilot worksheet](delivery/Research-Worksheet.md). Each task also has a standalone Markdown file under `delivery/issues/` for use in a tracker or a coding session.

6. Read the [website brief](delivery/Website-Brief.md) and compare the [dlnkd.com homepage sketch](design/dlnkd-homepage.png) with the suggested copy. This is a private design concept. Nothing has been published.

## Contents

| Folder | Included |
|---|---|
| Root | Plan in PDF and Markdown, plus this guide |
| `design/` | Three PNG mockups and an interaction specification with states, dimensions and colors |
| `delivery/` | 32 tasks totaling 160 estimated hours, 22 native and release tests, pilot and follow-up worksheet. Since 2026-12-22 there is one more task, P16a, and another order for P17 to P21. Since 2026-12-23 P20 is two tasks, P20a and P20, and the five testers of P16 come before the candidate and no longer before the release work: see `PLAN.md`. |
| `spec/` | Engineering notes, JSON Schema 2020-12, reference checker, 12 examples and their expected results |

## Try the data checker

Use Python 3.10 or newer with `jsonschema` 4.18 or newer in the 4.x series. From this folder, if the package is already present, only the last command is needed. These setup commands are for a Linux shell. Installing the dependency may require an internet connection. The checks run locally.

```sh
python3 -m venv .venv
. .venv/bin/activate
python3 -m pip install "jsonschema>=4.18,<5"
python3 spec/check_examples.py
```

The expected final line is `17/17 checks passed`. Two panel examples should be accepted. Ten intentionally invalid files and five raw inputs should be rejected for the expected reasons. The checker never sends keystrokes or controls the desktop. It verifies example data only. The actual product importer, native behavior and repeat use still need separate tests.

## Planning assumptions

The work estimate assumes one developer working ten hours a week, with 20 contingency hours available. Spend $0 on the first experiment. A pilot can use up to $100 for five thank-you payments. A separate optional $25 cap covers a domain if needed and affordable. Plan on zero tip revenue. All features ship together.
