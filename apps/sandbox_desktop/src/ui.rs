//! The panels: buttons, numbers, the texts of the scene, the labels in the picture. They
//! read the stage and give back what was pressed; only [`Viewer::perform`] acts on it.

use crate::camera::V3;
use crate::render::DrawStats;
use crate::scenes::{Kind, ProbeKind, ROW_HALF, SCENES, Scene, Stage};
use crate::viewer::{Action, Viewer, command_of};
use egui::{Align2, Color32, FontId, RichText, Ui};
use phys_world::{BodyHandle, CapacityKind, PhysError, ShapeHandle, Vec3};

const PANEL: f32 = 330.0;
const TEXTS: f32 = 250.0;
const GOOD: Color32 = Color32::from_rgb(120, 210, 130);
const BAD: Color32 = Color32::from_rgb(255, 110, 100);

/// Shows everything and returns the part of the window that is left for the picture.
pub fn show(
    ui: &mut Ui,
    viewer: &mut Viewer,
    stats: DrawStats,
    pressed: &mut Vec<Action>,
) -> egui::Rect {
    egui::Panel::left("tools").exact_size(PANEL).show(ui, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            // A long line must not make the panel wider than it is.
            ui.set_max_width(PANEL - 24.0);
            tools(ui, viewer, stats, pressed);
        });
    });
    // On its own side, so that the numbers and the buttons need no scrolling.
    egui::Panel::right("texts")
        .exact_size(TEXTS)
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| texts(ui, viewer.scene()));
        });
    let picture = ui.available_rect_before_wrap();
    over_the_picture(ui, viewer, picture);
    picture
}

fn button(ui: &mut Ui, action: Action, on: Option<bool>, pressed: &mut Vec<Action>) {
    let command = command_of(action);
    let text = format!("{} [{}]", command.label, command.key);
    let response = match on {
        Some(on) => ui.selectable_label(on, text),
        None => ui.button(text),
    };
    if response.clicked() {
        pressed.push(action);
    }
}

fn tools(ui: &mut Ui, viewer: &mut Viewer, stats: DrawStats, pressed: &mut Vec<Action>) {
    ui.horizontal_wrapped(|ui| {
        for number in 0..SCENES.len() {
            let open = number == viewer.number;
            button(ui, Action::Open(number), Some(open), pressed);
        }
    });
    let scene = viewer.scene();
    ui.heading(scene.title);
    ui.horizontal_wrapped(|ui| {
        button(ui, Action::Pause, Some(viewer.stage.paused), pressed);
        button(ui, Action::Step, None, pressed);
        button(ui, Action::Restart, None, pressed);
    });
    if let Some((label, _)) = scene.button
        && ui
            .button(format!("{label} [{}]", command_of(Action::Button).key))
            .clicked()
    {
        pressed.push(Action::Button);
    }
    if !viewer.stage.variant.says.is_empty() {
        ui.label(viewer.stage.variant.says);
    }
    if matches!(
        viewer.stage.refused,
        Some(PhysError::CapacityExceeded { .. })
    ) {
        button(ui, Action::Reserve, None, pressed);
    }
    if !viewer.stage.message.is_empty() {
        ui.label(RichText::new(&viewer.stage.message).strong());
    }

    caster(ui, &viewer.stage);

    ui.separator();
    numbers(ui, &viewer.stage, viewer.show.contacts, stats);

    ui.separator();
    ui.horizontal_wrapped(|ui| {
        button(ui, Action::Boxes, Some(viewer.show.boxes), pressed);
        button(ui, Action::Pairs, Some(viewer.show.pairs), pressed);
        button(ui, Action::Contacts, Some(viewer.show.contacts), pressed);
        button(ui, Action::Follow, Some(viewer.stage.follow), pressed);
    });
    ui.horizontal_wrapped(|ui| {
        for kind in Kind::ALL {
            let chosen = kind == viewer.kind;
            button(ui, Action::Choose(kind), Some(chosen), pressed);
        }
        button(ui, Action::Spawn, None, pressed);
        button(ui, Action::SpawnMany, None, pressed);
    });
    probe(ui, &mut viewer.stage, pressed);
    save(ui, &viewer.stage, pressed);
    selected(ui, &viewer.stage, pressed);
}

fn texts(ui: &mut Ui, scene: &Scene) {
    let mouse = "Right mouse button: turn. Middle: shift. Wheel: nearer. W A S D Q E: fly, with \
                 SHIFT faster. Left click: select a body.";
    for (title, text) in [
        ("What to do", scene.todo),
        ("Correct", scene.right),
        ("Wrong", scene.wrong),
        ("Mouse and flying", mouse),
    ] {
        ui.label(RichText::new(title).strong());
        ui.label(text);
        ui.separator();
    }
}

/// What a cast met first, and after how many metres.
fn caster(ui: &mut Ui, stage: &Stage) {
    let Some(caster) = &stage.caster else { return };
    ui.separator();
    match (&caster.error, &caster.found) {
        (Some(error), _) => {
            ui.colored_label(BAD, error);
        }
        (None, None) => {
            ui.label("The cast meets nothing.");
        }
        (None, Some(touch)) => {
            let shape = name_of(stage, touch.shape);
            ui.monospace(format!("meets  {shape} after {:.4} m", touch.distance));
            ui.monospace(format!("normal {}", three(touch.normal, 3)));
        }
    }
    let row = 2 * ROW_HALF + 1;
    ui.label(format!(
        "of the row {} of {row} casts meet something",
        caster.row.len()
    ));
}

fn numbers(ui: &mut Ui, stage: &Stage, contacts: bool, stats: DrawStats) {
    let world = &stage.world;
    let points = stage.contacts.iter().map(|found| found.contact.count);
    let points: u32 = points.sum();
    let (awake, asleep) = stage.awake_and_asleep();
    let pairs = world.in_use(CapacityKind::Pairs);
    let room = world.capacity(CapacityKind::Pairs);
    let simulated = stage.report.map_or(0, |report| report.awake_bodies);
    let rows = [
        ("tick", world.tick().to_string()),
        ("bodies", world.in_use(CapacityKind::Bodies).to_string()),
        ("awake / asleep", format!("{awake} / {asleep}")),
        ("moved by the last tick", simulated.to_string()),
        ("shapes", world.in_use(CapacityKind::Shapes).to_string()),
        ("pairs (room)", format!("{pairs} ({room})")),
        (
            "contacts / points now",
            if contacts {
                format!("{} / {points}", stage.contacts.len())
            } else {
                "not asked".to_string()
            },
        ),
        ("outside the bound", world.out_of_range_bodies().to_string()),
        (
            "World::step()",
            format!("{:.3} ms", stage.physics.as_secs_f64() * 1e3),
        ),
        ("ticks dropped", stage.dropped.to_string()),
        ("draw calls, scene pass", stats.draw_calls.to_string()),
        ("instances", stats.instances.to_string()),
    ];
    egui::Grid::new("numbers").striped(true).show(ui, |ui| {
        for (name, value) in rows {
            ui.label(name);
            ui.monospace(value);
            ui.end_row();
        }
    });
    // A body without a name is only remembered by its scene.
    if stage.watched.iter().all(|(name, _)| name.is_empty()) {
        return;
    }
    egui::Grid::new("watched").striped(true).show(ui, |ui| {
        for head in ["body", "position m", "velocity m/s"] {
            ui.label(RichText::new(head).strong());
        }
        ui.end_row();
        for (name, body) in &stage.watched {
            let Ok(state) = world.body_state(*body) else {
                continue;
            };
            // Small, so that places at the edge of the world fit into the panel.
            let cell = |v| RichText::new(three(v, 1)).monospace().size(10.0);
            ui.label(*name);
            ui.label(cell(state.position));
            ui.label(cell(state.linear_velocity));
            ui.end_row();
        }
    });
}

fn three(v: Vec3, digits: usize) -> String {
    format!("{:.digits$} {:.digits$} {:.digits$}", v.x, v.y, v.z)
}

/// A short name for a shape: the kind and its index, as the order of hits uses it.
fn name_of(stage: &Stage, shape: ShapeHandle) -> String {
    let thing = stage.things.iter().find(|thing| thing.shape == shape);
    let kind = thing.map_or("?", |thing| match thing.desc.kind {
        phys_world::ShapeKind::Sphere { .. } => "sphere",
        phys_world::ShapeKind::Box { .. } => "box",
        phys_world::ShapeKind::Capsule { .. } => "capsule",
        phys_world::ShapeKind::Hull { .. } => "hull",
    });
    format!("{kind} {}", shape.index())
}

fn probe(ui: &mut Ui, stage: &mut Stage, pressed: &mut Vec<Action>) {
    ui.separator();
    let kind = stage.probe.kind;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Probe: {kind:?}")).strong());
        button(ui, Action::NextProbe, None, pressed);
        if kind != ProbeKind::Off {
            button(ui, Action::Hold, Some(stage.probe.held), pressed);
        }
    });
    match kind {
        ProbeKind::Off => return,
        ProbeKind::Ray => {
            if stage.probe.hits.is_empty() {
                ui.label("The ray hits nothing.");
            }
            for hit in stage.probe.hits.iter().take(8) {
                let text = format!("{:8.3} m  {}", hit.distance, name_of(stage, hit.shape));
                ui.monospace(text);
            }
            if stage.probe.hits.len() > 8 {
                ui.label(format!("and {} more", stage.probe.hits.len() - 8));
            }
        }
        ProbeKind::Sphere | ProbeKind::Box => {
            ui.add(egui::Slider::new(&mut stage.probe.depth, 0.5..=30.0).text("m away"));
            ui.add(egui::Slider::new(&mut stage.probe.size, 0.05..=3.0).text("m large"));
            let names: Vec<String> = stage
                .probe
                .touched
                .iter()
                .take(12)
                .map(|shape| name_of(stage, *shape))
                .collect();
            ui.label(match stage.probe.touched.len() {
                0 => "It touches nothing.".to_string(),
                count => format!("touches {count}: {}", names.join(", ")),
            });
        }
    }
    if let Some(error) = stage.probe.error {
        ui.colored_label(BAD, format!("the query was refused: {error:?}"));
    }
}

fn save(ui: &mut Ui, stage: &Stage, pressed: &mut Vec<Action>) {
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        button(ui, Action::Save, None, pressed);
        button(ui, Action::Restore, None, pressed);
        button(ui, Action::RestoreImage, None, pressed);
        button(ui, Action::Rebuild, None, pressed);
    });
    let Some(save) = &stage.save else { return };
    ui.label(format!(
        "saved at tick {}; compared {} ticks, different {}",
        save.tick, save.compared, save.different
    ));
    if let Some((tick, first, now)) = save.last {
        let colour = if first == now { GOOD } else { BAD };
        for (name, moment) in [("first run", first), ("this run ", now)] {
            ui.label(
                RichText::new(format!(
                    "{name} tick {tick}: {:016x}, {} pairs",
                    moment.hash, moment.pairs
                ))
                .monospace()
                .size(10.5)
                .color(colour),
            );
        }
    }
}

fn selected(ui: &mut Ui, stage: &Stage, pressed: &mut Vec<Action>) {
    let Some(body) = stage.selected else { return };
    let Ok(state) = stage.world.body_state(body) else {
        return;
    };
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("Selected: body {}", body.index())).strong());
        button(ui, Action::Sleep, Some(state.asleep), pressed);
    });
    ui.monospace(format!("at     {}", three(state.position, 3)));
    ui.monospace(format!("speed  {}", three(state.linear_velocity, 3)));
    ui.monospace(format!("turn   {}", three(state.angular_velocity, 3)));
}

/// The names of the watched bodies, and the banner when a step was refused.
fn over_the_picture(ui: &Ui, viewer: &Viewer, picture: egui::Rect) {
    let painter = ui.painter_at(picture);
    let stage = &viewer.stage;
    let aspect = f64::from(picture.width() / picture.height().max(1.0));
    let label = |name: &str, place: Option<V3>| {
        let at = place.and_then(|place| viewer.camera.place(place, aspect));
        if let Some([x, y]) = at {
            let middle = picture.center();
            let half = picture.size() / 2.0;
            let spot = middle + egui::vec2(x as f32 * half.x, -y as f32 * half.y - 26.0);
            let font = FontId::proportional(14.0);
            painter.text(spot, Align2::CENTER_BOTTOM, name, font, Color32::WHITE);
        }
    };
    let place = |body: BodyHandle| stage.place_of(body);
    for (name, body) in &stage.watched {
        label(name, place(*body));
    }

    if let Some(error) = stage.refused {
        let text = match error {
            PhysError::CapacityExceeded { kind, needed } => format!(
                "THE STEP WAS REFUSED\nno room: {kind:?}, {needed} needed, room for {}\n\
                 the world stands at tick {}",
                stage.world.capacity(kind),
                stage.world.tick()
            ),
            other => format!("THE STEP WAS REFUSED: {other:?}"),
        };
        let font = FontId::proportional(22.0);
        let galley = painter.layout_no_wrap(text, font, Color32::WHITE);
        let size = galley.size() + egui::vec2(32.0, 20.0);
        let top = picture.center_top() + egui::vec2(-size.x / 2.0, 16.0);
        let banner = egui::Rect::from_min_size(top, size);
        painter.rect_filled(banner, 6.0, Color32::from_rgb(170, 30, 30));
        painter.galley(top + egui::vec2(16.0, 10.0), galley, Color32::WHITE);
    }
}
