# Accessibility polish

Fullscreen mode has Reduce Motion, which also follows the system setting, one Larger Text step of about a quarter,
remappable buttons, a confirm and back swap and a choice of button prompts. The desktop window follows the system's
text size, and high contrast turns the user's own stylesheet off. This workstream makes the controller shell
dependable at living-room distance and for more people; it adds no visual novelty. It is workstream **AC** of the
[product analysis](product-analysis.md#89-accessibility-and-controller-polish-ac), milestone M7 Launch confidence.

This page is the workstream's spec as issue #550 asks for it. Where this page and an issue disagree, the issue wins.

## What it does

- **Text sizes.** Several text sizes in fullscreen mode replace the single Larger Text step, each checked in every
  shipped design at 1080p. Quick Access → Design → Text Size, beside Cover Size and Reduce Motion.
- **Held buttons for destructive actions.** An option, off by default, makes Power Off, Restart, Forget and Stop need
  a held button, with visible hold progress. The hold logic lives in the core and is tested. Restart, Power Off and
  Forget already ask before acting in the cases that lose something; the hold is for people who want more. Quick
  Access → Controller → Hold to Confirm, after Swap Confirm and Back.
- **High contrast and reduced transparency.** A spike runs every shipped fullscreen design with high contrast and
  with reduced transparency and files an issue per real defect, in M7. Visual checks run in gamescope headless and are
  captured with `gamescopectl screenshot`, not Broadway: Broadway can draw a stale frame of a sliding panel and swaps
  red and blue, so positions and colours there are not what Pindu shows (#622).
- **Screen reader.** A spike walks every desktop page with Orca, or by inspecting the accessibility tree, notes
  unlabelled controls, wrong roles and focus traps, and files an issue per real defect, in M7.
- **Navigation repeat and dead zone.** Settings for the navigation repeat delay and rate and for the stick dead zone
  used for navigation. They change navigation only and never what a game receives. The repeat and dead-zone logic is
  tested in the core. Quick Access's Controller section offers Repeat Delay (short 0.2 s, normal 0.3 s, long 0.6 s),
  Repeat Rate (slow every 100 ms, normal every 50 ms, fast every 30 ms) and Stick Dead Zone (small past 30 % of the
  stick's travel, normal past half, large past 70 %), kept in GSettings.

## Flatpak, native and Pindu OS

The same in every install: these are fullscreen-mode settings and checks of the app's own interface, with no
permission and no network. They matter most on Pindu OS, where fullscreen mode is the whole interface and is read
from a sofa; every setting works with a controller alone. The navigation settings act only on how the launcher moves
its own focus, so a game, in a gamescope session or on a desktop, receives the controller unchanged.

## Out of scope

- Visual novelty or new designs.

## Issues

| Issue | Covers | Depends on |
| --- | --- | --- |
| #541 Offer several text sizes in fullscreen mode | Several text sizes, checked in every shipped design at 1080p | |
| #542 Let destructive actions need a held button | A held button for Power Off, Restart, Forget and Stop; off by default | |
| #543 Check the fullscreen designs under high contrast and reduced transparency | Spike: what breaks, per design, and an issue per defect | |
| #544 Review the desktop window with a screen reader | Spike: what breaks, per page, and an issue per defect | |
| #545 Add navigation repeat and dead-zone settings | Repeat delay and rate, stick dead zone, for navigation only | |
| #622 Fit Quick Access's rows inside the panel in the Panorama design | Not planned: the clipped rows were Broadway's drawing; GTK's layout and a gamescope headless run show every row inside the panel | #543 |
| #623 Show a still Home background under high contrast | Home's animated background stops and shows a plain surface under high contrast, and plays again when it is off | #543 |
| #624 Darken the scrim behind text on game art under high contrast | Titles and captions over art reach at least 7:1 under high contrast; nothing changes without it | #543 |
| #625 Name the selection check boxes and expose a tile's selected state | Selection mode's check boxes are named "Select {game}", and selected tiles and rows report themselves selected | #544 |
| #626 Label the collection name entry in the New and Rename Collection dialogs | The name entry is named "Name" for screen readers, not only by its placeholder | #544 |
| #627 Name each Play button after its game | Play and Stop on tiles and Jump Back In cards are named "Play {game}" for screen readers | #544 |
| #628 Let Tab leave the library grid in one step | Tab enters the grid and the list once and leaves on the next press; the arrow keys move between games | #544 |
| #629 Expose the game title and Jump Back In as headings | The game page's title is a level 1 heading and "Jump Back In" a level 2 heading for screen readers | #544 |
| #630 Announce the number of matching games after a search or filter change | Once search or filter changes pause, screen readers hear how many games match, unless the count is unchanged | #544 |

The issues #543 and #544 file join this table when they exist.

## Decisions

Taken by the maintainer on 2026-11-19 (analysis
[section 14](product-analysis.md#14-decisions-to-take-before-issues-are-filed)):

- None of the 2026-11-19 decisions concern this workstream; its issues carry no open product question.
- What gets fixed after the two reviews: settled by #543 (AC-3)'s write-up for high contrast and reduced transparency,
  and by #544 (AC-4)'s for the screen reader, each filing an issue per real defect.
