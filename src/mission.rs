//! Native scenario definitions. Binary scenario records are decoded once at
//! the asset boundary; simulation consumes houses, cells, typed objects,
//! orders, stock and reinforcement definitions rather than record keys.
#[cfg(test)]
mod tests;

use crate::{
    assets::{read, AssetError, AssetSource, GameAssets, Result},
    catalog::{BUILDING_COUNT, FIELD_COUNT},
    resources::{Scenario, ScenarioRecord},
};

/// Lookup order for the action and movement fields of a scenario team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamTags {
    /// Action tags in script entry order.
    actions: [u8; 5],
    /// Movement tags in class order. Repeated tags select the first class.
    movements: [u8; 6],
}

impl TeamTags {
    /// Read both ordered lists of team tags.
    ///
    /// - `root` The asset source containing the gameplay tables.
    ///
    /// Returns the tags or an error for a missing or malformed table.
    pub fn load(root: &dyn AssetSource) -> Result<Self> {
        Ok(Self {
            actions: team_tag_table(root, "gameplay/team-actions.bin")?,
            movements: team_tag_table(root, "gameplay/team-movements.bin")?,
        })
    }
}

/// Read a fixed number of uppercase tags without sorting or deduplicating them.
///
/// - `root` The asset source containing the table.
/// - `name` The path of the table within the pack.
///
/// Returns the tags in file order or an error if the table is invalid.
fn team_tag_table<const N: usize>(root: &dyn AssetSource, name: &str) -> Result<[u8; N]> {
    let bytes = read(root, name)?;
    if !bytes.iter().all(u8::is_ascii_uppercase) {
        return Err(AssetError::invalid(format!("invalid team tag in {name}")));
    }
    bytes
        .as_ref()
        .try_into()
        .map_err(|_| AssetError::invalid(format!("{name}: expected {N} tags")))
}

/// The possible house values used by mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
#[derive(save_derive::Save)]
pub enum House {
    /// The harkonnen alternative for house.
    Harkonnen = 0,
    /// The atreides alternative for house.
    Atreides = 1,
    /// The ordos alternative for house.
    Ordos = 2,
    /// The fremen alternative for house.
    Fremen = 3,
    /// The sardaukar alternative for house.
    Sardaukar = 4,
    /// The mercenary alternative for house.
    Mercenary = 5,
}
impl House {
    /// All used by house.
    pub const ALL: [Self; 6] = [
        Self::Harkonnen,
        Self::Atreides,
        Self::Ordos,
        Self::Fremen,
        Self::Sardaukar,
        Self::Mercenary,
    ];
    /// Construct the house from the supplied ID.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_id(id: u16) -> Result<Self> {
        Self::ALL
            .get(usize::from(id))
            .copied()
            .ok_or_else(|| bad("invalid house ID"))
    }
    /// Obtain the ID for the house.
    ///
    /// Returns the ID.
    pub fn id(self) -> usize {
        self as usize
    }
    /// Obtain the campaign code for the house.
    ///
    /// Returns the computed value, or an error if the operation cannot complete.
    pub fn campaign_code(self) -> Result<char> {
        match self {
            Self::Atreides => Ok('A'),
            Self::Harkonnen => Ok('H'),
            Self::Ordos => Ok('O'),
            _ => Err(bad("house has no playable campaign")),
        }
    }
}

/// The cell used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, save_derive::Save)]
pub struct Cell {
    /// The horizontal coordinate.
    pub x: u8,
    /// The vertical coordinate.
    pub y: u8,
}
impl Cell {
    /// Construct the cell with the supplied initial state.
    ///
    /// - `x` The horizontal coordinate.
    /// - `y` The vertical coordinate.
    ///
    /// Returns the cell on success, or the error that prevented it from being created.
    pub fn new(x: u8, y: u8) -> Result<Self> {
        if x >= 64 || y >= 64 {
            return Err(bad("cell outside battlefield"));
        }
        Ok(Self { x, y })
    }
    /// Obtain the index for the cell.
    ///
    /// Returns the index.
    pub fn index(self) -> usize {
        usize::from(self.y) * 64 + usize::from(self.x)
    }
}

/// The possible region values used by mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum Region {
    /// The full alternative for region.
    Full,
    /// The centered alternative for region.
    Centered,
}
impl Region {
    /// Obtain the side for the region.
    ///
    /// Returns the side.
    pub fn side(self) -> usize {
        match self {
            Self::Full => 64,
            Self::Centered => 32,
        }
    }
    /// Obtain the margin for the region.
    ///
    /// Returns the margin.
    pub fn margin(self) -> u8 {
        ((64 - self.side()) / 2) as u8
    }
    /// Radar map cell origin and number of image dots per cell.
    ///
    /// Returns the row origin in cells and the number of dots per cell.
    pub(crate) fn radar_grid(self) -> (usize, usize) {
        (usize::from(self.margin()), 64 / self.side())
    }
    /// Scenario cells use a row stride of 64 even in the centered region.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the corresponding map cell, or an error if the operation cannot complete.
    fn decode_cell(self, value: u16) -> Result<Cell> {
        if value >= 4096 {
            return Err(bad("invalid scenario cell index"));
        }
        let x = (value % 64) as u8;
        let y = (value / 64) as u8;
        // The centered region's source coordinate translation is (+16,+16).
        // Coordinates in the scenario file can name surrounding cells too.
        let m = self.margin();
        Cell::new(
            x.checked_add(m).ok_or_else(|| bad("cell overflow"))?,
            y.checked_add(m).ok_or_else(|| bad("cell overflow"))?,
        )
    }
}

/// The field kind used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, save_derive::Save)]
pub struct FieldKind(u8);
impl FieldKind {
    /// Construct the field kind from the supplied ID.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_id(id: u16) -> Result<Self> {
        if usize::from(id) >= FIELD_COUNT {
            return Err(bad("invalid field type"));
        }
        Ok(Self(id as u8))
    }
    /// Obtain the ID for the field kind.
    ///
    /// Returns the ID.
    pub fn id(self) -> usize {
        usize::from(self.0)
    }
}
/// The building kind used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, save_derive::Save)]
pub struct BuildingKind(u8);
impl BuildingKind {
    /// Construct the building kind from the supplied ID.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_id(id: u16) -> Result<Self> {
        if usize::from(id) >= BUILDING_COUNT {
            return Err(bad("invalid building type"));
        }
        Ok(Self(id as u8))
    }
    /// Obtain the ID for the building kind.
    ///
    /// Returns the ID.
    pub fn id(self) -> usize {
        usize::from(self.0)
    }
    /// Count the same base structures in the campaign and a network match.
    /// Returns false for paving, walls and both defensive turrets.
    pub(crate) fn counts_for_defeat(self) -> bool {
        !self.is_terrain() && !matches!(self.id(), 15 | 16)
    }
    /// Check whether the building kind is terrain.
    ///
    /// Returns true when the building kind is terrain.
    pub fn is_terrain(self) -> bool {
        matches!(self.0, 0 | 1 | 14)
    }
}

/// The possible order values used by mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
#[derive(save_derive::Save)]
pub enum Order {
    /// The move alternative for order.
    Move,
    /// The retreat alternative for order.
    Retreat,
    /// The guard alternative for order.
    Guard,
    /// The area guard alternative for order.
    AreaGuard,
    /// The harvest alternative for order.
    Harvest,
    /// The return alternative for order.
    Return,
    /// The stop alternative for order.
    Stop,
    /// The ambush alternative for order.
    Ambush,
    /// The sabotage alternative for order.
    Sabotage,
    /// The die alternative for order.
    Die,
    /// The hunt alternative for order.
    Hunt,
    /// The deploy alternative for order.
    Deploy,
    /// The destruct alternative for order.
    Destruct,
    /// The script only alternative for order.
    ScriptOnly,
}
impl Order {
    /// Construct the order from the supplied ID.
    ///
    /// - `id` The identifier of the object to find or update.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_id(id: u16) -> Result<Self> {
        /// Orders used by order.
        const ORDERS: [Order; 14] = [
            Order::Move,
            Order::Retreat,
            Order::Guard,
            Order::AreaGuard,
            Order::Harvest,
            Order::Return,
            Order::Stop,
            Order::Ambush,
            Order::Sabotage,
            Order::Die,
            Order::Hunt,
            Order::Deploy,
            Order::Destruct,
            Order::ScriptOnly,
        ];
        ORDERS
            .get(usize::from(id))
            .copied()
            .ok_or_else(|| bad("invalid order"))
    }
}
/// The heading used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct Heading(u8);
impl Heading {
    /// Construct the heading from the supplied byte.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed heading.
    pub const fn from_byte(value: u8) -> Self {
        Self(value)
    }
    /// Obtain the units for the heading.
    ///
    /// Returns the units.
    pub const fn units(self) -> u8 {
        self.0
    }
    /// Construct the heading from the supplied turn fraction.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_turn_fraction(value: u16) -> Result<Self> {
        Ok(Self(
            u8::try_from(value).map_err(|_| bad("invalid direction"))?,
        ))
    }
    /// Fraction of a turn in [0, 1), preserving the file's angular resolution.
    ///
    /// Returns the turns.
    pub fn turns(self) -> f32 {
        f32::from(self.0) / 256.0
    }
    /// Obtain the octant for the heading.
    ///
    /// Returns the octant.
    pub fn octant(self) -> usize {
        (usize::from(self.0) + 16) / 32 % 8
    }
}

/// Divide using an 8.8 scale, reducing both operands to fit a word.
/// The numerator is a multiple of 256, so each of its at most eight
/// halvings is exact. Repeated upward halving of the divisor composes
/// into one ceiling division by the same power of two.
///
/// - `divisor` The unscaled denominator.
/// - `value` The unscaled numerator.
///
/// Returns the scaled quotient, or the maximum word for a zero divisor.
pub(crate) fn fraction_8_8(divisor: u16, value: u16) -> u16 {
    let numerator = u32::from(value) * 256;
    let shift = 16u32.saturating_sub(numerator.leading_zeros());
    let denominator = u32::from(divisor).div_ceil(1 << shift);
    (numerator >> shift)
        .checked_div(denominator)
        .map_or(u16::MAX, |quotient| quotient as u16)
}

/// The health ratio used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct HealthRatio(u16);
impl HealthRatio {
    /// Original health-ratio quantization: both operands are reduced
    /// together before division. For valid game health values the
    /// result is the stock 8-bit fractional scale.
    ///
    /// - `maximum` The maximum used by this operation.
    /// - `health` The health value to set or compare.
    ///
    /// Returns the scaled fraction.
    pub fn scaled_fraction(maximum: u16, health: u16) -> u16 {
        fraction_8_8(maximum, health)
    }

    /// Construct the health ratio from the supplied raw.
    ///
    /// - `value` The value supplied for conversion or assignment.
    ///
    /// Returns the constructed health ratio.
    pub fn from_raw(value: u16) -> Self {
        Self(value)
    }
    /// Obtain the initial health for the health ratio.
    ///
    /// - `maximum` The maximum used by this operation.
    ///
    /// Returns the initial health.
    pub fn initial_health(self, maximum: u16) -> u16 {
        // The verified gameplay scaling rule rounds with an 80/256 bias.
        // No CPU registers or overflow-dependent arithmetic is involved.
        ((u32::from(maximum) * u32::from(self.0) + 80) / 256).min(u32::from(u16::MAX)) as u16
    }
}

/// The house setup used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct HouseSetup {
    /// The house selected for this operation.
    pub house: House,
    /// In a setup record this is the group-local control request. The
    /// world latches the human bit across successive declarations.
    pub human: bool,
    /// The initial credits stored for this house setup.
    pub initial_credits: i32,
    /// The credit goal stored for this house setup.
    pub credit_goal: u16,
    /// The unit limit stored for this house setup.
    pub unit_limit: u16,
}
/// The unit spawn used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct UnitSpawn {
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// The health value to set or compare.
    pub health: HealthRatio,
    /// The map cell to inspect or update.
    pub cell: Cell,
    /// The heading stored for this unit spawn.
    pub heading: Heading,
    /// The order to assign or inspect.
    pub order: Order,
}
/// Operating modes for structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum StructureMode {
    /// Use the direct operating mode.
    Direct,
    /// Reuse an existing structure at this cell when present; otherwise
    /// create at full catalog health. The source ignores declared health.
    FindOrCreate {
        /// The scenario ID stored for this find or create.
        scenario_id: u16,
        /// The declared health stored for this find or create.
        declared_health: HealthRatio,
    },
}
/// The structure spawn used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct StructureSpawn {
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The entity, resource, or operation type.
    pub kind: BuildingKind,
    /// The map cell to inspect or update.
    pub cell: Cell,
    /// The active mode that selects the processing rules.
    pub mode: StructureMode,
}
/// The team spawn used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct TeamSpawn {
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The script entry stored for this team spawn.
    pub script_entry: u8,
    /// The movement class stored for this team spawn.
    pub movement_class: u8,
    /// The min members stored for this team spawn.
    pub min_members: u16,
    /// The max members stored for this team spawn.
    pub max_members: u16,
}
/// The reinforcement used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct Reinforcement {
    /// The slot index to inspect or use.
    pub slot: u8,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The entity, resource, or operation type.
    pub kind: FieldKind,
    /// Original scenario selector retained as data. The stock delivery
    /// routine chooses mode 7 independently of this value.
    pub location_code: u16,
    /// Countdown in house reinforcement passes, not rendering frames.
    pub delay_passes: u16,
    /// Whether repeat applies to this reinforcement.
    pub repeat: bool,
}
/// The possible setup values used by mission.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub enum Setup {
    /// The ground patch alternative for setup.
    GroundPatch(Vec<Cell>),
    /// The second counted list is retained but its gameplay effect is
    /// not established by the stock scenarios.
    AuxiliaryList(Vec<u16>),
    /// The map alternative for setup.
    Map(u8),
    /// The house alternative for setup.
    House(HouseSetup),
    /// The starport stock alternative for setup.
    StarportStock {
        /// The entity, resource, or operation type.
        kind: FieldKind,
        /// The quantity associated with this starport stock, when present.
        quantity: Option<u16>,
    },
    /// The team alternative for setup.
    Team(TeamSpawn),
    /// The unit alternative for setup.
    Unit(UnitSpawn),
    /// The structure alternative for setup.
    Structure(StructureSpawn),
    /// The reinforcement alternative for setup.
    Reinforcement(Reinforcement),
}

/// The mission conditions used by the mission module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct MissionConditions {
    /// The victory flags stored for this mission conditions.
    pub victory_flags: u16,
    /// The ending flags stored for this mission conditions.
    pub ending_flags: u16,
}
/// The mission definition used by the mission module.
#[derive(Debug, Clone, PartialEq, Eq, save_derive::Save)]
pub struct MissionDefinition {
    /// The house selected for this operation.
    pub house: House,
    /// The campaign mission number.
    pub stage: u8,
    /// The region stored for this mission definition.
    pub region: Region,
    /// The map ID stored for this mission definition.
    pub map_id: u8,
    /// The two independently decoded scenario coordinates. The first
    /// establishes the initial focus; map setup replaces the second with
    /// a viewport derived from that focus before the first display.
    pub initial_cells: [Cell; 2],
    /// Legacy asset labels retained as metadata, not filenames to open at runtime.
    pub legacy_labels: [String; 3],
    /// The header option stored for this mission definition.
    pub header_option: u16,
    /// The conditions stored for this mission definition.
    pub conditions: MissionConditions,
    /// The setup stored for this mission definition.
    pub setup: Vec<Setup>,
}

/// Obtain the bad for the mission.
///
/// - `message` The message used by this operation.
///
/// Returns the bad.
fn bad(message: &str) -> AssetError {
    AssetError::invalid(format!("mission: {message}"))
}

/// Obtain the words for the mission.
///
/// - `record` The record used by this operation.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn words<const N: usize>(record: &ScenarioRecord) -> Result<[u16; N]> {
    record
        .values
        .as_slice()
        .try_into()
        .map_err(|_| bad("wrong record width"))
}

/// Obtain the label for the mission.
///
/// - `bytes` The byte sequence to read, copy, or interpret.
///
/// Returns the resulting text, or an error if the operation cannot complete.
fn label(bytes: &[u8]) -> Result<String> {
    let end = bytes
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| bad("unterminated header label"))?;
    let value = &bytes[..end];
    if value.iter().any(|b| !(32..=126).contains(b)) {
        return Err(bad("invalid header label"));
    }
    String::from_utf8(value.to_vec()).map_err(|_| bad("invalid header label encoding"))
}

/// Obtain the owner group for the mission.
///
/// - `records` The records used by this operation.
/// - `family` The family used by this operation.
/// - `previous` The previous used by this operation.
///
/// Returns the resulting `HouseSetup`, or an error if the operation cannot complete.
fn owner_group(
    records: &[ScenarioRecord],
    family: u16,
    previous: &[Option<HouseSetup>; 6],
) -> Result<HouseSetup> {
    // These are the four source scenario owner groups, not RAM indices.
    let house = match family {
        2 => House::Harkonnen,
        3 => House::Atreides,
        4 => House::Ordos,
        5 => House::Sardaukar,
        _ => return Err(bad("unknown owner group")),
    };
    let mut result = previous[house.id()].unwrap_or(HouseSetup {
        house,
        human: false,
        initial_credits: 0,
        credit_goal: 0,
        unit_limit: 0,
    });
    // This is the group-local control request, not the retained owner bit.
    result.human = false;
    for record in records {
        match record.key & 255 {
            0x42 => result.human = words::<1>(record)?[0] as u8 == b'H',
            0x43 => result.initial_credits = i32::from(words::<1>(record)?[0] as i16),
            0x4d => result.unit_limit = words::<1>(record)?[0],
            0x51 => result.credit_goal = words::<1>(record)?[0],
            _ if record.values.is_empty() => (),
            _ => return Err(bad("unexpected value for owner subtype")),
        }
    }
    Ok(result)
}

impl MissionDefinition {
    /// Logical starting focus from the first coordinate of the header.
    ///
    /// Returns the initial focus.
    pub fn initial_focus(&self) -> Cell {
        self.initial_cells[0]
    }

    /// Unclamped origin of the scenario's opening map rectangle, in cells.
    /// Camera movement does not change the spawn rectangle derived from it.
    ///
    /// Returns the initial map origin values in the order shown by the signature.
    pub fn initial_map_origin(&self) -> (i32, i32) {
        let focus = self.initial_focus();
        (i32::from(focus.x) - 4, i32::from(focus.y) - 3)
    }

    /// Decode the validated stock scenario grammar. No allocations of game
    /// entities or placement side effects occur at this layer.
    ///
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    /// - `scenario` The scenario used by this operation.
    /// - `tags` The ordered team tags from the same asset pack.
    ///
    /// Returns the mission definition on success, or the error that prevented it from being created.
    pub fn decode(house: House, stage: u8, scenario: &Scenario, tags: &TeamTags) -> Result<Self> {
        house.campaign_code()?;
        if !(1..=9).contains(&stage) {
            return Err(bad("invalid campaign stage"));
        }
        let [header_option, region, a, b, victory_flags, ending_flags] = scenario.scalars;
        let region = match region {
            0 => Region::Full,
            1 => Region::Centered,
            _ => return Err(bad("unknown scenario region")),
        };
        let initial_cells = [region.decode_cell(a)?, region.decode_cell(b)?];
        let legacy_labels = [
            label(&scenario.strings[0])?,
            label(&scenario.strings[1])?,
            label(&scenario.strings[2])?,
        ];
        let mut map_id = None;
        let mut human = None;
        let mut owner_fields = [None; 6];
        let mut setup = Vec::new();
        let mut i = 0;
        while let Some(record) = scenario.records.get(i) {
            let family = record.key >> 8;
            let subtype = (record.key & 255) as u8;
            let item = match record.key {
                0x0142 | 0x0146 => {
                    let (count, rest) = record
                        .values
                        .split_first()
                        .ok_or_else(|| bad("empty counted list"))?;
                    if usize::from(*count) != rest.len() {
                        return Err(bad("incorrect list count"));
                    }
                    if record.key == 0x0142 {
                        Setup::GroundPatch(
                            rest.iter()
                                .map(|&v| region.decode_cell(v))
                                .collect::<Result<_>>()?,
                        )
                    } else {
                        Setup::AuxiliaryList(rest.to_vec())
                    }
                }
                0x0153 => {
                    let [id] = words(record)?;
                    if !(1..=27).contains(&id) || map_id.replace(id as u8).is_some() {
                        return Err(bad("invalid or repeated map selector"));
                    }
                    Setup::Map(id as u8)
                }
                0x0947 => {
                    let [cell, owner, kind] = words(record)?;
                    Setup::Structure(StructureSpawn {
                        owner: House::from_id(owner)?,
                        kind: BuildingKind::from_id(kind)?,
                        cell: region.decode_cell(cell)?,
                        mode: StructureMode::Direct,
                    })
                }
                0x0949 => {
                    let [scenario_id, owner, kind, hp, cell] = words(record)?;
                    Setup::Structure(StructureSpawn {
                        owner: House::from_id(owner)?,
                        kind: BuildingKind::from_id(kind)?,
                        cell: region.decode_cell(cell)?,
                        mode: StructureMode::FindOrCreate {
                            scenario_id,
                            declared_health: HealthRatio::from_raw(hp),
                        },
                    })
                }
                _ if (2..=5).contains(&family) => {
                    let group = scenario
                        .records
                        .get(i..i + 4)
                        .ok_or_else(|| bad("truncated owner group"))?;
                    let value = owner_group(group, family, &owner_fields)?;
                    owner_fields[value.house.id()] = Some(value);
                    if value.human {
                        human = Some(value.house);
                    }
                    i += 3;
                    Setup::House(value)
                }
                _ if family == 6 => {
                    let [quantity] = words(record)?;
                    Setup::StarportStock {
                        kind: FieldKind::from_id(u16::from(subtype))?,
                        quantity: (quantity as i16 >= 0).then_some(quantity),
                    }
                }
                _ if family == 7 => {
                    let [owner, action, movement, min_members, max_members] = words(record)?;
                    // Duplicate tags resolve to their first occurrence.
                    let action = tags.actions.iter().position(|&x| x == action as u8);
                    let movement = tags.movements.iter().position(|&x| x == movement as u8);
                    let Some((action, movement)) = action.zip(movement) else {
                        i += 1;
                        continue; // verified source skips unmatched tags
                    };
                    Setup::Team(TeamSpawn {
                        owner: House::from_id(owner)?,
                        script_entry: action as u8,
                        movement_class: movement as u8,
                        min_members,
                        max_members,
                    })
                }
                _ if family == 8 => {
                    let [owner, kind, hp, cell, direction, order] = words(record)?;
                    Setup::Unit(UnitSpawn {
                        owner: House::from_id(owner)?,
                        kind: FieldKind::from_id(kind)?,
                        health: HealthRatio::from_raw(hp),
                        cell: region.decode_cell(cell)?,
                        heading: Heading::from_turn_fraction(direction)?,
                        order: Order::from_id(order)?,
                    })
                }
                _ if family == 10 => {
                    let [owner, kind, location_code, packed] = words(record)?;
                    let delay = packed >> 8;
                    if delay > 127 {
                        return Err(bad("invalid reinforcement delay"));
                    }
                    Setup::Reinforcement(Reinforcement {
                        slot: subtype,
                        owner: House::from_id(owner)?,
                        kind: FieldKind::from_id(kind)?,
                        location_code,
                        delay_passes: delay * 6 + 1,
                        repeat: packed as u8 == b'+',
                    })
                }
                _ => return Err(bad("unsupported scenario record")),
            };
            setup.push(item);
            i += 1;
        }
        let map_id = map_id.ok_or_else(|| bad("missing map selector"))?;
        if human != Some(house) {
            return Err(bad("human house differs from campaign"));
        }
        Ok(Self {
            house,
            stage,
            region,
            map_id,
            initial_cells,
            legacy_labels,
            header_option,
            conditions: MissionConditions {
                victory_flags,
                ending_flags,
            },
            setup,
        })
    }

    /// Construct the mission definition from the supplied assets.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `house` The house selected for this operation.
    /// - `stage` The campaign mission number.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn from_assets(assets: &GameAssets, house: House, stage: u8) -> Result<Self> {
        let name = crate::assets::scenario_name(house.campaign_code()?, stage)?;
        let scenario = assets
            .scenarios
            .get(&name)
            .ok_or_else(|| bad("missing campaign scenario"))?;
        let mission = Self::decode(house, stage, scenario, &assets.team_tags)?;
        let map = assets
            .battlefield
            .map(usize::from(mission.map_id))
            .ok_or_else(|| bad("missing map"))?;
        if map.side != mission.region.side() {
            return Err(bad("map dimensions differ from scenario region"));
        }
        Ok(mission)
    }
}
