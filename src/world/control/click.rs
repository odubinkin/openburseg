//! Classify one actor at a time. Only the caller may apply feedback or mutate orders.
use super::*;

/// Contextual actions before snapping and script dispatch.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Action {
    /// Ordinary travel.
    Move,
    /// Enter a compatible structure.
    Enter,
    /// Seek a spice cell.
    Harvest,
    /// Target an actor.
    Attack,
    /// Fire at terrain.
    AttackGround,
    /// Self or a non-admitting friendly repair bay.
    AreaGuard,
    /// Toggle the construction vehicle's deployment pulse.
    Deploy,
}

impl Action {
    /// Returns the original script command for this action.
    pub(super) fn command(self) -> u16 {
        match self {
            Self::Move | Self::Enter => 1,
            Self::Harvest => 5,
            Self::Attack | Self::AttackGround => 0,
            Self::AreaGuard => 3,
            Self::Deploy => 7,
        }
    }
}

/// Facts available to the click resolver after target authorization.
pub(super) struct Click {
    /// Controller issuing the action.
    pub issuer: House,
    /// Visible terrain class, or zero for a blind move.
    pub class: i8,
    /// Eligible FIELD contact.
    pub field: Option<UnitId>,
    /// Structure under the click.
    pub building: Option<BuildingId>,
    /// Classified command.
    pub action: Action,
}

impl World {
    /// Resolve one click without applying its effects.
    /// - `assets` Terrain and admission rules.
    /// - `id` Acting unit.
    /// - `c` Authorized cell.
    /// - `projected` Validated seat target, including explicit bare coordinates.
    /// Returns the command facts or an invalid actor or traversal error.
    pub(super) fn classify_click(
        &self,
        assets: &GameAssets,
        id: UnitId,
        c: Cell,
        projected: Option<Target>,
    ) -> Result<Click, LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        let issuer = projected.map_or(self.mission.house, |_| u.owner);
        let blind = projected.is_some()
            && self
                .skirmish
                .as_ref()
                .is_some_and(|net| net.sight[c.index()] & (1 << issuer.id()) == 0);
        let class = if blind {
            0
        } else {
            self.map.spice_class(assets, c)
        };
        let (field, building) = match projected {
            Some(Target::Unit(q)) => (Some(q), None),
            Some(Target::Building(b)) => (None, Some(b)),
            Some(_) => (None, None),
            None => {
                let tile = self.map.at(c);
                (tile.unit, tile.building)
            }
        };
        let field = field.filter(|&q| {
            (projected.is_some() || selectable(assets, self, c))
                && (q == id || self.unit(q).is_some_and(|v| v.owner != issuer))
        });
        let action = match u.kind.id() {
            16 if matches!(class, 8 | 9) => Action::Harvest,
            17 if field == Some(id) => Action::Deploy,
            16 | 17 => Action::Move,
            _ if field == Some(id) => Action::AreaGuard,
            _ => match building {
                Some(b) if self.can_enter_facility(assets, id, c, b)? => Action::Enter,
                Some(b)
                    if self
                        .building(b)
                        .is_some_and(|b| b.owner == issuer && b.kind.id() == 13) =>
                {
                    Action::AreaGuard
                }
                Some(_) => Action::Attack,
                None if field.is_some() => Action::Attack,
                None if matches!(class, 11 | 14) => Action::AttackGround,
                None => Action::Move,
            },
        };
        Ok(Click {
            issuer,
            class,
            field,
            building,
            action,
        })
    }
}
