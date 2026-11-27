#![forbid(unsafe_code)]

use std::{
    collections::HashSet,
    fs,
    io::Cursor,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use bevy::prelude::*;
use roguelike_core::{Action, Cell, GameRun, Item, Monster, PlayerClass, Point, RunStatus};
use serde::{Deserialize, Serialize};

const MAP_WIDTH: usize = 64;
const MAP_HEIGHT: usize = 40;
const TILE_SIZE: f32 = 14.0;
const MAP_SHIFT_X: f32 = 215.0;
const FLOOR_SAVE_VERSION: u32 = 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Screen {
    Title,
    Playing,
    Inventory,
    Bestiary,
    Merchant,
    Pause,
    Settings,
    HallOfFame,
    Death,
    Victory,
}

#[derive(Resource)]
struct GameSession {
    run: GameRun,
    screen: Screen,
    chosen_class: PlayerClass,
    message: String,
    recorded_result: bool,
    high_contrast: bool,
    reduced_motion: bool,
    minimap: bool,
    auto_explore: bool,
    auto_rest: bool,
    move_target: Option<Point>,
    automation_clock: f32,
    font_size: f32,
    merchant_position: Option<Point>,
    ranger_unlocked: bool,
    bounty_claimed: bool,
}

impl GameSession {
    fn new() -> Self {
        Self {
            run: GameRun::new(0xD06E_0A11, PlayerClass::Warden),
            screen: Screen::Title,
            chosen_class: PlayerClass::Warden,
            message: String::new(),
            recorded_result: false,
            high_contrast: false,
            reduced_motion: false,
            minimap: true,
            auto_explore: false,
            auto_rest: false,
            move_target: None,
            automation_clock: 0.0,
            font_size: 15.0,
            merchant_position: None,
            ranger_unlocked: false,
            bounty_claimed: false,
        }
    }
}

#[derive(Resource, Default)]
struct RenderedFloor {
    floor: u8,
    seed: u64,
}

#[derive(Resource, Default)]
struct HoveredTile(Option<Point>);

#[derive(Component)]
struct MapTile(Point);

#[derive(Component)]
struct FloorEntity;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum ActorType {
    Player,
    Monster(u32),
    Merchant,
    Item(Point, Item),
}

#[derive(Component)]
struct ActorGlyph(ActorType);

#[derive(Component)]
struct HudText;

#[derive(Component)]
struct HudHeading;

#[derive(Component)]
struct HudPanel;

#[derive(Clone, Copy)]
enum UiGroup {
    Title,
    Gameplay,
    Merchant,
    Settings,
    Overlay,
}

#[derive(Clone, Copy)]
enum UiAction {
    NewRun,
    DailyRun,
    ChangeClass,
    Load,
    Hall,
    Settings,
    BackTitle,
    Resume,
    Inventory,
    Bestiary,
    ToggleMap,
    Save,
    Pause,
    BuyPotion,
    BuyWeapon,
    BuyCharm,
    UseSkill,
    Search,
    ClaimBounty,
    LeaveMerchant,
    ToggleContrast,
    ToggleMotion,
    LargerText,
    SmallerText,
}

#[derive(Component)]
struct UiButton(UiAction, UiGroup);

#[derive(Component)]
struct ActorVisual(ActorType, Vec2);

#[derive(Serialize, Deserialize)]
struct SaveFile {
    version: u32,
    run: GameRun,
}

#[derive(Clone, Serialize, Deserialize)]
struct HallRecord {
    seed: u64,
    class: String,
    floor: u8,
    level: u32,
    kills: u32,
    gold: u32,
    turns: u64,
    outcome: String,
}

fn main() {
    #[allow(unused_mut)]
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.015, 0.02, 0.035)))
        .init_resource::<RenderedFloor>()
        .init_resource::<HoveredTile>()
        .insert_resource(GameSession::new())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "The Hollow Below".into(),
                resolution: (1360, 800).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                sync_ui_buttons,
                handle_ui_buttons,
                advance_automation,
                sync_floor,
                sync_map_colors,
                sync_actors,
                sync_actor_visuals,
                sync_visibility,
                record_finished_run,
                update_hud,
            )
                .chain(),
        );
    #[cfg(feature = "audio")]
    app.add_systems(Startup, setup_ambient_audio);
    app.run();
}

#[cfg(feature = "audio")]
fn setup_ambient_audio(asset_server: Res<AssetServer>, mut commands: Commands) {
    commands.spawn((
        AudioPlayer::new(asset_server.load("audio/ambient.wav")),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.22)),
    ));
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_color(
            Color::srgba(0.025, 0.035, 0.05, 0.98),
            Vec2::new(425.0, 790.0),
        ),
        Transform::from_xyz(457.5, 0.0, 5.0),
        HudPanel,
    ));
    commands.spawn((
        Sprite::from_color(Color::srgb(0.58, 0.36, 0.17), Vec2::new(425.0, 3.0)),
        Transform::from_xyz(457.5, 392.0, 6.0),
        HudPanel,
    ));
    commands.spawn((
        Text2d::new("THE HOLLOW BELOW"),
        TextFont {
            font_size: FontSize::Px(22.0),
            ..default()
        },
        TextColor(Color::srgb(0.91, 0.69, 0.38)),
        TextLayout::justify(Justify::Center),
        Transform::from_xyz(457.5, 355.0, 8.0),
        HudHeading,
    ));
    commands.spawn((
        Text2d::new(""),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.88, 0.9, 0.94)),
        TextLayout::justify(Justify::Left),
        Transform::from_xyz(270.0, 300.0, 8.0),
        HudText,
    ));
    spawn_button_row(
        &mut commands,
        UiGroup::Title,
        388.0,
        728.0,
        &[
            ("BEGIN RUN", UiAction::NewRun),
            ("DAILY", UiAction::DailyRun),
            ("CLASS", UiAction::ChangeClass),
            ("LOAD", UiAction::Load),
            ("HALL", UiAction::Hall),
            ("SETTINGS", UiAction::Settings),
        ],
        116.0,
    );
    spawn_button_row(
        &mut commands,
        UiGroup::Gameplay,
        840.0,
        728.0,
        &[
            ("PACK", UiAction::Inventory),
            ("GUIDE", UiAction::Bestiary),
            ("MAP", UiAction::ToggleMap),
            ("PAUSE", UiAction::Pause),
            ("SKILL / F", UiAction::UseSkill),
            ("SEARCH / Q", UiAction::Search),
        ],
        80.0,
    );
    spawn_button_row(
        &mut commands,
        UiGroup::Merchant,
        380.0,
        680.0,
        &[
            ("POTION", UiAction::BuyPotion),
            ("WEAPON", UiAction::BuyWeapon),
            ("ARMOR", UiAction::BuyCharm),
            ("BOUNTY", UiAction::ClaimBounty),
            ("LEAVE", UiAction::LeaveMerchant),
        ],
        132.0,
    );
    spawn_button_row(
        &mut commands,
        UiGroup::Settings,
        930.0,
        680.0,
        &[
            ("CONTRAST", UiAction::ToggleContrast),
            ("MOTION", UiAction::ToggleMotion),
            ("TEXT +", UiAction::LargerText),
            ("TEXT −", UiAction::SmallerText),
            ("BACK", UiAction::BackTitle),
        ],
        76.0,
    );
    spawn_button_row(
        &mut commands,
        UiGroup::Overlay,
        1000.0,
        728.0,
        &[
            ("SAVE", UiAction::Save),
            ("RESUME", UiAction::Resume),
            ("TITLE", UiAction::BackTitle),
        ],
        150.0,
    );
}

fn spawn_button_row(
    commands: &mut Commands,
    group: UiGroup,
    left: f32,
    top: f32,
    buttons: &[(&str, UiAction)],
    width: f32,
) {
    for (index, (label, action)) in buttons.iter().enumerate() {
        commands
            .spawn((
                Button,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left + index as f32 * (width + 6.0)),
                    top: Val::Px(top),
                    width: Val::Px(width),
                    height: Val::Px(42.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(Color::srgb(0.62, 0.43, 0.22)),
                BackgroundColor(Color::srgb(0.12, 0.14, 0.18)),
                UiButton(*action, group),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new(*label),
                    TextFont {
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.87, 0.73)),
                ));
            });
    }
}

fn sync_ui_buttons(
    session: Res<GameSession>,
    mut buttons: Query<(&UiButton, &Interaction, &mut Node, &mut BackgroundColor)>,
) {
    for (button, interaction, mut node, mut color) in &mut buttons {
        let visible = match button.1 {
            UiGroup::Title => session.screen == Screen::Title,
            UiGroup::Gameplay => session.screen == Screen::Playing,
            UiGroup::Merchant => session.screen == Screen::Merchant,
            UiGroup::Settings => session.screen == Screen::Settings,
            UiGroup::Overlay => {
                matches!(
                    session.screen,
                    Screen::Pause | Screen::Inventory | Screen::Bestiary
                )
            }
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        color.0 = match interaction {
            Interaction::Pressed => Color::srgb(0.55, 0.34, 0.16),
            Interaction::Hovered => Color::srgb(0.25, 0.21, 0.17),
            Interaction::None => Color::srgb(0.12, 0.14, 0.18),
        };
    }
}

fn handle_ui_buttons(
    mut session: ResMut<GameSession>,
    mut buttons: Query<(&Interaction, &UiButton), Changed<Interaction>>,
) {
    for (interaction, button) in &mut buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match button.0 {
            UiAction::NewRun => start_new_run(&mut session),
            UiAction::DailyRun => start_daily_run(&mut session),
            UiAction::ChangeClass => {
                session.chosen_class = next_class(session.chosen_class, session.ranger_unlocked);
            }
            UiAction::Load => load_game(&mut session),
            UiAction::Hall => session.screen = Screen::HallOfFame,
            UiAction::Settings => session.screen = Screen::Settings,
            UiAction::BackTitle => session.screen = Screen::Title,
            UiAction::Resume => session.screen = Screen::Playing,
            UiAction::Pause => session.screen = Screen::Pause,
            UiAction::Inventory => session.screen = Screen::Inventory,
            UiAction::Bestiary => session.screen = Screen::Bestiary,
            UiAction::ToggleMap => session.minimap = !session.minimap,
            UiAction::Save => session.message = save_game(&session.run),
            UiAction::UseSkill => take_action(&mut session, Action::ClassSkill),
            UiAction::Search => take_action(&mut session, Action::Search),
            UiAction::BuyPotion => {
                let price = 5 + u32::from(session.run.floor / 3);
                if session.run.gold >= price {
                    session.run.gold -= price;
                    session.run.potions += 1;
                    session.message =
                        format!("The trader hands you a healing draught for {price} gold.");
                } else {
                    session.message = format!("The trader asks for {price} gold.");
                }
            }
            UiAction::BuyWeapon => {
                let price = 12 + u32::from(session.run.floor) * 2;
                if session.run.gold >= price {
                    session.run.gold -= price;
                    session.run.weapon_bonus += 1;
                    session.message = format!("The trader sharpens your weapon for {price} gold.");
                } else {
                    session.message =
                        format!("The trader asks for {price} gold for a weapon upgrade.");
                }
            }
            UiAction::BuyCharm => {
                let price = 14 + u32::from(session.run.floor) * 2;
                if session.run.gold >= price {
                    session.run.gold -= price;
                    session.run.armor += 1;
                    session.message = format!("The trader reinforces your armor for {price} gold.");
                } else {
                    session.message =
                        format!("The trader asks for {price} gold for an armor upgrade.");
                }
            }
            UiAction::ClaimBounty => {
                if session.bounty_claimed {
                    session.message = "The trader has no more bounty contracts for you.".into();
                } else if session.run.kills >= 3 {
                    session.run.gold += 25;
                    session.bounty_claimed = true;
                    session.message = "Contract complete: 25 gold for three defeated foes.".into();
                } else {
                    session.message =
                        format!("Bounty contract: defeat 3 foes ({}/3).", session.run.kills);
                }
            }
            UiAction::LeaveMerchant => session.screen = Screen::Playing,
            UiAction::ToggleContrast => session.high_contrast = !session.high_contrast,
            UiAction::ToggleMotion => session.reduced_motion = !session.reduced_motion,
            UiAction::LargerText => session.font_size = (session.font_size + 1.0).min(24.0),
            UiAction::SmallerText => session.font_size = (session.font_size - 1.0).max(11.0),
        }
    }
}

fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    mut session: ResMut<GameSession>,
    mut hovered: ResMut<HoveredTile>,
) {
    let cursor_position = windows.single().ok().and_then(Window::cursor_position);
    let cursor =
        cursor_position.and_then(|position| cursor_to_tile(position, windows.single().ok()?));
    hovered.0 = cursor;

    if session.screen == Screen::Title {
        if keys.just_pressed(KeyCode::Enter) {
            start_new_run(&mut session);
        }
        if keys.just_pressed(KeyCode::KeyC) {
            session.chosen_class = match session.chosen_class {
                PlayerClass::Warden => PlayerClass::Arcanist,
                PlayerClass::Arcanist if session.ranger_unlocked => PlayerClass::Ranger,
                PlayerClass::Arcanist => PlayerClass::Warden,
                PlayerClass::Ranger => PlayerClass::Warden,
            };
        }
        if keys.just_pressed(KeyCode::KeyL) {
            load_game(&mut session);
        }
        if keys.just_pressed(KeyCode::KeyH) {
            session.screen = Screen::HallOfFame;
        }
        if keys.just_pressed(KeyCode::KeyS) {
            session.screen = Screen::Settings;
        }
        return;
    }

    match session.screen {
        Screen::Title => {}
        Screen::Settings => {
            if keys.just_pressed(KeyCode::Escape) {
                session.screen = Screen::Title;
            }
            if keys.just_pressed(KeyCode::KeyH) {
                session.high_contrast = !session.high_contrast;
            }
            if keys.just_pressed(KeyCode::KeyR) {
                session.reduced_motion = !session.reduced_motion;
            }
            if keys.just_pressed(KeyCode::Equal) {
                session.font_size = (session.font_size + 1.0).min(24.0);
            }
            if keys.just_pressed(KeyCode::Minus) {
                session.font_size = (session.font_size - 1.0).max(11.0);
            }
        }
        Screen::HallOfFame => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Enter) {
                session.screen = Screen::Title;
            }
        }
        Screen::Death | Screen::Victory => {
            if keys.just_pressed(KeyCode::KeyR) {
                start_new_run(&mut session);
            }
            if keys.just_pressed(KeyCode::KeyH) {
                session.screen = Screen::HallOfFame;
            }
            if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Escape) {
                session.screen = Screen::Title;
            }
            if keys.just_pressed(KeyCode::KeyS) {
                session.message = save_game(&session.run);
            }
        }
        Screen::Pause => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                session.screen = Screen::Playing;
            }
            if keys.just_pressed(KeyCode::KeyS) {
                session.message = save_game(&session.run);
            }
            if keys.just_pressed(KeyCode::KeyL) {
                load_game(&mut session);
            }
            if keys.just_pressed(KeyCode::KeyT) {
                session.screen = Screen::Settings;
            }
            if keys.just_pressed(KeyCode::Enter) {
                session.screen = Screen::Title;
            }
        }
        Screen::Inventory => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyI) {
                session.screen = Screen::Playing;
            }
        }
        Screen::Bestiary => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyB) {
                session.screen = Screen::Playing;
            }
        }
        Screen::Merchant => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyM) {
                session.screen = Screen::Playing;
            }
        }
        Screen::Playing => {
            if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
                session.screen = Screen::Pause;
                session.auto_explore = false;
                session.auto_rest = false;
                session.move_target = None;
                return;
            }
            if keys.just_pressed(KeyCode::KeyI) {
                session.screen = Screen::Inventory;
                return;
            }
            if keys.just_pressed(KeyCode::KeyB) {
                session.screen = Screen::Bestiary;
                return;
            }
            if keys.just_pressed(KeyCode::KeyM) {
                session.minimap = !session.minimap;
            }
            if keys.just_pressed(KeyCode::F5) {
                session.message = save_game(&session.run);
            }
            if keys.just_pressed(KeyCode::F9) {
                load_game(&mut session);
                return;
            }
            if keys.just_pressed(KeyCode::KeyX) {
                session.auto_explore = !session.auto_explore;
                session.move_target = None;
                session.auto_rest = false;
            }
            if keys.just_pressed(KeyCode::KeyZ) {
                session.auto_rest = !session.auto_rest;
                session.auto_explore = false;
                session.move_target = None;
            }
            if mouse.just_pressed(MouseButton::Left)
                && !cursor_position.is_some_and(|position| position.x > 890.0 && position.y > 640.0)
                && let Some(target) =
                    cursor.filter(|p| session.run.map.get(*p) == Some(&Cell::Floor))
            {
                if session.merchant_position == Some(target) && session.run.fov.is_visible(target) {
                    session.screen = Screen::Merchant;
                    session.message =
                        "A traveling trader offers healing draughts for 5 gold.".into();
                    session.auto_explore = false;
                    session.auto_rest = false;
                } else {
                    session.move_target = Some(target);
                    session.auto_explore = false;
                    session.auto_rest = false;
                }
            }
            let delta = movement_delta(&keys);
            let action = if let Some(delta) = delta {
                Some(Action::Move(delta))
            } else if keys.just_pressed(KeyCode::Space) {
                Some(Action::Wait)
            } else if keys.just_pressed(KeyCode::Digit1) {
                Some(Action::DrinkPotion)
            } else if keys.just_pressed(KeyCode::Digit2) {
                Some(Action::CastEmber)
            } else if keys.just_pressed(KeyCode::KeyF) {
                Some(Action::ClassSkill)
            } else if keys.just_pressed(KeyCode::KeyQ) {
                Some(Action::Search)
            } else if keys.just_pressed(KeyCode::KeyE) {
                Some(Action::Descend)
            } else {
                None
            };
            if let Some(action) = action {
                session.auto_explore = false;
                session.auto_rest = false;
                session.move_target = None;
                take_action(&mut session, action);
            }
        }
    }
}

fn movement_delta(keys: &ButtonInput<KeyCode>) -> Option<Point> {
    [
        (KeyCode::ArrowUp, Point::new(0, -1)),
        (KeyCode::KeyW, Point::new(0, -1)),
        (KeyCode::ArrowDown, Point::new(0, 1)),
        (KeyCode::KeyS, Point::new(0, 1)),
        (KeyCode::ArrowLeft, Point::new(-1, 0)),
        (KeyCode::KeyA, Point::new(-1, 0)),
        (KeyCode::ArrowRight, Point::new(1, 0)),
        (KeyCode::KeyD, Point::new(1, 0)),
    ]
    .into_iter()
    .find_map(|(key, delta)| keys.just_pressed(key).then_some(delta))
}

fn take_action(session: &mut GameSession, action: Action) {
    let old_floor = session.run.floor;
    session.run.act(action);
    if session.run.kills >= 8 && !session.ranger_unlocked {
        session.ranger_unlocked = true;
        session.message =
            "Ranger unlocked! Select CLASS from the title screen to play as the Ranger.".into();
    }
    if session.run.floor != old_floor {
        if let Err(error) = write_save(&session.run) {
            session.message = format!("Autosave failed: {error}");
        }
        session.move_target = None;
    }
    match session.run.status {
        RunStatus::Running => {}
        RunStatus::Dead => session.screen = Screen::Death,
        RunStatus::Victory => session.screen = Screen::Victory,
    }
}

fn start_new_run(session: &mut GameSession) {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos() as u64);
    session.run = GameRun::new(nanos, session.chosen_class);
    session.screen = Screen::Playing;
    session.recorded_result = false;
    session.auto_explore = false;
    session.auto_rest = false;
    session.move_target = None;
    session.message.clear();
    session.bounty_claimed = false;
}

fn start_daily_run(session: &mut GameSession) {
    let day = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs() / 86_400);
    start_seeded_run(session, day ^ 0xDA11_2026_10_30);
    session.message = format!(
        "Daily challenge / seed {} / same dungeon seed for every run today.",
        session.run.seed
    );
}

fn start_seeded_run(session: &mut GameSession, seed: u64) {
    session.run = GameRun::new(seed, session.chosen_class);
    session.screen = Screen::Playing;
    session.recorded_result = false;
    session.auto_explore = false;
    session.auto_rest = false;
    session.move_target = None;
    session.bounty_claimed = false;
}

fn next_class(class: PlayerClass, ranger_unlocked: bool) -> PlayerClass {
    match class {
        PlayerClass::Warden => PlayerClass::Arcanist,
        PlayerClass::Arcanist if ranger_unlocked => PlayerClass::Ranger,
        PlayerClass::Arcanist => PlayerClass::Warden,
        PlayerClass::Ranger => PlayerClass::Warden,
    }
}

fn advance_automation(time: Res<Time>, mut session: ResMut<GameSession>) {
    if session.screen != Screen::Playing {
        return;
    }
    let has_visible_enemy = session
        .run
        .monsters
        .iter()
        .any(|monster| session.run.fov.is_visible(monster.position));
    if has_visible_enemy {
        session.auto_explore = false;
        session.auto_rest = false;
        session.move_target = None;
    }
    if session.auto_rest
        && session.run.health >= session.run.max_health
        && session.run.mana >= session.run.max_mana
    {
        session.auto_rest = false;
    }
    if !session.auto_rest && !session.auto_explore && session.move_target.is_none() {
        return;
    }
    session.automation_clock += time.delta_secs();
    if session.automation_clock < 0.16 {
        return;
    }
    session.automation_clock = 0.0;
    if session.auto_rest {
        take_action(&mut session, Action::Wait);
        return;
    }
    if session.auto_explore && session.move_target.is_none() {
        session.move_target = nearest_frontier(&session.run);
    }
    let Some(goal) = session.move_target else {
        session.auto_explore = false;
        return;
    };
    if session.run.player == goal {
        session.move_target = None;
        return;
    }
    let Some(step) = session.run.path_step(session.run.player, goal) else {
        session.move_target = None;
        return;
    };
    let delta = Point::new(step.x - session.run.player.x, step.y - session.run.player.y);
    take_action(&mut session, Action::Move(delta));
    if session.run.player == goal {
        session.move_target = None;
    }
}

fn nearest_frontier(run: &GameRun) -> Option<Point> {
    let mut best: Option<(i32, Point)> = None;
    for y in 1..run.map.height().saturating_sub(1) {
        for x in 1..run.map.width().saturating_sub(1) {
            let point = Point::new(x as i32, y as i32);
            if !run.fov.is_explored(point) || run.map.get(point) != Some(&Cell::Floor) {
                continue;
            }
            let frontier = [
                Point::new(point.x + 1, point.y),
                Point::new(point.x - 1, point.y),
                Point::new(point.x, point.y + 1),
                Point::new(point.x, point.y - 1),
            ]
            .into_iter()
            .any(|neighbor| {
                run.map.get(neighbor) == Some(&Cell::Floor) && !run.fov.is_explored(neighbor)
            });
            if frontier {
                let distance = (point.x - run.player.x).abs() + (point.y - run.player.y).abs();
                if best.is_none_or(|(score, _)| distance < score) {
                    best = Some((distance, point));
                }
            }
        }
    }
    best.map(|(_, point)| point)
}

fn sync_floor(
    mut commands: Commands,
    mut session: ResMut<GameSession>,
    mut rendered: ResMut<RenderedFloor>,
    old: Query<Entity, With<FloorEntity>>,
) {
    if rendered.floor == session.run.floor && rendered.seed == session.run.seed {
        return;
    }
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let origin_x = map_origin_x();
    let origin_y = map_origin_y();
    for (point, cell) in session.run.map.iter() {
        commands.spawn((
            Sprite::from_color(
                tile_color(
                    *cell,
                    session.run.fov.is_visible(point),
                    session.run.fov.is_explored(point),
                    session.high_contrast,
                ),
                Vec2::splat(TILE_SIZE - 1.0),
            ),
            Transform::from_xyz(
                origin_x + point.x as f32 * TILE_SIZE,
                origin_y - point.y as f32 * TILE_SIZE,
                0.0,
            ),
            MapTile(point),
            FloorEntity,
        ));
    }
    spawn_actor(
        &mut commands,
        ActorType::Player,
        session.run.player,
        "@",
        player_color(session.run.class),
    );
    for monster in &session.run.monsters {
        spawn_monster(&mut commands, monster);
    }
    for (point, item) in &session.run.items {
        spawn_item(&mut commands, *point, *item);
    }
    session.merchant_position = choose_merchant_position(&session.run);
    if let Some(position) = session.merchant_position {
        spawn_actor(
            &mut commands,
            ActorType::Merchant,
            position,
            "M",
            Color::srgb(0.3, 0.8, 0.52),
        );
    }
    rendered.floor = session.run.floor;
    rendered.seed = session.run.seed;
}

fn choose_merchant_position(run: &GameRun) -> Option<Point> {
    run.map
        .iter()
        .filter(|(point, cell)| {
            **cell == Cell::Floor
                && *point != run.player
                && *point != run.exit
                && !run
                    .monsters
                    .iter()
                    .any(|monster| monster.position == *point)
                && !run
                    .items
                    .iter()
                    .any(|(item_point, _)| *item_point == *point)
        })
        .map(|(point, _)| point)
        .filter(|point| (point.x - run.player.x).abs() + (point.y - run.player.y).abs() >= 8)
        .max_by_key(|point| (point.x - run.player.x).abs() + (point.y - run.player.y).abs())
}

fn sync_map_colors(session: Res<GameSession>, mut tiles: Query<(&MapTile, &mut Sprite)>) {
    if !session.is_changed() {
        return;
    }
    for (tile, mut sprite) in &mut tiles {
        let cell = session.run.map.get(tile.0).copied().unwrap_or(Cell::Wall);
        sprite.color = tile_color(
            cell,
            session.run.fov.is_visible(tile.0),
            session.run.fov.is_explored(tile.0),
            session.high_contrast,
        );
    }
}

fn sync_actors(
    mut commands: Commands,
    session: Res<GameSession>,
    mut actors: Query<(
        Entity,
        &ActorGlyph,
        &mut Transform,
        &mut Text2d,
        &mut TextColor,
        &mut Visibility,
    )>,
) {
    if !session.is_changed() {
        return;
    }
    let mut found = HashSet::new();
    for (entity, marker, mut transform, mut glyph, mut color, mut visibility) in &mut actors {
        found.insert(marker.0);
        match marker.0 {
            ActorType::Player => {
                *visibility = Visibility::Visible;
                update_transform(&mut transform, session.run.player);
                glyph.0.clear();
                color.0 = player_color(session.run.class);
            }
            ActorType::Monster(id) => {
                if let Some(monster) = session.run.monsters.iter().find(|m| m.id == id) {
                    *visibility = if session.screen == Screen::Playing
                        && session.run.fov.is_visible(monster.position)
                    {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                    update_transform(&mut transform, monster.position);
                    glyph.0.clear();
                    color.0 = if monster.is_boss() {
                        Color::srgb(1.0, 0.2, 0.12)
                    } else {
                        Color::srgb(0.95, 0.52, 0.28)
                    };
                } else {
                    commands.entity(entity).despawn();
                }
            }
            ActorType::Merchant => {
                if let Some(position) = session.merchant_position {
                    *visibility = if matches!(session.screen, Screen::Playing | Screen::Merchant)
                        && session.run.fov.is_visible(position)
                    {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                    update_transform(&mut transform, position);
                    glyph.0.clear();
                    color.0 = Color::srgb(0.3, 0.8, 0.52);
                } else {
                    commands.entity(entity).despawn();
                }
            }
            ActorType::Item(position, item) => {
                if session.run.item_at(position) == Some(item) {
                    *visibility = if session.screen == Screen::Playing
                        && session.run.fov.is_visible(position)
                    {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                    glyph.0 = item.glyph().to_string();
                    color.0 = Color::srgb(0.5, 1.0, 0.55);
                } else {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
    if !found.contains(&ActorType::Player) {
        spawn_actor(
            &mut commands,
            ActorType::Player,
            session.run.player,
            "@",
            player_color(session.run.class),
        );
    }
    for monster in &session.run.monsters {
        if !found.contains(&ActorType::Monster(monster.id)) {
            spawn_monster(&mut commands, monster);
        }
    }
    if session.merchant_position.is_some() && !found.contains(&ActorType::Merchant) {
        spawn_actor(
            &mut commands,
            ActorType::Merchant,
            session.merchant_position.unwrap_or(session.run.player),
            "M",
            Color::srgb(0.3, 0.8, 0.52),
        );
    }
    for (point, item) in &session.run.items {
        if !found.contains(&ActorType::Item(*point, *item)) {
            spawn_item(&mut commands, *point, *item);
        }
    }
}

fn sync_visibility(
    session: Res<GameSession>,
    mut world: Query<&mut Visibility, (With<MapTile>, Without<HudPanel>)>,
    mut panels: Query<&mut Visibility, (With<HudPanel>, Without<MapTile>)>,
) {
    if !session.is_changed() {
        return;
    }
    let visibility = if matches!(session.screen, Screen::Playing | Screen::Merchant) {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut visible in &mut world {
        *visible = visibility;
    }
    for mut visible in &mut panels {
        *visible = visibility;
    }
}

fn player_color(class: PlayerClass) -> Color {
    match class {
        PlayerClass::Warden => Color::srgb(0.17, 0.38, 0.56),
        PlayerClass::Arcanist => Color::srgb(0.48, 0.27, 0.62),
        PlayerClass::Ranger => Color::srgb(0.24, 0.55, 0.38),
    }
}

fn spawn_monster(commands: &mut Commands, monster: &Monster) {
    let color = if monster.is_boss() {
        Color::srgb(1.0, 0.2, 0.12)
    } else {
        Color::srgb(0.95, 0.52, 0.28)
    };
    spawn_actor(
        commands,
        ActorType::Monster(monster.id),
        monster.position,
        &monster.glyph().to_string(),
        color,
    );
}

fn spawn_item(commands: &mut Commands, point: Point, item: Item) {
    spawn_actor(
        commands,
        ActorType::Item(point, item),
        point,
        &item.glyph().to_string(),
        Color::srgb(0.5, 1.0, 0.55),
    );
}

fn spawn_actor(commands: &mut Commands, kind: ActorType, point: Point, glyph: &str, color: Color) {
    let mut transform = Transform::from_xyz(0.0, 0.0, 2.0);
    update_transform(&mut transform, point);
    commands.spawn((
        Text2d::new(if matches!(kind, ActorType::Item(_, _)) {
            glyph
        } else {
            ""
        }),
        TextFont {
            font_size: FontSize::Px(17.0),
            ..default()
        },
        TextColor(color),
        Transform {
            scale: Vec3::splat(1.0),
            ..transform
        },
        ActorGlyph(kind),
        FloorEntity,
        Visibility::Hidden,
    ));
    spawn_actor_visuals(commands, kind, point, glyph, color);
}

fn spawn_actor_visuals(
    commands: &mut Commands,
    kind: ActorType,
    point: Point,
    glyph: &str,
    accent: Color,
) {
    if matches!(kind, ActorType::Item(_, _)) {
        return;
    }
    let dark = Color::srgb(0.06, 0.07, 0.09);
    let skin = Color::srgb(0.86, 0.66, 0.48);
    let parts: Vec<(Vec2, Vec2, Color)> = match kind {
        ActorType::Player => vec![
            (Vec2::new(10.0, 3.0), Vec2::new(0.0, -5.0), dark),
            (Vec2::new(9.0, 8.0), Vec2::new(0.0, -1.0), accent),
            (Vec2::new(7.0, 6.0), Vec2::new(0.0, 5.0), skin),
            (
                Vec2::new(9.0, 3.0),
                Vec2::new(0.0, 8.5),
                Color::srgb(0.68, 0.47, 0.23),
            ),
            (
                Vec2::new(3.0, 7.0),
                Vec2::new(-6.0, -2.0),
                Color::srgb(0.72, 0.73, 0.7),
            ),
            (
                Vec2::new(2.0, 9.0),
                Vec2::new(7.0, 0.0),
                Color::srgb(0.8, 0.84, 0.9),
            ),
        ],
        ActorType::Merchant => vec![
            (Vec2::new(11.0, 3.0), Vec2::new(0.0, -5.0), dark),
            (
                Vec2::new(9.0, 9.0),
                Vec2::new(0.0, -1.0),
                Color::srgb(0.25, 0.43, 0.3),
            ),
            (Vec2::new(7.0, 6.0), Vec2::new(0.0, 5.0), skin),
            (
                Vec2::new(9.0, 3.0),
                Vec2::new(0.0, 8.5),
                Color::srgb(0.52, 0.34, 0.19),
            ),
            (
                Vec2::new(4.0, 5.0),
                Vec2::new(6.0, -2.0),
                Color::srgb(0.57, 0.31, 0.19),
            ),
            (Vec2::new(3.0, 6.0), Vec2::new(-6.0, -2.0), accent),
        ],
        ActorType::Monster(_) if glyph == "r" => vec![
            (Vec2::new(11.0, 3.0), Vec2::new(0.0, -5.0), dark),
            (Vec2::new(9.0, 5.0), Vec2::new(-1.0, -1.0), accent),
            (
                Vec2::new(5.0, 4.0),
                Vec2::new(4.0, 2.0),
                Color::srgb(0.72, 0.47, 0.36),
            ),
            (
                Vec2::new(2.0, 7.0),
                Vec2::new(-7.0, 1.0),
                Color::srgb(0.62, 0.38, 0.31),
            ),
        ],
        ActorType::Monster(_) if glyph == "w" => vec![
            (Vec2::new(10.0, 3.0), Vec2::new(0.0, -5.0), dark),
            (Vec2::new(9.0, 8.0), Vec2::new(0.0, 0.0), accent),
            (
                Vec2::new(7.0, 7.0),
                Vec2::new(0.0, 5.0),
                Color::srgb(0.55, 0.94, 0.9),
            ),
            (
                Vec2::new(6.0, 3.0),
                Vec2::new(0.0, -5.0),
                Color::srgb(0.34, 0.72, 0.77),
            ),
        ],
        ActorType::Monster(_) if glyph == "B" => vec![
            (Vec2::new(13.0, 3.0), Vec2::new(0.0, -6.0), dark),
            (Vec2::new(12.0, 10.0), Vec2::new(0.0, -1.0), accent),
            (
                Vec2::new(9.0, 8.0),
                Vec2::new(0.0, 6.0),
                Color::srgb(0.48, 0.18, 0.16),
            ),
            (
                Vec2::new(3.0, 5.0),
                Vec2::new(-5.0, 11.0),
                Color::srgb(0.82, 0.62, 0.28),
            ),
            (
                Vec2::new(3.0, 5.0),
                Vec2::new(5.0, 11.0),
                Color::srgb(0.82, 0.62, 0.28),
            ),
        ],
        ActorType::Monster(_) => vec![
            (Vec2::new(11.0, 3.0), Vec2::new(0.0, -5.0), dark),
            (Vec2::new(8.0, 9.0), Vec2::new(0.0, -1.0), accent),
            (
                Vec2::new(8.0, 7.0),
                Vec2::new(0.0, 6.0),
                Color::srgb(0.72, 0.7, 0.59),
            ),
            (
                Vec2::new(2.0, 6.0),
                Vec2::new(-6.0, -1.0),
                Color::srgb(0.72, 0.7, 0.59),
            ),
            (
                Vec2::new(2.0, 6.0),
                Vec2::new(6.0, -1.0),
                Color::srgb(0.72, 0.7, 0.59),
            ),
        ],
        ActorType::Item(_, _) => Vec::new(),
    };
    for (index, (size, offset, color)) in parts.into_iter().enumerate() {
        let mut transform = Transform::from_xyz(0.0, 0.0, 2.5 + index as f32 * 0.01);
        update_transform(&mut transform, point);
        transform.translation.x += offset.x;
        transform.translation.y += offset.y;
        commands.spawn((
            Sprite::from_color(color, size),
            transform,
            ActorVisual(kind, offset),
            FloorEntity,
            Visibility::Hidden,
        ));
    }
}

fn sync_actor_visuals(
    session: Res<GameSession>,
    time: Res<Time>,
    mut visuals: Query<(&ActorVisual, &mut Transform, &mut Visibility)>,
) {
    for (visual, mut transform, mut visibility) in &mut visuals {
        let position = match visual.0 {
            ActorType::Player => Some(session.run.player),
            ActorType::Monster(id) => session
                .run
                .monsters
                .iter()
                .find(|monster| monster.id == id)
                .map(|monster| monster.position),
            ActorType::Merchant => session.merchant_position,
            ActorType::Item(_, _) => None,
        };
        if let Some(position) = position {
            update_transform(&mut transform, position);
            transform.translation.x += visual.1.x;
            let bob = if session.reduced_motion {
                0.0
            } else {
                (time.elapsed_secs() * 4.0 + visual.1.x).sin() * 0.7
            };
            transform.translation.y += visual.1.y + bob;
            let on_screen = match session.screen {
                Screen::Playing => true,
                Screen::Merchant => matches!(visual.0, ActorType::Player | ActorType::Merchant),
                _ => false,
            };
            *visibility = if on_screen
                && (visual.0 == ActorType::Player || session.run.fov.is_visible(position))
            {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

fn update_transform(transform: &mut Transform, point: Point) {
    transform.translation.x = map_origin_x() + point.x as f32 * TILE_SIZE;
    transform.translation.y = map_origin_y() - point.y as f32 * TILE_SIZE;
}

#[allow(clippy::too_many_arguments)]
fn update_hud(
    session: Res<GameSession>,
    hovered: Res<HoveredTile>,
    mut text: Query<&mut Text2d, (With<HudText>, Without<HudHeading>)>,
    mut font: Query<&mut TextFont, (With<HudText>, Without<HudHeading>)>,
    mut color: Query<&mut TextColor, (With<HudText>, Without<HudHeading>)>,
    mut layout: Query<&mut TextLayout, (With<HudText>, Without<HudHeading>)>,
    mut transform: Query<&mut Transform, (With<HudText>, Without<HudHeading>)>,
    mut heading_text: Query<&mut Text2d, With<HudHeading>>,
    mut heading_color: Query<&mut TextColor, With<HudHeading>>,
    mut heading_transform: Query<&mut Transform, With<HudHeading>>,
) {
    if !session.is_changed() && !hovered.is_changed() {
        return;
    }
    if let Ok(mut text) = text.single_mut() {
        *text = Text2d::new(screen_text(&session, hovered.0));
    }
    if let Ok(mut text) = heading_text.single_mut() {
        *text = Text2d::new(screen_heading(&session));
    }
    if let Ok(mut color) = heading_color.single_mut() {
        color.0 = Color::srgb(0.91, 0.69, 0.38);
    }
    if let Ok(mut font) = font.single_mut() {
        font.font_size = FontSize::Px(session.font_size);
    }
    if let Ok(mut color) = color.single_mut() {
        color.0 = if session.high_contrast {
            Color::WHITE
        } else {
            Color::srgb(0.88, 0.9, 0.94)
        };
    }
    let menu = matches!(
        session.screen,
        Screen::Title | Screen::Settings | Screen::HallOfFame | Screen::Death | Screen::Victory
    );
    if let Ok(mut layout) = layout.single_mut() {
        *layout = TextLayout::justify(if menu { Justify::Center } else { Justify::Left });
    }
    if let Ok(mut transform) = transform.single_mut() {
        transform.translation.x = if menu { 0.0 } else { 457.5 };
        transform.translation.y = if menu { -35.0 } else { 310.0 };
    }
    if let Ok(mut transform) = heading_transform.single_mut() {
        transform.translation.x = if menu { 0.0 } else { 457.5 };
        transform.translation.y = if menu { 220.0 } else { 355.0 };
    }
}

fn screen_heading(session: &GameSession) -> String {
    match session.screen {
        Screen::Title => "THE HOLLOW BELOW".into(),
        Screen::Playing => session.run.biome().name().into(),
        Screen::Merchant => "TRAVELING TRADER".into(),
        Screen::Inventory => "PACK & EQUIPMENT".into(),
        Screen::Bestiary => "FIELD GUIDE".into(),
        Screen::Pause => "PAUSED".into(),
        Screen::Settings => "SETTINGS".into(),
        Screen::HallOfFame => "HALL OF FAME".into(),
        Screen::Death => "YOU HAVE FALLEN".into(),
        Screen::Victory => "THE HOLLOW IS BROKEN".into(),
    }
}

fn screen_text(session: &GameSession, hovered: Option<Point>) -> String {
    match session.screen {
        Screen::Title => format!("A seed-driven dungeon run\nChoose your class: {}{}\n\nWASD / arrows move / 1 potion / 2 Ember / F class skill\nQ searches nearby stonework / E descends / X auto-explore\nZ safe rest / Esc pause\n\nDAILY starts a shared deterministic challenge seed.\nDefeat 8 foes to unlock the Ranger.\nFragile travelers survive by reading the dark.\n{}", session.chosen_class.name(), if session.chosen_class == PlayerClass::Ranger { " / UNLOCKED" } else if session.ranger_unlocked { " / Ranger unlocked" } else { " / Ranger locked" }, session.message),
        Screen::Settings => format!("[H] High contrast: {}\n[R] Reduced motion: {}\n[+] Larger text: {:.0}px\n[-] Smaller text: {:.0}px\n\nEsc returns to the title.", on_off(session.high_contrast), on_off(session.reduced_motion), session.font_size, session.font_size),
        Screen::HallOfFame => hall_text(),
        Screen::Pause => format!("PAUSED\n\n[Esc/P] Resume\n[S] Save run\n[L] Load saved run\n[T] Settings\n[Enter] Return to title\n\n{}", session.message),
        Screen::Inventory => format!("PACK & EQUIPMENT\n\nHealing draughts: {}  [1] drink\nEmber mana: {}/{}  [2] cast at nearest visible foe\nWeapon bonus: +{} damage\nIron charm: {} armor\nGold: {}\n\nItems are collected by walking over them.\nGreen `!` healing / `*` weapon / `]` armor\n\nEsc / I closes this panel.", session.run.potions, session.run.mana, session.run.max_mana, session.run.weapon_bonus, session.run.armor, session.run.gold),
        Screen::Bestiary => "BESTIARY\n\n[r] Cave Rat\nQuick and fragile. Moves rapidly.\n\n[s] Skeleton\nSlow, armored bones.\n\n[w] Ash Wisp\nA fast spirit of the lower mire.\n\n[B] Crypt Tyrant\nFloor boss. Defeat it to open the way.\n\nEsc / B closes this panel.".into(),
        Screen::Merchant => format!("A road-worn trader waits beside a pack of supplies.\n\nPrices rise deeper in the Hollow. Trade for healing, a weapon upgrade, or armor.\nBounty: defeat three foes for 25 gold. Progress: {}/3.\nYou carry {} gold and {} draughts.\n\n{}\n\nChoose an offer or LEAVE to return to the dungeon.", session.run.kills.min(3), session.run.gold, session.run.potions, session.message),
        Screen::Death => format!("YOU HAVE FALLEN\n\nCause: {}\nFloor: {}/10 / {}\nLevel: {} / Foes defeated: {}\nTurns: {} / Gold: {}\nSeed: {}\n\n[R] Start another run\n[H] Hall of fame\n[Enter] Title", if session.run.cause_of_death.is_empty() { "the dark" } else { &session.run.cause_of_death }, session.run.floor, session.run.biome().name(), session.run.level, session.run.kills, session.run.turns, session.run.gold, session.run.seed),
        Screen::Victory => format!("THE HOLLOW IS BROKEN\n\nYou defeat the Ashen Tyrant and escape.\nClass: {} / Level: {}\nFoes defeated: {} / Gold: {}\nTurns: {} / Seed: {}\n\n[R] Another run\n[H] Hall of fame\n[Enter] Title", session.run.class.name(), session.run.level, session.run.kills, session.run.gold, session.run.turns, session.run.seed),
        Screen::Playing => gameplay_text(session, hovered),
    }
}

fn gameplay_text(session: &GameSession, hovered: Option<Point>) -> String {
    let run = &session.run;
    let mut output = format!(
        "{}\nFloor {}/10   {}{}\n\nHP  {} {}/{}\nMP  {} {}/{}\nLevel {}   XP {}/{}\nPack: {} potions   Gold: {}\nWeapon +{}   Armor {}\n",
        run.biome().name(),
        run.floor,
        if run.is_boss_floor() {
            "BOSS FLOOR"
        } else {
            ""
        },
        if session.auto_explore {
            "  AUTO-EXPLORE"
        } else if session.auto_rest {
            "  RESTING"
        } else {
            ""
        },
        bar(run.health, run.max_health, 14),
        run.health,
        run.max_health,
        bar(run.mana, run.max_mana, 14),
        run.mana,
        run.max_mana,
        run.level,
        run.experience,
        run.level * 8,
        run.potions,
        run.gold,
        run.weapon_bonus,
        run.armor
    );
    output.push_str(&format!(
        "\n[F] {}",
        match run.class {
            PlayerClass::Warden => "Brace / soften your next two hits (2 MP)",
            PlayerClass::Arcanist => "Arc Pulse / damage a nearby foe (3 MP)",
            PlayerClass::Ranger => "Pinning Shot / interrupt a nearby foe",
        }
    ));
    if session.minimap {
        output.push_str("\nMAP\n");
        for my in 0..10 {
            for mx in 0..16 {
                let mut visible_glyph = ' ';
                for dy in 0..4 {
                    for dx in 0..4 {
                        let point = Point::new(mx * 4 + dx, my * 4 + dy);
                        if point == run.player {
                            visible_glyph = '@';
                        } else if run.fov.is_visible(point) {
                            visible_glyph = if point == run.exit {
                                '>'
                            } else if run.map.get(point) == Some(&Cell::Wall) {
                                '#'
                            } else {
                                '.'
                            };
                        } else if run.fov.is_explored(point) && visible_glyph == ' ' {
                            visible_glyph = if run.map.get(point) == Some(&Cell::Wall) {
                                '#'
                            } else {
                                '/'
                            };
                        }
                    }
                }
                output.push(visible_glyph);
            }
            output.push('\n');
        }
    }
    let visible: Vec<&Monster> = run
        .monsters
        .iter()
        .filter(|monster| run.fov.is_visible(monster.position))
        .collect();
    output.push_str("\nVISIBLE FOES\n");
    if visible.is_empty() {
        output.push_str("None in sight\n");
    }
    for monster in visible.iter().take(4) {
        output.push_str(&format!(
            "{} {} {} {}/{}{}\n",
            monster.glyph(),
            monster.name(),
            bar(monster.health, monster.max_health, 7),
            monster.health,
            monster.max_health,
            if monster.windup {
                "  !! STRIKE NEXT TURN"
            } else {
                ""
            }
        ));
    }
    output.push_str("\nRECENT\n");
    for entry in run.log.iter().rev().take(4).rev() {
        output.push_str(&format!("{}\n", entry.text));
    }
    if let Some(point) = hovered
        && run.map.in_bounds(point)
    {
        output.push_str(&format!(
            "\nEXAMINE ({}, {}): {}",
            point.x,
            point.y,
            if session.merchant_position == Some(point) {
                "traveling trader / click to trade".into()
            } else {
                describe_tile(run, point)
            }
        ));
    }
    output.push_str("\n\nMove: WASD/arrows  Wait: Space\n1 Potion  2 Ember  E stairs\nI pack  B bestiary  M map\nX auto-explore  Z safe rest\nF5 save  Esc pause");
    output
}

fn describe_tile(run: &GameRun, point: Point) -> String {
    if let Some(monster) = run.monster_at(point) {
        format!("{} / {} HP", monster.name(), monster.health)
    } else if point == run.exit {
        "stairs descend deeper".into()
    } else if let Some(item) = run.item_at(point) {
        item.name().into()
    } else if run.map.get(point) == Some(&Cell::Wall) {
        "stone wall".into()
    } else if run.fov.is_visible(point) {
        "dungeon floor".into()
    } else if run.fov.is_explored(point) {
        "remembered floor".into()
    } else {
        "unseen".into()
    }
}

fn bar(current: i32, maximum: i32, width: usize) -> String {
    let max = maximum.max(1) as usize;
    let filled = (current.max(0) as usize * width / max).min(width);
    format!("[{}{}]", "#".repeat(filled), ".".repeat(width - filled))
}

fn hall_text() -> String {
    let records = read_hall();
    let mut text = String::from("HALL OF FAME\n\n");
    if records.is_empty() {
        text.push_str("No completed runs yet.\n");
    }
    for (index, record) in records.iter().take(10).enumerate() {
        text.push_str(&format!(
            "{}. {} / {} / Floor {} / Lv {} / {} kills\n   {} turns / {} gold / seed {}\n",
            index + 1,
            record.outcome,
            record.class,
            record.floor,
            record.level,
            record.kills,
            record.turns,
            record.gold,
            record.seed
        ));
    }
    text.push_str("\nEsc / Enter returns.");
    text
}

fn record_finished_run(mut session: ResMut<GameSession>) {
    if session.recorded_result || session.run.status == RunStatus::Running {
        return;
    }
    let run = &session.run;
    let record = HallRecord {
        seed: run.seed,
        class: run.class.name().into(),
        floor: run.floor,
        level: run.level,
        kills: run.kills,
        gold: run.gold,
        turns: run.turns,
        outcome: if run.status == RunStatus::Victory {
            "Victory"
        } else {
            "Fallen"
        }
        .into(),
    };
    let mut records = read_hall();
    records.push(record);
    records.sort_by_key(|entry| {
        (
            entry.outcome != "Victory",
            std::cmp::Reverse(entry.floor),
            std::cmp::Reverse(entry.level),
            entry.turns,
        )
    });
    records.truncate(50);
    session.message = match write_hall(&records) {
        Ok(()) => "Run recorded in the hall of fame.".into(),
        Err(error) => format!("Could not save hall of fame: {error}"),
    };
    session.recorded_result = true;
}

fn save_game(run: &GameRun) -> String {
    match write_save(run) {
        Ok(()) => "Run saved.".into(),
        Err(error) => format!("Save failed: {error}"),
    }
}

fn write_save(run: &GameRun) -> Result<(), String> {
    let compressed = encode_save(run)?;
    let path = save_directory().join("current.run");
    fs::create_dir_all(save_directory()).map_err(|error| error.to_string())?;
    fs::write(path, compressed).map_err(|error| error.to_string())
}

fn encode_save(run: &GameRun) -> Result<Vec<u8>, String> {
    let save = SaveFile {
        version: FLOOR_SAVE_VERSION,
        run: run.clone(),
    };
    let bytes = bincode::serialize(&save).map_err(|error| error.to_string())?;
    let compressed =
        zstd::stream::encode_all(Cursor::new(bytes), 3).map_err(|error| error.to_string())?;
    Ok(compressed)
}

fn decode_save(compressed: &[u8]) -> Result<GameRun, String> {
    let decoded =
        zstd::stream::decode_all(Cursor::new(compressed)).map_err(|error| error.to_string())?;
    let save: SaveFile = bincode::deserialize(&decoded).map_err(|error| error.to_string())?;
    if save.version != FLOOR_SAVE_VERSION {
        return Err(format!("unsupported save version {}", save.version));
    }
    Ok(save.run)
}

fn load_game(session: &mut GameSession) {
    let result = (|| {
        let bytes =
            fs::read(save_directory().join("current.run")).map_err(|error| error.to_string())?;
        decode_save(&bytes)
    })();
    match result {
        Ok(run) => {
            session.chosen_class = run.class;
            session.run = run;
            session.screen = if session.run.status == RunStatus::Running {
                Screen::Playing
            } else if session.run.status == RunStatus::Victory {
                Screen::Victory
            } else {
                Screen::Death
            };
            session.recorded_result = session.run.status != RunStatus::Running;
            session.message = "Run loaded.".into();
        }
        Err(error) => session.message = format!("Could not load run: {error}"),
    }
}

fn write_hall(records: &[HallRecord]) -> Result<(), String> {
    fs::create_dir_all(save_directory()).map_err(|error| error.to_string())?;
    let content = ron::ser::to_string_pretty(records, ron::ser::PrettyConfig::default())
        .map_err(|error| error.to_string())?;
    fs::write(save_directory().join("hall_of_fame.ron"), content).map_err(|error| error.to_string())
}

fn read_hall() -> Vec<HallRecord> {
    fs::read_to_string(save_directory().join("hall_of_fame.ron"))
        .ok()
        .and_then(|source| ron::from_str(&source).ok())
        .unwrap_or_default()
}

fn save_directory() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("saves")
}

fn cursor_to_tile(cursor: Vec2, window: &Window) -> Option<Point> {
    let world_x = cursor.x - window.width() / 2.0;
    let world_y = window.height() / 2.0 - cursor.y;
    let x = ((world_x - map_origin_x()) / TILE_SIZE).floor() as i32;
    let y = ((map_origin_y() - world_y) / TILE_SIZE).floor() as i32;
    (x >= 0 && y >= 0 && x < MAP_WIDTH as i32 && y < MAP_HEIGHT as i32).then_some(Point::new(x, y))
}

fn map_origin_x() -> f32 {
    -(MAP_WIDTH as f32 * TILE_SIZE) / 2.0 + TILE_SIZE / 2.0 - MAP_SHIFT_X
}
fn map_origin_y() -> f32 {
    MAP_HEIGHT as f32 * TILE_SIZE / 2.0 - TILE_SIZE / 2.0
}

fn tile_color(cell: Cell, visible: bool, explored: bool, high_contrast: bool) -> Color {
    if !explored {
        return Color::srgb(0.012, 0.018, 0.028);
    }
    if visible {
        match (cell, high_contrast) {
            (Cell::Wall, true) => Color::srgb(0.58, 0.62, 0.68),
            (Cell::Floor, true) => Color::srgb(0.72, 0.62, 0.42),
            (Cell::Wall, false) => Color::srgb(0.24, 0.28, 0.34),
            (Cell::Floor, false) => Color::srgb(0.48, 0.38, 0.28),
        }
    } else {
        match cell {
            Cell::Wall => Color::srgb(0.08, 0.10, 0.14),
            Cell::Floor => Color::srgb(0.14, 0.12, 0.11),
        }
    }
}

fn on_off(value: bool) -> &'static str {
    if value { "On" } else { "Off" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_save_round_trips_full_run_state() {
        let mut run = GameRun::new(5150, PlayerClass::Arcanist);
        run.act(Action::Wait);
        let encoded = encode_save(&run).expect("run should serialize");
        let decoded = decode_save(&encoded).expect("run should deserialize");
        assert_eq!(decoded.seed, run.seed);
        assert_eq!(decoded.class, run.class);
        assert_eq!(decoded.health, run.health);
        assert_eq!(decoded.player, run.player);
        assert_eq!(decoded.floor, run.floor);
        assert_eq!(decoded.replay, run.replay);
        assert_eq!(decoded.monsters.len(), run.monsters.len());
    }
}
