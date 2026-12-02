# Translating

Pindu launcher uses gettext. Translators work on the
[Hosted Weblate project](https://hosted.weblate.org/projects/pindu-launcher/), which the maintainer set up in #60; this
file says how the repository is laid out for it, and which settings the Weblate project uses. To translate without
Weblate, send a translation as an ordinary pull request (see [Without Weblate](#without-weblate)).

## The repository side

| File | Role |
| --- | --- |
| `po/pindu-launcher.pot` | The template: every translatable string in the code, Blueprint files, desktop file, MetaInfo and GSettings schema. Committed, so Weblate reads it straight from `main` |
| `po/*.po` | One translation per language, named by its POSIX language code (`nl.po`, `pt_BR.po`) |
| `po/LINGUAS` | The languages Meson builds, one code per line; a `.po` file that is not listed here is not installed |
| `po/POTFILES.in` | The files xgettext reads. The `check-potfiles` Meson test fails when a file with translatable strings is missing from it |
| `po/check-pot.sh` | Run by CI after `meson test`; fails when the committed template's strings differ from the code's. Source locations and the creation date are ignored |

The template belongs to the repository: whoever changes a translatable string refreshes it in the same pull request with
`meson compile -C _build pindu-launcher-pot`, and CI enforces that. Weblate only reads the template and never writes
it.

## Placeholders

Many strings hold placeholders in braces, such as `Installing {store}…` or `Added {count} games`. The app fills them by
replacing the placeholder in the translated text, so a translation must keep every placeholder of its source string,
spelled exactly as in the source and not translated: `{store}`, never `{winkel}`. The order may change. A plural form
may leave out `{count}`, as Dutch does in the one-item form `Een game toegevoegd`.

CI's `Script tests` job runs `tests/scripts/test_translations.py` on every pull request, Weblate's included, and fails
when a translated entry drops a placeholder or uses one its source does not have. Untranslated and fuzzy entries are
skipped. `msgfmt --check` does not catch this, so run the test before sending a translation by hand:

```sh
python3 -m unittest discover -s tests/scripts -p test_translations.py
```

## Weblate settings

These match the [Weblate documentation](https://docs.weblate.org/en/latest/admin/projects.html) as of Weblate 2026.11.
Weblate keeps its configuration on the server; there is no repository file that sets up a project or component. (A
`.weblate` file is only read by the [`wlc` command-line client](https://docs.weblate.org/en/latest/wlc.html) to pick a
server and component, so the repository does not have one.)

### Project

| Setting | Value |
| --- | --- |
| Project website | `https://github.com/Tim-van-Oudheusden/pindu-launcher` |
| Translation license | GNU General Public License v3.0 or later (`GPL-3.0-or-later`), the app's licence |
| Language code style | Default based on the file format (POSIX for gettext, for example `pt_BR`) |

### Component

The component uses the Hosted Weblate GitHub App, installed on this repository only. Through it Weblate clones the
repository, sees new commits on `main` without a webhook and opens pull requests as `hosted-weblate[bot]`.

Until the first `po/*.po` file exists, Weblate's discovery offers no gettext option, so the component is set up with
"Specify configuration manually" and the values below.

| Setting | Value |
| --- | --- |
| Source code repository | `https://github.com/Tim-van-Oudheusden/pindu-launcher.git` |
| Repository branch | `main` |
| Version control system | GitHub pull requests |
| Repository push URL | empty (the GitHub App pushes its own branch) |
| Push branch | empty |
| File format | gettext PO file |
| File mask | `po/*.po` |
| Monolingual base language file | empty (PO is bilingual) |
| Intermediate language file | empty (only for monolingual formats) |
| Edit base file | off |
| Template for new translations | `po/pindu-launcher.pot` |
| Language filter | default (`^[^.]+$`) |
| Source language | English |
| Language code style | Default based on the file format (inherit from the project) |
| Adding new translation | Create new language file |
| Manage strings | off: strings come from the code through the template, so strings added on Weblate would be lost |
| Push on commit | on, so each batch of translations becomes a pull request |
| Push on update | on: merges into `main` are merge commits, so the pull request can follow `main` |
| Lock on error | on |

The App titles its pull requests `chore(l10n): update translations`. That is a Conventional Commits title, and the
`PR review rubric` asks bot authors for nothing more, since a translation update works no issue.

Translations never go straight to `main`: Weblate's pull requests pass the same CI as any other. `po/` is medium risk
([`risk-tiers.md`](risk-tiers.md)), so once every check passes the merge queue may merge them without a person.

### Add-ons

| Add-on | ID | Why |
| --- | --- | --- |
| Update LINGUAS file | `weblate.gettext.linguas` | Adds a new language to `po/LINGUAS` in the same commit as its `.po` file, so Meson builds and installs it |
| Update PO files to match POT (msgmerge) | `weblate.gettext.msgmerge` | Merges template changes from `main` into every `.po` file, so new strings show up and changed ones are marked for review |
| Squash Git commits (optional) | `weblate.git.squash` | Keeps a translation pull request to one commit. Choose "All commits into one" with "Append trailers", so every translator is credited with a `Co-authored-by:` line |

Do not install "Update POT file (Meson)" (`weblate.gettext.meson`): the template is generated by the project's own
Meson build and checked by CI, and a second generator on Weblate would fight with it.

## Without Weblate

A language already listed in `po/LINGUAS` has its `.po` file: edit that file. To start a new language, configure a
build folder once (`meson setup _build`), then, for German:

```sh
msginit --locale=de --input=po/pindu-launcher.pot --output-file=po/de.po
echo de >> po/LINGUAS
```

Translate `po/de.po`, check it with `msgfmt --check --output-file=/dev/null po/de.po`, and try it in a build with
`LANGUAGE=de`. When the template has changed since, `meson compile -C _build pindu-launcher-update-po` merges the new
strings into every `.po` file.
