//! A hardware sheet: one shaded picture of each purchased part the design lists, in a grid on one
//! sheet, each labelled with its part number, description and quantity, as a shop's drawing package
//! shows the parts it buys.
//!
//! Each picture is an ordinary isometric base view of one placement of the part (its first, in
//! path order), so it can be moved, rescaled or deleted like any view; each label is a note on its
//! view, below it. The labels are written once, from the parts list as it reads now: running the
//! command again on a fresh sheet writes them anew.

use std::sync::Arc;

use cad_values::Vec2;
use serde_json::Value;
use solidcraft_doc::BomType;
use solidcraft_doc::bom::{self, Request, Tree, View as BomView};
use solidcraft_doc::drawing::Drawing;
use solidcraft_doc::drawing::note::{Anchor, Note};
use solidcraft_doc::drawing::view::{View, ViewKind, ViewPlace};
use solidcraft_doc::drawing_view::{OccurrencePaths, ViewDirection, ViewOverrides};
use solidcraft_doc::ids;
use solidcraft_geom::Aabb2;
use solidcraft_geom::cell::{Content, HAlign, Part};
use solidcraft_geom::drawing_view::{NamedView, Scale};
use solidcraft_render::VisualStyle;

use super::CommandSpec;
use crate::drawing_view::{DrawnView, Room, ViewSessions};
use crate::params::bad;
use crate::schema::drawing_view::{HardwarePartResult, HardwareSheetParams, HardwareSheetResult};
use crate::schema::{TypedContract, output_schema_for};
use crate::{Result, Session};

const CMD: &str = "drawing.hardware_sheet";
const CONTRACT: TypedContract<HardwareSheetParams> = TypedContract::new();
/// The most purchased parts one sheet pictures.
const MAX_PARTS: usize = 64;
/// The band under each picture its label takes, and the gap round each cell.
const LABEL_MM: f64 = 16.0;
const GAP_MM: f64 = 5.0;

pub static COMMANDS: &[CommandSpec] = &[CommandSpec::new(CMD, "Hardware Sheet", crate::checked!("drawing.hardware_sheet", hardware_sheet))
    .begins_edit()
    .icon("new")
    .in_drawing()
    .doc_only()
    .contract(&CONTRACT)
    .output(output_schema_for::<HardwareSheetResult>)
    .params(
        "sheet: id or name (best an empty one); columns?: 1..8 pictures side by side (default about as many across as down) → {sheet, \
         parts: [{view, note, label, scale}]}. For each purchased part the design lists (parts only, at every level), in the parts list's \
         order: a shaded isometric view of its first placement, fitted to its place in a grid over the sheet's drawing space above its \
         title block, and a note under it: its part number (else its name), its description and QTY. Refused when the drawing draws \
         another design, when the design has no purchased part or more than 64, or when a picture fits its place at no preset scale. \
         One undo step.",
    )];

/// One purchased part: the placement pictured and its label's lines.
struct Bought {
    path: Vec<u64>,
    label: String,
}

/// The purchased parts of the design `s` holds, as a parts-only list has them, each with its first
/// placement.
fn bought(s: &Session) -> Result<Vec<Bought>> {
    let state = s.model.state();
    let mut tree = Tree::new(&s.doc, &state);
    let request = Request { view: BomView::PartsOnly, ..Request::default() };
    let list = bom::list_with(&mut tree, &request, true).map_err(|e| bad(CMD, e.to_string()))?;
    let parts = list
        .rows_deep()
        .into_iter()
        .filter(|(_, row)| row.bom_type == BomType::Purchased && !row.assembly)
        .filter_map(|(_, row)| {
            let path = row.placements().first()?.clone();
            let name = if row.part_number.is_empty() { row.names.join("; ") } else { row.part_number.clone() };
            let lines = [name, row.description.clone(), format!("QTY {}", row.count)];
            let label = lines.into_iter().filter(|line| !line.trim().is_empty()).collect::<Vec<_>>().join("\n");
            Some(Bought { path, label })
        })
        .collect();
    Ok(parts)
}

/// The part of `space` above `block` when the block sits along its bottom, else all of it.
fn above_block(space: Aabb2, block: Option<Aabb2>) -> Aabb2 {
    match block {
        Some(block) if block.max.y < space.max.y && block.min.y <= space.min.y + GAP_MM => {
            Aabb2 { min: Vec2::new(space.min.x, block.max.y), max: space.max }
        }
        _ => space,
    }
}

/// Cell `at` of a grid of `columns` across and `rows` down over `area`, numbered across from the top left.
fn cell(area: Aabb2, columns: usize, rows: usize, at: usize) -> Aabb2 {
    let size = area.size();
    let (w, h) = (size.x / columns.max(1) as f64, size.y / rows.max(1) as f64);
    let (column, row) = ((at % columns.max(1)) as f64, (at / columns.max(1)) as f64);
    let min = Vec2::new(area.min.x + column * w, area.max.y - (row + 1.0) * h);
    Aabb2 { min, max: min + Vec2::new(w, h) }
}

fn hardware_sheet(s: &mut Session, p: &Value) -> Result<Value> {
    let request: HardwareSheetParams = crate::schema::read(CMD, p)?;
    if request.columns.is_some_and(|c| !(1..=8).contains(&c)) {
        return Err(bad(CMD, "columns is 1 to 8"));
    }
    let record = s.drawing(CMD)?.clone();
    let at = record.sheet_index(&request.sheet).map_err(|e| bad(CMD, e.to_string()))?;
    let sheet = record.sheets.get(at).map(|sheet| sheet.id).ok_or_else(|| bad(CMD, format!("no sheet `{}`", request.sheet)))?;
    let source =
        record.own_source().ok_or_else(|| bad(CMD, "a hardware sheet pictures this design's purchased parts: the drawing draws another design"))?;
    let parts = bought(s)?;
    if parts.is_empty() {
        return Err(bad(CMD, "the design lists no purchased part: set a part's BOM type to purchased first"));
    }
    if parts.len() > MAX_PARTS {
        return Err(bad(CMD, format!("the design lists {} purchased parts: one sheet pictures at most {MAX_PARTS}", parts.len())));
    }
    let n = parts.len();
    let columns = request.columns.map_or_else(|| (n as f64).sqrt().ceil() as usize, usize::from).clamp(1, n);
    let rows = n.div_ceil(columns);
    let room = Room::on(crate::drawing_view::sheet(&record, sheet, CMD)?, CMD)?;
    let area = above_block(room.space, room.block);
    let one = Scale::new(1.0, 1.0).map_err(|e| bad(CMD, e.to_string()))?;
    let mut staged = Drawing::clone(&record);
    let mut views = Vec::with_capacity(n);
    let mut notes = Vec::with_capacity(n);
    let mut results = Vec::with_capacity(n);
    for (i, part) in parts.into_iter().enumerate() {
        let place = cell(area, columns, rows, i);
        let picture = Aabb2 { min: place.min + Vec2::new(GAP_MM, GAP_MM + LABEL_MM), max: place.max - Vec2::new(GAP_MM, GAP_MM) };
        let room_mm = picture.size();
        if !(room_mm.x > 0.0 && room_mm.y > 0.0) {
            return Err(bad(CMD, "the sheet is too small for so many pictures: give fewer columns or a larger sheet"));
        }
        let id = staged.allocate_id(&mut s.ids).map_err(|e| bad(CMD, e.to_string()))?;
        let centre = picture.center();
        let settings = ViewOverrides {
            scale: Some(one),
            visual_style: Some(VisualStyle::ShadedVisible),
            occurrences: Some(OccurrencePaths::from(vec![part.path.clone()])),
            ..ViewOverrides::default()
        };
        let mut view = View {
            id,
            sheet,
            kind: ViewKind::Base { source, view: ViewDirection::Named(NamedView::IsoFrontRight) },
            place: ViewPlace::At([centre.x, centre.y]),
            settings,
            reference_shown_percent: 0.0,
            centre_marks: None,
            breaks: None,
            label: None,
            rotation: 0.0,
            name: String::new(),
        };
        // Measured at 1:1, then fitted to its cell at the largest preset scale it fits.
        let mut probe = Drawing::clone(&staged);
        probe.add_views([Arc::new(view.clone())]);
        probe.validate().map_err(|e| bad(CMD, e.to_string()))?;
        let resolved = probe.resolve_view(id).map_err(|e| bad(CMD, e.to_string()))?;
        let mut sessions = ViewSessions::new(s);
        let shown = crate::drawing_view::shown_by(&mut sessions, &resolved);
        let drawn = DrawnView::new(s, resolved);
        let (set, extents) = crate::drawing_view::measured(&shown, &drawn)
            .map_err(|_| bad(CMD, format!("purchased part `{}` has nothing to picture", part.label.lines().next().unwrap_or_default())))?;
        let boxed = crate::drawing_view::drawn_box(&mut sessions, &drawn, &set, &extents);
        let off = boxed.center() - extents.model.center();
        let size = boxed.size() + Vec2::new(off.x.abs(), off.y.abs()) * 2.0;
        let scale =
            Scale::fit(size, room_mm).ok_or_else(|| bad(CMD, "a picture fits its place at no preset scale: give fewer columns or a larger sheet"))?;
        view.settings.scale = Some(scale);
        // The label sits under the picture, centred on it, from the view's centre.
        let below = (size.y * scale.factor()) / 2.0 + 4.0;
        let note_id = staged.allocate_id(&mut s.ids).map_err(|e| bad(CMD, e.to_string()))?;
        let note = Note {
            id: note_id,
            anchor: Anchor::View(id),
            at: [0.0, -below],
            content: Content(vec![Part::Text(part.label.clone())]),
            cap_mm: None,
            align: Some(HAlign::Centre),
            branches: Vec::new(),
            hardware: None,
            format: false,
            wrap_mm: None,
        };
        staged.add_views([Arc::new(view.clone())]);
        staged.notes.add([Arc::new(note.clone())]);
        results.push(HardwarePartResult { view: ids::encode(id), note: ids::encode(note_id), label: part.label, scale: scale.to_string() });
        views.push(view);
        notes.push(note);
    }
    staged.validate().map_err(|e| bad(CMD, e.to_string()))?;
    s.edit_drawing(CMD, |d| {
        d.add_views(views.into_iter().map(Arc::new));
        d.notes.add(notes.into_iter().map(Arc::new));
        Ok(())
    })?;
    let reply = HardwareSheetResult { sheet: ids::encode(sheet), parts: results, param_warnings: Vec::new() };
    serde_json::to_value(reply).map_err(|e| bad(CMD, e.to_string()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn run(s: &mut Session, id: &str, p: Value) -> Value {
        s.execute(id, &p).unwrap_or_else(|e| panic!("{id}: {e}"))
    }

    fn refused(s: &mut Session, p: Value) -> String {
        s.execute(CMD, &p).err().map(|e| e.to_string()).unwrap_or_else(|| panic!("accepted: {p}"))
    }

    /// A plate the shop makes, and two parts it buys: a nut placed twice and a handle once, each
    /// with its part number; the nut has a description.
    fn bought_parts() -> Session {
        let mut s = Session::default();
        run(&mut s, "component.create", json!({"name": "Plate"}));
        run(&mut s, "solid.box", json!({"length": 100, "width": 60, "height": 2}));
        run(&mut s, "component.activate", json!({"component": 0}));
        for (name, length) in [("Nut", 8), ("Handle", 120)] {
            run(&mut s, "component.create", json!({"name": name}));
            run(&mut s, "solid.box", json!({"length": length, "width": 8, "height": 6}));
            run(&mut s, "component.activate", json!({"component": 0}));
            run(&mut s, "component.metadata.set", json!({"component": name, "bom_type": "purchased"}));
        }
        run(&mut s, "component.metadata.set", json!({"component": "Nut", "part_number": "CLS-M5-1", "description": "Self-clinching nut M5"}));
        run(&mut s, "component.metadata.set", json!({"component": "Handle", "part_number": "H-120"}));
        s
    }

    /// Each purchased part gets an isometric shaded view of just itself, fitted into its own cell over
    /// the drawing space above the title block, and a label under it, in one undo step; the part made
    /// in the shop gets none.
    #[test]
    fn a_hardware_sheet_pictures_and_labels_each_purchased_part() {
        let mut s = bought_parts();
        run(&mut s, "drawing.create", json!({}));
        let steps = s.undo.len();
        let reply = run(&mut s, CMD, json!({"sheet": "Sheet 1"}));
        assert_eq!(s.undo.len(), steps + 1, "one undo step");
        let parts = reply["parts"].as_array().cloned().unwrap_or_default();
        let mut labels: Vec<&str> = parts.iter().filter_map(|p| p["label"].as_str()).collect();
        labels.sort_unstable();
        assert_eq!(labels, ["CLS-M5-1\nSelf-clinching nut M5\nQTY 1", "H-120\nQTY 1"], "{reply}");
        let d = s.drawing("test").unwrap().clone();
        let room = Room::on(crate::drawing_view::sheet(&d, d.sheets[0].id, CMD).unwrap(), CMD).unwrap();
        let area = above_block(room.space, room.block);
        for part in &parts {
            let view = d.view(ids::decode(part["view"].as_str().unwrap()).unwrap()).unwrap();
            assert_eq!(view.settings.visual_style, Some(VisualStyle::ShadedVisible));
            assert_eq!(view.settings.occurrences.as_ref().map(|paths| paths.len()), Some(1), "one placement");
            let ViewPlace::At(centre) = view.place else { panic!("placed at a point") };
            assert!(area.contains(Vec2::new(centre[0], centre[1])), "{centre:?} in {area:?}");
            let note = d.notes.by_id(ids::decode(part["note"].as_str().unwrap()).unwrap()).unwrap();
            assert_eq!(note.anchor, Anchor::View(view.id));
            assert!(note.at[1] < 0.0, "under its picture");
        }
    }

    /// Nothing bought, or a sheet it can't find, is refused with nothing changed.
    #[test]
    fn a_hardware_sheet_needs_a_purchased_part_and_a_sheet() {
        let mut s = Session::default();
        run(&mut s, "solid.box", json!({"length": 10, "width": 10, "height": 10}));
        run(&mut s, "drawing.create", json!({}));
        let before = s.drawing("test").unwrap().to_json().unwrap();
        assert!(refused(&mut s, json!({"sheet": "Sheet 1"})).contains("no purchased part"));
        let mut s2 = bought_parts();
        run(&mut s2, "drawing.create", json!({}));
        assert!(refused(&mut s2, json!({"sheet": "Nowhere"})).contains("Nowhere"));
        assert!(refused(&mut s2, json!({"sheet": "Sheet 1", "columns": 0})).contains("columns"));
        assert_eq!(s.drawing("test").unwrap().to_json().unwrap(), before);
    }

    #[test]
    fn cells_fill_the_area_across_from_the_top_left() {
        let area = Aabb2 { min: Vec2::new(0.0, 0.0), max: Vec2::new(300.0, 200.0) };
        assert_eq!(cell(area, 3, 2, 0), Aabb2 { min: Vec2::new(0.0, 100.0), max: Vec2::new(100.0, 200.0) });
        assert_eq!(cell(area, 3, 2, 4), Aabb2 { min: Vec2::new(100.0, 0.0), max: Vec2::new(200.0, 100.0) });
        let block = Aabb2 { min: Vec2::new(120.0, 0.0), max: Vec2::new(300.0, 40.0) };
        assert_eq!(above_block(area, Some(block)).min.y, 40.0, "a title block along the bottom");
        let high = Aabb2 { min: Vec2::new(120.0, 150.0), max: Vec2::new(300.0, 200.0) };
        assert_eq!(above_block(area, Some(high)), area, "one elsewhere leaves it");
    }
}
