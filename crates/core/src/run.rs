use rand::{Rng, SeedableRng};
use rand_pcg::Pcg32;
use serde::{Deserialize, Serialize};

use crate::{Cell, FieldOfView, GenerationAlgorithm, Grid, Point, compute_fov, generate_map};

const MAP_WIDTH: usize = 64;
const MAP_HEIGHT: usize = 40;
const FOV_RADIUS: i32 = 10;

/// Selectable adventurer archetype.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum PlayerClass {
    Warden,
    Arcanist,
    Ranger,
}

impl PlayerClass {
    /// Short player-facing class name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Warden => "Warden",
            Self::Arcanist => "Arcanist",
            Self::Ranger => "Ranger",
        }
    }
}

/// Biome currently being explored.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Biome {
    Crypt,
    DrownedMire,
    AshenDepths,
}

impl Biome {
    /// Display label for the current region.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Crypt => "The Sunken Crypt",
            Self::DrownedMire => "The Drowned Mire",
            Self::AshenDepths => "The Ashen Depths",
        }
    }
}

/// An enemy archetype used by the simulation and renderer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MonsterKind {
    Rat,
    Skeleton,
    Wisp,
    Brute,
}

impl MonsterKind {
    fn stats(self) -> (i32, u32, i32, u32, char, &'static str) {
        match self {
            Self::Rat => (5, 135, 1, 2, 'r', "Cave rat"),
            Self::Skeleton => (9, 90, 2, 4, 's', "Skeleton"),
            Self::Wisp => (7, 110, 2, 4, 'w', "Ash wisp"),
            Self::Brute => (30, 75, 4, 25, 'B', "Crypt tyrant"),
        }
    }
}

/// A living hostile actor.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Monster {
    /// Stable per-floor actor identifier.
    pub id: u32,
    /// Enemy archetype.
    pub kind: MonsterKind,
    /// Current map position.
    pub position: Point,
    /// Current hit points.
    pub health: i32,
    /// Maximum hit points.
    pub max_health: i32,
    /// Speed for the energy scheduler (100 is baseline).
    pub speed: u32,
    /// Base melee damage.
    pub damage: i32,
    /// Experience awarded on death.
    pub experience: u32,
    /// Accumulated action energy.
    pub energy: u32,
    /// Remaining burning turns.
    pub burning: u8,
    /// True when the monster has telegraphed its next adjacent attack.
    pub windup: bool,
}

impl Monster {
    /// Display glyph for this enemy.
    pub fn glyph(&self) -> char {
        self.kind.stats().4
    }
    /// Human-readable enemy name.
    pub fn name(&self) -> &'static str {
        self.kind.stats().5
    }
    /// Whether this enemy is a floor boss.
    pub fn is_boss(&self) -> bool {
        self.kind == MonsterKind::Brute
    }
}

/// Items found on the floor or in the player's inventory.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub enum Item {
    HealingPotion,
    EmberRune,
    IronCharm,
    Gold,
}

impl Item {
    /// Display label.
    pub const fn name(self) -> &'static str {
        match self {
            Self::HealingPotion => "Healing draught",
            Self::EmberRune => "Ember rune",
            Self::IronCharm => "Iron charm",
            Self::Gold => "Gold",
        }
    }
    /// Map glyph.
    pub const fn glyph(self) -> char {
        match self {
            Self::HealingPotion => '!',
            Self::EmberRune => '*',
            Self::IronCharm => ']',
            Self::Gold => '$',
        }
    }
}

/// Category for one visible message.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum LogCategory {
    Combat,
    Loot,
    System,
}

/// One line in the run message log.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogEntry {
    /// Message category.
    pub category: LogCategory,
    /// Renderable text.
    pub text: String,
}

/// Result of the current run.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum RunStatus {
    Running,
    Dead,
    Victory,
}

/// A deterministic player command, also used as the replay input format.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Move(Point),
    Wait,
    DrinkPotion,
    CastEmber,
    ClassSkill,
    Descend,
    Search,
}

/// Complete serializable state for one roguelike run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameRun {
    /// Original seed for this replayable run.
    pub seed: u64,
    /// Selected class.
    pub class: PlayerClass,
    /// Current floor, starting at one.
    pub floor: u8,
    /// Total accepted player actions across this run.
    pub turns: u64,
    /// Player location.
    pub player: Point,
    /// Current/max health.
    pub health: i32,
    /// Maximum health.
    pub max_health: i32,
    /// Mana for Ember casts.
    pub mana: i32,
    /// Maximum mana.
    pub max_mana: i32,
    /// Healing draught count.
    pub potions: u32,
    /// Permanent weapon damage bonus.
    pub weapon_bonus: i32,
    /// Permanent armor reduction.
    pub armor: i32,
    /// Number of incoming hits still softened by Brace.
    pub brace_turns: u8,
    /// Current level.
    pub level: u32,
    /// Current experience toward the next level.
    pub experience: u32,
    /// Run score.
    pub gold: u32,
    /// Enemies defeated during the run.
    pub kills: u32,
    /// Most recent source of damage to the player.
    pub cause_of_death: String,
    /// Whether the player's map view has ever seen each tile.
    pub fov: FieldOfView,
    /// Current dungeon terrain.
    pub map: Grid<Cell>,
    /// Stair position for the next floor.
    pub exit: Point,
    /// Living enemies on this floor.
    pub monsters: Vec<Monster>,
    /// Items remaining on this floor.
    pub items: Vec<(Point, Item)>,
    /// Concealed floor cache until discovered by a nearby search.
    pub hidden_cache: Option<(Point, Item)>,
    /// Simulation-visible messages.
    pub log: Vec<LogEntry>,
    /// Recorded commands for deterministic replay.
    pub replay: Vec<Action>,
    /// Run outcome.
    pub status: RunStatus,
}

impl GameRun {
    /// Starts a fresh ten-floor run from a reproducible seed.
    pub fn new(seed: u64, class: PlayerClass) -> Self {
        let (health, mana, armor) = match class {
            PlayerClass::Warden => (34, 5, 1),
            PlayerClass::Arcanist => (25, 12, 0),
            PlayerClass::Ranger => (29, 7, 0),
        };
        let mut run = Self {
            seed,
            class,
            floor: 1,
            turns: 0,
            player: Point::new(1, 1),
            health,
            max_health: health,
            mana,
            max_mana: mana,
            potions: 2,
            weapon_bonus: 0,
            armor,
            brace_turns: 0,
            level: 1,
            experience: 0,
            gold: 0,
            kills: 0,
            cause_of_death: String::new(),
            fov: compute_fov(&Grid::new(0, 0, Cell::Wall), Point::new(0, 0), 0, None),
            map: Grid::new(0, 0, Cell::Wall),
            exit: Point::new(0, 0),
            monsters: Vec::new(),
            items: Vec::new(),
            hidden_cache: None,
            log: Vec::new(),
            replay: Vec::new(),
            status: RunStatus::Running,
        };
        run.generate_floor();
        run.push_log(
            LogCategory::System,
            format!("You enter {}.", run.biome().name()),
        );
        run
    }

    /// Re-simulates a recorded input stream from its seed and starting class.
    pub fn replay(seed: u64, class: PlayerClass, actions: &[Action]) -> Self {
        let mut run = Self::new(seed, class);
        for action in actions {
            run.act(*action);
        }
        run
    }

    /// Current region name and its three-floor grouping.
    pub fn biome(&self) -> Biome {
        match self.floor {
            1..=3 => Biome::Crypt,
            4..=6 => Biome::DrownedMire,
            _ => Biome::AshenDepths,
        }
    }
    /// Whether the current floor has a boss.
    pub fn is_boss_floor(&self) -> bool {
        self.floor == 3 || self.floor == 6 || self.floor == 10
    }
    /// Health points restored by one potion.
    pub fn potion_heal(&self) -> i32 {
        12 + self.level as i32 * 2
    }
    /// Runs one player command and the scheduled monster turns.
    pub fn act(&mut self, action: Action) {
        if self.status != RunStatus::Running {
            return;
        }
        if matches!(action, Action::Descend) {
            if self.player != self.exit {
                self.push_log(
                    LogCategory::System,
                    "There are no stairs beneath you.".into(),
                );
                return;
            }
            if self.is_boss_floor() && self.monsters.iter().any(Monster::is_boss) {
                self.push_log(
                    LogCategory::System,
                    "The descent is sealed while the floor guardian lives.".into(),
                );
                return;
            }
            self.descend();
            self.replay.push(action);
            self.turns += 1;
            return;
        }
        let changed = match action {
            Action::Move(delta) => self.move_player(delta),
            Action::Wait => {
                self.push_log(LogCategory::System, "You wait and listen.".into());
                self.health = (self.health + 1).min(self.max_health);
                self.mana = (self.mana + 1).min(self.max_mana);
                true
            }
            Action::DrinkPotion => self.drink_potion(),
            Action::CastEmber => self.cast_ember(),
            Action::ClassSkill => self.class_skill(),
            Action::Descend => false,
            Action::Search => self.search_cache(),
        };
        if !changed || self.status != RunStatus::Running {
            return;
        }
        self.replay.push(action);
        self.turns = self.turns.saturating_add(1);
        self.tick_burning();
        self.monster_turns();
        self.fov = compute_fov(&self.map, self.player, FOV_RADIUS, Some(&self.fov));
        if self.health <= 0 {
            self.health = 0;
            self.status = RunStatus::Dead;
            self.push_log(LogCategory::Combat, "You have fallen in the dark.".into());
        }
    }

    /// Returns a monster occupying a tile, if any.
    pub fn monster_at(&self, position: Point) -> Option<&Monster> {
        self.monsters.iter().find(|m| m.position == position)
    }
    /// Finds the item on a tile, if any.
    pub fn item_at(&self, position: Point) -> Option<Item> {
        self.items
            .iter()
            .find(|(p, _)| *p == position)
            .map(|(_, item)| *item)
    }

    /// Returns the first walkable step from `start` toward `goal` using four-way pathfinding.
    pub fn path_step(&self, start: Point, goal: Point) -> Option<Point> {
        if !self.map.in_bounds(start)
            || !self.map.in_bounds(goal)
            || self.map.get(goal) != Some(&Cell::Floor)
        {
            return None;
        }
        let mut visited = Grid::new(self.map.width(), self.map.height(), false);
        let mut parent: Grid<Option<Point>> = Grid::new(self.map.width(), self.map.height(), None);
        let mut queue = std::collections::VecDeque::from([goal]);
        if let Some(v) = visited.get_mut(goal) {
            *v = true;
        }
        while let Some(at) = queue.pop_front() {
            if at == start {
                break;
            }
            for next in [
                Point::new(at.x + 1, at.y),
                Point::new(at.x - 1, at.y),
                Point::new(at.x, at.y + 1),
                Point::new(at.x, at.y - 1),
            ] {
                if !self.map.in_bounds(next)
                    || self.map.get(next) != Some(&Cell::Floor)
                    || (next != start && next != goal && self.monster_at(next).is_some())
                    || visited.get(next).copied().unwrap_or(true)
                {
                    continue;
                }
                if let Some(v) = visited.get_mut(next) {
                    *v = true;
                }
                if let Some(p) = parent.get_mut(next) {
                    *p = Some(at);
                }
                queue.push_back(next);
            }
        }
        if !visited.get(start).copied().unwrap_or(false) || start == goal {
            return None;
        }
        let mut cursor = start;
        while parent
            .get(cursor)
            .copied()
            .flatten()
            .is_some_and(|p| p != goal)
        {
            cursor = parent.get(cursor).copied().flatten()?;
        }
        (cursor != start).then_some(cursor)
    }

    fn move_player(&mut self, delta: Point) -> bool {
        if delta.x.abs() + delta.y.abs() != 1 {
            return false;
        }
        let destination = Point::new(self.player.x + delta.x, self.player.y + delta.y);
        if self.monster_at(destination).is_some() {
            self.player_attack(destination);
            return true;
        }
        if self.map.get(destination) != Some(&Cell::Floor) {
            return false;
        }
        self.player = destination;
        self.pick_up_item();
        true
    }

    fn player_attack(&mut self, position: Point) {
        let index = self.monsters.iter().position(|m| m.position == position);
        let Some(index) = index else {
            return;
        };
        let mut rng = Pcg32::seed_from_u64(
            self.seed ^ self.turns.rotate_left(17) ^ u64::from(self.monsters[index].id),
        );
        if rng.gen_range(0..100) >= 88 {
            self.push_log(
                LogCategory::Combat,
                format!("You miss the {}.", self.monsters[index].name()),
            );
            return;
        }
        let critical = rng.gen_range(0..100) < 12;
        let damage = 3 + self.weapon_bonus + self.level as i32 / 2 + i32::from(critical);
        self.monsters[index].health -= damage;
        self.push_log(
            LogCategory::Combat,
            format!(
                "{} hit {} for {damage} damage.",
                if critical { "Critical" } else { "You" },
                self.monsters[index].name()
            ),
        );
        if self.monsters[index].health <= 0 {
            self.kill_monster(index);
        }
    }

    fn drink_potion(&mut self) -> bool {
        if self.potions == 0 || self.health == self.max_health {
            self.push_log(
                LogCategory::System,
                "You have no need for a draught.".into(),
            );
            return false;
        }
        self.potions -= 1;
        let restored = self.potion_heal().min(self.max_health - self.health);
        self.health += restored;
        self.push_log(LogCategory::Loot, format!("You recover {restored} health."));
        true
    }

    fn search_cache(&mut self) -> bool {
        if let Some((position, item)) = self.hidden_cache
            && (position.x - self.player.x).abs() + (position.y - self.player.y).abs() <= 1
        {
            self.hidden_cache = None;
            self.items.push((position, item));
            self.push_log(LogCategory::Loot, "You uncover a concealed cache.".into());
            return true;
        }
        self.push_log(
            LogCategory::System,
            "You search the nearby stonework but find nothing.".into(),
        );
        false
    }

    fn cast_ember(&mut self) -> bool {
        if self.mana < 3 {
            self.push_log(LogCategory::System, "You need 3 mana to cast Ember.".into());
            return false;
        }
        let target = self
            .monsters
            .iter()
            .enumerate()
            .filter(|(_, m)| self.fov.is_visible(m.position))
            .filter(|(_, m)| {
                (m.position.x - self.player.x).abs() + (m.position.y - self.player.y).abs() <= 6
            })
            .min_by_key(|(_, m)| {
                (m.position.x - self.player.x).abs() + (m.position.y - self.player.y).abs()
            })
            .map(|(i, _)| i);
        let Some(index) = target else {
            self.push_log(
                LogCategory::System,
                "No visible target is close enough.".into(),
            );
            return false;
        };
        self.mana -= 3;
        self.monsters[index].health -= 5 + self.level as i32;
        self.monsters[index].burning = 2;
        self.push_log(
            LogCategory::Combat,
            format!("Ember scorches the {}.", self.monsters[index].name()),
        );
        if self.monsters[index].health <= 0 {
            self.kill_monster(index);
        }
        true
    }

    fn class_skill(&mut self) -> bool {
        match self.class {
            PlayerClass::Warden => {
                if self.mana < 2 {
                    self.push_log(LogCategory::System, "You need 2 mana to Brace.".into());
                    return false;
                }
                self.mana -= 2;
                self.brace_turns = 2;
                self.push_log(
                    LogCategory::System,
                    "You brace behind your shield; your next two hits are softened.".into(),
                );
                true
            }
            PlayerClass::Arcanist => {
                if self.mana < 3 {
                    self.push_log(
                        LogCategory::System,
                        "You need 3 mana to unleash Arc Pulse.".into(),
                    );
                    return false;
                }
                let Some(index) = self.monsters.iter().position(|m| {
                    (m.position.x - self.player.x).abs() + (m.position.y - self.player.y).abs() <= 5
                        && self.fov.is_visible(m.position)
                }) else {
                    self.push_log(
                        LogCategory::System,
                        "No foe is close enough for Arc Pulse.".into(),
                    );
                    return false;
                };
                self.mana -= 3;
                self.monsters[index].health -= 8 + self.level as i32;
                self.push_log(
                    LogCategory::Combat,
                    format!("Arc Pulse strikes the {}.", self.monsters[index].name()),
                );
                if self.monsters[index].health <= 0 {
                    self.kill_monster(index);
                }
                true
            }
            PlayerClass::Ranger => {
                let Some(index) = self.monsters.iter().position(|m| {
                    (m.position.x - self.player.x).abs() + (m.position.y - self.player.y).abs() <= 5
                        && self.fov.is_visible(m.position)
                }) else {
                    self.push_log(
                        LogCategory::System,
                        "No foe is in range for Pinning Shot.".into(),
                    );
                    return false;
                };
                self.monsters[index].health -= 6 + self.level as i32;
                self.monsters[index].windup = false;
                self.push_log(
                    LogCategory::Combat,
                    format!(
                        "Pinning Shot hits the {} and breaks its wind-up.",
                        self.monsters[index].name()
                    ),
                );
                if self.monsters[index].health <= 0 {
                    self.kill_monster(index);
                }
                true
            }
        }
    }

    fn pick_up_item(&mut self) {
        let Some(index) = self.items.iter().position(|(p, _)| *p == self.player) else {
            return;
        };
        let (_, item) = self.items.remove(index);
        match item {
            Item::HealingPotion => {
                self.potions += 1;
                self.push_log(LogCategory::Loot, "You collect a healing draught.".into());
            }
            Item::EmberRune => {
                self.weapon_bonus += 1;
                self.push_log(
                    LogCategory::Loot,
                    "The Ember rune sharpens your attacks.".into(),
                );
            }
            Item::IronCharm => {
                self.armor += 1;
                self.push_log(
                    LogCategory::Loot,
                    "The Iron charm hardens your guard.".into(),
                );
            }
            Item::Gold => {
                self.gold += 10;
                self.push_log(LogCategory::Loot, "You collect 10 gold.".into());
            }
        }
    }

    fn tick_burning(&mut self) {
        for index in (0..self.monsters.len()).rev() {
            if self.monsters[index].burning > 0 {
                self.monsters[index].burning -= 1;
                self.monsters[index].health -= 2;
                self.push_log(
                    LogCategory::Combat,
                    format!("Burning hurts the {}.", self.monsters[index].name()),
                );
                if self.monsters[index].health <= 0 {
                    self.kill_monster(index);
                }
            }
        }
    }

    fn monster_turns(&mut self) {
        let ids: Vec<u32> = self.monsters.iter().map(|m| m.id).collect();
        for id in ids {
            let Some(index) = self.monsters.iter().position(|m| m.id == id) else {
                continue;
            };
            self.monsters[index].energy = self.monsters[index]
                .energy
                .saturating_add(self.monsters[index].speed);
            while self.monsters.get(index).is_some_and(|m| m.energy >= 100) && self.health > 0 {
                self.monsters[index].energy -= 100;
                let at = self.monsters[index].position;
                let distance = (at.x - self.player.x).abs() + (at.y - self.player.y).abs();
                if distance == 1 {
                    if !self.monsters[index].windup {
                        self.monsters[index].windup = true;
                        self.push_log(
                            LogCategory::Combat,
                            format!("{} winds up an attack!", self.monsters[index].name()),
                        );
                        continue;
                    }
                    self.monsters[index].windup = false;
                    let mut rng = Pcg32::seed_from_u64(
                        self.seed ^ self.turns.rotate_left(9) ^ u64::from(id).rotate_left(29),
                    );
                    let attack = rng.gen_range(0..100) < 82;
                    if attack {
                        let damage = (self.monsters[index].damage
                            - self.armor
                            - i32::from(self.brace_turns > 0) * 3)
                            .max(1);
                        self.brace_turns = self.brace_turns.saturating_sub(1);
                        self.health -= damage;
                        self.cause_of_death = self.monsters[index].name().to_string();
                        self.push_log(
                            LogCategory::Combat,
                            format!(
                                "{} hits you for {damage} damage.",
                                self.monsters[index].name()
                            ),
                        );
                    }
                } else if distance <= 12
                    && let Some(next) = self.step_toward(at)
                {
                    self.monsters[index].position = next;
                }
            }
        }
    }

    fn step_toward(&self, start: Point) -> Option<Point> {
        self.path_step(start, self.player)
    }

    fn kill_monster(&mut self, index: usize) {
        let monster = self.monsters.remove(index);
        self.kills = self.kills.saturating_add(1);
        self.push_log(
            LogCategory::Combat,
            format!("The {} falls.", monster.name()),
        );
        self.experience = self.experience.saturating_add(monster.experience);
        self.gold = self
            .gold
            .saturating_add(if monster.is_boss() { 50 } else { 2 });
        let threshold = self.level * 8;
        if self.experience >= threshold {
            self.experience -= threshold;
            self.level += 1;
            self.max_health += 4;
            self.health = (self.health + 4).min(self.max_health);
            self.max_mana += 2;
            self.mana = (self.mana + 2).min(self.max_mana);
            self.push_log(
                LogCategory::System,
                format!("You reach level {}. Health and mana increase.", self.level),
            );
        }
        if monster.is_boss() && self.floor == 10 {
            self.status = RunStatus::Victory;
            self.push_log(
                LogCategory::System,
                "The Ashen Tyrant is defeated. You escape the Hollow Below!".into(),
            );
        }
    }

    fn descend(&mut self) {
        if self.floor >= 10 {
            return;
        }
        self.floor += 1;
        self.mana = (self.mana + 4).min(self.max_mana);
        self.health = (self.health + 5).min(self.max_health);
        self.generate_floor();
        self.push_log(
            LogCategory::System,
            format!(
                "You descend to floor {} — {}.",
                self.floor,
                self.biome().name()
            ),
        );
    }

    fn generate_floor(&mut self) {
        let floor_seed = self.seed ^ u64::from(self.floor).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let algorithm = match self.floor {
            2 | 5 | 9 => GenerationAlgorithm::CellularCave,
            3 | 8 | 10 => GenerationAlgorithm::TempleVault,
            4 | 7 => GenerationAlgorithm::DrunkardWalk,
            _ => GenerationAlgorithm::BspRooms,
        };
        self.map = generate_map(MAP_WIDTH, MAP_HEIGHT, floor_seed, algorithm);
        let floors: Vec<Point> = self
            .map
            .iter()
            .filter_map(|(p, c)| (*c == Cell::Floor).then_some(p))
            .collect();
        let mut rng = Pcg32::seed_from_u64(floor_seed ^ 0xA11C_E5EED);
        self.player = floors.first().copied().unwrap_or(Point::new(1, 1));
        self.exit = floors
            .iter()
            .copied()
            .max_by_key(|p| (p.x - self.player.x).abs() + (p.y - self.player.y).abs())
            .unwrap_or(self.player);
        self.fov = compute_fov(&self.map, self.player, FOV_RADIUS, None);
        self.monsters.clear();
        self.items.clear();
        let mut occupied = vec![self.player, self.exit];
        let boss_floor = self.is_boss_floor();
        let count = if boss_floor {
            5
        } else {
            (3 + self.floor as usize).min(12)
        };
        for id in 0..count {
            let Some(position) = random_open(&floors, &occupied, self.player, &mut rng) else {
                continue;
            };
            occupied.push(position);
            let kind = if boss_floor && id == 0 {
                MonsterKind::Brute
            } else {
                match rng.gen_range(0..3) {
                    0 => MonsterKind::Rat,
                    1 => {
                        if self.floor < 4 {
                            MonsterKind::Skeleton
                        } else {
                            MonsterKind::Wisp
                        }
                    }
                    _ => MonsterKind::Skeleton,
                }
            };
            let (hp, speed, damage, xp, _, _) = kind.stats();
            let scale = i32::from(self.floor.saturating_sub(1)) / 2;
            self.monsters.push(Monster {
                id: id as u32,
                kind,
                position,
                health: hp + scale,
                max_health: hp + scale,
                speed,
                damage: damage + scale / 2,
                experience: xp + self.floor as u32 / 3,
                energy: 0,
                burning: 0,
                windup: false,
            });
        }
        for item in [
            Item::HealingPotion,
            Item::EmberRune,
            Item::IronCharm,
            Item::Gold,
        ] {
            if let Some(position) = random_open(&floors, &occupied, self.player, &mut rng) {
                occupied.push(position);
                self.items.push((position, item));
            }
        }
        self.hidden_cache =
            random_open(&floors, &occupied, self.player, &mut rng).map(|position| {
                (
                    position,
                    if self.floor % 2 == 0 {
                        Item::IronCharm
                    } else {
                        Item::Gold
                    },
                )
            });
    }

    fn push_log(&mut self, category: LogCategory, text: String) {
        self.log.push(LogEntry { category, text });
        if self.log.len() > 8 {
            self.log.remove(0);
        }
    }
}

fn random_open(
    rng_floors: &[Point],
    occupied: &[Point],
    player: Point,
    rng: &mut Pcg32,
) -> Option<Point> {
    let candidates: Vec<Point> = rng_floors
        .iter()
        .copied()
        .filter(|p| !occupied.contains(p) && (p.x - player.x).abs() + (p.y - player.y).abs() >= 5)
        .collect();
    (!candidates.is_empty()).then(|| candidates[rng.gen_range(0..candidates.len())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_repeats_world_and_enemy_placements() {
        let a = GameRun::new(123, PlayerClass::Warden);
        let b = GameRun::new(123, PlayerClass::Warden);
        assert_eq!(a.map, b.map);
        assert_eq!(a.player, b.player);
        assert_eq!(a.exit, b.exit);
        assert_eq!(a.monsters.len(), b.monsters.len());
        assert!(
            a.monsters
                .iter()
                .zip(b.monsters.iter())
                .all(|(x, y)| x.position == y.position && x.kind == y.kind)
        );
    }

    #[test]
    fn wandering_monsters_pursue_and_the_exit_advances_floor() {
        let mut run = GameRun::new(9, PlayerClass::Warden);
        let enemy = run
            .monsters
            .first()
            .map(|m| m.position)
            .expect("floor contains enemies");
        let previous = (enemy.x - run.player.x).abs() + (enemy.y - run.player.y).abs();
        run.act(Action::Wait);
        let current = run
            .monsters
            .iter()
            .find(|m| m.id == 0)
            .map(|m| (m.position.x - run.player.x).abs() + (m.position.y - run.player.y).abs())
            .unwrap_or(previous);
        assert!(current <= previous);
        run.player = run.exit;
        run.act(Action::Descend);
        assert_eq!(run.floor, 2);
    }

    #[test]
    fn replay_reproduces_the_same_state() {
        let mut original = GameRun::new(41, PlayerClass::Arcanist);
        original.act(Action::Wait);
        original.act(Action::Wait);
        let replayed = GameRun::replay(41, PlayerClass::Arcanist, &original.replay);
        assert_eq!(original.player, replayed.player);
        assert_eq!(original.health, replayed.health);
        assert_eq!(original.mana, replayed.mana);
        assert_eq!(original.floor, replayed.floor);
        assert_eq!(original.status, replayed.status);
        assert!(
            original
                .monsters
                .iter()
                .zip(replayed.monsters.iter())
                .all(|(a, b)| a.position == b.position && a.health == b.health)
        );
    }

    #[test]
    fn actions_are_recorded_and_leveling_improves_the_player() {
        let mut run = GameRun::new(77, PlayerClass::Warden);
        run.experience = 7;
        let target = run.monsters[0].position;
        run.monsters[0].health = 1;
        let (player, delta) = [
            Point::new(-1, 0),
            Point::new(1, 0),
            Point::new(0, -1),
            Point::new(0, 1),
        ]
        .into_iter()
        .map(|delta| (Point::new(target.x + delta.x, target.y + delta.y), delta))
        .find(|(point, _)| run.map.get(*point) == Some(&Cell::Floor))
        .expect("monster has a walkable neighbor");
        run.player = player;
        run.act(Action::Move(Point::new(-delta.x, -delta.y)));
        assert!(!run.replay.is_empty());
        assert_eq!(run.level, 2);
    }
}
