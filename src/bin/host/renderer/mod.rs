//! Graphics-context state lives in the host, outside the simulation and saves.
use openburseg::{
    assets::{GameAssets, Result},
    presentation::{
        live::{BattlefieldPaint, MissionFrames},
        Raster,
    },
};

/// Development renderer selection, independent of view geometry.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Backend {
    /// Reference and recovery renderer.
    #[default]
    Software,
    /// Experimental device renderer.
    Macroquad,
}

/// Host-side presentation adapter for the currently loaded resource set.
#[derive(Default)]
pub(super) struct Renderer {
    /// Requested backend for this graphics context.
    backend: Backend,
    /// Scratch masks and retained software publication.
    software: BattlefieldPaint,
    /// Invalidates cached publications after restoring resources.
    generation: u64,
}

impl Renderer {
    /// Returns a renderer with experimental selection confined to development.
    pub(super) fn new() -> Self {
        let mut renderer = Self::default();
        if cfg!(debug_assertions) && option_env!("OPENBURSEG_RENDERER") == Some("macroquad") {
            renderer.backend = Backend::Macroquad;
        }
        renderer
    }

    /// Drop retained state without changing the requested backend.
    pub(super) fn invalidate(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.software = BattlefieldPaint::default();
    }

    /// Present only the published pair. Both choices use the reference until
    /// the device passes have qualified for playable builds.
    ///
    /// - `assets` Current resources.
    /// - `frames` Mission publication history.
    /// - `current` Whether a modal or another screen replaced the picture.
    ///
    /// Returns a replacement raster if needed, or a projection error.
    pub(super) fn update(
        &mut self,
        assets: &GameAssets,
        frames: &MissionFrames,
        current: bool,
    ) -> Result<Option<Raster>> {
        let scene = frames.scene(self.generation)?;
        match self.backend {
            Backend::Software | Backend::Macroquad => self.software.paint(assets, &scene, current),
        }
    }
}
