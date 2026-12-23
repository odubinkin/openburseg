use super::*;
use crate::{
    presentation::live::{render::render_battlefield, Camera},
    world::{control::Control, World},
};

#[test]
fn native_descriptor_relinks_against_live_unsorted_keys_before_display() {
    let a = MissionSprite::Effect(1);
    let b = MissionSprite::Effect(2);
    let c = MissionSprite::Effect(3);
    let d = MissionSprite::Effect(4);
    let key = |y| SpritePriority::new(8, y, 0);
    let mut resident = SpriteResidency::default();
    resident.admit(a, key(30));
    resident.admit(b, key(10));
    assert_eq!(resident.order, [a, b]);
    // Existing descriptors cross without being relinked.
    resident.update_key(a, key(5));
    resident.update_key(b, key(40));
    resident.admit(c, key(20));
    assert_eq!(resident.order, [c, a, b]);
    // An equal successor precedes the new allocation, but later
    // high keys are not globally sorted around lower predecessors.
    resident.admit(d, key(20));
    assert_eq!(resident.order, [c, d, a, b]);
    resident.update_key(c, key(0));
    assert_eq!(resident.order, [c, d, a, b]);
    let generation = resident.publication(d).unwrap();
    assert!(resident.release(d));
    assert_eq!(resident.order, [c, a, b]);
    assert!(resident.admit(d, key(50)) > generation);
    assert_eq!(resident.order, [d, c, a, b]);
}

#[test]
fn native_descriptor_hidden_harvester_image_controls_later_admission() {
    use crate::{
        mission::{FieldKind, Heading, MissionDefinition, Order, Setup},
        world::{allocation::FieldPresence, scripts::GameRandom, UnitLocation},
    };
    let mut assets = crate::test_fixtures::assets();
    let sprites = &mut assets.battlefield.sprites;
    sprites.secondary[10].pieces[0].y = -6;
    sprites.slots[usize::from(assets.battlefield.animations.fields[9].base)]
        .frame
        .as_mut()
        .unwrap()
        .pieces[0]
        .y = -10;
    let harvester = usize::from(assets.battlefield.animations.fields[16].base);
    for slot in &mut sprites.slots[harvester..harvester + 8] {
        slot.frame.as_mut().unwrap().pieces[0].y = -14;
    }
    for frame in &mut sprites.tanks {
        frame.pieces[0].y = -10;
    }
    let site = Cell::new(24, 24).unwrap();
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 1).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    assert!(!matches!(w.map.spice_class(&assets, site), 8 | 9));
    assert!(w.map.change_spice(&assets, site, 1));
    let mut rng = GameRandom::new([0, 6, 0]);
    let id = w
        .create_positioned_ground(
            &assets,
            House::Atreides,
            FieldKind::from_id(16).unwrap(),
            site,
            Heading::from_byte(64),
            FieldPresence::Deployed,
            &mut rng,
        )
        .unwrap()
        .unwrap();
    w.request_combat_order(&assets, id, Order::Return as u16)
        .unwrap();
    let secondary = MissionSprite::Secondary(id);
    let body = MissionSprite::Body(id);
    let publication = w.map.sprite_publication(secondary);
    w.tick_unit_animation(&assets, id).unwrap();
    let shown = w
        .unit(id)
        .unwrap()
        .spice
        .terrain_sprite
        .visible_frame()
        .unwrap();
    assert_eq!(shown, 10);
    w.request_combat_order(&assets, id, Order::Stop as u16)
        .unwrap();
    w.tick_unit_animation(&assets, id).unwrap(); // finish display delay
    w.tick_unit_animation(&assets, id).unwrap(); // source hide
    assert!(w
        .unit(id)
        .unwrap()
        .spice
        .terrain_sprite
        .visible_frame()
        .is_none());
    w.suspend_payload(&assets, id, UnitLocation::Reserve)
        .unwrap();
    let hidden = w.unit(id).unwrap().spice.terrain_sprite;
    assert_eq!(hidden.retained_frame(), Some(shown));
    assert!(hidden.visible_frame().is_none());
    assert_eq!(w.map.sprite_publication(secondary), publication);
    let tank = w
        .create_transport_actor(
            &assets,
            House::Atreides,
            FieldKind::from_id(9).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    // At the off-map coordinate the retained secondary offset wraps
    // above the tank. Its constructor frame would sort below the tank.
    assert_eq!(
        w.map.sprite_order(),
        &[secondary, MissionSprite::Body(tank), body]
    );
    // A return-order harvester redeployed on spice may publish a
    // new frame immediately. Use an admissible non-spice destination
    // to exercise preservation of the last hidden image instead.
    let margin = w.map.region.margin();
    let end = 64 - margin;
    let destination = (margin..end)
        .flat_map(|y| (margin..end).map(move |x| Cell { x, y }))
        .find(|&c| {
            !matches!(w.map.spice_class(&assets, c), 8 | 9)
                && w.cargo_placement(&assets, id, c).unwrap()
        })
        .unwrap();
    assert!(w
        .deploy_payload(&assets, id, destination, Heading::from_byte(64))
        .unwrap());
    assert_eq!(w.map.sprite_publication(secondary), publication);
    let state = w.unit(id).unwrap().spice.terrain_sprite;
    assert!(state.visible_frame().is_none());
    assert_eq!(state.retained_frame(), Some(shown));
    assert_eq!(
        w.map.sprite_order(),
        &[secondary, MissionSprite::Body(tank), body]
    );
}

#[test]
fn native_descriptor_mission_order_survives_unobserved_movement() {
    use crate::{
        mission::{FieldKind, Heading, MissionDefinition, Setup},
        presentation::live::{
            navigation::Navigation,
            observe_battlefield,
            projection::{DescriptorId, SpriteTimeline},
        },
        world::{scripts::GameRandom, UnitLocation},
    };
    let assets = crate::test_fixtures::assets();
    let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
    mission
        .setup
        .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
    let mut w = World::initialize(
        mission,
        &assets.catalog,
        &assets.battlefield,
        &assets.world_rules,
        &assets.programs,
    )
    .unwrap();
    let mut rng = GameRandom::new([0, 6, 0]);
    let kind = FieldKind::from_id(0).unwrap();
    let pos = |y| Position::center(Cell { x: 24, y });
    let spawn = |w: &mut World, rng: &mut GameRandom, y| {
        w.create_transport_actor(
            &assets,
            House::Atreides,
            kind,
            UnitLocation::Deployed(pos(y)),
            Heading::from_byte(0),
            rng,
        )
        .unwrap()
        .unwrap()
    };
    let a = spawn(&mut w, &mut rng, 30);
    let b = spawn(&mut w, &mut rng, 10);
    assert_eq!(
        w.map.sprite_order(),
        &[MissionSprite::Body(a), MissionSprite::Body(b)]
    );
    // Simulate two completed air movements before the next draw.
    w.units[a.0].location = UnitLocation::Deployed(pos(5));
    w.units[b.0].location = UnitLocation::Deployed(pos(40));
    let c = spawn(&mut w, &mut rng, 20);
    assert_eq!(
        w.map.sprite_order(),
        &[
            MissionSprite::Body(c),
            MissionSprite::Body(a),
            MissionSprite::Body(b)
        ]
    );
    // Later movement cannot change the order chosen when c was born.
    w.units[c.0].location = UnitLocation::Deployed(pos(1));
    let mut timeline = SpriteTimeline::default();
    let camera = Camera::new(&w);
    let nav = Navigation::new((0, 0));
    observe_battlefield(
        &assets,
        &w,
        camera,
        &Control::default(),
        &nav,
        0,
        &mut timeline,
        1,
    );
    let order = timeline.retained_order();
    assert_eq!(
        order
            .identities()
            .iter()
            .copied()
            .filter(|id| !matches!(id, DescriptorId::Ui(_)))
            .collect::<Vec<_>>(),
        [
            DescriptorId::UnitBody(c),
            DescriptorId::UnitBody(a),
            DescriptorId::UnitBody(b)
        ]
    );
    w.release_unit(&assets, a).unwrap();
    assert_eq!(
        w.map.sprite_order(),
        &[MissionSprite::Body(c), MissionSprite::Body(b)]
    );
}

#[test]
fn crowded_effects_do_not_prevent_indicator_lifetime_or_visibility() {
    use crate::{
        mission::{FieldKind, Heading},
        presentation::live::{
            navigation::Navigation,
            observe_battlefield,
            projection::{DescriptorId, SpriteTimeline},
        },
        world::{
            construction::status::{IndicatorMode, Marker},
            scripts::GameRandom,
            UnitLocation,
        },
    };
    let assets = crate::test_fixtures::assets();
    let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let yard = w
        .buildings()
        .iter()
        .find(|b| b.owner == House::Atreides && b.kind.id() == 8)
        .unwrap()
        .id;
    let mut rng = GameRandom::new([0, 6, 0]);
    let mut reserve = Vec::new();
    while w.map.sprite_residency.admitted.len() < 60 {
        reserve.push(
            w.create_transport_actor(
                &assets,
                House::Atreides,
                FieldKind::from_id(9).unwrap(),
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .unwrap(),
        );
    }
    let cue = ImpactCue {
        effect: 21,
        position: Position::center(Cell { x: 28, y: 28 }),
        owner: House::Atreides,
        duration: None,
    };
    while w.map.sprite_residency.admitted.len() < 208 {
        w.map.start_sprite_animation(&assets.battlefield, cue);
    }
    w.set_building_repair(&assets, yard, true).unwrap();
    let first = w.published_building_indicator(yard).unwrap();
    assert_eq!(first.0, Marker::Repair(3));
    assert_eq!(first.1, 7);
    w.map.start_sprite_animation(&assets.battlefield, cue);
    assert!(w
        .map
        .sprite_animations
        .last()
        .unwrap()
        .publication
        .is_some());
    let mut timeline = SpriteTimeline::default();
    let camera = Camera::new(&w);
    let ctl = Control::default();
    let nav = Navigation::new((0, 0));
    observe_battlefield(&assets, &w, camera, &ctl, &nav, 0, &mut timeline, 0);
    assert!(timeline
        .retained_order()
        .contains(DescriptorId::BuildingMarker(yard, first.2)));
    w.show_building_indicator(&assets, yard, Marker::Ready(3));
    assert_eq!(
        w.published_building_indicator(yard),
        Some((Marker::Ready(3), 7, first.2))
    );
    w.clear_building_indicator_mode(yard, IndicatorMode::Power);
    assert!(w.published_building_indicator(yard).is_some());
    // Clearing the older Repair latch retires the shared Ready image.
    w.set_building_repair(&assets, yard, false).unwrap();
    assert!(w.published_building_indicator(yard).is_none());
    w.map.start_sprite_animation(&assets.battlefield, cue);
    assert!(w
        .map
        .sprite_animations
        .last()
        .unwrap()
        .publication
        .is_some());
    w.release_unit(&assets, reserve[0]).unwrap();
    w.show_building_indicator(&assets, yard, Marker::Ready(3));
    let fresh = w.published_building_indicator(yard).unwrap();
    assert_eq!(fresh.1, 6);
    assert!(fresh.2 > first.2);
    observe_battlefield(&assets, &w, camera, &ctl, &nav, 0, &mut timeline, 1);
    assert!(!timeline
        .retained_order()
        .contains(DescriptorId::BuildingMarker(yard, first.2)));
    assert!(timeline
        .retained_order()
        .contains(DescriptorId::BuildingMarker(yard, fresh.2)));
    let hp = w.building(yard).unwrap().health;
    w.damage_building(&assets, yard, hp).unwrap();
    assert_eq!(w.map.sprite_publication(MissionSprite::Marker(yard)), None);
    assert_eq!(
        w.building(yard).unwrap().construction.indicator,
        Default::default()
    );
    w.map.start_sprite_animation(&assets.battlefield, cue);
    assert!(w
        .map
        .sprite_animations
        .last()
        .unwrap()
        .publication
        .is_some());
}

#[test]
fn native_descriptor_admission_detached_position_controls_later_allocation() {
    use crate::{
        mission::{FieldKind, Heading, MissionDefinition, Setup},
        world::{scripts::GameRandom, UnitLocation},
    };
    let assets = crate::test_fixtures::assets();
    for kind in [7, 16] {
        let mut mission = MissionDefinition::from_assets(&assets, House::Atreides, 5).unwrap();
        mission
            .setup
            .retain(|s| matches!(s, Setup::Map(_) | Setup::House(_)));
        let mut w = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        let mut rng = GameRandom::new([0, 6, 0]);
        let field_kind = FieldKind::from_id(kind).unwrap();
        let first = w
            .create_transport_actor(
                &assets,
                House::Atreides,
                field_kind,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .unwrap();
        let blocked = Cell { x: 31, y: 28 };
        w.map.at_mut(blocked).ground = 100;
        assert!(!w.cargo_placement(&assets, first, blocked).unwrap());
        let body = MissionSprite::Body(first);
        let publication = w.map.sprite_publication(body).unwrap();
        let secondary = MissionSprite::Secondary(first);
        let secondary_publication = w.map.sprite_publication(secondary);
        assert!(!w
            .deploy_payload(&assets, first, blocked, Heading::from_byte(0))
            .unwrap());
        let unit = w.unit(first).unwrap();
        assert!(unit.position().is_none());
        assert_eq!(unit.script_position(), Position::center(blocked));
        assert_ne!(w.map.at(blocked).unit, Some(first));
        let sprites = &assets.battlefield.sprites;
        let (frame, _) = sprites.field_frame(unit.sprite).unwrap();
        let expected =
            SpritePriority::for_frame(unit.sprite_priority_class, unit.script_position().y, frame);
        let expected_secondary = unit.spice.terrain_sprite.frame(sprites).map(|frame| {
            SpritePriority::for_frame(unit.sprite_priority_class, unit.script_position().y, frame)
        });
        let next = w
            .create_transport_actor(
                &assets,
                House::Atreides,
                field_kind,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .unwrap();
        assert_eq!(w.map.sprite_residency.keys[&body], expected);
        assert_eq!(w.map.sprite_publication(body), Some(publication));
        if kind == 16 {
            assert_eq!(
                w.map.sprite_residency.keys[&secondary],
                expected_secondary.unwrap()
            );
            assert_eq!(w.map.sprite_publication(secondary), secondary_publication);
        }
        w.release_unit(&assets, first).unwrap();
        assert_eq!(w.map.sprite_publication(body), None);
        assert_eq!(w.map.sprite_publication(secondary), None);
        assert!(w
            .map
            .sprite_publication(MissionSprite::Body(next))
            .is_some());
    }
}

#[test]
fn crowded_descriptors_keep_new_bodies_and_effects_and_release_by_identity() {
    use crate::{
        mission::{FieldKind, Heading},
        presentation::live::{
            navigation::Navigation,
            observe_battlefield,
            projection::{DescriptorId, SpriteTimeline},
        },
        world::{scripts::GameRandom, UnitLocation},
    };
    let assets = crate::test_fixtures::assets();
    let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let mut rng = GameRandom::new([0, 6, 0]);
    let tank = FieldKind::from_id(9).unwrap();
    let mut reserve = Vec::new();
    while w.map.sprite_residency.admitted.len() < 60 {
        reserve.push(
            w.create_transport_actor(
                &assets,
                House::Atreides,
                tank,
                UnitLocation::Reserve,
                Heading::from_byte(0),
                &mut rng,
            )
            .unwrap()
            .unwrap(),
        );
    }
    let site = Cell { x: 28, y: 28 };
    let cue = |effect| ImpactCue {
        effect,
        position: Position::center(site),
        owner: House::Atreides,
        duration: None,
    };
    while w.map.sprite_residency.admitted.len() <= 208 {
        let previous = w.map.sprite_animations.len();
        w.map.start_sprite_animation(&assets.battlefield, cue(21));
        assert_eq!(w.map.sprite_animations.len(), previous + 1);
    }
    let before = w.clone();
    let h = w
        .create_transport_actor(
            &assets,
            House::Atreides,
            FieldKind::from_id(16).unwrap(),
            UnitLocation::Reserve,
            Heading::from_byte(0),
            &mut rng,
        )
        .unwrap()
        .unwrap();
    let secondary = w
        .map
        .sprite_publication(MissionSprite::Secondary(h))
        .unwrap();
    let body = w.map.sprite_publication(MissionSprite::Body(h)).unwrap();
    assert!(body > secondary);
    assert_eq!(
        before.map.sprite_publication(MissionSprite::Secondary(h)),
        None
    );
    assert_eq!(
        before.map.sprite_residency.admitted.len() + 2,
        w.map.sprite_residency.admitted.len()
    );

    w.map.start_sprite_animation(&assets.battlefield, cue(6));
    let effect = w.map.sprite_animations.last().unwrap().id;
    let effect_publication = w
        .map
        .sprite_publication(MissionSprite::Effect(effect))
        .unwrap();
    let freed = reserve[0];
    w.release_unit(&assets, freed).unwrap();
    assert_eq!(w.map.sprite_publication(MissionSprite::Body(freed)), None);
    w.map.advance_sprite_animations(&assets.battlefield, 20);
    let clip = w
        .map
        .sprite_animations
        .iter()
        .find(|a| a.id == effect)
        .unwrap();
    assert_eq!(clip.frame_index, 1);
    assert!(clip.publication.unwrap() > effect_publication);
    assert_eq!(w.map.sprite_publication(MissionSprite::Body(h)), Some(body));
    let mut timeline = SpriteTimeline::default();
    observe_battlefield(
        &assets,
        &w,
        Camera::new(&w),
        &Control::default(),
        &Navigation::new((0, 0)),
        0,
        &mut timeline,
        1,
    );
    let order = timeline.retained_order();
    assert!(order.contains(DescriptorId::UnitSecondary(h)));
    assert!(order.contains(DescriptorId::UnitBody(h)));
    assert!(order.contains(DescriptorId::Effect(effect, 1)));
    w.release_unit(&assets, h).unwrap();
    assert_eq!(w.map.sprite_publication(MissionSprite::Secondary(h)), None);
    w.map.remove_animations_at(site);
    assert!(w.map.sprite_animations.is_empty());
    assert!(w
        .map
        .sprite_residency
        .admitted
        .keys()
        .all(|id| !matches!(id, MissionSprite::Effect(_))));
}

#[test]
fn native_sprite_lifetime_and_rendering() {
    use crate::battlefield::animation::{Clip, Keyframe};
    let mut assets = crate::test_fixtures::assets();
    let clip = |frames: &[(u16, i16)]| Clip {
        frames: frames
            .iter()
            .copied()
            .chain([(0, 0)])
            .map(|(id, duration)| Keyframe { id, duration })
            .collect(),
    };
    assets.battlefield.animations.sprite_clips[6] = clip(&[(85, 13), (92, 11)]);
    assets.battlefield.animations.sprite_clips[12] = clip(&[]);

    assets.battlefield.animations.sprite_clips[21] = clip(&[(96, 117)]);
    let mut w = World::from_assets(&assets, House::Atreides, 1).unwrap();
    let cell = Cell::new(28, 28).unwrap();
    let other = Cell::new(29, 28).unwrap();
    for y in 24..35 {
        for x in 24..39 {
            let tile = w.map.at_mut(Cell { x, y });
            tile.revealed = true;
            tile.overlay = 0;
            if tile.building.is_none() {
                tile.ground = 127;
            }
        }
    }
    let b = &assets.battlefield;
    let cue = |effect, c, duration| ImpactCue {
        effect,
        position: Position::center(c),
        owner: House::Atreides,
        duration,
    };
    let camera = Camera {
        x: 25 * 32,
        y: 25 * 32,
    };
    let control = Control::default();
    let before =
        render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap();
    w.map.start_sprite_animation(b, cue(6, cell, Some(37)));
    assert_eq!(w.map.sprite_animations()[0].remaining, 13);
    w.map.start_sprite_animation(b, cue(6, other, Some(37)));
    assert_eq!(w.map.sprite_animations()[1].remaining, 37);
    w.map.start_sprite_animation(b, cue(12, cell, None));
    assert_eq!(w.map.sprite_animations().len(), 2);
    w.map.advance_sprite_animations(b, 13);
    assert_eq!(w.map.sprite_animations()[0].slot, 92);
    assert_eq!(w.map.sprite_animations()[0].owner, House::Harkonnen);
    assert_eq!(w.map.sprite_animations()[1].remaining, 24);
    assert_ne!(
        render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap(),
        before
    );
    w.map.remove_animations_at(cell);
    assert_eq!(w.map.sprite_animations().len(), 1);
    w.map.remove_animations_at(other);
    assert!(w.map.sprite_animations().is_empty());
    assert_eq!(
        render_battlefield(&assets, &w, camera, &control, (0, 0), 0, None, None, None).unwrap(),
        before
    );
    w.map.start_sprite_animation(b, cue(21, cell, None));
    w.map.advance_sprite_animations(b, 116);
    assert_eq!(w.map.sprite_animations()[0].remaining, 1);
    w.map.advance_sprite_animations(b, 1);
    assert!(w.map.sprite_animations().is_empty());

    for _ in 0..TERRAIN_ANIMATION_LIMIT + 1 {
        w.map.start_sprite_animation(b, cue(21, cell, None));
    }
    assert_eq!(w.map.sprite_animations().len(), TERRAIN_ANIMATION_LIMIT + 1);
    assert_eq!(w.map.terrain_animation_load(), TERRAIN_ANIMATION_LIMIT);
    w.map.remove_animations_at(cell);
    assert!(w.map.sprite_animations().is_empty());
}
