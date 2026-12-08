# Andrews Fabrication builder log

One entry per overnight run. Items (in order) are in the scheduled task's prompt; status below.

## Status

| # | Item | Status |
|---|---|---|
| 1 | Bend notes on the drawing flat pattern | **Skipped**: shipped upstream on main, [#28296](https://github.com/tangency-labs/solidcraft/pull/28296) merged 8 Dec 21:30 UTC (also claimed by draft [#26538](https://github.com/tangency-labs/solidcraft/pull/26538)). |
| 2 | Bend direction colours + bend line legend | **Deferred**: open [#18991](https://github.com/tangency-labs/solidcraft/pull/18991) (CamWight, updated 8 Dec) recolours the same bend lines (one colour for all bends, per-kind colour preferences). An up/down split + legend should build on it after it merges; tracked in [#25624](https://github.com/tangency-labs/solidcraft/issues/25624) ("a style per bend kind"). Re-check each run. |
| 3 | Dual dimensions, mm in brackets | **Done (command level)**: branch `andrews/dual-dimensions`. Panel UI is a follow-up. |
| 4 | Per-part colours + COLOR KEY table | Next |
| 5–11 | | Not started |

## 2026-12-08 (run 1, by hand, 22:41 UTC)

**Setup.** Fork attached as `origin`; `upstream` added and fetched (depth 200). No `andrews/*` branches existed, so this log was created from upstream main. Checklist doc read (rev 36, 23 of 48).

Note: this run's GitHub access covers only the fork, so upstream PRs/issues were read through the search API (works), not `repos/tangency-labs/...` (403). If later runs need more, add `tangency-labs/solidcraft` to the task's repositories.

**Item 1, skipped.** #28296 "Drawings: a flat pattern view writes bend notes along their bend lines" merged today; the checklist will pick it up on release.

**Item 2, deferred** (see table): building it now would collide with open #18991 on the same lines and colours, and changing bend-line colours by default needs a maintainer talk (AGENTS.md).

**Item 3, done.** `upstream` already had the formatter pieces (`display_units::AlternateUnit`, #9418) but nothing in drawings used them; #9418 calls dual units "a separate small follow-up", unassigned. Branch: `andrews/dual-dimensions` (1 commit on upstream main 4f0a53c129).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/dual-dimensions

What changed:
- `crates/doc/src/drawing/alternate_length.rs` (new): `AlternateLength {unit, decimals?, show_unit}` and `bracketed()`; the second value comes from the unrounded measurement; never `-0`; bad settings write nothing, never panic.
- `Drawing.alternate_length: Option<AlternateLength>`, saved only when chosen, validated; pending drawing-format note `crates/doc/src/drawing/format/pending/alternate-length.rs`.
- `dimension.rs` `resolve`: appends ` [865.000 mm]` to lengths, R/Ø/SR/SØ, chain/baseline/ordinate members and `{value}` in override text. Not angles; not dimensions with a tolerance (converting tolerances is a follow-up). `measured_text` stays the primary number.
- `drawing.set`: `alternate_unit` ("" = off), `alternate_decimals` (0–6, else each dimension's own), `alternate_unit_shown` (false = bare `[865.000]`, the Andrews style). `drawing.inspect` reports `alternate_length`. The scene re-reads dimensions when it changes (`Lettering`).

Choices: inline brackets only (dimension text on paper is one line, so the stacked "[865.000] over 34.055" layout needs layout work); unit shown by default to match #9418's rule that an alternate value identifies its unit, with `alternate_unit_shown: false` for the bare shop style.

Testing: this cloud box has ~7 GB of memory and can't download the pinned 1.99.1 toolchain, so builds used installed stable 1.97 with `-j1` and deps at opt-level 0.
- `cargo test -p solidcraft-doc --lib -- drawing`: **438 passed, 0 failed** (5 new in `alternate_length`).
- `cargo check -p solidcraft-doc -p solidcraft-engine` (libs): **OK**.
- `scripts/test-format-pending.sh`: **OK** (folds into drawing v22).
- rustfmt applied to touched files.
- **Not run:** the engine test `a_second_length_unit_reads_in_brackets_after_each_length` (in `crates/engine/src/cmd/drawing_dimension_tests.rs`). The engine's test build is killed for lack of memory even under `cargo check`. Also not run: clippy, `cargo xtask ci`. The owner should run `cargo test -p solidcraft-engine a_second_length_unit` and `cargo xtask ci` locally before sending upstream.

Ready to send upstream? **Almost**: run the engine test and `cargo xtask ci` locally first; then a draft PR claims it. Before filing, the contributing skill wants a comment on #9418 and screenshots of a sheet.

**Ready-to-paste PR**

Title: `Drawings: dual dimensions, each length read again in a second unit in brackets (#9418)`

Body:
```
A shop that works in inches and sends drawings to metric suppliers writes each length twice: 34.055 [865.000]. A drawing can now name a second length unit, and every length its dimensions read is written again in brackets after the drawing's own.

Part of #9418 (dual units, "a separate small follow-up"), under #4896.

Changes a default: no

## Change
- `drawing.set` takes `alternate_unit` (a length unit such as "mm", or "" for none), `alternate_decimals` (0–6; else each dimension's own places) and `alternate_unit_shown` (false writes a bare `[865.000]`, for drawings that state once in a note what the brackets hold). `drawing.inspect` reports `alternate_length`.
- Lengths, radii, diameters, sphere sizes, chain, baseline and ordinate members, and `{value}` in a dimension's text get the second value, worked out from the unrounded measurement. Angles have no second unit. A dimension with a tolerance or fit code keeps one unit for now: a second value between the nominal and its tolerance would read as part of it, and converting the tolerance is a follow-up.
- The setting is saved in the drawing only when chosen (pending drawing-format change `alternate-length.rs`); older drawings read as before.
- Single line only: the stacked "[mm] over in" layout is a follow-up for the paper layout.

## Validation
- `cargo test -p solidcraft-doc --lib -- drawing`: 438 passed (new: `drawing::alternate_length::tests::*`, including hostile settings that never panic).
- `cargo test -p solidcraft-engine a_second_length_unit_reads_in_brackets_after_each_length`: <run before filing>
- `scripts/test-format-pending.sh`: ok.
- `cargo xtask ci`: <run before filing>

## Screenshots
<sheet with an 80 mm box dimensioned in mm with [in] alternates>
```

**Next run:** re-check item 2 (#18991 status). If it's still open, start item 4 (per-part colours in drawing views + COLOR KEY table). Follow-ups for item 3, if the owner wants them: a panel row in Drawing settings (`ui/drawing_workspace/panels.rs` next to `length_format_fields`, strings in `assets/locales/pending/`), tolerances in the second unit, and the stacked layout.
