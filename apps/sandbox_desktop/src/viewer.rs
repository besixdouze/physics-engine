//! What is open: one scene, the camera, the switches, and what each command does. It needs
//! no window and no graphics device, so `--check` and the tests run it as the window does.

use crate::camera::Camera;
use crate::render::lists::Show;
use crate::scenes::{Kind, ProbeKind, SCENES, Scene, Stage};
use phys_world::{CapacityKind, PhysError, Ray};

/// A ray of the mouse is this long, metres.
const SIGHT: f32 = 1000.0;
/// How far before the eye a new body is made, metres.
const SPAWN_AHEAD: f64 = 6.0;
/// What "spawn many" makes.
pub const MANY: u32 = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open(usize),
    Restart,
    Pause,
    Step,
    Boxes,
    Pairs,
    Contacts,
    Follow,
    Choose(Kind),
    Spawn,
    SpawnMany,
    Sleep,
    NextProbe,
    Hold,
    Save,
    Restore,
    RestoreImage,
    Rebuild,
    Reserve,
    /// The scene's own button.
    Button,
    /// Moves the arrow of a cast by one step.
    Move(Way),
}

/// Where an arrow key points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Left,
    Right,
    Up,
    Down,
}

/// One command: its key, its word for a script on the command line, and its button.
pub struct Command {
    pub action: Action,
    pub key: &'static str,
    pub word: &'static str,
    pub label: &'static str,
}

const fn command(
    action: Action,
    key: &'static str,
    word: &'static str,
    label: &'static str,
) -> Command {
    Command {
        action,
        key,
        word,
        label,
    }
}

pub static COMMANDS: [Command; 38] = [
    command(Action::Pause, "SPACE", "pause", "Pause"),
    command(Action::Step, "N", "step", "One tick"),
    command(Action::Restart, "R", "restart", "Start again"),
    command(Action::Boxes, "B", "boxes", "Boxes"),
    command(Action::Pairs, "P", "pairs", "Pair lines"),
    command(Action::Contacts, "G", "contacts", "Contacts"),
    command(Action::Follow, "F", "follow", "Follow the selected body"),
    command(Action::Choose(Kind::Sphere), "1", "sphere", "Sphere"),
    command(Action::Choose(Kind::Box), "2", "box", "Box"),
    command(Action::Choose(Kind::Capsule), "3", "capsule", "Capsule"),
    command(Action::Choose(Kind::Hull), "4", "hull", "Hull"),
    command(Action::Spawn, "ENTER", "spawn", "Spawn one"),
    command(Action::SpawnMany, "M", "many", "Spawn 1,000"),
    command(Action::Sleep, "Z", "sleep", "Sleep / wake"),
    command(Action::NextProbe, "C", "probe", "Next probe"),
    command(Action::Hold, "V", "hold", "Hold the probe"),
    command(Action::Save, "K", "save", "Save"),
    command(Action::Restore, "L", "restore", "Restore (rollback)"),
    command(Action::RestoreImage, "I", "image", "Restore (image)"),
    command(Action::Rebuild, "T", "rebuild", "Rebuild the trees"),
    command(Action::Reserve, "Y", "reserve", "Reserve the room needed"),
    command(Action::Button, "X", "button", "The scene's button"),
    command(Action::Open(0), "F1", "s1", "S1"),
    command(Action::Open(1), "F2", "s2", "S2"),
    command(Action::Open(2), "F3", "s3", "S3"),
    command(Action::Open(3), "F4", "s4", "S4"),
    command(Action::Open(4), "F5", "s5", "S5"),
    command(Action::Open(5), "F6", "s6", "S6"),
    command(Action::Open(6), "F7", "s7", "S7"),
    command(Action::Open(7), "F8", "s8", "S8"),
    command(Action::Open(8), "F9", "s9", "S9"),
    command(Action::Open(9), "F10", "s10", "S10"),
    command(Action::Open(10), "F11", "s11", "S11"),
    command(Action::Open(11), "F12", "s12", "S12"),
    command(Action::Move(Way::Left), "LEFT", "left", "Arrow: left"),
    command(Action::Move(Way::Right), "RIGHT", "right", "Arrow: right"),
    command(Action::Move(Way::Up), "UP", "up", "Arrow: up"),
    command(Action::Move(Way::Down), "DOWN", "down", "Arrow: down"),
];

/// The command of an action.
pub fn command_of(action: Action) -> &'static Command {
    COMMANDS
        .iter()
        .find(|command| command.action == action)
        .unwrap_or(&COMMANDS[0])
}

pub struct Viewer {
    /// The place of the open scene in [`SCENES`].
    pub number: usize,
    pub stage: Stage,
    pub camera: Camera,
    pub show: Show,
    /// The kind of shape the next spawn makes.
    pub kind: Kind,
    /// Where the mouse is in the picture, from -1 to 1 to the right and up. `None` if it is
    /// not over the picture.
    pub mouse: Option<[f64; 2]>,
    /// Width of the picture over its height.
    pub aspect: f64,
}

impl Viewer {
    pub fn open(number: usize) -> Result<Viewer, PhysError> {
        let stage = (SCENES[number].build)()?;
        let mut viewer = Viewer {
            number,
            camera: stage.camera,
            show: Show {
                boxes: stage.show_boxes,
                pairs: stage.show_boxes,
                contacts: stage.show_contacts,
            },
            stage,
            kind: Kind::Sphere,
            mouse: None,
            aspect: 1.6,
        };
        viewer.look();
        Ok(viewer)
    }

    pub fn scene(&self) -> &'static Scene {
        SCENES[self.number]
    }

    /// One frame of the window, `nanos` long.
    pub fn frame(&mut self, nanos: u64) {
        self.stage.frame(nanos);
        self.look();
    }

    /// Ticks without a clock, for a script.
    pub fn run(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.stage.one_tick_of_time();
        }
        self.look();
    }

    /// Brings what is shown up to date with the world.
    fn look(&mut self) {
        if self.stage.follow {
            let place = self
                .stage
                .selected
                .and_then(|body| self.stage.place_of(body));
            match place {
                Some(place) => self.camera.target = place,
                None => self.stage.follow = false,
            }
        }
        self.stage.refresh();
        if self.show.contacts {
            self.stage.read_contacts();
        }
        let ray = self.mouse_ray();
        self.stage.probe_with(ray);
    }

    fn mouse_ray(&self) -> Option<Ray> {
        let at = self.mouse?;
        let direction = self.camera.direction_at(at, self.aspect);
        Some(Stage::ray_from(self.camera.eye(), direction, SIGHT))
    }

    /// A click selects the body under the mouse.
    pub fn click(&mut self) {
        if let Some(ray) = self.mouse_ray() {
            self.stage.pick(&ray);
            self.look();
        }
    }

    pub fn perform(&mut self, action: Action) {
        match action {
            Action::Open(number) => self.reopen(number),
            Action::Restart => self.reopen(self.number),
            Action::Pause => self.stage.paused = !self.stage.paused,
            Action::Step => self.stage.single_step(),
            Action::Boxes => self.show.boxes = !self.show.boxes,
            Action::Pairs => self.show.pairs = !self.show.pairs,
            Action::Contacts => self.show.contacts = !self.show.contacts,
            Action::Follow => self.stage.follow = !self.stage.follow,
            Action::Choose(kind) => self.kind = kind,
            Action::Spawn => self.spawn(1),
            Action::SpawnMany => self.spawn(MANY),
            Action::Sleep => self.stage.toggle_sleep(),
            Action::NextProbe => {
                self.stage.probe.kind = match self.stage.probe.kind {
                    ProbeKind::Off => ProbeKind::Ray,
                    ProbeKind::Ray => ProbeKind::Sphere,
                    ProbeKind::Sphere => ProbeKind::Box,
                    ProbeKind::Box => ProbeKind::Off,
                }
            }
            Action::Hold => self.stage.probe.held = !self.stage.probe.held,
            Action::Save => self.stage.save_now(),
            Action::Restore => self.restore(false),
            Action::RestoreImage => self.restore(true),
            Action::Rebuild => self.stage.rebuild(),
            Action::Reserve => self.stage.reserve(),
            Action::Button => {
                if let Some((_, press)) = self.scene().button {
                    press(&mut self.stage);
                    self.go_to_the_variant();
                }
            }
            Action::Move(way) => {
                let [right, up] = match way {
                    Way::Left => [-1.0, 0.0],
                    Way::Right => [1.0, 0.0],
                    Way::Up => [0.0, 1.0],
                    Way::Down => [0.0, -1.0],
                };
                self.stage.move_arrow(right, up);
            }
        }
        self.look();
    }

    fn restore(&mut self, from_image: bool) {
        self.stage.restore(from_image);
        self.go_to_the_variant();
    }

    /// The variants of a scene can be of very different size, so each has its own camera.
    fn go_to_the_variant(&mut self) {
        if let Some(camera) = self.stage.variant.camera {
            self.camera = camera;
        }
    }

    fn spawn(&mut self, count: u32) {
        let ahead = self.camera.direction_at([0.0; 2], self.aspect);
        let eye = self.camera.eye();
        let at = [0, 1, 2].map(|k| eye[k] + ahead[k] * SPAWN_AHEAD);
        self.stage.spawn(self.kind, at, count);
    }

    fn reopen(&mut self, number: usize) {
        match Viewer::open(number) {
            Ok(new) => {
                *self = Viewer {
                    mouse: self.mouse,
                    aspect: self.aspect,
                    kind: self.kind,
                    ..new
                };
            }
            Err(error) => self.stage.message = format!("the scene was refused: {error:?}"),
        }
    }

    /// Runs the words of a script: a number is that many ticks, `at=x,y` puts the mouse
    /// there, `look=yaw,pitch,distance` the camera, `click` clicks, and every other word
    /// is a command of [`COMMANDS`].
    pub fn script<'a>(&mut self, words: impl Iterator<Item = &'a str>) -> Result<(), String> {
        for word in words {
            let numbers = |list: &str| -> Result<Vec<f64>, String> {
                list.split(',')
                    .map(|x| {
                        x.parse::<f64>()
                            .map_err(|_| format!("not a number in {word}"))
                    })
                    .collect()
            };
            if let Ok(ticks) = word.parse::<u64>() {
                self.run(ticks);
            } else if let Some(list) = word.strip_prefix("at=") {
                let [x, y] = numbers(list)?[..] else {
                    return Err(format!("{word}: two numbers are needed"));
                };
                self.mouse = Some([x, y]);
                self.look();
            } else if let Some(list) = word.strip_prefix("look=") {
                let [yaw, pitch, distance] = numbers(list)?[..] else {
                    return Err(format!("{word}: three numbers are needed"));
                };
                self.camera = Camera::new(self.camera.target, yaw, pitch, distance);
                self.look();
            } else if word == "click" {
                self.click();
            } else {
                let known = COMMANDS.iter().find(|command| command.word == word);
                self.perform(known.ok_or(format!("unknown word: {word}"))?.action);
            }
        }
        Ok(())
    }

    /// What `--check` prints: the numbers of the world, and its state hash.
    pub fn report(&self) -> String {
        let world = &self.stage.world;
        let hash = match world.state_hash() {
            Ok(hash) => format!("{hash:016x}"),
            Err(error) => format!("{error:?}"),
        };
        let mut text = format!(
            "{} tick {} bodies {} shapes {} pairs {} outside {} hash {hash}",
            self.scene().key,
            world.tick(),
            world.in_use(CapacityKind::Bodies),
            world.in_use(CapacityKind::Shapes),
            world.in_use(CapacityKind::Pairs),
            world.out_of_range_bodies(),
        );
        if let Some(error) = self.stage.refused {
            text += &format!("\nthe last step was refused: {error:?}");
        }
        if !self.stage.message.is_empty() {
            text += &format!("\n{}", self.stage.message);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_command_has_its_own_key_word_and_action() {
        for (at, one) in COMMANDS.iter().enumerate() {
            for other in &COMMANDS[at + 1..] {
                assert_ne!(one.key, other.key);
                assert_ne!(one.word, other.word);
                assert_ne!(one.action, other.action);
            }
            assert_eq!(command_of(one.action).word, one.word);
        }
        for (number, scene) in SCENES.iter().enumerate() {
            let command = command_of(Action::Open(number));
            assert_eq!(command.word, scene.key);
            assert!(scene.title.starts_with(command.label));
        }
    }

    /// Items 3 and 4 of the checklist of G4.4.
    #[test]
    fn pause_stands_still_and_one_press_is_one_tick() {
        for number in 0..SCENES.len() {
            let mut viewer = Viewer::open(number).expect("opens");
            viewer.run(3);
            viewer.perform(Action::Pause);
            assert!(viewer.stage.paused);
            let before = viewer.report();
            for _ in 0..50 {
                viewer.frame(33_000_000);
            }
            assert_eq!(viewer.report(), before, "nothing moves while paused");
            let tick = viewer.stage.world.tick();
            for press in 1..=5 {
                viewer.perform(Action::Step);
                viewer.frame(33_000_000);
                assert_eq!(viewer.stage.world.tick(), tick + press);
            }
            viewer.perform(Action::Pause);
            viewer.frame(17_000_000);
            assert_eq!(viewer.stage.world.tick(), tick + 6, "it runs again");
        }
    }

    /// The window's frames give the ticks the host's clock says, however long they are, and
    /// the same state as ticks one by one.
    #[test]
    fn frames_of_any_length_run_the_same_ticks() {
        let mut steady = Viewer::open(0).expect("opens");
        let mut uneven = Viewer::open(0).expect("opens");
        let lengths = [5_000_000u64, 40_000_000, 1, 16_666_667, 9_999_999];
        let total: u64 = (0..60).map(|k| lengths[k % lengths.len()]).sum();
        for k in 0..60 {
            uneven.frame(lengths[k % lengths.len()]);
        }
        assert_eq!(uneven.stage.dropped, 0);
        steady.run(total / 16_666_667);
        assert_eq!(uneven.report(), steady.report());
    }

    /// Item 2 of the checklist: a new body stands before the camera, made with
    /// `create_body` and `create_shape`.
    #[test]
    fn a_spawn_makes_one_body_before_the_camera() {
        for kind in Kind::ALL {
            let mut viewer = Viewer::open(6).expect("opens");
            viewer.perform(Action::Choose(kind));
            let before = viewer.stage.world.in_use(CapacityKind::Bodies);
            viewer.perform(Action::Spawn);
            assert_eq!(viewer.stage.world.in_use(CapacityKind::Bodies), before + 1);
            let body = viewer.stage.things.last().expect("it is there").body;
            let place = viewer.stage.place_of(body).expect("alive");
            let at = viewer.camera.place(place, viewer.aspect).expect("ahead");
            assert!(at[0].abs() < 1e-3 && at[1].abs() < 1e-3);
            // And a click in the middle of the picture selects it.
            viewer.mouse = Some([0.0, 0.0]);
            viewer.click();
            assert_eq!(viewer.stage.selected, Some(body));
        }
    }

    #[test]
    fn a_script_is_read_or_refused() {
        let mut viewer = Viewer::open(6).expect("opens");
        let words = ["10", "step", "look=0.5,0.2,9", "at=0.1,-0.4", "boxes", "2"];
        viewer.script(words.into_iter()).expect("known words");
        assert_eq!(viewer.stage.world.tick(), 13);
        assert_eq!(viewer.camera.distance, 9.0);
        assert_eq!(viewer.mouse, Some([0.1, -0.4]));
        assert!(viewer.show.boxes);
        for bad in ["dance", "at=1", "look=1,2", "at=a,b", "-3"] {
            assert!(viewer.script([bad].into_iter()).is_err(), "{bad}");
        }
    }
}
