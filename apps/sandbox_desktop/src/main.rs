//! `sandbox_desktop`: the debug viewer (`docs/phases/phase-04/PLAN.md` sections 6 and 7, and
//! section 7 of the PLAN.md of each later phase that adds scenes).
//!
//! It shows what the engine does, and **it has no physics code of its own**: the world is
//! stepped through `phys_world::FixedStep` and `World::step()`, a click is
//! `World::ray_cast`, the boxes are `World::debug_aabbs`, the pairs `World::debug_pairs`, the
//! contacts `World::debug_contacts`, a cast is `phys_collision::cast` (the world has none of its
//! own yet), and a body is changed only with the commands a game has.
//!
//! ```text
//! sandbox_desktop [scene]                          a window
//! sandbox_desktop --list                           the scenes and the commands
//! sandbox_desktop --check <scene> <word>...        no window: prints the state hash
//! sandbox_desktop --picture <scene> <file> <word>...   no window: one frame as a PNG file
//! ```
//!
//! A word is a number of ticks or a command; `--list` has them.

#![forbid(unsafe_code)]

mod camera;
mod png;
mod render;
mod scenes;
mod screen;
mod ui;
mod viewer;
mod window;

use scenes::SCENES;
use std::error::Error;
use std::process::ExitCode;
use viewer::{COMMANDS, Viewer};

/// The size of a picture, pixels.
const PICTURE: [u32; 2] = [1440, 860];

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sandbox_desktop: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(words: &[&str]) -> Result<(), Box<dyn Error>> {
    match words {
        [] => window::run(open(SCENES[0].key)?),
        ["--list"] => {
            print!("{}", list());
            Ok(())
        }
        ["--check", scene, script @ ..] => {
            println!("{}", check(scene, script)?);
            Ok(())
        }
        ["--picture", scene, file, script @ ..] => {
            let mut viewer = open(scene)?;
            viewer.script(script.iter().copied())?;
            std::fs::write(file, screen::picture(&mut viewer, PICTURE)?)?;
            println!("{}", viewer.report());
            Ok(())
        }
        [scene] if !scene.starts_with('-') => window::run(open(scene)?),
        _ => Err(
            "usage: sandbox_desktop [scene] | --list | --check <scene> <word>... | \
                  --picture <scene> <file> <word>..."
                .into(),
        ),
    }
}

/// A scene by its key.
fn open(key: &str) -> Result<Viewer, Box<dyn Error>> {
    let number = SCENES
        .iter()
        .position(|scene| scene.key == key)
        .ok_or_else(|| format!("there is no scene {key}; --list shows them"))?;
    Viewer::open(number).map_err(|error| format!("the scene was refused: {error:?}").into())
}

fn check(scene: &str, script: &[&str]) -> Result<String, Box<dyn Error>> {
    let mut viewer = open(scene)?;
    viewer.script(script.iter().copied())?;
    Ok(viewer.report())
}

fn list() -> String {
    let mut text = String::from("Scenes:\n");
    for scene in SCENES {
        text += &format!("  {}  {}\n", scene.key, scene.title);
    }
    text += "Commands (key, word):\n";
    for command in &COMMANDS {
        text += &format!("  {:6} {:8} {}\n", command.key, command.word, command.label);
    }
    text += "Other words: a number (so many ticks), at=x,y (the mouse, -1 to 1),\n  \
             look=yaw,pitch,distance (the camera), click\n";
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_runs_a_scene_and_says_what_is_wrong_with_the_words() {
        for scene in SCENES {
            let twice = [0; 2].map(|_| check(scene.key, &["40", "step", "2"]).expect("runs"));
            assert_eq!(twice[0], twice[1], "the same run twice");
            assert!(twice[0].starts_with(scene.key));
        }
        assert!(check("s13", &[]).is_err());
        assert!(check("s1", &["dance"]).is_err());
        assert!(run(&["--what"]).is_err());
        assert!(list().contains("S12"));
    }
}
