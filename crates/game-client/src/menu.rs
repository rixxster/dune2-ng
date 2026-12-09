//! Main menu and pause menu. The map seed can be stepped or randomized, and each seed
//! deterministically rebuilds the map and its starting scenario.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::ai::AiPlayers;
use crate::factions::FactionChoice;
use crate::hud::HudBlock;
use crate::hud::style::{self, BUTTON_BG, BUTTON_HOVER, DIM, PANEL_BG, TEXT, WARN};
use crate::scenario;
use crate::sim::{PendingCommands, Sim};
use crate::speed::GameSpeed;

const BUTTON_WIDTH: f32 = 220.0;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuState>()
            .init_resource::<FactionChoice>()
            .add_systems(Startup, (open_menu, spawn_menu).chain())
            .add_systems(Update, (toggle_pause_menu, handle_input, refresh_menu).chain());
    }
}

/// Shared menu visibility and whether the player has entered a skirmish yet.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuState {
    pub open: bool,
    started: bool,
}

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct SeedLabel;

#[derive(Component)]
struct FactionLabel;

#[derive(Component, Clone, Copy)]
enum Action {
    Start,
    Continue,
    PreviousSeed,
    NextSeed,
    RandomSeed,
    PreviousFaction,
    NextFaction,
    Quit,
}

fn open_menu(mut state: ResMut<MenuState>, mut speed: ResMut<GameSpeed>) {
    state.open = true;
    speed.paused = true;
}

fn spawn_menu(mut commands: Commands) {
    let button = |action: Action, label: &'static str| {
        (
            action,
            Hovered::default(),
            Node {
                width: px(BUTTON_WIDTH),
                height: px(40.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BUTTON_BG),
            children![style::text(label, 16.0, TEXT)],
        )
    };

    commands.spawn((
        Name::new("main and pause menu"),
        MenuRoot,
        HudBlock,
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
                width: px(460.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(11.0),
                padding: UiRect::axes(px(48.0), px(30.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            children![
                style::text("UNTITLED RTS", 36.0, WARN),
                style::text("CHOOSE YOUR FACTION", 14.0, DIM),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(10.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        button(Action::PreviousFaction, "‹"),
                        (FactionLabel, style::text("The Ember Concord", 18.0, TEXT)),
                        button(Action::NextFaction, "›"),
                    ],
                ),
                (SeedLabel, style::text("MAP SEED 0", 20.0, TEXT)),
                style::text("The same seed always creates the same map.", 13.0, DIM),
                (
                    Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: px(10.0),
                        margin: UiRect::top(px(4.0)),
                        ..default()
                    },
                    children![
                        button(Action::PreviousSeed, "SEED −1"),
                        button(Action::NextSeed, "SEED +1"),
                    ],
                ),
                button(Action::RandomSeed, "RANDOMIZE MAP"),
                button(Action::Start, "START GAME"),
                button(Action::Continue, "CONTINUE"),
                button(Action::Quit, "QUIT GAME"),
            ],
        )],
    ));
}

fn toggle_pause_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<MenuState>,
    mut speed: ResMut<GameSpeed>,
) {
    if !keys.just_pressed(KeyCode::Escape) || !state.started {
        return;
    }
    state.open = !state.open;
    speed.paused = state.open;
}

fn refresh_menu(
    sim: Res<Sim>,
    state: Res<MenuState>,
    faction: Res<FactionChoice>,
    mut root: Single<&mut Node, With<MenuRoot>>,
    mut seed_label: Single<&mut Text, (With<SeedLabel>, Without<FactionLabel>)>,
    mut faction_label: Single<&mut Text, (With<FactionLabel>, Without<SeedLabel>)>,
    mut buttons: Query<(&Hovered, &mut BackgroundColor, &mut Node, &Action)>,
) {
    let display = if state.open { Display::Flex } else { Display::None };
    if root.display != display {
        root.display = display;
    }
    style::set_text(&mut seed_label, format!("MAP SEED {}", sim.seed()));
    style::set_text(&mut faction_label, faction.name());
    for (hovered, mut background, mut node, action) in &mut buttons {
        let visible = match action {
            Action::Start => !state.started,
            Action::Continue => state.started,
            _ => true,
        };
        node.display = if visible { Display::Flex } else { Display::None };
        let colour = if hovered.0 { BUTTON_HOVER } else { BUTTON_BG };
        background.set_if_neq(BackgroundColor(colour));
    }
}

fn handle_input(
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<MenuState>,
    buttons: Query<(&Hovered, &Action)>,
    mut sim: ResMut<Sim>,
    mut pending: ResMut<PendingCommands>,
    mut speed: ResMut<GameSpeed>,
    mut ais: Option<ResMut<AiPlayers>>,
    mut faction: ResMut<FactionChoice>,
    mut exit: MessageWriter<AppExit>,
) {
    if !state.open || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(action) = buttons
        .iter()
        .find(|(hovered, _)| hovered.0)
        .map(|(_, action)| *action)
    else {
        return;
    };

    match action {
        Action::Start => {
            state.started = true;
            state.open = false;
            speed.paused = false;
        }
        Action::Continue => {
            state.open = false;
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
        Action::PreviousFaction => *faction = faction.previous(),
        Action::NextFaction => *faction = faction.next(),
        Action::Quit => exit.write(AppExit::Success),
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
