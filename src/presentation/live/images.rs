//! Retained image publication for the battlefield. An observation accepts
//! an ordered batch of image bytes; a split write keeps its exact offset.
use super::{
    cursor::CursorPublication,
    descriptors::{credit_graphic, credit_tile, radar_graphic, retained_hud_graphic},
    hud::HudBarHistory,
    projection::UiRole,
};
use crate::{
    assets::GameAssets,
    battlefield::{
        sprites::{SharedSpriteBank, SharedSpriteImages, SpriteImageUpdate},
        TileChunk, TILE_BYTES,
    },
    world::World,
};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
};

/// Image bytes per observation used by images.
const IMAGE_BYTES_PER_OBSERVATION: usize = 4_488;
/// HUD images used by images.
pub(super) const HUD_IMAGES: [UiRole; 4] = [
    UiRole::Primary,
    UiRole::PrimaryBar,
    UiRole::Secondary,
    UiRole::SecondaryBar,
];

/// The possible image bank values used by images.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum ImageBank {
    /// The shared alternative for image bank.
    Shared(SharedSpriteBank),
    /// The frigate alternative for image bank.
    Frigate,
    /// The periodic alternative for image bank.
    Periodic(usize),
    /// The HUD alternative for image bank.
    Hud(UiRole),
}

/// Periodic banks used by images.
const PERIODIC_BANKS: [ImageBank; 4] = [
    ImageBank::Shared(SharedSpriteBank::Dust),
    ImageBank::Periodic(1),
    ImageBank::Periodic(2),
    ImageBank::Periodic(3),
];

/// Identity of an immutable graphic within the loaded asset set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum StaticGraphic {
    /// Art stored in a sprite slot.
    Sprite(u16),
    /// One of the frigate's complete image variants.
    Frigate(u8),
    /// One phase and destination component of the periodic terrain art.
    Periodic(usize),
}

/// The possible image write values used by images.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ImageWrite {
    /// The replace alternative for image write.
    Replace(ImageBank, Arc<TileChunk>),
    /// The credit alternative for image write.
    Credit {
        /// The zero-based index into the relevant sequence.
        index: usize,
        /// The glyph stored for this credit.
        glyph: u8,
    },
}

/// The image publication used by the images module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct ImagePublication {
    /// The banks stored for this image publication.
    banks: BTreeMap<ImageBank, Arc<TileChunk>>,
    /// Immutable source buffers shared across complete writes.
    static_graphics: BTreeMap<StaticGraphic, Arc<TileChunk>>,
    /// The bar sources stored for this image publication.
    bar_sources: [Option<Arc<TileChunk>>; 2],
    /// The waiting stored for this image publication.
    waiting: VecDeque<ImageWrite>,
    /// The written stored for this image publication.
    written: usize,
    /// The HUD tail stored for this image publication.
    hud_tail: VecDeque<(usize, ImageWrite)>,
}

impl ImagePublication {
    /// Obtain the seed for the image publication.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `world` The mission world with the current entity and terrain state.
    /// - `credits` The current credit amount.
    /// - `history` The history, if supplied.
    ///
    /// Returns the constructed image publication.
    pub(super) fn seed(
        assets: &GameAssets,
        world: &World,
        credits: u32,
        history: Option<HudBarHistory>,
    ) -> Self {
        let mut publication = Self::default();
        let sprites = &assets.battlefield.sprites;
        for bank in SharedSpriteImages::BANKS {
            if let Some(slot) = world.map.shared_sprite_images().slot(bank) {
                if let Some(graphic) = sprites.slots[usize::from(slot)].graphic.as_ref() {
                    let shared = publication.static_graphic(StaticGraphic::Sprite(slot), graphic);
                    publication.banks.insert(ImageBank::Shared(bank), shared);
                }
            }
        }
        let variant = world.map.frigate_variant().unwrap_or(3);
        let frigate = publication.static_graphic(
            StaticGraphic::Frigate(variant),
            &sprites.frigate_variants[usize::from(variant)],
        );
        publication.banks.insert(ImageBank::Frigate, frigate);
        for (index, bank) in PERIODIC_BANKS.into_iter().enumerate() {
            let group = usize::from(index != 0);
            if let Some(phase) = world.map.periodic_tile_phases()[group] {
                let index = phase * 4 + index;
                let graphic = publication.static_graphic(
                    StaticGraphic::Periodic(index),
                    &assets.battlefield.atlas.periodic[index],
                );
                publication.banks.insert(bank, graphic);
            }
        }
        if let Some(history) = history {
            for role in HUD_IMAGES {
                if let Some(graphic) = retained_hud_graphic(assets, role, history) {
                    publication
                        .banks
                        .insert(ImageBank::Hud(role), Arc::new(graphic));
                }
            }
        }
        publication.banks.insert(
            ImageBank::Hud(UiRole::Credits),
            Arc::new(credit_graphic(assets, credits)),
        );
        publication.banks.insert(
            ImageBank::Hud(UiRole::Radar),
            Arc::new(radar_graphic(assets, world)),
        );
        publication
    }

    /// Obtain the bank for the image publication.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the bank if it is available.
    pub(super) fn bank(&self, bank: ImageBank) -> Option<&Arc<TileChunk>> {
        self.banks.get(&bank)
    }

    /// Obtain the terrain banks for the image publication.
    ///
    /// Returns the terrain banks values in the order shown by the signature.
    pub(super) fn terrain_banks(&self) -> [Option<Arc<TileChunk>>; 4] {
        PERIODIC_BANKS.map(|bank| self.bank(bank).cloned())
    }

    /// Input-tail writes follow requests already emitted by the action,
    /// but precede requests produced by the ensuing actor pass.
    ///
    /// - `after` The after used by this operation.
    /// - `role` The role used by this operation.
    /// - `graphic` The graphic used by this operation.
    pub(super) fn stage_hud(&mut self, after: usize, role: UiRole, graphic: TileChunk) {
        let bank = ImageBank::Hud(role);
        let graphic = Arc::new(graphic);
        if let Some(index) = Self::bar_index(bank) {
            // Bar requests read the shared painting scratch at the
            // observation, including a remainder from an older request.
            self.bar_sources[index] = Some(Arc::clone(&graphic));
        }
        self.hud_tail
            .push_back((after, ImageWrite::Replace(bank, graphic)));
    }

    /// Stage the frame.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `updates` The updates used by this operation.
    /// - `credit_suffix` The credit suffix used by this operation.
    /// - `credits` The current credit amount.
    pub(super) fn stage_frame(
        &mut self,
        assets: &GameAssets,
        updates: Vec<SpriteImageUpdate>,
        mut credit_suffix: impl FnMut(u32) -> Vec<(usize, u8)>,
        credits: u32,
    ) {
        let sprites = &assets.battlefield.sprites;
        let periodic = &assets.battlefield.atlas.periodic;
        for (index, update) in updates.into_iter().enumerate() {
            while self
                .hud_tail
                .front()
                .is_some_and(|(after, _)| *after <= index)
            {
                self.waiting.push_back(self.hud_tail.pop_front().unwrap().1);
            }
            match update {
                SpriteImageUpdate::Shared { bank, slot } => self.stage_static(
                    ImageBank::Shared(bank),
                    StaticGraphic::Sprite(slot),
                    sprites.slots[usize::from(slot)].graphic.as_ref().unwrap(),
                ),
                SpriteImageUpdate::Frigate(variant) => self.stage_static(
                    ImageBank::Frigate,
                    StaticGraphic::Frigate(variant),
                    &sprites.frigate_variants[usize::from(variant)],
                ),
                SpriteImageUpdate::Periodic { group, phase } => {
                    let indices = if group == 0 { 0..1 } else { 1..4 };
                    for i in indices {
                        let index = phase * 4 + i;
                        self.stage_static(
                            PERIODIC_BANKS[i],
                            StaticGraphic::Periodic(index),
                            &periodic[index],
                        );
                    }
                }
                SpriteImageUpdate::Credits(value) => self.stage_credits(credit_suffix(value)),
                SpriteImageUpdate::RadarImage(image) => {
                    #[cfg(feature = "test-support")]
                    super::audit::WORK.with_borrow_mut(|work| work.radar_updates += 32);
                    let bank = ImageBank::Hud(UiRole::Radar);
                    let first = self.banks[&bank].first;
                    let mut graphic = TileChunk {
                        first,
                        bytes: vec![0; 512],
                    };
                    for y in 0..32 {
                        let row = assets.radar.image_row(image, y);
                        let packed =
                            std::array::from_fn::<_, 16, _>(|x| (row[x * 2] << 4) | row[x * 2 + 1]);
                        Self::write_radar_row(&mut graphic.bytes, y, &packed);
                    }
                    self.waiting
                        .push_back(ImageWrite::Replace(bank, Arc::new(graphic)));
                }
                SpriteImageUpdate::RadarRow { y, packed } => {
                    #[cfg(feature = "test-support")]
                    super::audit::WORK.with_borrow_mut(|work| work.radar_updates += 1);
                    let bank = self.banks.get_mut(&ImageBank::Hud(UiRole::Radar)).unwrap();
                    Self::write_radar_row(&mut Arc::make_mut(bank).bytes, y, &packed);
                }
                SpriteImageUpdate::RadarClear(house) => {
                    #[cfg(feature = "test-support")]
                    super::audit::WORK.with_borrow_mut(|work| work.radar_updates += 64);
                    let bank = self.banks.get_mut(&ImageBank::Hud(UiRole::Radar)).unwrap();
                    let bytes = &mut Arc::make_mut(bank).bytes;
                    for y in 0..64 {
                        let row = assets.radar.initial_row(house, y);
                        let packed =
                            std::array::from_fn::<_, 32, _>(|x| (row[x * 2] << 4) | row[x * 2 + 1]);
                        Self::write_radar_row(bytes, y, &packed);
                    }
                }
            }
        }
        self.waiting
            .extend(self.hud_tail.drain(..).map(|(_, write)| write));
        self.stage_credits(credit_suffix(credits));
    }

    /// Queue a replacement with a shared immutable source buffer.
    ///
    /// - `bank` The destination image bank.
    /// - `key` The identity of the graphic within the asset set.
    /// - `graphic` The immutable source graphic.
    fn stage_static(&mut self, bank: ImageBank, key: StaticGraphic, graphic: &TileChunk) {
        let source = self.static_graphic(key, graphic);
        self.waiting.push_back(ImageWrite::Replace(bank, source));
    }

    /// Share one copy of each static graphic for the lifetime of this publication.
    ///
    /// - `key` The identity of the graphic within the asset set.
    /// - `graphic` The immutable source graphic.
    ///
    /// Returns the shared source buffer.
    fn static_graphic(&mut self, key: StaticGraphic, graphic: &TileChunk) -> Arc<TileChunk> {
        Arc::clone(
            self.static_graphics
                .entry(key)
                .or_insert_with(|| Arc::new(graphic.clone())),
        )
    }

    /// Stage the credits.
    ///
    /// - `glyphs` The glyphs used by this operation.
    fn stage_credits(&mut self, glyphs: Vec<(usize, u8)>) {
        self.waiting.extend(
            glyphs
                .into_iter()
                .map(|(index, glyph)| ImageWrite::Credit { index, glyph }),
        );
    }

    // Map rows write directly; the animation writes only its first
    // quadrant from the deferred image queue.
    /// Write the radar row.
    ///
    /// - `bytes` The byte sequence to read, copy, or interpret.
    /// - `y` The vertical coordinate.
    /// - `packed` The packed used by this operation.
    fn write_radar_row(bytes: &mut [u8], y: usize, packed: &[u8]) {
        for (x, tile_row) in packed.chunks_exact(4).enumerate() {
            let quadrant = y / 32 * 2 + x / 4;
            let tile = quadrant * 16 + x % 4 * 4 + y % 32 / 8;
            let offset = tile * TILE_BYTES + y % 8 * 4;
            bytes[offset..offset + 4].copy_from_slice(tile_row);
        }
    }

    /// Obtain the bar index for the image publication.
    ///
    /// - `bank` The resource or memory bank to use.
    ///
    /// Returns the bar index if it is available.
    fn bar_index(bank: ImageBank) -> Option<usize> {
        match bank {
            ImageBank::Hud(UiRole::PrimaryBar) => Some(0),
            ImageBank::Hud(UiRole::SecondaryBar) => Some(1),
            _ => None,
        }
    }

    /// Return whether this observation had pending image writes to accept.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `cursor` The current pointer position or cursor state.
    /// - `display_blanked` Whether to display blanked.
    ///
    /// Returns whether the accept test or action succeeded.
    pub(super) fn accept(
        &mut self,
        assets: &GameAssets,
        cursor: &mut CursorPublication,
        display_blanked: bool,
    ) -> bool {
        let had_pending = !self.waiting.is_empty();
        let mut remaining = if display_blanked {
            usize::MAX
        } else {
            IMAGE_BYTES_PER_OBSERVATION
        };
        while remaining != 0 {
            let Some(write) = self.waiting.front() else {
                break;
            };
            let live_bar = match write {
                ImageWrite::Replace(bank, _) => {
                    Self::bar_index(*bank).and_then(|i| self.bar_sources[i].as_ref())
                }
                ImageWrite::Credit { .. } => None,
            };
            let length = match write {
                ImageWrite::Replace(_, graphic) => graphic.bytes.len(),
                ImageWrite::Credit { .. } => TILE_BYTES,
            };
            let end = self.written + remaining.min(length - self.written);
            let range = self.written..end;
            match write {
                ImageWrite::Replace(bank, graphic)
                    if range.len() == length && *bank != ImageBank::Hud(UiRole::Radar) =>
                {
                    self.banks
                        .insert(*bank, Arc::clone(live_bar.unwrap_or(graphic)));
                }
                ImageWrite::Replace(bank, graphic) => {
                    let graphic = live_bar.unwrap_or(graphic);
                    let destination = self.banks.entry(*bank).or_insert_with(|| {
                        let mut initial = graphic.as_ref().clone();
                        for (index, chunk) in initial.bytes.chunks_exact_mut(TILE_BYTES).enumerate()
                        {
                            let tile = assets
                                .battlefield
                                .atlas
                                .tile(initial.first + index as u16, None);
                            chunk.copy_from_slice(tile.unwrap_or(&[0; TILE_BYTES]));
                        }
                        Arc::new(initial)
                    });
                    debug_assert_eq!(destination.first, graphic.first);
                    Arc::make_mut(destination).bytes[range.clone()]
                        .copy_from_slice(&graphic.bytes[range.clone()]);
                }
                ImageWrite::Credit { index, glyph } if *index >= 6 => {
                    cursor.write_credit_bytes(assets, index - 6, *glyph, range.clone());
                }
                ImageWrite::Credit { index, glyph } => {
                    let bank = self
                        .banks
                        .get_mut(&ImageBank::Hud(UiRole::Credits))
                        .unwrap();
                    let at = index * TILE_BYTES;
                    Arc::make_mut(bank).bytes[at + range.start..at + range.end]
                        .copy_from_slice(&credit_tile(assets, *glyph)[range.clone()]);
                }
            }
            remaining -= range.len();
            self.written = end;
            if end == length {
                self.waiting.pop_front();
                self.written = 0;
            }
        }
        had_pending
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mission::House, test_fixtures};

    #[test]
    fn partial_hud_upload_preserves_the_atlas_tail_until_the_blanked_observation() {
        let assets = test_fixtures::mission_return_assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut images = ImagePublication::seed(&assets, &world, 0, None);
        let mut cursor = CursorPublication::default();
        let graphic = TileChunk {
            first: 43,
            bytes: assets.screens.tiles[&4].bytes.clone(),
        };
        let primary = ImageBank::Hud(UiRole::Primary);
        let original_frigate = images.bank(ImageBank::Frigate).unwrap().clone();
        images.stage_hud(0, UiRole::Primary, graphic.clone());
        images.stage_frame(
            &assets,
            vec![
                SpriteImageUpdate::Frigate(1),
                SpriteImageUpdate::Periodic { group: 1, phase: 2 },
                SpriteImageUpdate::Credits(2),
            ],
            |credits| {
                if credits == 2 {
                    vec![(0, b'2'), (6, b'3')]
                } else {
                    Vec::new()
                }
            },
            0,
        );

        assert!(images.bank(primary).is_none());
        assert!(images.accept(&assets, &mut cursor, false));
        let partial = images.bank(primary).unwrap();
        let boundary = IMAGE_BYTES_PER_OBSERVATION;
        assert_eq!(&partial.bytes[..boundary], &graphic.bytes[..boundary]);
        let offset = usize::from(graphic.first) * TILE_BYTES;
        assert_eq!(
            &partial.bytes[boundary..],
            &assets.battlefield.atlas.terrain.bytes
                [offset + boundary..offset + graphic.bytes.len()]
        );
        assert_eq!(images.bank(ImageBank::Frigate), Some(&original_frigate));

        assert!(images.accept(&assets, &mut cursor, true));
        assert_eq!(images.bank(primary).unwrap().as_ref(), &graphic);
        assert_eq!(
            images.bank(ImageBank::Frigate).unwrap().as_ref(),
            &assets.battlefield.sprites.frigate_variants[1]
        );
        for (index, bank) in images.terrain_banks().iter().enumerate().skip(1) {
            assert_eq!(
                bank.as_deref(),
                Some(&assets.battlefield.atlas.periodic[8 + index])
            );
        }
        let credits = images.bank(ImageBank::Hud(UiRole::Credits)).unwrap();
        assert_eq!(&credits.bytes[..TILE_BYTES], credit_tile(&assets, b'2'));
        assert_eq!(
            cursor.banks().tile(&assets, 1980),
            Some(credit_tile(&assets, b'3'))
        );
        assert!(!images.accept(&assets, &mut cursor, false));
    }

    #[test]
    fn recurring_image_updates_reuse_the_original_immutable_buffer() {
        let assets = test_fixtures::mission_return_assets();
        let world = World::from_assets(&assets, House::Atreides, 1).unwrap();
        let mut images = ImagePublication::seed(&assets, &world, 0, None);
        let mut cursor = CursorPublication::default();

        let old = Arc::clone(images.bank(ImageBank::Frigate).unwrap());
        let variant = world.map.frigate_variant().unwrap_or(3);
        for next in [(variant + 1) % 4, variant] {
            images.stage_frame(
                &assets,
                vec![SpriteImageUpdate::Frigate(next)],
                |_| Vec::new(),
                0,
            );
            assert!(images.accept(&assets, &mut cursor, true));
        }
        assert!(Arc::ptr_eq(&old, images.bank(ImageBank::Frigate).unwrap()));
    }

    #[test]
    fn deferred_radar_picture_replaces_only_its_quadrant() {
        let assets = test_fixtures::mission_return_assets();
        let house = House::Ordos;
        let world = World::from_assets(&assets, house, 1).unwrap();
        let mut images = ImagePublication::seed(&assets, &world, 0, None);
        let mut cursor = CursorPublication::default();
        let radar = ImageBank::Hud(UiRole::Radar);
        let packed = std::array::from_fn::<_, 32, _>(|i| 7 * i as u8);
        images.stage_frame(
            &assets,
            vec![
                SpriteImageUpdate::RadarClear(house),
                SpriteImageUpdate::RadarRow { y: 32, packed },
                SpriteImageUpdate::RadarImage(2),
            ],
            |_| Vec::new(),
            0,
        );
        let bytes = &images.bank(radar).unwrap().bytes;
        let initial = assets.radar.initial_row(house, 0);
        assert_eq!(bytes[0], initial[0] << 4 | initial[1]);
        assert_eq!(&bytes[1024..1028], &packed[..4]);
        assert_eq!(&bytes[1536..1540], &packed[16..20]);

        assert!(images.accept(&assets, &mut cursor, false));
        let bytes = &images.bank(radar).unwrap().bytes;
        let first_pixels = assets.radar.image_row(2, 0);
        assert_eq!(bytes[0], first_pixels[0] << 4 | first_pixels[1]);
        assert_eq!(&bytes[1024..1028], &packed[..4]);
        assert_eq!(&bytes[1536..1540], &packed[16..20]);
        assert!(!images.accept(&assets, &mut cursor, false));
    }
}
