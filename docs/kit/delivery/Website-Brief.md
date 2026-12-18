# dlnkd.com · Website brief

Use one address for free desktop software. Give visitors a clear path from a problem to the relevant project. PointKeys can lead immediately. Keep Pinrow labeled as a concept until a test build is ready. This is draft copy and a layout proposal. The domain, hosting and payment settings have not been changed.

![Proposed dlnkd.com homepage showing a PointKeys download, a Pinrow concept and one optional tip link](../design/dlnkd-homepage.png)

## Homepage copy

### Free tools for KDE Plasma

Type from the couch or keep your favorite shortcuts within reach.

**PointKeys · Available**  
Type with a mouse or touchscreen using a floating keyboard for Plasma 6 on Wayland.

**Get PointKeys**

**Pinrow · Planned**  
Build a panel of shortcuts for browsing, music and the apps you use every day.

**See the concept**

### Support development

Tips help cover testing and maintenance. All features stay free. Bug reports and suggestions are welcome too.

**Leave a one-time tip**

## What goes where

| Proposed location | Primary purpose | What a visitor sees |
|---|---|---|
| `/` | Pick the right tool | The two projects, current status and direct links, followed by optional support |
| `/pointkeys/` | Get the keyboard | Short demo, requirements, installation steps, release notes, help and source |
| `/pinrow/` | Understand the idea | Panel and editor mockups. Replace the concept link with a free download only when a tested release exists |
| `/updates/` | Follow development | Short dated notes about fixes and new features, with direct release links. A release history can serve this purpose initially |
| `/#support` | Help the projects | One small section with a clearly optional external tip link, a bug report link and a way to volunteer for testing |

Give help and financial contributions distinct labels. Use “Get help” for troubleshooting and “Support development” for a tip. All project pages should work without a funding link. Keep troubleshooting, release history and issue reporting available without a contribution.

## A launch that can happen in stages

1. **Start with PointKeys.** Link to the existing project page and releases. Use the project’s current screenshots and compatibility details. The keyboard shown in the mockup is an illustration. Check each destination before redirecting any traffic.
2. **Add the Pinrow concept.** Show the proposed interface with a plain “Planned” label. If there is no useful public material yet, omit the card until the first demo. Link the technical prototype only as a test build, with a clear explanation of the requested desktop permission.
3. **Add the support link when ready.** Use one shared destination for both projects. Removing that link should require no code changes to either app. If a provider is unavailable, keep the bug report and testing links visible.
4. **Publish a free Pinrow release after testing.** Make the supported platform, version and package format visible next to the download. Provide release notes, verification instructions and a recovery guide. Keep the package reachable from the release host if the main site is offline.

## Domain and hosting

- Confirm control of the proposed domain and check both first-year and renewal costs before spending money. The existing PointKeys page and repository were listed in its [public introduction](https://www.reddit.com/r/linuxapps/comments/1ymmo6i/pointkeys_an_onscreen_keyboard_for_kde_plasma_on/). Verify the current [project page](https://dlnkd.github.io/pointkeys/) and [repository](https://github.com/dlnkd/pointkeys) before using them in a new site.
- A small static site is sufficient. If using [GitHub Pages with a custom domain](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/about-custom-domains-and-github-pages), a user-level domain may also change the default addresses of public project sites for that account. Check the existing PointKeys route, assets, downloads, bookmarks and any other project sites. Avoid creating a second route that competes with an existing project path.
- Keep the old site working while previewing the new one. Test both narrow and wide screens, keyboard navigation, legibility, direct file links, HTTPS and the existing project address. Record the previous configuration and a rollback path before switching. Only change DNS or publish when ready.
- Use a plain link to a hosted support page. The site needs no card fields, login, embedded payment widget, donation database, tracking pixel or supporter API.

## Optional one-time tips

A possible starting point is [Ko-fi Free](https://help.ko-fi.com/hc/en-us/articles/360002506494-Does-Ko-fi-take-a-fee). Check Settings, then Payment. Its Free setting takes 0% of one-time tips. Standard takes 5% of those tips. Payment processors charge separately. Confirm current terms before linking a profile.

Use a project display name if available. Check the actual name and email a contributor will see before sharing the link. [Ko-fi’s creator privacy guide](https://help.ko-fi.com/hc/en-us/articles/115004001294-What-personal-information-is-shared-on-Ko-fi-as-a-creator) explains what PayPal and Stripe may disclose. A project nickname alone does not guarantee privacy on payment records. Keep any payment account and private correspondence separate from public issue reports.

If you later want a repository link, [GitHub supports a Ko-fi sponsor button](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/displaying-a-sponsor-button-in-your-repository). The website link is enough for a first launch.

## Decisions to preserve

- Keep downloads one click away from the release page. Never require “skip payment,” a sign-in, a waiting period or an email address to get the software.
- Offer all presets, features, profiles, fixes and updates to every user. A tip carries no entitlement to priority help, new features or delivery deadlines.
- Ask for support only on the website. Skip in-app reminders, a first-run request, unsolicited email, recurring pledges and supporter tiers.
- Keep the choice of code license separate from the decision to make downloads free. State the actual license for each project when available.
- Track recurring costs, aggregate contributions after fees and time spent maintaining both tools. Plan spending as if contributions remain zero.

## Release checklist

- [ ] A first-time visitor can tell which product is available and which is planned.
- [ ] The primary download works without signing in or visiting the support provider.
- [ ] A visitor looking for technical help can find it without entering a payment flow.
- [ ] Both projects remain usable when the tip destination is blocked or unavailable.
- [ ] Existing links and asset paths still work on desktop and mobile.
- [ ] The correct supporter destination and publicly visible provider details have been checked. If unsure, omit the financial link for now.
