//! Source DEA0: live technology dependencies are distinct from the
//! catalog's order-time availability. A lost prerequisite invalidates a
//! player-managed reservation and refunds the credits actually paid.
//! AI rebuild orders retain the child even when its displayed choice changes.
use super::super::{live::LiveError, BuildingId, World};
use super::Product;
use crate::{
    assets::GameAssets,
    mission::{BuildingKind, House},
};

/// The dependency transition used by the technology module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyTransition {
    /// The choice stored for this dependency transition.
    pub choice: u16,
    /// Whether cancel applies to this dependency transition.
    pub cancel: bool,
}

/// The linked product and the highlighted product are independent. The
/// original cancellation branches additionally require the player-managed
/// order latch; choosing a replacement does not itself release the child.
///
/// - `kind` The entity, resource, or operation type.
/// - `owner` The house that owns or controls the entity.
/// - `mask` The bit mask used to select active bits.
/// - `linked` The linked, if supplied.
/// - `managed` Whether managed applies to this operation.
/// - `choice` The choice used by this operation.
///
/// Returns the dependency transition.
pub fn dependency_transition(
    kind: BuildingKind,
    owner: House,
    mask: u32,
    linked: Option<Product>,
    managed: bool,
    choice: u16,
) -> DependencyTransition {
    let linked = linked.map(Product::kind);
    let mut next = choice;
    let mut cancel = false;
    if kind.id() == 8 {
        if mask & (1 << 9) == 0 {
            cancel = linked.is_some_and(|k| (2..=18).contains(&k) && !matches!(k, 6 | 8 | 9));
            next = if (2..=18).contains(&choice) && !matches!(choice, 6 | 8) {
                9
            } else {
                1
            };
        } else if mask & (1 << 18) == 0 {
            cancel = linked.is_some_and(|k| matches!(k, 4 | 5 | 7 | 10 | 13..=16));
            if matches!(choice, 5 | 7 | 10 | 13..=16) {
                next = 18;
            }
        } else {
            if mask & (1 << 4) == 0 {
                cancel = linked.is_some_and(|k| matches!(k, 5 | 13));
                if matches!(choice, 5 | 13) {
                    next = 4;
                }
            }
            if mask & (1 << 11) == 0 {
                cancel |= linked == Some(2);
                if next == 2 {
                    next = 11;
                }
            }
        }
    } else if kind.id() == 4 {
        let fallback = match owner {
            House::Atreides => 13,
            House::Ordos => 14,
            _ => 15,
        };
        if mask & (1 << 18) == 0 {
            cancel = linked.is_some_and(|k| matches!(k, 7 | 9 | 10 | 17));
            if matches!(choice, 7 | 9 | 10 | 17) {
                next = fallback;
            }
        }
        // The second branch observes the linked product, not the menu choice.
        // A released child from the first branch is no longer linked.
        if mask & (1 << 5) == 0
            && !(cancel && managed)
            && linked.is_some_and(|k| matches!(k, 8 | 11 | 12))
        {
            cancel = true;
            next = fallback;
        }
    }
    DependencyTransition {
        choice: next,
        cancel: cancel && managed,
    }
}

impl World {
    /// Reconcile the building technology.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the structure involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn reconcile_building_technology(
        &mut self,
        assets: &GameAssets,
        id: BuildingId,
    ) -> Result<(), LiveError> {
        let b = self.building(id).ok_or(LiveError::InvalidPosition)?.clone();
        // A lethally damaged building still reaches this pass while its
        // BUILD registration remains placed. Its order is gone, but the
        // independent highlighted choice still follows the technology mask.
        if !matches!(b.kind.id(), 4 | 8) {
            return Ok(());
        }
        let order = b.construction.production;
        let decision = dependency_transition(
            b.kind,
            b.owner,
            self.houses[b.owner.id()].technology,
            order.map(|p| p.product),
            // A ready announcement or pickup dispatch clears the source
            // active-order latch without releasing the queued product.
            order.is_some_and(|p| p.dependency_managed && !p.completion_observed),
            b.construction.choice,
        );
        if decision.cancel {
            self.cancel_production(assets, id)?;
        }
        self.buildings[id.0].construction.choice = decision.choice;
        // DEA0 does not rewrite the retained upgrade latch. The catalog
        // queries eligibility independently when opened.
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::FieldKind;

    #[test]
    fn losing_yard_prerequisites_changes_the_choice_but_only_cancels_managed_orders() {
        let yard = BuildingKind::from_id(8).unwrap();
        let structure = |id| Some(Product::Structure(BuildingKind::from_id(id).unwrap()));
        for (mask, linked, choice, next, cancel) in [
            (0, 5, 13, 9, true),
            (0, 6, 6, 1, false),
            (1 << 9, 4, 7, 18, true),
            ((1 << 9) | (1 << 18), 5, 13, 4, true),
            ((1 << 9) | (1 << 18), 2, 2, 11, true),
            ((1 << 9) | (1 << 18) | (1 << 4) | (1 << 11), 2, 2, 2, false),
        ] {
            let managed =
                dependency_transition(yard, House::Atreides, mask, structure(linked), true, choice);
            assert_eq!(
                managed,
                DependencyTransition {
                    choice: next,
                    cancel
                }
            );
            let unmanaged = dependency_transition(
                yard,
                House::Atreides,
                mask,
                structure(linked),
                false,
                choice,
            );
            assert_eq!(
                unmanaged,
                DependencyTransition {
                    choice: next,
                    cancel: false
                }
            );
        }
    }

    #[test]
    fn factory_fallback_follows_faction_and_checks_the_linked_unit() {
        let factory = BuildingKind::from_id(4).unwrap();
        let unit = |id| Some(Product::Field(FieldKind::from_id(id).unwrap()));
        for (house, fallback) in [
            (House::Atreides, 13),
            (House::Ordos, 14),
            (House::Harkonnen, 15),
        ] {
            assert_eq!(
                dependency_transition(factory, house, 0, unit(17), true, 10),
                DependencyTransition {
                    choice: fallback,
                    cancel: true
                }
            );
            assert_eq!(
                dependency_transition(factory, house, 1 << 18, unit(8), true, 9),
                DependencyTransition {
                    choice: fallback,
                    cancel: true
                }
            );
            assert_eq!(
                dependency_transition(factory, house, (1 << 18) | (1 << 5), unit(8), true, 9),
                DependencyTransition {
                    choice: 9,
                    cancel: false
                }
            );
        }
        let power = BuildingKind::from_id(9).unwrap();
        assert_eq!(
            dependency_transition(power, House::Atreides, 0, unit(17), true, 2),
            DependencyTransition {
                choice: 2,
                cancel: false
            }
        );
    }
}
