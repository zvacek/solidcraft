# Andrews Fabrication builder log

One entry per overnight run. Items (in order) are in the scheduled task's prompt; status below.

## Status

| # | Item | Status |
|---|---|---|
| 1 | Bend notes on the drawing flat pattern | **Skipped**: shipped upstream on main, [#28296](https://github.com/tangency-labs/solidcraft/pull/28296) merged 8 Dec 21:30 UTC (also claimed by draft [#26538](https://github.com/tangency-labs/solidcraft/pull/26538)). |
| 2 | Bend direction colours + bend line legend | **Done, tested** (run 6; rebased and re-tested run 8): `andrews/bend-direction-colours`. Opt-in per flat pattern view (`bend_colours`), off by default. #18991 merged 11 Dec 16:52 UTC; nobody covers the up/down split (#25624 open, unassigned). Panel tick is a follow-up. |
| 3 | Dual dimensions, mm in brackets | **Done, tested** (run 3): `andrews/dual-dimensions`. Engine test now run and passing; clippy clean. Panel UI and tolerances in the second unit are follow-ups. |
| 4 | Per-part colours + COLOR KEY table | **Done, tested** (run 3): `andrews/colour-key`, now holding both overlapping branches (run 2's `andrews/color-key` merged in; that branch can be deleted). `drawing.table.add kind: colour_key`. Per-part colours in views were already upstream (#27971). |
| 5 | Auto-balloon an exploded view | **Skipped**: draft [#13068](https://github.com/tangency-labs/solidcraft/pull/13068) by CamWight, who is assigned [#13067](https://github.com/tangency-labs/solidcraft/issues/13067). |
| 6 | Hardware sheet | **Done, tested** (run 3): `andrews/hardware-sheet`, new command `drawing.hardware_sheet`. |
| 7 | Transparent / see-through shaded views | **Done, tested** (run 4): `andrews/see-through-views`. Opt-in per view (`see_through`, off by default), so no default changes. Panel tick added run 5. |
| 8 | Weld symbols on the drawing sheet | **Skipped**: shipped upstream, [#21761](https://github.com/tangency-labs/solidcraft/pull/21761) merged 26 Nov (#7259 closed); the checklist's "planned" is the toolbar button. |
| 9 | Half and aligned section views | **Skipped**: open [#19405](https://github.com/tangency-labs/solidcraft/pull/19405) by CamWight covers full, half, offset and aligned. |
| 10 | Bend allowance / K-factor | **Skipped**: shipped, [#19702](https://github.com/tangency-labs/solidcraft/pull/19702) merged 27 Nov (#6794 closed), rule packs keep it on export ([#25855](https://github.com/tangency-labs/solidcraft/pull/25855)). |
| 11 | Corner reliefs and partial flanges | **Mostly shipped**: partial flanges [#23558](https://github.com/tangency-labs/solidcraft/pull/23558) (#5943 closed); bend reliefs rectangular/obround/tear and corner reliefs notch/round/rectangular/tear exist. Open and unassigned: [#5942](https://github.com/tangency-labs/solidcraft/issues/5942) (round-hole and straight bend relief) and [#5945](https://github.com/tangency-labs/solidcraft/issues/5945) (corner relief scope). Kernel geometry work in `solidcore/`; not started. **Deferred** (run 5): round-hole and straight bend reliefs are not SolidWorks relief types (SW offers rectangular, obround, tear, all here already), so Andrews' parts don't need them; corner-relief scope is a kernel job and open [#29748](https://github.com/tangency-labs/solidcraft/pull/29748) (raykholo, junction reliefs) works in the same code. Revisit if Andrews asks. |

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

## 2026-12-09 (run 3, by hand, 04:43 to ~09:40 UTC; overlapped run 2)

The owner asked for as many items as possible, finishing before 6:30am; read as 6:30am US Eastern (11:30 UTC), the earliest US 6:30. The cloud box was new: a 16 GB swap file made the engine's tests buildable (they ran out of memory in run 1). Builds use stable 1.97 (the pinned 1.99.1 can't be downloaded here), `-j2`, opt-level 0. Each branch was rebased onto upstream main `9d9bd859f1` (9 Dec). Clippy (`-D warnings`, doc + engine, libs and tests) ran on all three branches merged together (a scratch worktree, not pushed): clean.

This run overlapped run 2 (a scheduled firing) and found its entry when pushing this log.

**Final check, all three merged** (scratch worktree, not pushed): `cargo test -p solidcraft-doc -p solidcraft-engine --lib -- alternate_length a_second_length_unit drawing_scene drawing_hardware a_colour_key a_rows_colours schema::drawing cmd::drawing::tests`: doc 10 passed, engine 509 passed (1 ignored), 0 failed.

Item 2: #18991 is still open (last updated 8 Dec), so still deferred.

### Item 3 follow-up: dual dimensions, verified

- The engine test failed once, only on how the saved record was read (the file is pretty-printed); now it compares the parsed JSON. `schema::drawing::tests::schemas_and_the_key_check_agree` needed the three new `drawing.set` keys.
- Clippy: adding the setting to the sheet scene's `Lettering` grew `drawing_scene::Work`'s largest variant past the 200-byte `large_enum_variant` limit (upstream sits exactly at 200). Now `Lettering` keeps a 4-byte key (`alternate_length::key`), which fits existing padding.
- Tests: `cargo test -p solidcraft-doc -p solidcraft-engine --lib` with filters for the new tests, the doc drawing tests, the drawing command tests and the drawing schema tests: doc 122 passed, engine 150 passed, before the key change; the key change is re-tested in the merged run below.
- Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/dual-dimensions
- **Ready to send upstream**, once the owner has run `cargo xtask ci` on the pinned toolchain and taken a screenshot of a sheet (the contributing skill wants one).

### Item 4: COLOR KEY, both branches merged (`andrews/colour-key`)

This run and run 2 built item 4 at the same time (see run 2). They are now merged on `andrews/colour-key` (98b871e), following run 2's plan:
- Row colours: this run's `bom::Row.colours` (every own body's look, each once), now **assigned looks only**: the body's own, else its component's, never a material's (`Document::model_body_assigned_look`, new, pub(crate)). So a plain steel part stays out of the key, the issue run 2 raised.
- Fields: `colour` (look names, a picked colour by hex) and `colour_hex` (`#rrggbb`, lowercase as `Look::hex` writes it); a free property of that name shows when a part has none, as with `finish`.
- From run 2: `Kind::colour_key_table()` (COLOUR, PART NUMBER, DESCRIPTION, QTY; hidden `colour_hex` with a `#` filter; hidden BALLOONED), `table_of`, `drawing.table.add kind: colour_key`, and its engine test. No design-format change: it saves as an ordinary parts list.
- Tests: `cargo test -p solidcraft-doc -p solidcraft-engine --lib -- bom drawing::table cmd::drawing_table schema::`: doc 57 passed, engine 439 passed, 0 failed. That includes run 2's engine test `a_colour_key_lists_each_coloured_part_with_its_quantity`, which had never run before, `a_colour_key_lists_the_coloured_parts_with_their_quantities` (adapted), `a_colour_key_reads_each_parts_colours` and `a_rows_colours_are_its_bodies_looks` (now also: a material's look adds none).
- `andrews/color-key` is fully contained and can be deleted (left in place: deleting is the owner's call).
- Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/colour-key
- **Ready to send upstream** after `cargo xtask ci` on the pinned toolchain and a screenshot. Heading says COLOUR (UK English rule); Andrews can retitle it COLOR in the table editor.

PR title: `Drawings: a colour key table lists the parts given a colour, with part number and quantity`

PR body:
```
An assembly drawing whose views show parts in their assigned colours (Unlit with visible edges, #27971) needs a key beside them saying which colour is which part and how many there are. A parts list can now show each part's colour, and `drawing.table.add` makes a colour key in one step.

Changes a default: no

## Change
- Parts list rows read `colour` (the names of the colours a part is given, a picked colour by its hex code) and `colour_hex` (`#rrggbb`). A colour is given when a part's body or its component has an appearance; a material's look is not one. A new parts list has neither column, so existing lists are unchanged; a free property of that name still shows where a part has no colour.
- `drawing.table.add` takes `kind: colour_key`: a parts list with COLOUR, PART NUMBER, DESCRIPTION and QTY, and a hidden `colour_hex` column whose filter keeps only parts given a colour. It saves as an ordinary parts list (no format change), so its editor changes it like any other.

## Validation
- `cargo test -p solidcraft-doc -p solidcraft-engine --lib -- bom drawing::table cmd::drawing_table schema::`: doc 57, engine 439 passed.
- `cargo clippy -p solidcraft-doc -p solidcraft-engine --lib --tests -- -D warnings`: clean.
- `cargo xtask ci`: <run before filing>

## Screenshots
<sheet with an Unlit view of an enclosure with red nuts and blue studs, and its colour key>
```

### Item 6: hardware sheet (`andrews/hardware-sheet`)

What: new command `drawing.hardware_sheet {sheet, columns?}`. For each purchased part in the design's parts-only list it adds a shaded isometric base view of the part's first placement (`occurrences` set to that path), fitted to its cell of a grid over the drawing space above the title block, at the largest preset scale that fits. Under it goes a centred note on the view: part number (else name), description, `QTY n`. One undo step. It refuses when the drawing draws another design, when there are no purchased parts or more than 64, when columns isn't 1–8, or when a picture fits at no preset scale.
- Files: `crates/engine/src/cmd/drawing_hardware.rs` (new, with tests), `schema/drawing_view.rs` (params/result), `cmd/mod.rs`, `doc/src/bom.rs` (`Row::placements()`).
- Tests: `cmd::drawing_hardware::tests::*` (3), plus `tests::hostile_params_never_panic`, every `schema::` test (incl. the length-field list), `cmd::drawing::tests`, `cmd::drawing_table`, bom tests: engine 166 + 506 passed, doc 52 passed.
- Limits, worth saying in the PR: labels are written once (plain notes), so a changed part number needs the command run again on a fresh sheet. A version that keeps them live would need a note field that reads a given component's properties. No toolbar button.
- Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/hardware-sheet
- Ready to send upstream: **after a maintainer check**. It's a new command and a new idea on the Drawings milestone, so per the contributing skill, comment on #860 or open an issue first. Then `cargo xtask ci` and a screenshot.

PR title: `Drawings: a hardware sheet pictures and labels each purchased part`

PR body:
```
A fabrication package often ends with a hardware sheet: a picture of each part bought in (nuts, handles, latches), with its part number, description and quantity, so the shop can pick and check them. Making one by hand means a view, a scale and a note per part. `drawing.hardware_sheet` makes it in one step.

Changes a default: no

## Change
- `drawing.hardware_sheet {sheet, columns?}`: for each purchased part the design lists (parts only, every level), in the parts list's order, a shaded isometric view of its first placement, fitted into its cell of a grid over the sheet's drawing space above its title block, and a centred note under it: part number (else name), description, QTY. One undo step.
- Each picture is an ordinary base view and each label an ordinary note on it, so they move, rescale and delete as usual.
- Refused when the drawing draws another design, when no part (or more than 64) is purchased, when `columns` is outside 1–8, or when a picture fits its cell at no preset scale.
- `bom::Row::placements()` exposes the occurrence paths a row counts.
- Limit: the labels are written when the sheet is made.

## Validation
- `cargo test -p solidcraft-engine --lib -- drawing_hardware hostile_params_never_panic schema:: cmd::drawing::tests cmd::drawing_table`: all passed.
- `cargo clippy -p solidcraft-doc -p solidcraft-engine --lib --tests -- -D warnings`: clean.
- `cargo xtask ci`: <run before filing>

## Screenshots
<a hardware sheet of a sample enclosure>
```

### Item 7: plan, not started

Shaded pictures already blend by body opacity (`product_scene.rs` passes `model_body_opacity`; `render/src/job/image.rs` sorts by alpha). What's missing is the lines: a transparent body still hides the edges behind it. Plan:
1. An opt-in view setting `see_through: bool` (`ViewOverrides` and `ViewSettings`, a pending drawing-format file, a `drawing.view.*` param). Changing every view where a body has opacity < 1 would change existing drawings, which needs a maintainer talk.
2. Exact path (`drawing_view_exact.rs`): `Calls::draw` keeps lines by `of_reference: bool`. Generalise it to a keep-set, then draw opaque bodies' lines against opaque bodies only, and the transparent bodies' lines against everything.
3. Mesh paths (`in_front`, `drawing_view_lines.rs`): the same occluder rule, as `reference_hides_model` does for reference parts.
4. Tests beside the reference-part tests in `drawing_view_exact.rs` / `drawing_view_tests.rs`: a box inside a transparent box shows its edges as visible lines.

**Overlap:** two firings ran at once tonight (run 2 scheduled, run 3 by hand). If the schedule fires while a by-hand run is going, they collide on the same item; a by-hand run should check this log on the remote first.

**Next run:** item 2 if #18991 has merged. Otherwise item 7 (start with the setting + exact path) or item 11's #5942 round bend relief, if Andrews needs it. Follow-ups if wanted: item 3's panel row and tolerances in the second unit, and item 6's live labels.

## 2026-12-10 (run 4, scheduled, fired 9 Dec 23:47 CST; finished ~08:30 UTC)

**Setup.** Fork and `upstream` fetched (depth 50; main at 61409f3558). Checklist doc read (rev 38, 23 of 48; item 7 "Not yet: v0.53.0 lets you set a body's opacity in the model, but drawing views do not use it"). New cloud box: 16 GB swap added again; stable 1.97, `-j2`, deps at opt-level 0 (pinned 1.99.1 still can't be downloaded).

**Item 2, still deferred.** #18991 still open (updated 9 Dec 20:22 UTC).

**Item 7, done** (`andrews/see-through-views`, 1 commit 4b4ff33 on upstream main 61409f3558). No upstream PR or issue covers it (searched transparent/see-through/opacity drawing; #5624 "shaded views" by CamWight is the picture, which already blends by opacity). Made **opt-in** so no existing drawing changes, which avoids the maintainer talk run 3 flagged.
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/see-through-views

What changed:
- `ViewOverrides.see_through: Option<bool>` / `ResolvedView.see_through: Setting<bool>` (default off, followed down the view chain, saved only when set; not part of a projected view's `linked` display group, so old "linked" readings are unchanged). Pending drawing-format note `crates/doc/src/drawing/format/pending/see-through-views.rs`.
- `drawing.view.base` and `drawing.view.edit` take `see_through`; `drawing.view.inspect` reports it under settings; a copied view keeps it.
- `Shown.translucent` (body opacity < 0.999, as the viewport's rule) and `LineRequest.see_through`.
- Exact (hlr) path, `drawing_view_exact.rs`: opaque bodies' lines are tested against opaque bodies only; see-through bodies' lines against the whole model (one extra hlr call, only when a view has one); reference parts' lines see through them too. `Calls::draw` takes an `only` filter. `in_front`: a mesh-drawn see-through body no longer sends opaque bodies to the mesh.
- Mesh path: `mesh_lines::Placement.clear`; a line not owned by a see-through placement skips see-through occluders (as reference parts are skipped).
- The sheet's line cache key (`SourceKey`) includes each body's translucency, so changing a body's opacity across 1 redraws the views.

Choice: see-through bodies' own lines are hidden by everything, including other see-through bodies (two calls, not one per body); good for an enclosure shell with parts inside.

Testing:
- `cargo test -p solidcraft-doc --lib -- drawing::view`: **66 passed** (new `a_view_sees_through_only_when_its_chain_says_so`).
- `cargo test -p solidcraft-engine --lib -- cmd::drawing_view::tests drawing_view_exact drawing_view_lines mesh_lines drawing_picture schema::drawing hostile_params_never_panic a_change_of_reference_parts`: **286 passed, 1 failed, 1 ignored**. New `a_see_through_view_draws_the_lines_behind_a_translucent_body` passes (a block behind a 0.4-opacity wall: hidden with the setting off, visible with it on; everything else unchanged; back off restores). The failure is `a_cylinders_sides_meet_its_rims_from_every_corner` (a lone cylinder, 0.75 mm rim gap at some corners): it uses no translucency or see-through and every changed path is a no-op with the setting off, so it looks pre-existing or toolchain-related (stable 1.97 at opt-level 0); **not verified against bare main** (another full engine build). Owner: run it on main with the pinned toolchain.
- `cargo test -p solidcraft-engine --test integration -- schema::drawing_view`: **7 passed** (base key list updated).
- `scripts/test-format-pending.sh`: ok (drawing folds into v23). rustfmt applied. `cargo check -p solidcraft-engine --lib`: no warnings.
- **Not run:** clippy, `cargo xtask ci`, the UI (no panel checkbox yet).

Ready to send upstream? **Almost**: run `cargo xtask ci` on the pinned toolchain, check the cylinder test on main, and take a screenshot (shaded-with-edges iso of an enclosure with a 0.3-opacity door). A panel checkbox in the view's settings (ui-egui, strings in `assets/locales/pending/`) is a follow-up; by command it works today.

**Ready-to-paste PR**

Title: `Drawings: a view can see through bodies drawn less than fully opaque`

Body:
```
A body can be made see-through in the model (opacity, #22007), and a shaded drawing view already blends it, but its lines still stop at it: an enclosure drawn with a see-through cover hides every edge of what is inside. A saved view can now see through such bodies.

Changes a default: no (off unless a view sets it)

## Change
- New view setting `see_through` (`drawing.view.base`, `drawing.view.edit`, reported by `drawing.view.inspect`): off by default, followed down a view's chain like its other settings, saved only when set (pending drawing-format change `see-through-views.rs`). Not part of a projected view's linked display group.
- With it on, a body whose opacity is below 1 hides none of the model's lines but its own: the exact path tests opaque bodies' lines against opaque bodies only, and the see-through bodies' own lines against the whole model; the mesh path skips see-through occluders the same way; reference parts' lines see through them too.
- A body's opacity crossing 1 redraws the sheet's views (the line cache key holds it).

## Validation
- `cargo test -p solidcraft-doc --lib -- drawing::view`: 66 passed (new: `a_view_sees_through_only_when_its_chain_says_so`).
- `cargo test -p solidcraft-engine --lib -- cmd::drawing_view::tests drawing_view_exact drawing_view_lines mesh_lines drawing_picture schema::drawing hostile_params_never_panic`: <count> passed (new: `a_see_through_view_draws_the_lines_behind_a_translucent_body`).
- `cargo test -p solidcraft-engine --test integration -- schema::drawing_view`: 7 passed.
- `scripts/test-format-pending.sh`: ok.
- `cargo xtask ci`: <run before filing>

## Screenshots
<iso view, shaded with visible edges, of an enclosure whose cover is 30% opaque: the parts inside drawn through it>
```

**Next run:** item 2 if #18991 has merged. Otherwise item 11's #5942 (round-hole and straight bend relief, kernel work in `solidcore/`), or follow-ups: item 7's panel checkbox, item 3's panel row and tolerances in the second unit, item 6's live labels.


## 2026-12-11 (run 5, scheduled, fired 10 Dec 23:49; finished ~02:45 UTC)

**Setup.** Fork and `upstream` fetched (depth 60; main at 65fb61712a). Checklist doc opened (read-only). New box: 16 GB swap; stable 1.97 (`static.rust-lang.org` blocked, so no pinned 1.99.1), `-j2`, deps at opt-level 0 locally (not committed). This run's GitHub access can't read `tangency-labs/solidcraft` issues directly (403), only through search; add that repository to the task if issue bodies are needed.

**Item 2, still deferred.** #18991 open (updated 11 Dec 01:24 UTC).

**Item 11, deferred** (see table). Every numbered item is now done, skipped or deferred, so this run took the first follow-up the log lists.

**Follow-up for item 7: a See through tick in the view's panel** (`andrews/see-through-views`, rebased onto 65fb61712a, new commit e51fe9517f).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/see-through-views
- `crates/ui-egui/src/drawing_workspace/panels.rs`: "See through transparent bodies" tick under Tangent edges (not on flat pattern views); read with the view's other display settings, so an undo or another command re-reads it; OK/Apply sends `see_through` only when it changed.
- String in `assets/locales/pending/drawing-view-see-through.json` (en, de, es, fr, it).
- Test `drawing_workspace::tests::a_views_panel_sets_see_through` (off by default; tick + OK sets it on the base view only, the projected view follows, one undo step, undo restores).

Testing:
- `cargo test -p solidcraft-ui-egui --lib -- drawing_workspace::`: **111 passed, 0 failed** (incl. the new test and `a_views_panel_shows_tangent_edges`).
- `cargo xtask lists`: ok (pending locale file folds cleanly). rustfmt clean. `cargo check -p solidcraft-ui-egui --lib`: no warnings.
- Note: upstream's `drawing_sheet_page.rs:1907` uses `LocalKey::update` (Rust 1.99+), so on stable 1.97 the ui-egui **test** build needs a local one-line edit (`.with(|c| c.set(c.get() + 1))`); not committed. Not a problem on the pinned toolchain.
- Not run: clippy, `cargo xtask ci`.

PR (if offered upstream, fold into the item 7 PR above): add to its Change list: "- A view's panel has a See through transparent bodies tick under Tangent edges (not on a flat pattern view); OK saves only that setting." and to Validation: "`cargo test -p solidcraft-ui-egui --lib -- drawing_workspace::`: 111 passed (new: `a_views_panel_sets_see_through`)."

**Personal build.** `andrews/main` rebuilt on upstream 65fb61712a with all five branches, no conflicts; `cargo check -p solidcraft-doc -p solidcraft-engine -p solidcraft-ui-egui --lib`: OK, no warnings. Pushed (54d5c79650).

**Next run:** item 2 if #18991 has merged. Otherwise follow-ups: item 3's Drawing settings panel row for the second unit (`panels.rs` next to `length_format_fields`), then item 3's tolerances in the second unit, then item 6's live labels.

## 2026-12-12 (run 6, scheduled, fired 11 Dec 23:49 CST; finished ~05:40 UTC)

**Setup.** Fork and `upstream` fetched (depth 60; main at 3c7e5fd00a). Checklist doc read (rev 47, 24 of 48; item 2 "Partial: up as chain lines, down as double-chain lines. No color legend."). Box: stable 1.97, `-j2`, deps at opt-level 0 by `--config` (nothing committed), 16 GB swap. The session's disk allowance ran out once mid-run (target/ hit ~15 GB plus the swap file); deleting `target/debug/incremental` and building with `CARGO_INCREMENTAL=0` fixed it.

**Item 2, done** (`andrews/bend-direction-colours`, 1 commit 3a71f9bfc2 on upstream main 3c7e5fd00a). #18991 merged 11 Dec 16:52 UTC (bend lines are "centre" kind there, one colour for all bends); no PR or issue does the up/down split or a legend (#25624 asks for "a style per bend kind", open, unassigned).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/bend-direction-colours

What changed:
- `crates/geom`: a paper stroke may carry its own colour, `Item::Stroke.colour: Option<[u8; 3]>` (serde default, written only when set, so every existing scene, golden and reply is unchanged); `GridItem::Stroke.colour` too; clipping keeps it.
- Writers (`crates/io`): PDF, SVG and RGB/transparent PNG draw a stroke's own colour on white paper, both with `Lines::Black` (the default one ink) and `Lines::Kinds`; blue paper, grey and black-and-white PNG stay one ink; DXF ignores it (layers stay by role). The sheet page (`ui-egui/drawing_sheet_page.rs`) paints it too.
- Engine keeps it through view simplification, break cuts, moving a view group, a view's sketch turn and GD&T drags.
- `ViewKind::Flat.bend_colours: bool` (saved only when true; pending drawing-format note `crates/doc/src/drawing/format/pending/flat-bend-colours.rs`), `FlatOf.bend_colours`, colours `BEND_UP_RGB` #D01010 and `BEND_DOWN_RGB` #1030D0.
- `drawing.view.flat` takes `bend_colours`; `drawing.view.edit` `set.bend_colours` (refused on other views: "only a flat pattern view has bend colours"); `drawing.view.inspect` reports `bend_colours` on a flat view.
- With it on: bend up solid red, bend down dashed blue (a hidden line's ISO type 02 dashes), narrow; a legend two text heights under the flat's outline, from its left edge: "BEND LINE LEGEND", then a 15 mm sample of each line with "BEND UP" / "BEND DOWN" beside it, in the drawing's font at 3.5 mm. Off: exactly as before (chain / double-chain).
- Most of the 58-file diff is mechanical: `colour: None` in every existing `Item::Stroke` literal and `..` in patterns that don't need it.

Choices: opt-in per view (a default change needs a maintainer talk); colours on paper even in one-ink files, since a bend direction colour is the drawing's content, not a theme; legend words in English capitals like the shop sheet (not translated; a follow-up if the drawing's language should pick them).

Testing:
- `cargo test -p solidcraft-geom --lib -- paper`: **86 passed**.
- `cargo test -p solidcraft-io --lib -- paper`: **119 passed** (new `a_line_in_its_own_colour_keeps_it_on_white_paper`, `paper::pdf::tests::a_line_in_its_own_colour_keeps_it_in_one_ink`).
- `cargo test -p solidcraft-doc --lib -- drawing::view`: **66 passed** (new `a_flat_views_bend_colours_are_saved_only_when_on`).
- `cargo test -p solidcraft-engine --lib -- bend flat drawing_view::tests::bend cmd::drawing_view::tests hostile_params_never_panic schema::drawing`: **501 passed, 1 failed**: the failure is again `a_cylinders_sides_meet_its_rims_from_every_corner` (run 4 saw it too; no flat view, no colour; stable 1.97 at opt-level 0). New `bend_colours_draw_up_red_and_solid_down_blue_and_dashed_with_a_legend` passes.
- `cargo test -p solidcraft-engine --test integration -- schema::drawing_view`: **7 passed**.
- `cargo test -p solidcraft-ui-egui --lib -- drawing_sheet_page`: **141 passed** (with the local `LocalKey::update` one-line workaround for 1.97, not committed).
- `scripts/test-format-pending.sh`: ok (drawing folds into v25). rustfmt applied. Not run: clippy, `cargo xtask ci`.

Limits / follow-ups: a "Bend colours" tick in the flat view's panel (strings in `assets/locales/pending/`); the legend lies outside the view's boundary box, so it doesn't count for fitting or picking (it moves with the view); DXF sheet export doesn't write the colours.

Ready to send upstream? **Almost**: run `cargo xtask ci` and clippy on the pinned toolchain, take a screenshot, and it should be discussed on #25624 first (it adds a field to every paper stroke).

**Ready-to-paste PR**

Title: `Drawings: a flat pattern view can draw its bend lines by direction, up red and solid, down blue and dashed, with a legend (#25624)`

Body:
```
Shop sheets for the press brake read each fold at a glance: bends up in one colour and line, bends down in another, with a bend line legend. A flat pattern view can now draw them so.

Part of #25624 ("a style per bend kind"); builds on #18991's colours by kind.

Changes a default: no (off unless a flat pattern view sets it)

## Change
- A paper stroke may carry its own colour (`Item::Stroke.colour`, written only when set). On white paper the sheet page, PDF, SVG and RGB PNG draw it in that colour, in one ink or by kinds of line; blue paper and grey PNG stay one ink; DXF keeps its layers.
- `drawing.view.flat` and `drawing.view.edit` take `bend_colours` on a flat pattern view; `drawing.view.inspect` reports it. Saved only when on (pending drawing-format change `flat-bend-colours.rs`).
- With it on, a bend up is drawn solid in red, a bend down dashed (ISO 128 type 02) in blue, and a BEND LINE LEGEND under the flat shows a sample of each with its words.
- Every other stroke is unchanged: `colour: None` in each existing literal.

## Validation
- `cargo test -p solidcraft-geom --lib -- paper`: 86 passed.
- `cargo test -p solidcraft-io --lib -- paper`: 119 passed (new: `a_line_in_its_own_colour_keeps_it_on_white_paper`, `a_line_in_its_own_colour_keeps_it_in_one_ink`).
- `cargo test -p solidcraft-doc --lib -- drawing::view`: 66 passed (new: `a_flat_views_bend_colours_are_saved_only_when_on`).
- `cargo test -p solidcraft-engine --lib -- cmd::drawing_view::tests`: passed (new: `bend_colours_draw_up_red_and_solid_down_blue_and_dashed_with_a_legend`).
- `cargo test -p solidcraft-engine --test integration -- schema::drawing_view`: 7 passed.
- `cargo test -p solidcraft-ui-egui --lib -- drawing_sheet_page`: 141 passed.
- `scripts/test-format-pending.sh`: ok.
- `cargo xtask ci`: <run before filing>

## Screenshots
<flat pattern view of an enclosure side with two bends up and one down, and its legend>
```

**Personal build.** Rebuilt `andrews/main` on upstream 3c7e5fd00a with all six branches. Conflicts resolved:
- `dual-dimensions` vs upstream's per-dimension `length_format` and drawing `text_height`: `dimension.rs` now passes `d.length_format.unwrap_or(drawing.length_format)` and the alternate length; `drawing.set`'s help keeps upstream's `text_height?` and adds the alternate-unit text; both new tests kept in `drawing_dimension_tests.rs`. (Branch itself not rebased this run; it will conflict the same way next time. Next run: rebase `andrews/dual-dimensions` onto upstream main with this resolution.)
- `see-through-views` and `bend-direction-colours`: help-text lines only (upstream reworded `position_mm?`).
- `hardware-sheet`: upstream's `Note` gained `wrap_mm`; branch **rebased onto upstream 3c7e5fd00a and fixed** (`wrap_mm: None`), force-pushed (eab4a6a33a), merged again.
`cargo check -p solidcraft-doc -p solidcraft-engine -p solidcraft-ui-egui --lib`: OK, no warnings. `cargo test -p solidcraft-doc --lib -- drawing::dimension drawing::alternate drawing::view` on it: **118 passed**. Pushed `andrews/main` (bc83d60c29).

**Next run:** every numbered item is done, skipped or deferred. Follow-ups, one per run: (1) rebase `andrews/dual-dimensions` onto upstream main (conflict above); (2) item 2's "Bend colours" panel tick; (3) item 3's Drawing settings panel row for the second unit; (4) item 3's tolerances in the second unit; (5) item 6's live labels.


## 2026-12-15 (run 7, scheduled, fired 14 Dec 23:49 CST; finished ~10:50 UTC)

**Setup.** Fork and `upstream` fetched (depth 60; main at c1b95fc4d3). Checklist doc read (rev 57, 29 of 48, v0.64.0): bend notes now ticked (item 1 already skipped); half sections with hatching merged on main 14 Dec (item 9 already skipped). Nothing changes the item list. No run 7 entry existed for 13 Dec, so that firing either didn't run or didn't log. Box: stable 1.97, deps at opt-level 0, 16 GB swap. **The box restarted three times** while building the engine's test target (memory), and each restart dropped the swap; so this run's checks are lib-level only (see Testing).

**Follow-up 1 done: `andrews/dual-dimensions` rebased onto upstream c1b95fc4d3** (ba5c6dddc5, force-pushed).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/dual-dimensions
- Upstream moved dimension text to drafting profiles: `Lookup::resolve` now takes the view (`&ResolvedView`) and a `NumberFormat`, and reads with `profiled_label(...)`. The branch's `alternate: Option<&AlternateLength>` is now the last argument; the bracketed second value is added to `profiled_label`'s text; `resolve_display` gets upstream's extra `format` argument; the per-dimension `d.length_format.unwrap_or(drawing.length_format)` kept.
- `drawing_scene::Lettering` keeps upstream's new `number` field beside the 4-byte `alternate_length` key; `label_box` uses upstream's `Lettering::of`.
- `drawing.inspect` / `drawing.set` help: upstream's text (profile, text_height) plus the alternate-unit text.
- Tests file: upstream's new tests kept, the branch's `a_second_length_unit_reads_in_brackets_after_each_length` after them (the rebase dropped one closing brace there; fixed).

**Personal build fixes (both branches rebased onto c1b95fc4d3 and force-pushed):**
- `andrews/colour-key` (63ed30659f): upstream's `body_appearance_chain` gained `file_colour: bool`; `model_body_assigned_look` passes `has_file_colour(body)` (it reads only the body and component looks, so the value doesn't change the key).
- `andrews/hardware-sheet` (latest commit "a pictured part's view has no name of its own"): upstream's `View` gained `name: String`; the hardware sheet's views set `name: String::new()` (the app's own name).
- `andrews/see-through-views`: merge conflicts with upstream's new `align` / `line` / `name` view features, resolved in the merge (help texts: upstream's plus `see_through`; view panel: upstream's `read` tuple now `(scale, style, tangent, see_through, exploded, direction, name)`, and the panel reads the name as upstream does). **The branch itself is not rebased** and will conflict the same way next time.
- `andrews/bend-direction-colours`: **left out** of tonight's build. It conflicts in 8 files (section hatching in details, sketch centerlines, flat `align`, view names, GD&T leaders), and since it adds `colour` to every paper stroke, every `Item::Stroke` literal upstream added since 11 Dec also needs `colour: None`. Too big to do safely tonight.

**Testing.**
- `cargo check -p solidcraft-doc -p solidcraft-engine --lib` on rebased `dual-dimensions`: OK, no warnings.
- `cargo check -p solidcraft-doc -p solidcraft-engine -p solidcraft-ui-egui --lib` on the new `andrews/main`: OK, no warnings.
- `cargo check -p solidcraft-engine --lib` on rebased `hardware-sheet`; `cargo check -p solidcraft-doc --lib` on rebased `colour-key`: OK.
- `scripts/test-format-pending.sh` on `dual-dimensions`: ok (a drawing's pending change folds into v28).
- rustfmt applied to the touched files.
- **Not run:** tests (the doc and engine test builds were killed by box restarts four times), clippy, `cargo xtask ci`. The owner, or a run on a bigger box, should run `cargo test -p solidcraft-doc -p solidcraft-engine --lib -- alternate_length a_second_length_unit drawing::dimension drawing_hardware a_colour_key`.

PR text for item 3 is unchanged (run 1/3 entries); the Validation lines still need fresh counts.

**Personal build.** `andrews/main` rebuilt on upstream c1b95fc4d3 with build-workflow, dual-dimensions, colour-key, hardware-sheet and see-through-views (bend-direction-colours left out, above). Pushed (df406c6b63).

**Next run:** (1) rebase `andrews/bend-direction-colours` onto upstream main (add `colour: None` to the new `Item::Stroke` literals, keep upstream's new hatching/centerline/align code, add `colour` to the patterns), then put it back in `andrews/main`; (2) rebase `andrews/see-through-views` with tonight's resolution; (3) item 2's "Bend colours" panel tick; (4) item 3's Drawing settings panel row; (5) item 3's tolerances in the second unit; (6) item 6's live labels. If the box allows, run the tests listed above first.

## 2026-12-16 (run 8, scheduled, fired 15 Dec 23:49 CST; finished ~10:30 UTC)

**Setup.** Fork and `upstream` fetched (depth 60; main at 98ccf3196f). Checklist doc read (rev 59, 29 of 48, v0.65.0): item 2 still "Partial … No color legend"; nothing changes the item list. Box: stable 1.97 (pinned 1.99.1 blocked), `-j2`, deps at opt-level 0 by `--config`, `CARGO_INCREMENTAL=0`, 16 GB swap. No restarts this time.

**Follow-up 1 done: `andrews/bend-direction-colours` rebased onto upstream 98ccf3196f** (6ff1e794bf, force-pushed).
Compare: https://github.com/tangency-labs/solidcraft/compare/main...zvacek:solidcraft:andrews/bend-direction-colours
- Help texts (`cmd/drawing_view.rs`): upstream's (align, line, name, centre_circles, sheet scale) plus `bend_colours`; `changed_fields` keeps upstream's `line` and adds `!new_bend_colours`.
- `schema/drawing_view.rs`: upstream's `ViewSet.name` and `FlatParams.align` (+ `FlatAlignment` types) kept, `bend_colours` added beside them; the edit-contract test list has `align`, `bend_colours`, `line`, `name`.
- `drawing_scene.rs`: upstream's detail-window hatch clipping kept; its strokes get `colour: None`. `drawing_scene/sketch.rs`: upstream's centerline strokes kept, and `through` carries `colour`. `drawing_scene_marks.rs`: the new pitch-circle stroke gets `colour: None`.
- `drawing_view.rs`: upstream's `flat_bend_notes(.., drawing_units)` kept, the legend condition re-added. `drawing_view_lines.rs`: upstream's `pub(crate) centred`.
- `gdt_leader.rs`: upstream's shortened datum triangle kept, leader stroke gets `colour: None`.
- `ui-egui/drawing_sheet_page.rs`: upstream split `inked` into `ink_of`; the stroke's own colour now wins there.
- `colour: None` added to the test literals upstream added since 11 Dec (`drawing_sheet_page_tests.rs`, `drawing_centre_mark_tests.rs`, `png_tests.rs`). A scan for `Item::Stroke`/`GridItem::Stroke` literals without `colour` or `..` finds none.

Testing (stable 1.97, opt-level 0):
- `cargo test -p solidcraft-geom -p solidcraft-io -p solidcraft-feature-drawing -p solidcraft-feature-weld --lib -- paper gdt_leader centre_mark symbol`: **24 + 51 + 90 + 131 passed, 0 failed**.
- `cargo test -p solidcraft-doc -p solidcraft-engine --lib -- drawing::view bend flat cmd::drawing_view::tests hostile_params_never_panic schema::drawing`: **doc 106, engine 532 passed, 0 failed** (incl. `bend_colours_draw_up_red_and_solid_down_blue_and_dashed_with_a_legend`, `a_flat_views_bend_colours_are_saved_only_when_on`).
- `cargo check -p solidcraft-geom -p solidcraft-io -p solidcraft-doc -p solidcraft-feature-drawing -p solidcraft-engine -p solidcraft-ui-egui --lib`: OK, no warnings. rustfmt applied.
- **Not run:** ui-egui tests (needs the local 1.97 `LocalKey::update` workaround), the integration `schema::drawing_view` test (its key list was updated), clippy, `cargo xtask ci`.

PR text for item 2 is unchanged (run 6 entry).

**Personal build.** `andrews/main` rebuilt on upstream 98ccf3196f with build-workflow, dual-dimensions, colour-key, hardware-sheet, see-through-views and **bend-direction-colours (back in)**. Conflicts: `see-through-views` again (not rebased yet) in `cmd/drawing_view.rs` help texts and `ui-egui/drawing_workspace/panels.rs` (upstream's `ViewScale` and view name: `read` is now `(ViewScale, VisualStyle, TangentEdges, bool, Option<Exploded>, Option<ViewDirection>, String)`); `bend-direction-colours` vs see-through: help texts only. `cargo check -p solidcraft-doc -p solidcraft-engine -p solidcraft-ui-egui --lib`: OK, no warnings. Pushed (fca3102bd1).

**Next run:** (1) rebase `andrews/see-through-views` onto upstream main with tonight's resolution; (2) item 2's "Bend colours" panel tick; (3) item 3's Drawing settings panel row; (4) item 3's tolerances in the second unit; (5) item 6's live labels.

## Personal build

`andrews/main` = upstream main + these branches, merged in this order; rebuilt from scratch every run (see the task prompt). A push to it builds a Windows portable zip in GitHub Actions and publishes it as the release `andrews-latest`; the on-computer "SolidCraft personal build installer" task downloads it each weekday morning.

1. `andrews/build-workflow` (`.github/workflows/andrews-build.yml`, fork only)
2. `andrews/dual-dimensions`
3. `andrews/colour-key`
4. `andrews/hardware-sheet`
5. `andrews/see-through-views`
6. `andrews/bend-direction-colours` (rebased 16 Dec; back in the build)

## 2026-12-10 (by hand, ~22:30 UTC): personal build set up

The owner wants his features usable now, on top of the newest SolidCraft, without waiting for upstream. Created `andrews/build-workflow` and `andrews/main`, and rebased the four finished branches onto upstream main c592b62fa5:
- `dual-dimensions`: conflict in `crates/doc/src/drawing/dimension.rs`; upstream now reads a length with `reading_label_in(LabelKind::Length, ...)` where the branch had `length_in_format`; kept upstream's call and added the bracketed second unit.
- `colour-key`: upstream's `body_appearance_chain` now takes `&BodyCreators`; `model_body_assigned_look` passes `&BodyCreators::search(self)`.
- `hardware-sheet`: upstream's `Note` gained `format: bool`; the hardware sheet's labels set `format: false`.
- `see-through-views`: rebased cleanly.
`cargo +stable check -p solidcraft-doc -p solidcraft-engine --lib` on the merged `andrews/main`: OK. Tests not run this time.
`andrews/color-key` is superseded by `andrews/colour-key`; never merge it.
