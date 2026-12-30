//! Source field descriptor publication is distinct from actor pose.
//! No renderer callback is allowed to advance the retained frame.
use super::{live::LiveError, map::MissionSprite, Unit, UnitId, World};
use crate::{
    assets::GameAssets,
    battlefield::sprites::{FieldImage, FieldPose, FieldSprite},
    mission::Order,
};

impl Unit {
    /// Obtain the visual pose for the unit.
    ///
    /// Returns the visual pose.
    pub(super) fn visual_pose(&self) -> FieldPose {
        FieldPose {
            kind: self.kind,
            owner: self.owner,
            primary: self.motion.primary.current,
            secondary: self.motion.secondary.current,
            animation: self.animation_frame,
            carrying: !self.transport.cargo.is_empty(),
            waiting: self.transport.frigate_waiting,
            firing: self.combat.firing,
        }
    }
}

impl World {
    /// 01220C checks the encoded status, signed frame and existing body
    /// descriptor. Tank firing suppresses one ordinary update; the FIELD
    /// caller clears its independent latch after this call.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn refresh_unit_sprite(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if u.combat.target_disabled
            || u.animation_frame >= 128
            || self
                .map
                .sprite_publication(MissionSprite::Body(id))
                .is_none()
            || (matches!(u.kind.id(), 9 | 10) && u.combat.firing)
        {
            return Ok(());
        }
        let mut sprite = FieldSprite::select(&assets.battlefield, u.visual_pose());
        // 00A704/00A6AE change only the image/direction, not the
        // descriptor palette inherited from construction.
        if matches!(
            sprite.image,
            FieldImage::Ornithopter(_) | FieldImage::Frigate { .. }
        ) {
            sprite.palette = u.sprite.palette;
        }
        let secondary = if u.kind.id() == 16
            && u.position().is_some()
            && self
                .map
                .sprite_publication(MissionSprite::Secondary(id))
                .is_some()
        {
            Some(
                if u.order == Order::Return
                    && u.animation_frame < 3
                    && u.cell()
                        .is_some_and(|c| matches!(self.map.spice_class(assets, c), 8 | 9))
                {
                    Some(u.animation_frame * 8 + u.heading().octant() as u8)
                } else {
                    None
                },
            )
        } else {
            None
        };
        let u = self.unit_mut(id)?;
        u.sprite = sprite;
        if let Some(secondary) = secondary {
            match secondary {
                Some(frame) => u.spice.terrain_sprite.show(frame),
                None => u.spice.terrain_sprite.hide(),
            }
        }
        self.map.refresh_field_graphic(id, sprite.image);
        Ok(())
    }

    /// The firing descriptor child publishes immediately, rather
    /// than waiting for the ordinary refresh that its latch suppresses.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `id` The identity of the field unit involved in the operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(super) fn publish_firing_sprite(
        &mut self,
        assets: &GameAssets,
        id: UnitId,
    ) -> Result<(), LiveError> {
        let u = self.unit(id).ok_or(LiveError::MissingUnit)?;
        if self
            .map
            .sprite_publication(MissionSprite::Body(id))
            .is_none()
        {
            return Ok(());
        }
        let sprite = FieldSprite::select(&assets.battlefield, u.visual_pose());
        self.unit_mut(id)?.sprite = sprite;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{
            Cell, FieldKind, Heading, HealthRatio, House, MissionDefinition, Setup, UnitSpawn,
        },
        presentation::live::{projection::DescriptorId, Camera, MissionFrames},
    };

    #[test]
    fn native_field_refresh_retains_hidden_and_missing_descriptor_state() {
        let assets = crate::test_fixtures::assets();
        let house = House::Ordos;
        let origin = Cell { x: 24, y: 24 };
        let mut scenario = MissionDefinition::from_assets(&assets, house, 5).unwrap();
        scenario
            .setup
            .retain(|record| matches!(record, Setup::Map(_) | Setup::House(_)));
        scenario.setup.push(Setup::Unit(UnitSpawn {
            owner: house,
            kind: FieldKind::from_id(6).unwrap(),
            health: HealthRatio::from_raw(256),
            cell: origin,
            heading: Heading::from_byte(0),
            order: Order::Guard,
        }));
        let mut world = World::initialize(
            scenario,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        world.hide_shroud = true;
        let id = world.units()[0].id;
        let identity = MissionSprite::Body(id);
        let publication = world.map.sprite_publication(identity).unwrap();
        let initial = world.unit(id).unwrap().sprite;
        let initial_graphics = world.map.shared_sprite_images();

        let turn = |world: &mut World, direction| {
            let heading = Heading::from_byte(direction);
            world.request_turn(&assets, id, heading, false).unwrap();
            for _ in 0..128 {
                world.turn_unit(&assets, id).unwrap();
                if world.unit(id).unwrap().heading() == heading {
                    return;
                }
            }
            panic!("FIELD did not finish turning"); // coverage-exclude: This diagnostic runs only when the test fails.
        };
        world.unit_mut(id).unwrap().combat.body_hidden = true;
        turn(&mut world, 64);
        let updated = world.unit(id).unwrap().sprite;
        let updated_graphics = world.map.shared_sprite_images();
        assert_ne!(initial.image, updated.image);
        assert_ne!(initial_graphics, updated_graphics);
        assert!(world.unit(id).unwrap().combat.body_hidden);
        assert_eq!(world.map.sprite_publication(identity), Some(publication));

        let camera = Camera {
            x: 20 * 32,
            y: 21 * 32,
        };
        let mut frames = MissionFrames::default();
        let body = DescriptorId::UnitBody(id);
        frames.prepare_ceremony(&assets, &world, camera, 0, None, 0);
        frames.publish_prepared(&assets, &world, 0);
        assert!(frames
            .published()
            .unwrap()
            .pieces()
            .iter()
            .all(|piece| piece.id != body));
        let hidden = frames.raster(&assets).unwrap();

        world.unit_mut(id).unwrap().combat.body_hidden = false;
        frames.prepare_ceremony(&assets, &world, camera, 0, None, 1);
        frames.publish_prepared(&assets, &world, 0);
        assert_eq!(world.map.sprite_publication(identity), Some(publication));
        assert!(frames
            .published()
            .unwrap()
            .pieces()
            .iter()
            .any(|piece| piece.id == body));
        let visible = frames.raster(&assets).unwrap();
        assert_ne!(visible, hidden);

        world.map.release_field_sprites(id);
        turn(&mut world, 0);
        assert_eq!(world.unit(id).unwrap().sprite, updated);
        assert_eq!(world.map.shared_sprite_images(), updated_graphics);
        assert_eq!(world.map.sprite_publication(identity), None);
        assert_eq!(frames.raster(&assets).unwrap(), visible);
    }
}
