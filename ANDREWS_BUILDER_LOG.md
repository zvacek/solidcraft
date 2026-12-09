# Andrews Fabrication builder log

One entry per overnight run. Items (in order) are in the scheduled task's prompt; status below.

## Status

| # | Item | Status |
|---|---|---|
| 1 | Bend notes on the drawing flat pattern | **Skipped**: shipped upstream on main, [#28296](https://github.com/tangency-labs/solidcraft/pull/28296) merged 8 Dec 21:30 UTC (also claimed by draft [#26538](https://github.com/tangency-labs/solidcraft/pull/26538)). |
| 2 | Bend direction colours + bend line legend | **Deferred**: open [#18991](https://github.com/tangency-labs/solidcraft/pull/18991) (CamWight, updated 8 Dec) recolours the same bend lines (one colour for all bends, per-kind colour preferences). An up/down split + legend should build on it after it merges; tracked in [#25624](https://github.com/tangency-labs/solidcraft/issues/25624) ("a style per bend kind"). Re-check each run. |
| 3 | Dual dimensions, mm in brackets | **Done (command level)**: branch `andrews/dual-dimensions`. Panel UI is a follow-up. |
| 4 | Per-part colours + COLOR KEY table | **Two overlapping branches, merge next**: `andrews/colour-key` (session …saDV3) and `andrews/color-key` (run 2). See run 2. |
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

## 2026-12-09 (run 2, scheduled, fired 8 Dec 23:47 CST; finished ~07:20 UTC)

**Setup.** Fork and `upstream` fetched (depth 50). Checklist doc read (rev 36, 23 of 48; per-part colours "Not yet"; v0.58.0 already draws views in assigned colours with "Unlit with visible edges").

**Item 2, still deferred.** #18991 still open (updated 8 Dec 12:50 UTC).

**Item 4.** No upstream issue or PR covers a colour key (searched PRs/issues for colour key, color key, part colours, drawing colour). Per-part colours in views already ship (v0.58.0, Unlit with visible edges), so the gap is the COLOR KEY table.

**Overlap found at push time.** While this run worked, another session (`session_01P7yxsaLRWcTs6YDDF5pDV3`, probably an overlapping firing of this task) pushed:
- `andrews/colour-key` (c82dc70, 06:11 UTC): `colour`/`colour_hex` row fields from each own body's resolved look (body → component → material), several joined with "; ", Custom looks shown by hex. No preset, no command, no filter.
- a rebase of `andrews/dual-dimensions` onto 9d9bd85 plus a test fix (615364c). This run's own rebase of that branch was refused by `--force-with-lease` and **not pushed**; theirs stands.
It had not written a log entry when this run finished. If two firings overlap again, the schedule may need a longer gap.

**This run's branch:** `andrews/color-key` (1 commit 0280414 on upstream main 9d9bd859f1).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/color-key
- `bom::Row.colour`: the first of the row's definitions' **component appearances** only (what the Appearance panel assigns to a part), so steel parts with only a material look stay out of the key.
- Parts list rows get `colour` (look name) and `colour_hex` (`#rrggbb`) when the row has one; a free property named `colour` still shows otherwise, as with `finish`.
- `Kind::colour_key_table()`: COLOUR, PART NUMBER, DESCRIPTION, QTY, plus hidden `colour_hex` and BALLOONED columns; a text filter on `colour_hex` contains `#` keeps only coloured rows. Saved as an ordinary parts list: **no design-format change**.
- `drawing.table.add` takes `kind: colour_key` (parts-only view, so QTY is the total in the design).
- Heading says COLOUR (project rule: UK English); Andrews can rename it to COLOR KEY's "COLOR" in the table editor.

Testing (stable 1.97, `-j1`, opt-level 0; 7 GB box):
- `cargo test -p solidcraft-doc --lib -- drawing::table bom`: **56 passed, 0 failed** (new: `a_rows_colour_reads_by_name_and_value`, `a_colour_key_lists_the_coloured_parts_with_their_quantities`).
- `cargo check -p solidcraft-engine --lib`: **OK, 0 warnings**. rustfmt clean.
- **Not run:** the new engine test `a_colour_key_lists_each_coloured_part_with_its_quantity` (engine test build is too big for this box), the full doc suite (over 10 min unoptimised), clippy, `cargo xtask ci`.

Ready to send upstream? **Not yet**: merge the two branches first.

**Next run: merge item 4 into one branch** (keep the name `andrews/colour-key`, UK spelling):
1. Start from `andrews/colour-key` (their richer body-look resolution and Custom→hex naming).
2. Cherry-pick 0280414's `Kind::colour_key_table()`, `KindParam::ColourKey`, the `drawing.table.add` help text and the engine test; drop its `bom::Row.colour` in favour of their `colours`.
3. Decide the key's filter: their `colours` include material looks, so a `#` filter would list every steel part. Either fill `colour_hex` only from body/component looks (not material), or add a separate `assigned_colour_hex` field for the filter. Recommended: assigned looks only for the key.
4. Run the doc tests above, `cargo check -p solidcraft-engine --lib`; then delete `andrews/color-key`.
Then item 5 (auto-balloon exploded view, #13067).

**Ready-to-paste PR (after the merge)**

Title: `Drawings: a colour key table lists the parts given a colour, with part number and quantity`

Body:
```
An assembly drawing whose views show parts in their assigned colours (Unlit with visible edges, v0.58.0) needs a key beside them saying which colour is which part and how many there are. A parts list can now show each part's colour, and `drawing.table.add` makes a colour key in one step.

Changes a default: no

## Change
- Parts list rows read `colour` (the look's name, a picked colour by its hex code) and `colour_hex` (`#rrggbb`). A new parts list has neither column, so existing lists are unchanged; a free property of that name still shows where a part has no colour.
- `drawing.table.add` takes `kind: colour_key`: a parts list (every part at any depth) with COLOUR, PART NUMBER, DESCRIPTION and QTY, and a hidden `colour_hex` column whose filter keeps only parts given a colour. It saves as an ordinary parts list (no design-format change), so its editor changes it like any other.

## Validation
- `cargo test -p solidcraft-doc --lib -- drawing::table bom`: <count> passed.
- `cargo test -p solidcraft-engine a_colour_key_lists_each_coloured_part_with_its_quantity`: <run before filing>
- `cargo xtask ci`: <run before filing>

## Screenshots
<sheet with an Unlit view of an enclosure with red nuts and blue studs, and its colour key>
```
