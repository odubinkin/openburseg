//! Semantic gameplay metadata decoded from the existing named asset tables.
use crate::{
    assets::{read, text, AssetError, AssetSource, Result},
    battlefield::TileRef,
    catalog::{BUILDING_COUNT, FIELD_COUNT},
    mission::House,
};

/// The field rules used by the rules module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldRules {
    /// The sight stored for this field rules.
    pub sight: u8,
    /// The width of the requested area.
    pub width: u8,
    /// Whether counts towards limit applies to this field rules.
    pub counts_towards_limit: bool,
    /// The speed coefficient stored for this field rules.
    pub speed_coefficient: u16,
    /// Walk animation ticks on the clock that advances this field rules.
    pub walk_animation_ticks: u16,
    /// The player order stored for this field rules.
    pub player_order: u16,
    /// The AI order stored for this field rules.
    pub ai_order: u16,
    /// The target weight stored for this field rules.
    pub target_weight: u16,
    /// The production weight stored for this field rules.
    pub production_weight: u16,
    /// The survivor chance stored for this field rules.
    pub survivor_chance: u16,
    /// The death style stored for this field rules.
    pub death_style: u16,
}
/// The building rules used by the rules module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingRules {
    /// The sight stored for this building rules.
    pub sight: u8,
    /// The storage stored for this building rules.
    pub storage: u16,
    /// The initial animation stored for this building rules.
    pub initial_animation: u8,
    /// Field kinds permitted to enter this building.
    pub allowed_cargo: u32,
    /// The target weight stored for this building rules.
    pub target_weight: u16,
    /// The survivor chance stored for this building rules.
    pub survivor_chance: u16,
    /// The upgrade levels stored for this building rules.
    pub upgrade_levels: [u16; 3],
}
/// The terrain rules used by the rules module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerrainRules {
    /// The speed stored for this terrain rules.
    pub speed: [u8; 6],
    /// Whether rough applies to this terrain rules.
    pub rough: bool,
    /// Whether rank allowed applies to this terrain rules.
    pub rank_allowed: bool,
    /// Whether building allowed applies to this terrain rules.
    pub building_allowed: bool,
    /// Whether slab allowed applies to this terrain rules.
    pub slab_allowed: bool,
}

/// The world rules used by the rules module.
#[derive(Debug)]
pub struct WorldRules {
    /// The fields stored for this world rules.
    pub fields: [FieldRules; FIELD_COUNT],
    /// Which stock field types receive rough-pixel displacement at projection.
    pub field_sprite_markers: [bool; FIELD_COUNT],
    /// The buildings stored for this world rules.
    pub buildings: [BuildingRules; BUILDING_COUNT],
    /// The terrain stored for this world rules.
    pub terrain: [TerrainRules; 15],
    /// The wall variants stored for this world rules.
    pub wall_variants: [u8; 256],
    /// The fog stored for this world rules.
    pub fog: [u8; 16],
    /// The concrete stored for this world rules.
    pub concrete: u16,
    /// The wall base stored for this world rules.
    pub wall_base: u16,
    /// The turret bases stored for this world rules.
    pub turret_bases: [u16; 2],
    /// The facility animation tiles stored for this world rules.
    pub facility_animation_tiles: [[u16; 4]; 6],
    /// The building marker offsets stored for this world rules.
    pub building_marker_offsets: [i16; 7],
    /// The building marker tiles stored for this world rules.
    pub building_marker_tiles: [[TileRef; 4]; 6],
    /// The ground patch stored for this world rules.
    pub ground_patch: u16,
    /// The vehicle birth threshold stored for this world rules.
    pub vehicle_birth_threshold: [u16; 6],
    /// The infantry guard threshold stored for this world rules.
    pub infantry_guard_threshold: [u16; 6],
    /// The scatter offsets stored for this world rules.
    pub scatter_offsets: [super::geometry::Displacement; 4],
    /// The missile offsets stored for this world rules.
    pub missile_offsets: [super::geometry::Displacement; 17],
    /// The terrain impact allowed stored for this world rules.
    pub terrain_impact_allowed: [bool; 15],
    /// The placement weights stored for this world rules.
    pub placement_weights: [u8; 4],
    /// The placement neighbors stored for this world rules.
    pub placement_neighbors: [u8; 48],
    /// The demolition waves stored for this world rules.
    pub demolition_waves: [[Vec<i16>; 2]; 7],
    /// The rubble animations stored for this world rules.
    pub rubble_animations: [u16; 7],
    /// The foundation decay stored for this world rules.
    pub foundation_decay: [u16; 6],
    /// The palace cooldown stored for this world rules.
    pub palace_cooldown: [u16; 6],
    /// Starport delay on the clock that advances this world rules.
    pub starport_delay: [u16; 6],
    /// The palace weapon stored for this world rules.
    pub palace_weapon: [super::palace::Weapon; 6],
    /// The fremen types stored for this world rules.
    pub fremen_types: [u16; 4],
    /// The fremen counts stored for this world rules.
    pub fremen_counts: [u8; 16],
    /// The relations stored for this world rules.
    pub(super) relations: [[[bool; 6]; 6]; 6],
}

/// Obtain the invalid for the rules.
///
/// - `reason` Cause recorded in the error or status report.
///
/// Returns the invalid.
fn invalid(reason: &str) -> AssetError {
    AssetError::invalid(format!("world rules: {reason}"))
}

/// Obtain the table for the rules.
///
/// - `data` The data to process.
/// - `columns` The columns used by this operation.
/// - `row` The row to read or update.
///
/// Returns the populated output array, or an error if the operation cannot complete.
fn table<const N: usize, T>(
    data: &str,
    columns: &[&str],
    mut row: impl FnMut(usize, &[u16]) -> Result<T>,
) -> Result<[T; N]> {
    let mut lines = data.lines();
    let header: Vec<_> = lines
        .next()
        .ok_or_else(|| invalid("missing header"))?
        .split('\t')
        .collect();
    let indices = columns
        .iter()
        .map(|c| {
            header
                .iter()
                .position(|h| h == c)
                .ok_or_else(|| invalid("missing metadata column"))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut result = Vec::new();
    for (i, line) in lines.enumerate() {
        let values: Vec<_> = line.split('\t').collect();
        if values.len() != header.len() || values[0].parse::<usize>().ok() != Some(i) {
            return Err(invalid("metadata row"));
        }
        let data = indices
            .iter()
            .map(|&j| {
                values[j]
                    .parse::<u16>()
                    .map_err(|_| invalid("metadata value"))
            })
            .collect::<Result<Vec<_>>>()?;
        result.push(row(i, &data)?);
    }
    result.try_into().map_err(|_| invalid("metadata row count"))
}

impl WorldRules {
    /// A successfully allocated vehicle consumes one constructor draw.
    /// Placed scenario records use their distinct, nonrandom constructor.
    ///
    /// - `movement_class` The movement class used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `random` The mission random number stream, advanced when a draw is needed.
    ///
    /// Returns whether the vehicle birth trait test or action succeeded.
    pub(crate) fn vehicle_birth_trait(
        &self,
        movement_class: u16,
        owner: House,
        random: &mut super::scripts::GameRandom,
    ) -> bool {
        movement_class == 1
            && u16::from(random.next_byte()) < self.vehicle_birth_threshold[owner.id()]
    }
    /// Load the world rules.
    ///
    /// - `root` The root of the asset bundle or filesystem operation.
    ///
    /// Returns the world rules on success, or the error that prevented it from being created.
    pub fn load(root: &dyn AssetSource) -> Result<Self> {
        let marker_bytes: [u8; FIELD_COUNT] = read(root, "gameplay/field-marker-types.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("field sprite marker types"))?;
        let field_sprite_markers = marker_bytes.map(|v| v != 0);
        let flags = read(root, "gameplay/field-list-types.bin")?;
        if flags.len() != FIELD_COUNT || flags.iter().any(|&f| f > 1) {
            return Err(invalid("field list types"));
        }
        let fields = table(
            &text(root, "gameplay/field-attributes.tsv")?,
            &[
                "word_18", "word_58", "word_66", "word_64", "word_40", "word_74", "word_46",
                "word_48", "word_14", "word_76",
            ],
            |i, v| {
                if i >= FIELD_COUNT || v[0] > 64 || v[1] > 64 || v[2] > 255 {
                    return Err(invalid("field geometry"));
                }
                Ok(FieldRules {
                    sight: v[0] as u8,
                    width: v[1] as u8,
                    counts_towards_limit: flags[i] != 0,
                    speed_coefficient: v[2],
                    walk_animation_ticks: v[3] / 5,
                    player_order: v[4],
                    ai_order: v[5],
                    target_weight: v[6].wrapping_add(v[7]),
                    production_weight: v[6],
                    survivor_chance: v[8],
                    death_style: v[9],
                })
            },
        )?;
        let buildings = table(
            &text(root, "gameplay/building-attributes.tsv")?,
            &[
                "word_18", "word_56", "word_62", "word_52", "word_54", "word_46", "word_48",
                "word_14", "word_96", "word_98", "word_100",
            ],
            |_, v| {
                if v[0] > 64 || v[2] >= 64 {
                    return Err(invalid("building geometry"));
                }
                Ok(BuildingRules {
                    sight: v[0] as u8,
                    storage: v[1],
                    initial_animation: v[2] as u8,
                    allowed_cargo: u32::from(v[3]) * 65536 + u32::from(v[4]),
                    target_weight: v[5].wrapping_add(v[6]),
                    survivor_chance: v[7],
                    upgrade_levels: [v[8], v[9], v[10]],
                })
            },
        )?;
        let terrain = table(
            &text(root, "gameplay/terrain-rules.tsv")?,
            &[
                "speed_0", "speed_1", "speed_2", "speed_3", "speed_4", "speed_5", "word_10",
                "word_14", "word_12", "word_16",
            ],
            |_, v| {
                if v[..6].iter().any(|&n| n > 255) {
                    return Err(invalid("terrain speed"));
                }
                Ok(TerrainRules {
                    speed: std::array::from_fn(|i| v[i] as u8),
                    rough: v[6] != 0,
                    rank_allowed: v[7] != 0,
                    building_allowed: v[8] != 0,
                    slab_allowed: v[9] != 0,
                })
            },
        )?;
        let mut wall_variants: [u8; 256] = read(root, "gameplay/construction/wall-mask-table.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("wall table size"))?;
        let remap = read(root, "gameplay/construction/wall-mask-remap.bin")?;
        if remap.len() != 74 {
            return Err(invalid("wall remap size"));
        }
        for (i, key) in remap.iter().copied().enumerate() {
            wall_variants[usize::from(key)] = i as u8;
        }
        for (key, value) in [
            (10, 1),
            (8, 1),
            (1, 3),
            (5, 3),
            (34, 13),
            (136, 14),
            (68, 17),
        ] {
            wall_variants[key] = value;
        }
        let mut groups = Vec::<Vec<u16>>::new();
        let data = text(root, "gameplay/terrain-groups.tsv")?;
        let mut rows = data.lines();
        if rows.next() != Some("group\tmetatiles") {
            return Err(invalid("terrain groups header"));
        }
        for (i, line) in rows.enumerate() {
            let (id, tiles) = line
                .split_once('\t')
                .ok_or_else(|| invalid("terrain group"))?;
            if id.parse::<usize>().ok() != Some(i) {
                return Err(invalid("terrain group ID"));
            }
            let tiles = tiles
                .split(',')
                .map(|v| v.parse::<u16>().map_err(|_| invalid("terrain tile ID")))
                .collect::<Result<Vec<_>>>()?;
            if tiles.is_empty() || tiles.iter().any(|&v| v >= 360) {
                return Err(invalid("terrain group tile"));
            }
            groups.push(tiles);
        }
        let group = |i| {
            groups
                .get(i)
                .map(Vec::as_slice)
                .ok_or_else(|| invalid("terrain group absent"))
        };
        let fog: [u8; 16] = group(7)?
            .iter()
            .map(|&v| u8::try_from(v).map_err(|_| invalid("fog tile")))
            .collect::<Result<Vec<_>>>()?
            .try_into()
            .map_err(|_| invalid("fog count"))?;
        if fog.windows(2).any(|w| w[1] != w[0] + 1) || fog[15] >= 128 {
            return Err(invalid("fog variants"));
        }
        let concrete = *group(8)?.get(2).ok_or_else(|| invalid("concrete tile"))?;
        let wall_base = group(6)?[0];
        let ground_patch = group(10)?[0];
        let turret_bases = [
            *group(23)?.get(2).ok_or_else(|| invalid("turret base"))?,
            *group(24)?
                .get(2)
                .ok_or_else(|| invalid("rocket turret base"))?,
        ];
        let mut relations = [[[false; 6]; 6]; 6];
        let data = text(root, "gameplay/house-relations.tsv")?;
        let mut rows = data.lines();
        if rows.next() != Some("selected\towner\tother\trelated") {
            return Err(invalid("relation header"));
        }
        let mut count = 0;
        for (i, line) in rows.enumerate() {
            let vals = line
                .split('\t')
                .map(str::parse::<usize>)
                .collect::<std::result::Result<Vec<_>, _>>()
                .map_err(|_| invalid("relation row"))?;
            if vals.len() != 4
                || i >= 216
                || vals[..3] != [i / 36, (i / 6) % 6, i % 6]
                || vals[3] > 1
            {
                return Err(invalid("relation order"));
            }
            relations[vals[0]][vals[1]][vals[2]] = vals[3] != 0;
            count += 1;
        }
        if count != 216 {
            return Err(invalid("relation count"));
        }
        let vehicle_birth_threshold =
            table(&text(root, "gameplay/houses.tsv")?, &["word_08"], |_, v| {
                Ok(v[0])
            })?;
        let infantry_guard_threshold =
            table(&text(root, "gameplay/houses.tsv")?, &["word_06"], |_, v| {
                Ok(v[0])
            })?;
        let scatter = read(root, "gameplay/effects/scatter-offsets.bin")?;
        if scatter.len() != 16 {
            return Err(invalid("scatter offsets length"));
        }
        let scatter_offsets = std::array::from_fn(|i| super::geometry::Displacement {
            x: i32::from(i16::from_be_bytes([scatter[4 * i + 2], scatter[4 * i + 3]])),
            y: i32::from(i16::from_be_bytes([scatter[4 * i], scatter[4 * i + 1]])),
        });
        let missile_text = text(root, "gameplay/effects/missile-impact-offsets.tsv")?;
        let mut lines = missile_text.lines();
        if lines.next() != Some("index\tdx\tdy") {
            return Err(invalid("missile offsets header"));
        }
        let mut offsets = Vec::new();
        for (i, line) in lines.enumerate() {
            let v = line.split('\t').collect::<Vec<_>>();
            if v.len() != 3 || v[0].parse::<usize>().ok() != Some(i) {
                return Err(invalid("missile offset row"));
            }
            offsets.push(super::geometry::Displacement {
                x: v[1].parse::<i32>().map_err(|_| invalid("missile x"))?,
                y: v[2].parse::<i32>().map_err(|_| invalid("missile y"))?,
            });
        }
        let missile_offsets = offsets
            .try_into()
            .map_err(|_| invalid("missile offsets count"))?;
        let terrain_impact_allowed = table(
            &text(root, "gameplay/effects/terrain-impact-gates.tsv")?,
            &["allowed"],
            |_, v| match v[0] {
                0 => Ok(false),
                1 => Ok(true),
                _ => Err(invalid("impact gate")),
            },
        )?;
        let placement_weights = read(root, "gameplay/construction/placement-weights.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("placement weights"))?;
        let placement_neighbors = read(root, "gameplay/construction/placement-neighbors.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("placement neighbors"))?;
        let mut demolition_waves: [[Vec<i16>; 2]; 7] =
            std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
        let data = text(root, "gameplay/construction/demolition-wave-offsets.tsv")?;
        let mut lines = data.lines();
        if lines.next() != Some("shape\twave\tordinal\toffset") {
            return Err(invalid("demolition header"));
        }
        for l in lines {
            let v = l.split('\t').collect::<Vec<_>>();
            if v.len() != 4 {
                return Err(invalid("demolition row"));
            }
            let shape = v[0]
                .parse::<usize>()
                .map_err(|_| invalid("demolition shape"))?;
            let wave = v[1]
                .parse::<usize>()
                .map_err(|_| invalid("demolition wave"))?;
            let slot = demolition_waves
                .get_mut(shape)
                .and_then(|s| s.get_mut(wave))
                .ok_or_else(|| invalid("demolition index"))?;
            if v[2].parse::<usize>().ok() != Some(slot.len()) {
                return Err(invalid("demolition ordinal"));
            }
            slot.push(
                v[3].parse::<i16>()
                    .map_err(|_| invalid("demolition offset"))?,
            );
        }
        if demolition_waves
            .iter()
            .any(|w| w[0].is_empty() || w[0].len() != w[1].len() || w[0].len() > 9)
        {
            return Err(invalid("demolition length"));
        }
        let rubble = read(root, "gameplay/construction/building-tiles.bin")?;
        if rubble.len() != 14 {
            return Err(invalid("rubble selectors"));
        }
        let rubble_animations =
            std::array::from_fn(|i| u16::from_be_bytes([rubble[2 * i], rubble[2 * i + 1]]));
        let foundation_decay = table(&text(root, "gameplay/houses.tsv")?, &["word_10"], |_, v| {
            Ok(v[0].wrapping_add(1))
        })?;
        let palace_cooldown = table(&text(root, "gameplay/houses.tsv")?, &["word_14"], |_, v| {
            Ok(v[0])
        })?;
        let starport_delay = table(&text(root, "gameplay/houses.tsv")?, &["word_16"], |_, v| {
            Ok(v[0])
        })?;
        let palace_weapon = table(&text(root, "gameplay/houses.tsv")?, &["word_20"], |_, v| {
            super::palace::Weapon::from_word(v[0]).ok_or_else(|| invalid("palace weapon"))
        })?;
        let types: [u8; 8] = read(root, "gameplay/effects/fremen-types.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("Fremen types"))?;
        let fremen_types =
            std::array::from_fn(|i| u16::from_be_bytes([types[2 * i], types[2 * i + 1]]));
        let fremen_counts: [u8; 16] = read(root, "gameplay/effects/fremen-counts.bin")?
            .as_ref()
            .try_into()
            .map_err(|_| invalid("Fremen counts"))?;
        if fremen_types.iter().any(|&k| !matches!(k, 3 | 5)) || fremen_counts.iter().any(|&n| n > 5)
        {
            return Err(invalid("Fremen table"));
        }
        let tile_bytes = read(root, "gameplay/construction/animation-tiles.bin")?;
        let marker_bytes = read(root, "gameplay/construction/marker-offsets.bin")?;
        if tile_bytes.len() != 96 || marker_bytes.len() != 14 {
            return Err(invalid("building animation table length"));
        }
        let facility_animation_tiles = std::array::from_fn(|row| {
            std::array::from_fn(|frame| {
                let i = row * 16 + frame * 2;
                u16::from_be_bytes([tile_bytes[i], tile_bytes[i + 1]])
            })
        });
        if facility_animation_tiles
            .iter()
            .flatten()
            .any(|&tile| tile >= 360)
        {
            return Err(invalid("building animation tile"));
        }
        let building_marker_offsets = std::array::from_fn(|i| {
            i16::from_be_bytes([marker_bytes[i * 2], marker_bytes[i * 2 + 1]])
        });
        if building_marker_offsets
            .iter()
            .any(|&v| !matches!(v, 0 | 64 | 128))
        {
            return Err(invalid("building marker offset"));
        }
        let building_marker_tiles = table(
            &text(root, "gameplay/construction/marker-tile-words.tsv")?,
            &["tile0", "tile1", "tile2", "tile3"],
            |_, words| Ok(std::array::from_fn(|i| TileRef(words[i]))),
        )?;
        Ok(Self {
            fields,
            field_sprite_markers,
            buildings,
            terrain,
            wall_variants,
            fog,
            concrete,
            wall_base,
            turret_bases,
            facility_animation_tiles,
            building_marker_offsets,
            building_marker_tiles,
            ground_patch,
            vehicle_birth_threshold,
            infantry_guard_threshold,
            scatter_offsets,
            missile_offsets,
            terrain_impact_allowed,
            placement_weights,
            placement_neighbors,
            demolition_waves,
            rubble_animations,
            foundation_decay,
            palace_cooldown,
            starport_delay,
            palace_weapon,
            fremen_types,
            fremen_counts,
            relations,
        })
    }

    /// Check the related condition for the world rules.
    ///
    /// - `selected` The selected used by this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `other` The other used by this operation.
    ///
    /// Returns whether the related test or action succeeded.
    pub fn related(&self, selected: House, owner: House, other: House) -> bool {
        self.relations[selected.id()][owner.id()][other.id()]
    }
}

#[cfg(test)]
pub(crate) mod tests;

#[cfg(any(test, feature = "test-support"))]
impl WorldRules {
    /// Construct synthetic world rules.
    ///
    /// Returns the rules used by the authored scenarios.
    pub(crate) fn synthetic() -> Self {
        let field = FieldRules {
            sight: 3,
            width: 8,
            counts_towards_limit: true,
            speed_coefficient: 256,
            walk_animation_ticks: 6,
            player_order: 3,
            ai_order: 3,
            target_weight: 20,
            production_weight: 15,
            survivor_chance: 0,
            death_style: 0,
        };
        let building = BuildingRules {
            sight: 3,
            storage: 75,
            initial_animation: 0,
            allowed_cargo: 0,
            target_weight: 20,
            survivor_chance: 0,
            upgrade_levels: [0; 3],
        };
        let terrain = TerrainRules {
            speed: [96; 6],
            rough: false,
            rank_allowed: true,
            building_allowed: true,
            slab_allowed: true,
        };
        Self {
            fields: [field; FIELD_COUNT],
            field_sprite_markers: [false; FIELD_COUNT],
            buildings: std::array::from_fn(|i| BuildingRules {
                allowed_cargo: match i {
                    12 => 1 << 16,
                    13 => (1 << 7) | (1 << 9) | (1 << 10) | (1 << 16),
                    _ => 0,
                },
                ..building
            }),
            terrain: std::array::from_fn(|i| {
                if i == 6 || i == 13 {
                    TerrainRules {
                        speed: [96, 0, 96, 0, 96, 0],
                        ..terrain
                    }
                } else {
                    terrain
                }
            }),
            wall_variants: std::array::from_fn(|i| (i % 5) as u8),
            fog: std::array::from_fn(|i| 53 + i as u8),
            concrete: 31,
            wall_base: 37,
            turret_bases: [42, 46],
            facility_animation_tiles: [[12, 13, 14, 15]; 6],
            building_marker_offsets: [1, 2, 2, 2, 2, 2, 2],
            building_marker_tiles: std::array::from_fn(|i| [TileRef(70 + i as u16); 4]),
            ground_patch: 35,
            vehicle_birth_threshold: [0; 6],
            infantry_guard_threshold: [167, 181, 197, 59, 233, 101],
            scatter_offsets: [Default::default(); 4],
            missile_offsets: [Default::default(); 17],
            terrain_impact_allowed: [true; 15],
            placement_weights: [1, 2, 3, 4],
            placement_neighbors: [0; 48],
            demolition_waves: std::array::from_fn(|_| [vec![1], vec![64]]),
            rubble_animations: [0; 7],
            foundation_decay: [0; 6],
            palace_cooldown: [72; 6],
            starport_delay: [35; 6],
            palace_weapon: [
                super::palace::Weapon::Missile,
                super::palace::Weapon::Fremen,
                super::palace::Weapon::Saboteur,
                super::palace::Weapon::Missile,
                super::palace::Weapon::Fremen,
                super::palace::Weapon::Saboteur,
            ],
            fremen_types: [2, 3, 2, 4],
            // provenance: Authored group sizes exercise Fremen population limits in synthetic missions.
            fremen_counts: [3, 2, 2, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            relations: std::array::from_fn(|_| {
                std::array::from_fn(|owner| std::array::from_fn(|other| owner == other))
            }),
        }
    }
}
