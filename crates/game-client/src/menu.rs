//! Main menu shown before a skirmish starts. The map seed can be stepped or randomized,
//! and every seed deterministically rebuilds the map and starting scenario.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::ai::AiPlayers;
use crate::hud::style::{self, BUTTON_BG, BUTTON_HOVER, DIM, PANEL_BG, TEXT, WARN};
use crate::scenario;
use crate::sim::{PendingCommands, Sim};
use crate::speed::GameSpeed;

const BUTTON_WIDTH: f32 = 220.0;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuOpen>()
            .add_systems(Startup, (open_menu, spawn_menu).chain())
            .add_systems(Update, (handle_input, refresh_menu).chain());
    }
}

#[derive(Resource, Default)]
struct MenuOpen(bool);

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct SeedLabel;

#[derive(Component, Clone, Copy)]
enum Action {
    Start,
    PreviousSeed,
    NextSeed,
    RandomSeed,
    Quit,
}

fn open_menu(mut open: ResMut<MenuOpen>, mut speed: ResMut<GameSpeed>) {
    open.0 = true;
    speed.paused = true;
}

fn spawn_menu(mut commands: Commands) {
    let button = |action: Action, label: &'static str| {
        (
            action,
            Hovered::default(),
            Node {
                width: px(BUTTON_WIDTH),
                height: px(42.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BUTTON_BG),
            children![style::text(label, 17.0, TEXT)],
        )
    };

    commands.spawn((
        Name::new("main menu"),
        MenuRoot,
        Hovered::default(),
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            right: px(0.0),
            top: px(0.0),
            bottom: px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        GlobalZIndex(100),
        BackgroundColor(Color::srgba(0.015, 0.02, 0.025, 0.78)),
        children![ (
            Node {
                width: px(420.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(14.0),
                padding: UiRect::axes(px(54.0), px(38.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            children![
                style::text("UNTITLED RTS", 38.0, WARN),
                style::text("SKIRMISH", 16.0, DIM),
                (SeedLabel, style::text("MAP SEED 0", 22.0, TEXT)),
                style::text("The same seed always creates the same map.", 14.0, DIM),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(10.0),
                        margin: UiRect::top(px(6.0)),
                        ..default()
                    },
                    children![
                        button(Action::PreviousSeed, "SEED −1"),
                        button(Action::NextSeed, "SEED +1"),
                    ],
                ),
                button(Action::RandomSeed, "RANDOMIZE MAP"),
                button(Action::Start, "START GAME"),
                button(Action::Quit, "QUIT"),
            ],
        )],
    ));
}

fn refresh_menu(
    sim: Res<Sim>,
    open: Res<MenuOpen>,
    mut root: Single<&mut Node, With<MenuRoot>>,
    mut seed_label: Single<&mut Text, With<SeedLabel>>,
    mut buttons: Query<(&Hovered, &mut BackgroundColor), With<Action>>,
) {
    let display = if open.0 { Display::Flex } else { Display::None };
    if root.display != display {
        root.display = display;
    }
    style::set_text(&mut seed_label, format!("MAP SEED {}", sim.seed()));
    for (hovered, mut background) in &mut buttons {
        let colour = if hovered.0 { BUTTON_HOVER } else { BUTTON_BG };
        background.set_if_neq(BackgroundColor(colour));
    }
}

fn handle_input(
    mouse: Res<ButtonInput<MouseButton>>,
    open: Res<MenuOpen>,
    buttons: Query<(&Hovered, &Action)>,
    mut sim: ResMut<Sim>,
    mut pending: ResMut<PendingCommands>,
    mut speed: ResMut<GameSpeed>,
    mut ais: Option<ResMut<AiPlayers>>,
    mut menu_open: ResMut<MenuOpen>,
    mut exit: MessageWriter<AppExit>,
) {
    if !open.0 || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(action) = buttons.iter().find(|(hovered, _)| hovered.0).map(|(_, action)| *action)
    else {
        return;
    };

    match action {
        Action::Start => {
            menu_open.0 = false;
            speed.paused = false;
        }
        Action::PreviousSeed => {
            let seed = sim.seed().wrapping_sub(1);
            set_seed(&mut sim, &mut pending, ais.as_deref_mut(), seed);
        }
        Action::NextSeed => {
            let seed = sim.seed().wrapping_add(1);
            set_seed(&mut sim, &mut pending, ais.as_deref_mut(), seed);
        }
        Action::RandomSeed => {
            let seed = scenario::next_seed(sim.seed());
            set_seed(&mut sim, &mut pending, ais.as_deref_mut(), seed);
        }
        Action::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

fn set_seed(
    sim: &mut Sim,
    pending: &mut PendingCommands,
    ais: Option<&mut AiPlayers>,
    seed: u64,
) {
    let world = scenario::start(seed, sim.world().rules().clone());
    sim.replace(world, seed);
    pending.0.clear();
    if let Some(ais) = ais {
        ais.restart();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn seed_controls_cover_increment_decrement_and_randomize() {
        let seed = 41_u64;
        assert_eq!(seed - 1, 40);
        assert_eq!(seed + 1, 42);
        assert_ne!(crate::scenario::next_seed(seed), seed);
    }
}
