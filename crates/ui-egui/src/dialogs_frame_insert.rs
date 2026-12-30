//! Insert Profile (`frame.profile.insert`): the section of a built-in profile, drawn into the
//! sketch being edited — the sketch ribbon's Create panel opens this form.
//!
//! The section is tabulated (an aluminium T-slot size, a standard steel size, or one of the
//! parametric kinds), so the form only picks it and places it: the profile, where its anchor
//! point goes in the sketch, how far it is turned, and whether its curves are locked.
use crate::dialogs::tool_body::ToolBody;
use crate::tool_form::Field;
use crate::{SolveApp, dialogs::Kind, selection::SelInput};
use serde_json::{Value, json};
use solidcraft_engine::doc::expr::Kind as ValueKind;
use solidcraft_engine::doc::frame;

/// The Insert Profile form's values (the sketch comes from the edit session).
#[derive(Clone, Debug)]
pub struct Insert {
    /// The built-in profile: an index into `frame::profile_kinds`.
    pub kind: usize,
    /// Each kind's dimensions, its required ones then its optional ones, as typed; an empty
    /// optional one takes its default. Aluminium sizes have none.
    pub dims: Vec<Vec<String>>,
    /// Where the profile's anchor point goes, in sketch millimetres (length expressions).
    pub x: String,
    pub y: String,
    /// How far the section is turned, counter-clockwise (an angle expression).
    pub angle: String,
    /// Lock the curves, so solving the sketch keeps the shape.
    pub fixed: bool,
}

impl Default for Insert {
    fn default() -> Self {
        let kinds = frame::profile_kinds();
        let dims = kinds
            .iter()
            .map(|k| {
                let example = serde_json::to_value(&k.example).unwrap_or(Value::Null);
                k.required
                    .iter()
                    .map(|d| example.get(*d).and_then(Value::as_f64).map(|v| format!("{v} mm")).unwrap_or_default())
                    .chain(k.optional.iter().map(|_| String::new()))
                    .collect()
            })
            .collect();
        // Start on the 30x30 aluminium size: the one this build adds.
        let kind = kinds.iter().position(|k| k.kind == "aluminum_30x30x1.8").unwrap_or(0);
        Self { kind, dims, x: "0".into(), y: "0".into(), angle: "0 deg".into(), fixed: true }
    }
}

/// Open the form for its command.
pub fn start(_: &SolveApp, id: &str) -> Option<(Kind, Vec<SelInput>)> {
    (id == "frame.profile.insert").then(|| (Kind::FrameInsert(Insert::default()), Vec::new()))
}

/// Draw the profile choice, its dimensions, the placement and the lock; report Enter.
pub fn rows(_: &SolveApp, host: &mut impl ToolBody, m: &mut Insert) -> bool {
    let kinds = frame::profile_kinds();
    let labels: Vec<&str> = kinds.iter().map(|k| k.label).collect();
    let mut enter = host.show([Field::choice("frame_insert_profile", tr!("ui.frame_insert.profile"), &mut m.kind, &labels)]);
    if let (Some(k), Some(values)) = (kinds.get(m.kind), m.dims.get_mut(m.kind)) {
        let names: Vec<(&str, &str)> = k.required.iter().map(|n| (*n, "")).chain(k.optional.iter().map(|n| (*n, "default"))).collect();
        for (i, ((name, hint), v)) in names.iter().zip(values.iter_mut()).enumerate() {
            let id = format!("frame_insert_dim:{}:{i}", k.kind);
            enter |= host.show([Field::expr(&id, *name, v, *hint)]);
        }
    }
    enter |= host.show([
        Field::expr("frame_insert_x", tr!("ui.frame_insert.position_x"), &mut m.x, "0 mm"),
        Field::expr("frame_insert_y", tr!("ui.frame_insert.position_y"), &mut m.y, "0 mm"),
        Field::expr("frame_insert_angle", tr!("ui.frame_insert.angle"), &mut m.angle, "0 deg"),
    ]);
    enter |= host.show([Field::toggle("frame_insert_fixed", tr!("ui.frame_insert.lock_curves"), &mut m.fixed)]);
    enter
}

/// Send the profile and its placement, exactly as a script would.
pub fn commands(app: &SolveApp, m: &Insert, _: &[SelInput]) -> Result<Vec<(String, Value)>, String> {
    let kinds = frame::profile_kinds();
    let k = kinds.get(m.kind).ok_or_else(|| tr!("ui.frame_insert.choose_profile").to_string())?;
    let mut profile = json!({"kind": k.kind});
    if let Some(values) = m.dims.get(m.kind) {
        for (name, v) in k.required.iter().chain(k.optional).zip(values) {
            if !v.trim().is_empty() {
                profile[*name] = json!(v);
            }
        }
    }
    // The command takes numbers here: work the typed lengths and the angle out in this design.
    let length = |text: &str| app.session.doc.eval(text, ValueKind::Length).map_err(|e| e.to_string());
    let x = length(&m.x)?;
    let y = length(&m.y)?;
    let angle = app.session.doc.eval(&m.angle, ValueKind::Angle).map_err(|e| e.to_string())?;
    let params = json!({"profile": profile, "at": [x, y], "angle": angle, "fixed": m.fixed});
    Ok(vec![("frame.profile.insert".into(), params)])
}
