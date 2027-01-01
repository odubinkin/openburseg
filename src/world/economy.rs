//! Native house economy and mission result predicates.
use super::{rules::WorldRules, Building, Unit};
use crate::{
    catalog::TypeCatalog,
    mission::{HealthRatio, House, HouseSetup, MissionConditions},
};

/// Low-credit notice has an independent rest/show cadence. Only an
/// eligible credit-counter observation advances it; repainting never does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub struct CreditWarning {
    /// Whether armed applies to this credit warning.
    armed: bool,
    /// Whether detached applies to this credit warning.
    detached: bool,
    /// The rest stored for this credit warning.
    rest: i16,
    /// The show stored for this credit warning.
    show: i16,
    /// Whether visible applies to this credit warning.
    visible: bool,
}

impl Default for CreditWarning {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed credit warning.
    fn default() -> Self {
        Self {
            armed: false,
            detached: false,
            rest: -1,
            show: -1,
            visible: false,
        }
    }
}

impl CreditWarning {
    /// Check the visible condition for the credit warning.
    ///
    /// Returns whether the visible test or action succeeded.
    pub fn visible(self) -> bool {
        self.visible
    }

    /// Extended credit text replaces the update handle, leaving the
    /// resident notice at its current visibility until scenario entry.
    ///
    /// - `value` The value supplied for conversion or assignment.
    pub(super) fn credit_text_changed(&mut self, value: u32) {
        self.detached |= !(-9_999_999..=99_999_999).contains(&(value as i32));
    }

    /// 99A8 is called before the counter changes its displayed amount.
    /// A still-moving low balance leaves the existing notice untouched.
    ///
    /// - `displayed` The displayed used by this operation.
    /// - `balance` The balance used by this operation.
    /// - `elapsed` The number of elapsed ticks since the last observation.
    pub fn observe(&mut self, displayed: u32, balance: u32, elapsed: u16) {
        if self.detached {
            return;
        }
        if displayed >= 50 {
            *self = Self {
                armed: true,
                rest: 0,
                show: 90,
                ..Self::default()
            };
        } else if displayed == balance && self.armed {
            if self.rest >= 0 {
                self.rest = self.rest.wrapping_sub(elapsed as i16);
            } else {
                self.show = self.show.wrapping_sub(elapsed as i16);
                if self.show >= 0 {
                    self.visible = true;
                } else {
                    self.rest = 900;
                    self.show = 60;
                    self.visible = false;
                }
            }
        }
    }
}

/// The house state maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, save_derive::Save)]
pub struct HouseState {
    /// Whether active applies to this house state.
    pub active: bool,
    /// Whether human applies to this house state.
    pub human: bool,
    /// The current credit amount.
    pub credits: i32,
    /// The credit goal stored for this house state.
    pub credit_goal: u16,
    /// The unit limit stored for this house state.
    pub unit_limit: u16,
    /// Actual allocated actors, classified by permanent allegiance.
    pub unit_count: u16,
    /// Retained gameplay quota, separate from the live census. Scenario
    /// rebuild counts all actors; later constructors and releases count
    /// only qualifying field kinds. Capture changes the release owner,
    /// but does not rebalance this already-latched quota.
    pub quota_used: u16,
    /// Source owner pending replacement-harvester word.
    pub harvester_retry: u16,
    /// Source owner bit 4, distinct from the TEAM/BUILD automation gate.
    pub attacked: bool,
    /// Original +44 warning cooldown, decremented on HOUSE maintenance.
    pub attack_warning: u16,
    /// First-contact voice cooldown, independent of the building-attack warning.
    pub contact_warning: u16,
    /// The storage stored for this house state.
    pub storage: u32,
    /// The power produced stored for this house state.
    pub power_produced: u32,
    /// The power used stored for this house state.
    pub power_used: u32,
    /// Retained technology bits: explicit group refresh at initialization,
    /// demolition or menu entry, incremental updates on placement/capture/upgrade.
    pub technology: u32,
}
impl HouseState {
    /// Keep the usage and supply ratio in range for the original 16-bit gauges.
    pub(crate) fn power_gauge(&self) -> (u16, u16) {
        let scale = self
            .power_used
            .max(self.power_produced)
            .div_ceil(u32::from(u16::MAX))
            .max(1);
        (
            self.power_used.div_ceil(scale) as u16,
            self.power_produced.div_ceil(scale) as u16,
        )
    }

    /// The caller supplies the shared floor for the selected house, or zero.
    ///
    /// - `initial_floor` The initial floor for this update.
    pub fn cap_credits(&mut self, initial_floor: u32) {
        let cap = self.storage.max(initial_floor);
        self.credits = self.credits.min(cap.min(i32::MAX as u32) as i32);
    }

    /// Original periodic base upkeep, one credit plus one per 32 power.
    ///
    /// Returns the pay upkeep.
    pub fn pay_upkeep(&mut self) -> u32 {
        let debit = (1 + self.power_used / 32).min(self.credits.max(0) as u32);
        self.credits -= debit as i32;
        debit
    }
}

/// The scenario loader activates five houses in this order. Mercenary
/// is not activated by stock scenarios; it is last if explicitly present
/// in a custom world. Runtime combat does not remove empty houses.
const OWNER_ORDER: [House; 6] = [
    House::Harkonnen,
    House::Atreides,
    House::Ordos,
    House::Sardaukar,
    House::Fremen,
    House::Mercenary,
];

impl super::World {
    /// Typed active-house lookup, independent of the house's remaining
    /// units, credits or buildings.
    ///
    /// - `house` The house selected for this operation.
    ///
    /// Returns the active house if it is available.
    pub fn active_house(&self, house: House) -> Option<&HouseState> {
        let state = &self.houses[house.id()];
        state.active.then_some(state)
    }

    /// The compact owner roster in the source activation order.
    ///
    /// Returns an iterator over active houses.
    pub fn active_houses(&self) -> impl Iterator<Item = House> + '_ {
        OWNER_ORDER
            .into_iter()
            .filter(|&h| self.active_house(h).is_some())
    }

    /// Apply the HOUSE limit after updating this owner's floor.
    /// - `owner` House visited at the cap boundary.
    pub fn cap_house_credits(&mut self, owner: House) {
        let cap = self.credit_limit(owner, CreditVisit::House);
        let house = &mut self.houses[owner.id()];
        house.credits = house.credits.min(cap as i32);
    }

    /// Record a deposit without refreshing the HOUSE floor.
    /// - `owner` Refinery owner.
    /// - `income` Income for the current batch.
    /// - `rules` Live relation table for campaign totals.
    pub(super) fn deposit_spice(&mut self, owner: House, income: u16, rules: &WorldRules) {
        if let Some(net) = self.skirmish.as_mut() {
            net.income[owner.id()] += u64::from(income);
        } else {
            let selected = self.mission.house;
            let group = usize::from(!rules.related(selected, owner, selected));
            self.spice_income[group] = self.spice_income[group].wrapping_add(income).min(65000);
        }
        let cap = self.credit_limit(owner, CreditVisit::Deposit);
        let house = &mut self.houses[owner.id()];
        house.credits = (house.credits as u32)
            .wrapping_add(u32::from(income))
            .min(cap) as i32;
    }

    /// Read the current balance and storage at the owning boundary.
    /// - `owner` House receiving the cap.
    /// - `visit` Deposit or HOUSE scheduler visit.
    /// Returns the effective storage limit.
    fn credit_limit(&mut self, owner: House, visit: CreditVisit) -> u32 {
        let house = &self.houses[owner.id()];
        let floor = match &mut self.skirmish {
            Some(net) => {
                let floor = &mut net.floors[owner.id()];
                if matches!(visit, CreditVisit::House) {
                    if house.credits < 1000 {
                        *floor = 1000;
                    }
                    if house.storage > *floor {
                        *floor = 0;
                    }
                }
                *floor
            }
            None if matches!(visit, CreditVisit::Deposit) || owner == self.mission.house => {
                self.credit_floor
            }
            None => 0,
        };
        house.storage.max(floor).min(i32::MAX as u32)
    }
}

/// Distinct update times for storage and income.
enum CreditVisit {
    /// Read the retained floor for a refinery batch.
    Deposit,
    /// Refresh the floor before capping the balance.
    House,
}

/// Initialize the houses.
///
/// - `selected` The selected used by this operation.
/// - `setup` The setup used by this operation.
/// - `units` The units used by this operation.
/// - `buildings` The buildings used by this operation.
/// - `catalog` The catalog of field and structure types.
/// - `rules` The world rules that govern this operation.
/// - `harvester_requests` The harvester requests used by this operation.
///
/// Returns the houses values in the order shown by the signature.
pub(super) fn initialize_houses<'a>(
    selected: House,
    setup: &[Option<HouseSetup>; 6],
    units: impl IntoIterator<Item = &'a Unit>,
    buildings: impl IntoIterator<Item = &'a Building>,
    catalog: &TypeCatalog,
    rules: &WorldRules,
    harvester_requests: [u16; 6],
) -> [HouseState; 6] {
    let mut states = [HouseState::default(); 6];
    let mut limit_counts = [0u16; 6];
    // Campaign owner iteration begins in this order. Removing an empty
    // owner advances to the following position in the compacted collection.
    let mut active = OWNER_ORDER[..5].to_vec();
    for house in &active {
        states[house.id()].active = true;
        states[house.id()].harvester_retry = harvester_requests[house.id()];
    }
    for setup in setup.iter().flatten() {
        let h = &mut states[setup.house.id()];
        h.human = setup.human;
        h.credits = setup.initial_credits;
        h.credit_goal = setup.credit_goal;
        h.unit_limit = setup.unit_limit;
    }
    for u in units {
        states[u.owner.id()].unit_count += 1;
        // Final scenario roster rebuild counts every allocated field actor.
        states[u.owner.id()].quota_used += 1;
        if rules.fields[u.kind.id()].counts_towards_limit
            && catalog.fields[u.kind.id()].movement_class != 4
        {
            limit_counts[u.owner.id()] += 1;
        }
    }
    if states[selected.id()].unit_limit == 0 {
        states[selected.id()].unit_limit = 77u16.saturating_sub(
            active
                .iter()
                .filter(|&&h| !states[h.id()].human)
                .map(|h| states[h.id()].unit_limit)
                .sum::<u16>(),
        );
    }
    let mut i = 0;
    while i < active.len() {
        let h = active[i];
        if limit_counts[h.id()] == 0 {
            states[h.id()].active = false;
            active.remove(i);
        }
        i += 1;
    }
    let mut technology = [0u32; 2];
    for b in buildings {
        let def = &catalog.buildings[b.kind.id()];
        let h = &mut states[b.owner.id()];
        h.storage += u32::from(rules.buildings[b.kind.id()].storage);
        if def.power_consumption < 0 {
            let full = u32::from(def.power_consumption.unsigned_abs());
            // The stock initialization always sets buildings to full health.
            // Runtime damage scales generation by health, with a half-power floor.
            h.power_produced += if b.health >= def.stats.max_health {
                full
            } else {
                let ratio = u32::from(HealthRatio::scaled_fraction(def.stats.max_health, b.health))
                    .clamp(128, 255);
                (full * ratio + 80) / 256
            };
        } else {
            h.power_used += def.power_consumption as u32;
        }
        let group = usize::from(!rules.related(selected, b.owner, selected));
        technology[group] |= 1 << b.kind.id();
    }
    for mask in &mut technology {
        if *mask & (1 << 4) != 0 {
            *mask |= 1 << 3;
        }
    }
    for house in House::ALL {
        if states[house.id()].active {
            states[house.id()].technology = technology[usize::from(house != selected)];
            // The scenario terminator consumes one outstanding request
            // for each of the three campaign houses, when nonzero.
            if matches!(house, House::Harkonnen | House::Atreides | House::Ordos) {
                states[house.id()].harvester_retry =
                    states[house.id()].harvester_retry.saturating_sub(1);
            }
        }
    }
    states
}

/// The possible mission outcome values used by economy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, save_derive::Save)]
pub enum MissionOutcome {
    /// The running alternative for mission outcome.
    Running,
    /// The victory alternative for mission outcome.
    Victory,
    /// The defeat alternative for mission outcome.
    Defeat,
}

/// The outcome input used by the economy module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutcomeInput {
    /// The campaign mission number.
    pub stage: u8,
    /// The own buildings stored for this outcome input.
    pub own_buildings: usize,
    /// The other buildings stored for this outcome input.
    pub other_buildings: usize,
    /// The original checks the displayed credit count; None represents
    /// the uninitialized credit display rather than a numeric sentinel.
    pub displayed_credits: Option<u32>,
    /// The credit goal stored for this outcome input.
    pub credit_goal: u16,
    /// The number of elapsed logical ticks.
    pub elapsed_ticks: u64,
    /// The deadline stored for this outcome input.
    pub deadline: u64,
}

/// Source ending gate followed by victory predicate, independent of
/// presentation, audio and campaign transitions.
///
/// - `conditions` The conditions used by this operation.
/// - `input` The input to interpret or dispatch.
///
/// Returns the outcome.
pub fn outcome(conditions: MissionConditions, input: OutcomeInput) -> MissionOutcome {
    let first = input.stage == 1;
    let goal = input
        .displayed_credits
        .is_some_and(|c| c >= u32::from(input.credit_goal));
    let end = input.own_buildings == 0
        || (input.other_buildings == 0 && !first)
        || (conditions.ending_flags & 4 != 0 && goal);
    if !end {
        return MissionOutcome::Running;
    }
    let flags = conditions.victory_flags;
    let mut win =
        flags & 3 != 0 && input.own_buildings > 0 && (first || input.other_buildings == 0);
    win |= flags & 4 != 0 && goal;
    if flags & 8 != 0 {
        win &= input.elapsed_ticks < input.deadline;
    }
    if win {
        MissionOutcome::Victory
    } else {
        MissionOutcome::Defeat
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stable_low_balance_repeats_the_warning_until_credit_text_detaches() {
        let mut warning = CreditWarning::default();
        warning.observe(80, 80, 1);
        warning.observe(45, 40, 100);
        assert!(!warning.visible());
        warning.observe(40, 40, 1);
        assert!(!warning.visible());
        warning.observe(40, 40, 90);
        assert!(warning.visible());
        warning.observe(40, 40, 1);
        assert!(!warning.visible());
        warning.observe(40, 40, 900);
        warning.observe(40, 40, 1);
        warning.observe(40, 40, 60);
        assert!(warning.visible());

        warning.credit_text_changed(100_000_000);
        warning.observe(0, 0, 300);
        assert!(warning.visible());
        warning.observe(200, 200, 3);
        assert!(warning.visible());
    }

    #[test]
    fn house_initialization_scales_damaged_generation_with_a_half_power_floor() {
        use crate::{mission::Cell, test_fixtures, world::World};

        let mut assets = test_fixtures::assets();
        let owner = House::Atreides;
        let world = World::from_assets(&assets, owner, 5).unwrap();
        let cell = Cell { x: 30, y: 27 };
        let power = world.map.at(cell).building.unwrap();
        let mut building = world.building(power).unwrap().clone();
        let kind = &mut assets.catalog.buildings[building.kind.id()];
        kind.power_consumption = -96;
        kind.stats.max_health = 256;
        for (health, expected) in [(256, 96), (192, 72), (64, 48)] {
            building.health = health;
            let states = initialize_houses(
                owner,
                &[None; 6],
                world.units(),
                std::slice::from_ref(&building),
                &assets.catalog,
                &assets.world_rules,
                [3; 6],
            );
            assert_eq!(states[owner.id()].power_produced, expected);
            assert_eq!(states[owner.id()].power_used, 0);
            assert_eq!(states[owner.id()].harvester_retry, 2);
        }
    }

    #[test]
    fn elimination_respects_first_mission_and_player_survival() {
        let conditions = MissionConditions {
            victory_flags: 1,
            ending_flags: 0,
        };
        let mut input = OutcomeInput {
            stage: 1,
            own_buildings: 1,
            other_buildings: 0,
            displayed_credits: None,
            credit_goal: 100,
            elapsed_ticks: 50,
            deadline: 100,
        };
        assert_eq!(outcome(conditions, input), MissionOutcome::Running);
        input.stage = 2;
        assert_eq!(outcome(conditions, input), MissionOutcome::Victory);
        input.own_buildings = 0;
        assert_eq!(outcome(conditions, input), MissionOutcome::Defeat);
        input.other_buildings = 1;
        assert_eq!(outcome(conditions, input), MissionOutcome::Defeat);
    }

    #[test]
    fn credit_goal_requires_initialized_display_and_honors_exact_deadline() {
        let conditions = MissionConditions {
            victory_flags: 4 | 8,
            ending_flags: 4,
        };
        let mut input = OutcomeInput {
            stage: 1,
            own_buildings: 1,
            other_buildings: 1,
            displayed_credits: None,
            credit_goal: 100,
            elapsed_ticks: 99,
            deadline: 100,
        };
        assert_eq!(outcome(conditions, input), MissionOutcome::Running);
        input.displayed_credits = Some(99);
        assert_eq!(outcome(conditions, input), MissionOutcome::Running);
        input.displayed_credits = Some(100);
        assert_eq!(outcome(conditions, input), MissionOutcome::Victory);
        input.elapsed_ticks = 100;
        assert_eq!(outcome(conditions, input), MissionOutcome::Defeat);

        let untimed = MissionConditions {
            victory_flags: 4,
            ..conditions
        };
        assert_eq!(outcome(untimed, input), MissionOutcome::Victory);
        let no_credit_ending = MissionConditions {
            ending_flags: 0,
            ..untimed
        };
        assert_eq!(outcome(no_credit_ending, input), MissionOutcome::Running);
    }

    #[test]
    fn house_upkeep_and_credit_caps() {
        let mut state = HouseState {
            human: true,
            credits: 3000,
            storage: 1005,
            power_used: 97,
            ..Default::default()
        };
        assert_eq!(state.pay_upkeep(), 4);
        assert_eq!(state.credits, 2996);
        state.cap_credits(2500);
        assert_eq!(state.credits, 2500);
        state.human = false;
        state.cap_credits(0);
        assert_eq!(state.credits, 1005);
        state.credits = 2;
        assert_eq!(state.pay_upkeep(), 2);
        assert_eq!(state.credits, 0);
    }
}
