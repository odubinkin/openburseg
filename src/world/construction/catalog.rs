//! Production lists, structure prerequisites, and buildable product metadata.

use super::super::{rules::WorldRules, scripts::GameRandom, Building, BuildingId, World};
use crate::{
    assets::GameAssets,
    catalog::TypeCatalog,
    mission::{BuildingKind, House},
};

/// A live availability query. Ownership controls infrastructure and unique
/// building counts; the retained production faction controls unit variants.
/// The original temporary status lists are overwritten by the catalog
/// consumer before display, so this query exposes their gameplay result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CatalogAvailability {
    /// The entity, resource, or operation type.
    pub kind: BuildingKind,
    /// The house that owns or controls the entity.
    pub owner: House,
    /// The faction stored for this catalog availability.
    pub faction: House,
    /// The selected stored for this catalog availability.
    pub selected: House,
    /// The technology stored for this catalog availability.
    pub technology: u8,
    /// The owned stored for this catalog availability.
    pub owned: u32,
    /// The counts stored for this catalog availability.
    pub counts: [u16; 19],
    /// The upgrade stored for this catalog availability.
    pub upgrade: u8,
    /// Whether limited applies to this catalog availability.
    pub limited: bool,
}

/// Obtain the availability mask for the catalog.
///
/// - `catalog` The catalog of field and structure types.
/// - `query` The query used by this operation.
///
/// Returns the availability mask.
pub fn availability_mask(catalog: &TypeCatalog, query: CatalogAvailability) -> u32 {
    let CatalogAvailability {
        kind,
        owner: h,
        faction,
        selected,
        technology: tech,
        owned,
        counts,
        upgrade,
        limited,
    } = query;
    let k = kind.id();
    if k == 11 {
        return u32::MAX;
    }
    if k == 8 {
        let mut mask = 0u32;
        for (i, v) in catalog.buildings.iter().enumerate() {
            let mut min = v.stats.minimum_technology;
            let mut prereq = v.stats.prerequisites;
            if i == 7 && h == House::Harkonnen && tech >= 1 {
                prereq &= !(1 << 10);
                min = 2
            }
            if h != House::Harkonnen && i == 3 {
                min = 2
            }
            if h == selected && owned & prereq != prereq {
                continue;
            }
            if matches!(i, 4 | 6)
                || i == 7 && selected == House::Ordos
                || i16::from(tech) < min - 1
                || v.stats.house_mask & (1 << h.id()) == 0
            {
                continue;
            }
            if i16::from(v.stats.required_upgrade) <= i16::from(upgrade) || h != selected {
                mask |= 1 << i
            }
        }
        mask |= 2;
        if limited {
            mask &= 0x4002
        } else if mask & 0x804 != 0 {
            if counts[2] != 0 {
                mask &= !(1 << 2)
            }
            if counts[11] != 0 {
                mask &= !(1 << 11)
            }
        }
        return mask;
    }
    if matches!(k, 3..=5) {
        let mut mask = 0u32;
        if k == 5 {
            if (4..=8).contains(&tech) {
                mask |= 1;
                if tech >= 6 && upgrade != 0 {
                    mask |= 2
                }
            }
        } else {
            if k == 4 {
                if (3..=8).contains(&tech) {
                    if tech >= 6 {
                        mask |= 1 << 10;
                        if owned & 32 != 0 {
                            mask |= match faction {
                                House::Harkonnen => 1 << 11,
                                House::Atreides => 1 << 12,
                                House::Ordos => 1 << 8,
                                House::Sardaukar => match selected {
                                    House::Harkonnen => 1 << 12,
                                    House::Atreides => 1 << 11,
                                    House::Ordos => (1 << 12) | (1 << 11),
                                    _ => 0,
                                },
                                _ => 0,
                            }
                        }
                    }
                    if tech >= 5 && upgrade >= 3 {
                        mask |= 1 << 10
                    }
                    if tech >= 4 && upgrade >= 2 && faction != House::Ordos {
                        mask |= 1 << 7
                    }
                    if upgrade >= 1 {
                        mask |= 1 << 17
                    }
                    mask |= (1 << 16) | (1 << 9);
                }
                mask |= 1 << 15;
            }
            if (1..=8).contains(&tech) {
                if tech != 1 && upgrade >= 1 {
                    mask |= 1 << 15
                }
                mask |= match faction {
                    House::Atreides | House::Sardaukar => 1 << 13,
                    House::Ordos => 1 << 14,
                    _ => 0,
                }
            }
            if owned & 0x40000 == 0 {
                mask &= 0xfffdf97f
            }
        }
        return mask;
    }
    if matches!(k, 7 | 10) {
        let mut mask = 0;
        for c in catalog.buildings[k].products.into_iter().flatten() {
            let c = if c == 13 && faction == House::Ordos {
                14
            } else {
                c
            };
            let v = &catalog.fields[usize::from(c)].stats;
            if owned & v.prerequisites != v.prerequisites || v.house_mask & (1 << faction.id()) == 0
            {
                continue;
            }
            let mut req = v.required_upgrade;
            if h == House::Ordos {
                if k == 10 && c == 5 {
                    req = 9
                }
                if k == 7 && c == 2 {
                    req = 0
                }
            }
            if i16::from(req) <= i16::from(upgrade) {
                mask |= 1 << c
            }
        }
        return mask;
    }
    0
}
/// Mask the for.
///
/// - `catalog` The catalog of field and structure types.
/// - `b` The second operand.
/// - `selected` The selected used by this operation.
/// - `tech` The tech used by this operation.
/// - `owned` The owned used by this operation.
/// - `counts` The counts used by this operation.
/// - `limited` Whether limited applies to this operation.
///
/// Returns the for.
fn mask_for(
    catalog: &TypeCatalog,
    b: &Building,
    selected: House,
    tech: u8,
    owned: u32,
    counts: [u16; 19],
    limited: bool,
) -> u32 {
    availability_mask(
        catalog,
        CatalogAvailability {
            kind: b.kind,
            owner: b.owner,
            faction: b.construction.faction,
            selected,
            technology: tech,
            owned,
            counts,
            upgrade: b.construction.upgrade_level,
            limited,
        },
    )
}

fn has_outpost(owned: u32) -> bool {
    owned & (1 << 18) != 0
}

fn yard_upgrade_ready(catalog: &TypeCatalog, owned: u32) -> bool {
    // The rocket turret defines the yard requirements. WOR also needs barracks.
    let required = catalog.buildings[16].stats.prerequisites;
    owned & required == required
}

/// Stock upgrade eligibility depends on the retained faction, not the
/// current owner of a captured factory.
///
/// - `catalog` The catalog of field and structure types.
/// - `rules` The world rules that govern this operation.
/// - `kind` The entity, resource, or operation type.
/// - `faction` The faction used by this operation.
/// - `level` The level used by this operation.
/// - `tech` The tech used by this operation.
/// - `owned` The owned used by this operation.
///
/// Returns whether the upgrade eligible test or action succeeded.
pub fn upgrade_eligible(
    catalog: &TypeCatalog,
    rules: &WorldRules,
    kind: BuildingKind,
    faction: House,
    level: u8,
    tech: u8,
    owned: u32,
) -> bool {
    let k = kind.id();
    if k == 5 && faction == House::Harkonnen {
        return false;
    }
    if k == 4 && faction == House::Ordos {
        if tech == 5 {
            return true;
        }
        if tech > 5 || level == 1 && u16::from(tech) < rules.buildings[k].upgrade_levels[2] {
            return false;
        }
    }
    let needed = rules.buildings[k]
        .upgrade_levels
        .get(usize::from(level))
        .copied()
        .unwrap_or(0);
    if needed == 0 || needed > u16::from(tech) + 1 {
        return k == 7 && faction == House::Harkonnen && level == 0 && tech >= 3;
    }
    if k == 8 {
        return yard_upgrade_ready(catalog, owned);
    }
    !(k == 10 && faction == House::Atreides && level == 1
        || k == 4 && faction == House::Ordos && tech >= 7)
}
/// Check whether the catalog can upgrade.
///
/// - `catalog` The catalog of field and structure types.
/// - `rules` The world rules that govern this operation.
/// - `b` The second operand.
/// - `tech` The tech used by this operation.
/// - `owned` The owned used by this operation.
///
/// Returns true when the catalog can upgrade.
fn can_upgrade(
    catalog: &TypeCatalog,
    rules: &WorldRules,
    b: &Building,
    tech: u8,
    owned: u32,
) -> bool {
    upgrade_eligible(
        catalog,
        rules,
        b.kind,
        b.construction.faction,
        b.construction.upgrade_level,
        tech,
        owned,
    )
}

/// Source 010D9E: current production kind, faction and available
/// technology select the default child independently of the grid sort.
///
/// - `kind` The entity, resource, or operation type.
/// - `owner` The house that owns or controls the entity.
/// - `faction` The faction used by this operation.
/// - `level` The level used by this operation.
/// - `owned` The owned used by this operation.
///
/// Returns the factory default.
pub fn factory_default(kind: usize, owner: House, faction: House, level: u8, owned: u32) -> u16 {
    match kind {
        3 => {
            if level == 1 {
                16
            } else {
                15
            }
        }
        4 => {
            if owned & (1 << 18) == 0 {
                16
            } else {
                match level {
                    1 if faction != House::Ordos => 7,
                    1 | 2 => 10,
                    _ => 17,
                }
            }
        }
        5 => u16::from(owner != House::Harkonnen),
        7 => 3,
        10 => {
            if owner == House::Ordos && level == 1 {
                5
            } else {
                2
            }
        }
        _ => 0,
    }
}
/// Obtain the default choice for the catalog.
///
/// - `b` The second operand.
/// - `owned` The owned used by this operation.
///
/// Returns the default choice.
fn default_choice(b: &Building, owned: u32) -> u16 {
    factory_default(
        b.kind.id(),
        b.owner,
        b.construction.faction,
        b.construction.upgrade_level,
        owned,
    )
}

/// 0293C4 adjusts the already reserved map product before the actual
/// placement. The constructor/scenario path must not perform this
/// selected-house conversion. Technology is the zero-based campaign level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedDefaults {
    /// The entity, resource, or operation type.
    pub kind: crate::mission::BuildingKind,
    /// The upgrade stored for this placed defaults.
    pub upgrade: u8,
    /// Whether choose factory default applies to this placed defaults.
    pub choose_factory_default: bool,
}
/// Obtain the placed defaults for the catalog.
///
/// - `kind` The entity, resource, or operation type.
/// - `selected` The selected used by this operation.
/// - `tech` The tech used by this operation.
/// - `initial` The initial used by this operation.
///
/// Returns the placed defaults.
pub fn placed_defaults(
    kind: crate::mission::BuildingKind,
    selected: House,
    tech: u8,
    initial: u8,
) -> PlacedDefaults {
    let mut out = PlacedDefaults {
        kind,
        upgrade: initial,
        choose_factory_default: false,
    };
    match kind.id() {
        3 => {
            out.choose_factory_default = true;
            match tech {
                3 => out.upgrade = 1,
                4..=8 => {
                    out.kind = crate::mission::BuildingKind::from_id(4).expect("heavy factory");
                    out.upgrade = initial
                        + match tech {
                            4 => 0,
                            5 => 1,
                            6 => 1 + u8::from(selected != House::Ordos),
                            _ => {
                                1 + u8::from(selected != House::Ordos)
                                    + u8::from(selected == House::Atreides)
                            }
                        };
                }
                _ => {}
            }
        }
        5 => {
            out.choose_factory_default = true;
            if matches!(tech, 7 | 8) && selected != House::Harkonnen {
                out.upgrade += 1;
            }
        }
        8 => out.upgrade = u8::from(matches!(tech, 7 | 8)),
        _ => {}
    }
    out
}

/// E580's base constructor precedes catalog selection and enemy upgrades.
///
/// - `kind` The entity, resource, or operation type.
/// - `owner` The house that owns or controls the entity.
///
/// Returns the base constructor upgrade.
pub(super) fn base_constructor_upgrade(kind: BuildingKind, owner: House) -> u8 {
    u8::from(kind.id() == 3 && owner == House::Harkonnen)
}

/// Enemy constructor transform. Threshold misses retain the previous level;
/// non-producer branches explicitly reset it. Faction is independent of
/// ownership, even though a newly constructed building starts with both equal.
///
/// - `kind` The entity, resource, or operation type.
/// - `faction` The faction used by this operation.
/// - `tech` The tech used by this operation.
/// - `prior` The prior used by this operation.
///
/// Returns the enemy upgrade level.
pub fn enemy_upgrade_level(kind: BuildingKind, faction: House, tech: u8, prior: u8) -> u8 {
    match kind.id() {
        3 if tech >= 2 => 1,
        4 if (3..=8).contains(&tech) => (tech - 2).min(3),
        5 if tech >= 6 && faction != House::Harkonnen => 1,
        7 if (tech >= 5 && faction == House::Ordos)
            || (tech >= 3 && faction == House::Harkonnen) =>
        {
            1
        }
        8 if tech >= 5 => 1,
        10 if tech != 0 => 1,
        3 | 4 | 5 | 7 | 8 | 10 => prior,
        _ => 0,
    }
}

/// FA84's first-choice request retains the old value for non-producers;
/// an empty producer catalog stores zero, and Starport has no first product.
///
/// - `catalog` The catalog of field and structure types.
/// - `kind` The entity, resource, or operation type.
/// - `mask` The bit mask used to select active bits.
/// - `prior` The prior used by this operation.
///
/// Returns the first catalog choice.
pub(super) fn first_catalog_choice(
    catalog: &TypeCatalog,
    kind: BuildingKind,
    mask: u32,
    prior: u16,
) -> u16 {
    if catalog.buildings[kind.id()].stats.flags & 2 == 0 {
        prior
    } else if mask == 0 {
        0
    } else if kind.id() == 11 {
        0xfffe
    } else {
        mask.trailing_zeros() as u16
    }
}

/// E6CC assigns a palace's special product before publishing the footprint.
/// Owners without a source palace branch retain their constructor choice.
///
/// - `rules` The world rules that govern this operation.
/// - `kind` The entity, resource, or operation type.
/// - `owner` The house that owns or controls the entity.
/// - `prior` The prior used by this operation.
///
/// Returns the placed constructor choice.
pub(in crate::world) fn placed_constructor_choice(
    rules: &WorldRules,
    kind: BuildingKind,
    owner: House,
    prior: u16,
) -> u16 {
    if kind.id() == 2
        && matches!(
            owner,
            House::Harkonnen | House::Atreides | House::Ordos | House::Sardaukar
        )
    {
        rules.palace_weapon[owner.id()].field_kind()
    } else {
        prior
    }
}

// Campaign stage skips can assume an already upgraded factory. Network
// construction starts at zero, including the Ordos heavy factory.
fn network_upgrade(
    catalog: &TypeCatalog,
    rules: &WorldRules,
    kind: BuildingKind,
    faction: House,
    level: u8,
    owned: u32,
) -> bool {
    let k = kind.id();
    if !has_outpost(owned) || (k == 8 && !yard_upgrade_ready(catalog, owned)) {
        return false;
    }
    // Keep house exceptions even when the mission thresholds are ignored.
    match (k, faction, level) {
        (5, House::Harkonnen, _) | (10, House::Atreides, 1..) => false,
        (7, House::Harkonnen, 0) => true,
        _ => rules.buildings[k]
            .upgrade_levels
            .get(usize::from(level))
            .is_some_and(|&v| v != 0),
    }
}

impl World {
    /// E580 initializes a reserved building before the placement changes
    /// the infrastructure. The enemy upgrade transform follows the initial
    /// choice, not the other way around.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the deferred structure.
    pub(super) fn deferred_structure(
        &self,
        assets: &GameAssets,
        owner: House,
        kind: BuildingKind,
    ) -> super::DeferredStructure {
        self.constructor_state(&assets.catalog, &assets.world_rules, owner, kind)
    }

    /// Scenario and live E580 share this snapshot. The current owner's
    /// infrastructure is observed before the new footprint publishes its bit.
    ///
    /// - `catalog` The catalog of field and structure types.
    /// - `rules` The world rules that govern this operation.
    /// - `owner` The house that owns or controls the entity.
    /// - `kind` The entity, resource, or operation type.
    ///
    /// Returns the constructor state.
    pub(in crate::world) fn constructor_state(
        &self,
        catalog: &TypeCatalog,
        rules: &WorldRules,
        owner: House,
        kind: BuildingKind,
    ) -> super::DeferredStructure {
        let tech = self.mission.stage.saturating_sub(1);
        let base = if self.skirmish.is_some() {
            0
        } else {
            base_constructor_upgrade(kind, owner)
        };
        let owned = self.houses[owner.id()].technology;
        let mask = availability_mask(
            catalog,
            CatalogAvailability {
                kind,
                owner,
                faction: owner,
                selected: self.issuer_house(owner),
                technology: tech,
                owned,
                counts: self.building_counts(owner),
                upgrade: base,
                limited: false,
            },
        );
        super::DeferredStructure {
            choice: first_catalog_choice(catalog, kind, mask, 0xffff),
            admission: None,
            identity: None,
            upgrade_available: self.manual_owner(owner)
                && catalog.buildings[kind.id()].stats.flags & 2 != 0
                && if self.skirmish.is_some() {
                    network_upgrade(catalog, rules, kind, owner, base, owned)
                } else {
                    upgrade_eligible(catalog, rules, kind, owner, base, tech, owned)
                },
            upgrade_level: if self.skirmish.is_some() || self.manual_owner(owner) {
                base
            } else {
                enemy_upgrade_level(kind, owner, tech, base)
            },
        }
    }

    /// Retained per-type counts used by BUILD and by northern edge impacts.
    ///
    /// - `h` The h used by this operation.
    ///
    /// Returns the building counts values in the order shown by the signature.
    pub fn building_counts(&self, h: House) -> [u16; 19] {
        let mut counts = self.building_count_adjustments[h.id()];
        for b in self
            .buildings
            .iter()
            .filter(|b| b.allocated() && b.owner == h)
        {
            let count = &mut counts[b.kind.id()];
            *count = count.wrapping_add(1);
        }
        for kind in [0, 1, 14] {
            let kind = BuildingKind::from_id(kind).expect("terrain product");
            counts[kind.id()] = self.terrain_type_count(h, kind).expect("terrain count");
        }
        counts.map(u16::from)
    }
    /// Obtain the production mask for the mission world.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the production mask if it is available.
    pub fn production_mask(&self, assets: &GameAssets, id: BuildingId) -> Option<u32> {
        let b = self.building(id)?;
        let mut mask = mask_for(
            &assets.catalog,
            b,
            self.issuer_house(b.owner),
            self.mission.stage.saturating_sub(1),
            self.houses[b.owner.id()].technology,
            self.building_counts(b.owner),
            // The source yard reads its last BUILD restriction, which
            // can lag a reservation or release until the next visit.
            b.construction.restriction.is_some(),
        );
        // The late campaign grants siege tanks directly. In multiplayer
        // the last heavy factory upgrade must still unlock them.
        if self.mission.map_id == crate::world::skirmish::NETWORK_MAP
            && b.kind.id() == 4
            && b.construction.upgrade_level < 3
        {
            mask &= !(1 << 10);
        }
        Some(mask)
    }
    /// Check whether the mission world can upgrade building.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns true when the mission world can upgrade building.
    pub fn can_upgrade_building(&self, assets: &GameAssets, id: BuildingId) -> bool {
        self.building(id).is_some_and(|b| {
            if self.skirmish.is_some() {
                return !b.destroying
                    && network_upgrade(
                        &assets.catalog,
                        &assets.world_rules,
                        b.kind,
                        b.construction.faction,
                        b.construction.upgrade_level,
                        self.houses[b.owner.id()].technology,
                    );
            }
            !b.destroying
                && can_upgrade(
                    &assets.catalog,
                    &assets.world_rules,
                    b,
                    self.mission.stage.saturating_sub(1),
                    self.houses[b.construction.faction.id()].technology,
                )
        })
    }
    /// Source FA84 full catalog: an upgrade is exposed only when the
    /// high-tech prerequisite is present and the child is eligible.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the panel upgrade product if it is available.
    pub fn panel_upgrade_product(&self, assets: &GameAssets, id: BuildingId) -> Option<u16> {
        let b = self.building(id)?;
        if self.mission.map_id == crate::world::skirmish::NETWORK_MAP {
            // The seat has only the eligibility bit disclosed by the host.
            let eligible = if self.skirmish.is_some() {
                self.can_upgrade_building(assets, id)
            } else {
                b.construction.upgrade_available
            };
            return eligible.then(|| {
                if b.kind.id() == 8 {
                    16
                } else {
                    factory_default(
                        b.kind.id(),
                        b.owner,
                        b.construction.faction,
                        b.construction.upgrade_level,
                        u32::MAX,
                    )
                }
            });
        }
        let owned = self.houses[b.owner.id()].technology;
        let mask = self.production_mask(assets, id)?;
        if !has_outpost(owned)
            || mask == 0
            || b.kind.id() == 11
            || b.construction.faction == House::Sardaukar
            || (b.kind.id() == 5 && b.owner == House::Harkonnen)
            || b.health > assets.catalog.buildings[b.kind.id()].stats.max_health
            || !self.can_upgrade_building(assets, id)
        {
            return None;
        }
        if b.kind.id() == 8 {
            Some(16)
        } else {
            let child = self.default_product(id)?;
            (mask & (1 << child) == 0).then_some(child)
        }
    }
    /// Obtain the default product for the mission world.
    ///
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns the default product if it is available.
    pub fn default_product(&self, id: BuildingId) -> Option<u16> {
        let b = self.building(id)?;
        Some(default_choice(
            b,
            self.houses[b.construction.faction.id()].technology,
        ))
    }
    /// Source AI selection consumes RNG only for reached set bits.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    /// - `rng` The random number generator from which to draw.
    ///
    /// Returns the AI product if it is available.
    pub fn ai_product(
        &self,
        assets: &GameAssets,
        id: BuildingId,
        rng: &mut GameRandom,
    ) -> Option<u16> {
        let b = self.building(id)?;
        // Starport is a market command, not a field producer. Its
        // all-bits source selector is serviced separately by the AI tail.
        if b.kind.id() == 11 {
            return None;
        }
        let mut mask = self.production_mask(assets, id)?;
        if b.kind.id() == 8 {
            return self.rebuild_orders[b.owner.id()]
                .iter()
                .flatten()
                .map(|r| r.kind.id() as u16)
                .find(|&k| k != 0 && mask & (1 << k) != 0);
        }
        if b.kind.id() == 5
            && self.units.iter().any(|u| {
                u.allocated() && u.position().is_some() && u.owner == b.owner && u.kind.id() == 0
            })
        {
            mask &= !1
        }
        if b.kind.id() == 4 {
            mask &= 0xfffcffff
        }
        let mut best = None;
        for k in 0..27u16 {
            if mask & (1 << k) == 0 {
                continue;
            }
            if rng.next_byte() & 3 == 0 {
                return Some(k);
            }
            if best.is_none_or(|v: u16| {
                assets.world_rules.fields[usize::from(k)].production_weight
                    > assets.world_rules.fields[usize::from(v)].production_weight
            }) {
                best = Some(k)
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fixtures;

    #[test]
    fn converted_factories_apply_the_faction_upgrade_and_choose_the_matching_default() {
        for (house, tech, kind, level, choice) in [
            (House::Atreides, 3, 3, 1, 16),
            (House::Atreides, 4, 4, 0, 17),
            (House::Atreides, 5, 4, 1, 7),
            (House::Atreides, 6, 4, 2, 10),
            (House::Atreides, 7, 4, 3, 17),
            (House::Harkonnen, 7, 4, 2, 10),
            (House::Ordos, 6, 4, 1, 10),
            (House::Ordos, 8, 4, 1, 10),
        ] {
            let defaults = placed_defaults(BuildingKind::from_id(3).unwrap(), house, tech, 0);
            assert!(defaults.choose_factory_default);
            assert_eq!((defaults.kind.id(), defaults.upgrade), (kind, level));
            assert_eq!(factory_default(kind, house, house, level, 1 << 18), choice);
        }
        assert_eq!(
            factory_default(3, House::Atreides, House::Atreides, 0, 0),
            15
        );
        assert_eq!(factory_default(4, House::Ordos, House::Harkonnen, 1, 0), 16);
        assert_eq!(
            factory_default(5, House::Harkonnen, House::Harkonnen, 0, 0),
            0
        );
        assert_eq!(factory_default(5, House::Ordos, House::Ordos, 0, 0), 1);
        assert_eq!(
            factory_default(7, House::Harkonnen, House::Harkonnen, 0, 0),
            3
        );
        assert_eq!(factory_default(10, House::Ordos, House::Ordos, 1, 0), 5);
        assert_eq!(
            factory_default(10, House::Atreides, House::Atreides, 1, 0),
            2
        );
        assert_eq!(
            factory_default(9, House::Atreides, House::Atreides, 0, 0),
            0
        );

        let refinery = BuildingKind::from_id(5).unwrap();
        let defaults = placed_defaults(refinery, House::Ordos, 7, 1);
        assert_eq!(
            (
                defaults.kind,
                defaults.upgrade,
                defaults.choose_factory_default
            ),
            (refinery, 2, true)
        );
        let untouched = placed_defaults(refinery, House::Harkonnen, 8, 2);
        assert_eq!(untouched.upgrade, 2);
        assert!(untouched.choose_factory_default);
        let yard = BuildingKind::from_id(8).unwrap();
        assert_eq!(placed_defaults(yard, House::Atreides, 6, 1).upgrade, 0);
        let factory = BuildingKind::from_id(3).unwrap();
        let defaults = placed_defaults(factory, House::Atreides, 2, 0);
        assert_eq!((defaults.kind, defaults.upgrade), (factory, 0));
    }

    #[test]
    fn factory_upgrade_eligibility_distinguishes_retained_factions_and_technology() {
        let mut assets = test_fixtures::assets();
        assets.world_rules.buildings[4].upgrade_levels = [3, 4, 7];
        assets.world_rules.buildings[5].upgrade_levels = [1, 2, 3];
        for (kind, faction, level, tech, eligible) in [
            (4, House::Ordos, 0, 5, true),
            (4, House::Ordos, 1, 4, false),
            (4, House::Ordos, 1, 6, false),
            (4, House::Atreides, 1, 4, true),
            (5, House::Harkonnen, 0, 8, false),
            (5, House::Atreides, 0, 8, true),
            (7, House::Harkonnen, 0, 2, false),
            (7, House::Harkonnen, 0, 3, true),
        ] {
            assert_eq!(
                upgrade_eligible(
                    &assets.catalog,
                    &assets.world_rules,
                    BuildingKind::from_id(kind).unwrap(),
                    faction,
                    level,
                    tech,
                    0,
                ),
                eligible
            );
        }
    }

    #[test]
    fn barracks_catalog_uses_retained_prerequisites_and_the_ordos_overrides() {
        let mut assets = test_fixtures::assets();
        assets.catalog.buildings[7].products[0..3].copy_from_slice(&[Some(2), Some(3), Some(13)]);
        assets.catalog.buildings[7].products[3..].fill(None);
        assets.catalog.buildings[10].products[0..2].copy_from_slice(&[Some(5), Some(13)]);
        assets.catalog.buildings[10].products[2..].fill(None);
        assets.catalog.fields[2].stats.required_upgrade = 7;
        assets.catalog.fields[3].stats.prerequisites = 1 << 18;
        assets.catalog.fields[14].stats.prerequisites = 1 << 9;
        let mut query = CatalogAvailability {
            kind: BuildingKind::from_id(7).unwrap(),
            owner: House::Ordos,
            faction: House::Ordos,
            selected: House::Ordos,
            technology: 7,
            owned: 0,
            counts: [0; 19],
            upgrade: 0,
            limited: false,
        };
        assert_eq!(availability_mask(&assets.catalog, query), 1 << 2);
        query.owned = (1 << 9) | (1 << 18);
        assert_eq!(
            availability_mask(&assets.catalog, query),
            (1 << 2) | (1 << 3) | (1 << 14)
        );
        query.kind = BuildingKind::from_id(10).unwrap();
        assert_eq!(availability_mask(&assets.catalog, query), 1 << 14);
        query.upgrade = 9;
        assert_eq!(
            availability_mask(&assets.catalog, query),
            (1 << 5) | (1 << 14)
        );
    }

    #[test]
    fn captured_factory_catalog_keeps_its_faction_but_uses_the_selected_house_for_sardaukar() {
        let assets = test_fixtures::assets();
        let mut query = CatalogAvailability {
            kind: BuildingKind::from_id(4).unwrap(),
            owner: House::Atreides,
            faction: House::Atreides,
            selected: House::Atreides,
            technology: 7,
            owned: (1 << 5) | (1 << 18),
            counts: [0; 19],
            upgrade: 3,
            limited: false,
        };
        let mask = |kinds: &[u32]| kinds.iter().fold(0, |set, id| set | (1 << id));
        let normal_products = mask(&[9, 10, 15, 16, 17]);
        for (faction, selected, extra) in [
            (House::Atreides, House::Atreides, &[7, 12, 13][..]),
            (House::Harkonnen, House::Harkonnen, &[7, 11][..]),
            (House::Ordos, House::Harkonnen, &[8, 14][..]),
            (House::Sardaukar, House::Atreides, &[7, 11, 13][..]),
            (House::Sardaukar, House::Harkonnen, &[7, 12, 13][..]),
            (House::Sardaukar, House::Ordos, &[7, 11, 12, 13][..]),
            (House::Sardaukar, House::Fremen, &[7, 13][..]),
            (House::Mercenary, House::Atreides, &[7][..]),
        ] {
            query.faction = faction;
            query.selected = selected;
            assert_eq!(
                availability_mask(&assets.catalog, query),
                normal_products | mask(extra)
            );
        }
        query.technology = 9;
        assert_eq!(availability_mask(&assets.catalog, query), 1 << 15);
        query.kind = BuildingKind::from_id(5).unwrap();
        query.technology = 3;
        assert_eq!(availability_mask(&assets.catalog, query), 0);
        query.technology = 6;
        assert_eq!(availability_mask(&assets.catalog, query), mask(&[0, 1]));
    }

    #[test]
    fn yard_catalog_respects_active_special_building_counts_and_recent_capacity_restriction() {
        let mut assets = test_fixtures::assets();
        assets.catalog.buildings[7].stats.prerequisites = 1 << 10;
        let mut query = CatalogAvailability {
            kind: BuildingKind::from_id(8).unwrap(),
            owner: House::Harkonnen,
            faction: House::Harkonnen,
            selected: House::Harkonnen,
            technology: 5,
            owned: 0,
            counts: [0; 19],
            upgrade: 0,
            limited: false,
        };
        let base = availability_mask(&assets.catalog, query);
        let special = (1 << 2) | (1 << 11);
        assert_eq!(base & special, special);
        assert_ne!(base & (1 << 7), 0);
        query.counts[2] = 1;
        query.counts[11] = 1;
        assert_eq!(availability_mask(&assets.catalog, query), base & !special);
        query.limited = true;
        assert_eq!(
            availability_mask(&assets.catalog, query),
            (1 << 1) | (1 << 14)
        );
        assert_eq!(placed_defaults(query.kind, query.owner, 8, 0).upgrade, 1);
    }

    #[test]
    fn an_aircraft_upgrade_exposes_the_next_product_and_ai_avoids_duplicate_carryalls() {
        use crate::{
            mission::{
                Cell, FieldKind, Heading, HealthRatio, MissionDefinition, Setup, StructureMode,
                StructureSpawn,
            },
            world::UnitLocation,
        };

        let mut assets = test_fixtures::assets();
        let owner = House::Atreides;
        assets.world_rules.buildings[5].upgrade_levels = [3, 0, 0];
        assets.world_rules.buildings[8].upgrade_levels = [3, 0, 0];
        assets.catalog.buildings[16].stats.prerequisites = 0;
        let origin = Cell { x: 36, y: 35 };
        let mut mission = MissionDefinition::from_assets(&assets, owner, 7).unwrap();
        mission.setup.push(Setup::Structure(StructureSpawn {
            owner,
            kind: BuildingKind::from_id(5).unwrap(),
            cell: origin,
            mode: StructureMode::FindOrCreate {
                scenario_id: 31,
                declared_health: HealthRatio::from_raw(256),
            },
        }));
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let factory = world.map.at(origin).building.unwrap();
        let yard = world.map.at(Cell { x: 27, y: 24 }).building.unwrap();
        world.houses[owner.id()].technology |= 1 << 18;
        world.buildings[factory.0].construction.upgrade_level = 0;
        world.buildings[yard.0].construction.upgrade_level = 0;
        assert_eq!(world.panel_upgrade_product(&assets, yard), Some(16));
        assert_eq!(world.panel_upgrade_product(&assets, factory), Some(1));
        let seed = GameRandom::new([0x55; 3]);
        let mut random = seed;
        assert_eq!(world.ai_product(&assets, factory, &mut random), Some(0));
        assert_ne!(random, seed);

        world
            .create_transport_actor(
                &assets,
                owner,
                FieldKind::from_id(0).unwrap(),
                UnitLocation::Deployed(crate::world::geometry::Position::center(origin)),
                Heading::from_byte(35),
                &mut random,
            )
            .unwrap()
            .unwrap();
        let current = random;
        assert_eq!(world.ai_product(&assets, factory, &mut random), None);
        assert_eq!(random, current);
        world.buildings[factory.0].construction.upgrade_level = 1;
        assert_eq!(world.panel_upgrade_product(&assets, factory), None);
        assert_eq!(world.ai_product(&assets, factory, &mut random), Some(1));
    }
}
