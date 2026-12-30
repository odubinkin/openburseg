//! Device readback of Classic tile commands for the unscaled comparison area.
use super::screen::Screens;
use openburseg::{
    assets::{GameAssets, Result},
    presentation::{
        live::{scene::Scene, view::Capture},
        Raster,
    },
};

pub(super) struct WorldReference {
    pub raster: Raster,
    pub priority: Vec<bool>,
    pub occupied: Vec<bool>,
}

// Keep shader programs and atlas pages across observations. Limit the cache to
// the logical screen and the current world extent, then release before profiling.
thread_local! {
    static TARGETS: std::cell::RefCell<[Option<((u16,u16), Screens)>;2]> = const{std::cell::RefCell::new([None,None])};
}

pub(super) fn release() {
    TARGETS.with_borrow_mut(|targets| *targets = [None, None]);
}

fn read<T>(picture: &Raster, inspect: impl FnOnce(&mut Screens) -> T) -> T {
    let size = (picture.width, picture.height);
    TARGETS.with_borrow_mut(|targets| {
        let slot = &mut targets[usize::from(size != (320, 224))];
        if slot.as_ref().is_some_and(|(old, _)| *old != size) {
            *slot = None;
        }
        let (_, screens) = slot.get_or_insert_with(|| {
            (
                size,
                Screens::with_size((size.0.into(), size.1.into())).unwrap(),
            )
        });
        inspect(screens)
    })
}

/// Render a fixed screen or a world crop at one device pixel per source pixel.
pub(super) fn layers(mut picture: Raster) -> WorldReference {
    let (rgba, (priority, occupied)) = read(&picture, |screens| {
        let rgba = screens.render(&picture).unwrap().get_texture_data().bytes;
        (rgba, screens.audit_masks())
    });
    picture.rgba = rgba;
    picture.picture = None;
    WorldReference {
        raster: picture,
        priority,
        occupied,
    }
}

pub(super) trait ClassicReadback {
    fn world_reference_crop(&self, assets: &GameAssets, crop: Capture) -> Result<WorldReference>;
}
impl ClassicReadback for Scene {
    fn world_reference_crop(&self, assets: &GameAssets, crop: Capture) -> Result<WorldReference> {
        self.world_picture(assets, crop).map(layers)
    }
}

/// Present the Classic publication with its transition palette.
pub(super) fn picture(assets: &GameAssets, scene: &Scene, steps: u8) -> Raster {
    let mut frame = scene.picture(assets).unwrap();
    frame.fade = steps;
    frame.rgba = read(&frame, |screens| {
        screens.render(&frame).unwrap().get_texture_data().bytes
    });
    frame.picture = None;
    frame
}
