//! The game executable: window, input, rendering and audio around the `game-core` simulation.

#![allow(elided_lifetimes_in_paths)]

mod ai;
mod app;
mod args;
mod bench;
mod build_panel;
mod buildings;
mod camera;
mod combat_view;
mod diag;
mod display;
mod factions;
mod fog;
mod groups;
mod hud;
mod menu;
mod models;
mod noise;
mod orders;
mod perf;
mod picking;
mod placement;
mod scenario;
mod screenshot;
mod selection;
mod sim;
mod speed;
mod terrain;
mod units;
mod wrecks;

use std::process::ExitCode;
use bevy::app::AppExit;

const EXIT_USAGE: u8 = 64;
const EXIT_DATA: u8 = 65;

fn main() -> ExitCode {
    let mode = match args::parse(std::env::args_os().skip(1)) {
        Ok(args::Command::Run(mode)) => *mode,
        Ok(args::Command::Help) => {
            print!("{}", args::usage());
            return ExitCode::SUCCESS;
        }
        Err(err) => {
            eprint!("error: {err}\n\n{}", args::usage());
            return ExitCode::from(EXIT_USAGE);
        }
    };
    let show_menu = matches!(&mode, args::Mode::Play { .. });
    let rules = match game_data::load_shipped_rules() {
        Ok(rules) => rules,
        Err(err) => {
            eprintln!("error: cannot load the game data: {err}");
            return ExitCode::from(EXIT_DATA);
        }
    };
    let ai = match game_data::load_shipped_ai(&rules) {
        Ok(ai) => ai,
        Err(err) => {
            eprintln!("error: cannot load the game data: {err}");
            return ExitCode::from(EXIT_DATA);
        }
    };
    let mut app = match app::build(mode, rules, &ai) {
        Ok(app) => app,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(EXIT_USAGE);
        }
    };
    if show_menu {
        app.add_plugins(menu::MainMenuPlugin);
    }
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
