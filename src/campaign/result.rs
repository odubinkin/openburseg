//! Mission reports, campaign result screens, and campaign transitions.

use super::*;

/// Details of the mission report from this operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissionReport {
    /// Whether won applies to this mission report.
    pub won: bool,
    /// The house selected for this operation.
    pub house: House,
    /// The campaign mission number.
    pub stage: u8,
    /// The score stored for this mission report.
    pub score: u16,
    /// The number of elapsed logical ticks.
    pub elapsed_ticks: u32,
    /// The hours stored for this mission report.
    pub hours: u16,
    /// The minutes stored for this mission report.
    pub minutes: u16,
    /// Original call argument order: spice, kills/losses, buildings.
    pub counts: [u16; 6],
    /// The increments stored for this mission report.
    pub increments: [u16; 3],
    /// The rank stored for this mission report.
    pub rank: [u8; 17],
    /// The next password associated with this mission report, when present.
    pub next_password: Option<[u8; 10]>,
}
impl MissionReport {
    /// Refresh elapsed time after the clock advances in the results sequence.
    /// - `ticks` The updated count of logical campaign ticks.
    fn update_elapsed(&mut self, ticks: u32) {
        self.elapsed_ticks = ticks;
        let (hours, minutes) = elapsed_registers(ticks, true);
        self.hours = hours as u16;
        self.minutes = minutes as u16;
    }

    /// Obtain the capture for the mission report.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `simulation` The simulation used by this operation.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn capture(assets: &CampaignAssets, simulation: &MissionSimulation) -> Result<Self> {
        let w = simulation.world();
        let won = match simulation.outcome() {
            MissionOutcome::Victory => true,
            MissionOutcome::Defeat => false,
            MissionOutcome::Running => return Err(bad("mission still running")),
        };
        let stage = w.mission.stage;
        let house = w.mission.house;
        let s = w.combat_statistics;
        let score = if won {
            s.score
        } else {
            (s.score as i16 / 10).max(0) as u16
        };
        let elapsed_ticks = simulation.elapsed_ticks() as u32;
        let (hours, minutes) = elapsed_registers(elapsed_ticks, true);
        let counts = [
            w.spice_income[0],
            w.spice_income[1],
            s.unit_kills,
            s.unit_losses,
            s.building_kills,
            s.building_losses,
        ];
        Ok(Self {
            won,
            house,
            stage,
            score,
            elapsed_ticks,
            hours: hours as u16,
            minutes: minutes as u16,
            counts,
            increments: std::array::from_fn(|i| bar_increment(counts[i * 2], counts[i * 2 + 1])),
            rank: assets.rank(score, won, stage)?,
            next_password: if won {
                assets.password(house, stage + 1)
            } else {
                None
            },
        })
    }
}

/// Original 02694E/026A96. Late defeat uses the source rival fallback;
/// typed retained map admissions replace raw record-slot inspection.
///
/// - `world` The mission world with the current entity and terrain state.
/// - `won` Whether won applies to this operation.
///
/// Returns the computed values in the order of the return tuple, or an error if the operation cannot complete.
pub fn ending_music(world: &World, won: bool) -> Result<(Option<House>, u16)> {
    let h = world.mission.house;
    if h.id() >= 3 {
        return Err(bad("noncampaign house"));
    }
    if won {
        return Ok((Some(h), [6, 7, 5][h.id()]));
    }
    let mut opponent = world.rival_house();
    let late = world.mission.stage == 8;
    if late && !world.has_rival_structure_record(opponent) {
        opponent = match (h, opponent) {
            (House::Harkonnen, House::Atreides) => House::Ordos,
            (House::Ordos, House::Harkonnen) => House::Atreides,
            (House::Atreides, House::Ordos) => House::Harkonnen,
            _ => opponent,
        };
    }
    Ok((Some(opponent), if late { [3, 4, 2][h.id()] } else { 1 }))
}

/// The banner state maintained across observations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BannerState {
    /// The vertical coordinate.
    pub y: u16,
    /// The delay stored for this banner state.
    pub delay: u8,
    /// The background stored for this banner state.
    pub background: u8,
    /// The cycle stored for this banner state.
    pub cycle: u8,
    /// The frame to render, decode, or advance.
    pub frame: u8,
}
impl Default for BannerState {
    /// Construct the initial value with its default settings.
    ///
    /// Returns the constructed banner state.
    fn default() -> Self {
        Self {
            y: 240,
            delay: 0,
            background: 0,
            cycle: 1,
            frame: 0,
        }
    }
}
impl BannerState {
    /// Accept any of A/B/C/Start from the sampled modal buttons.
    ///
    /// - `buttons` The packed controller button state.
    ///
    /// Returns whether the acknowledged test or action succeeded.
    pub fn acknowledged(buttons: u8) -> bool {
        buttons & 0xf0 != 0
    }

    /// Step the banner state.
    pub fn step(&mut self) {
        let old = self.delay;
        self.delay = old.wrapping_sub(1);
        if old as i8 <= 0 && self.y > 176 {
            self.y -= 1;
            self.delay = 2;
        }
        if self.frame >= 11 {
            self.background = self.cycle;
            self.cycle = (self.cycle + 1) & 3;
            self.frame = 1;
        } else {
            self.frame += 1;
        }
    }
}

/// The possible transition values used by result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Transition {
    /// The reload alternative for transition.
    Reload(u8),
    /// The enter finale alternative for transition.
    EnterFinale,
}

/// Stages of the result sequence.
#[derive(Debug, Clone)]
pub enum ResultPhase {
    /// The ceremony stage of the sequence.
    Ceremony(Ceremony),
    /// The banner stage of the sequence.
    Banner(BannerState),
    /// The message stage of the sequence.
    Message(Box<briefing::ResultMessage>),
    /// The statistics stage of the sequence.
    Statistics(Box<StatisticsScreen>),
    /// The returned stage of the sequence.
    Returned(Transition),
}

/// The possible banner transition values used by result.
#[derive(Debug, Clone)]
pub enum BannerTransition {
    /// The battlefield fade alternative for banner transition.
    BattlefieldFade {
        /// The fade stored for this battlefield fade.
        fade: PaletteFade,
        /// The flag associated with this battlefield fade, when present.
        flag: Option<FlagMotion>,
        /// Whether saved radar applies to this battlefield fade.
        saved_radar: bool,
    },
    /// The blanking alternative for banner transition.
    Blanking {
        /// The remaining stored for this blanking.
        remaining: u16,
        /// The flag associated with this blanking, when present.
        flag: Option<FlagMotion>,
    },
    /// The loading alternative for banner transition.
    Loading(u16),
    /// The reveal alternative for banner transition.
    Reveal(u16),
    /// The banner fade alternative for banner transition.
    BannerFade {
        /// The fade stored for this banner fade.
        fade: PaletteFade,
        /// The displayed stored for this banner fade.
        displayed: Palette,
    },
}

/// The possible statistics transition values used by result.
#[derive(Debug, Clone)]
pub(super) enum StatisticsTransition {
    /// The loading alternative for statistics transition.
    Loading(u16),
    /// The reveal alternative for statistics transition.
    Reveal(PaletteFade),
    /// The uploading alternative for statistics transition.
    Uploading(u8),
    /// The closing alternative for statistics transition.
    Closing {
        /// The fade stored for this closing.
        fade: PaletteFade,
        /// The displayed stored for this closing.
        displayed: Palette,
    },
}

/// The campaign ending used by the result module.
#[derive(Debug, Clone)]
pub struct CampaignEnding {
    /// The accumulated report of the operation.
    pub report: MissionReport,
    /// The phase stored for this campaign ending.
    pub phase: ResultPhase,
    /// The display tick stored for this campaign ending.
    display_tick: u64,
    /// The last ceremony observation stored for this campaign ending.
    last_ceremony_observation: u64,
    /// The banner transition associated with this campaign ending, when present.
    banner_transition: Option<BannerTransition>,
    /// The statistics transition associated with this campaign ending, when present.
    statistics_transition: Option<StatisticsTransition>,
}
impl CampaignEnding {
    /// Begin the at with control.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `viewport` The visible battlefield bounds for this operation.
    /// - `control` The player's selection and input state.
    ///
    /// Returns the resulting value, or an error if the operation cannot complete.
    pub fn begin_at_with_control(
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        viewport: crate::world::scripts::Viewport,
        control: &mut Control,
    ) -> Result<Self> {
        let report = MissionReport::capture(&assets.campaign, sim)?;
        let (flag_house, track) = ending_music(sim.world(), report.won)?;
        let mut next = sim.clone();
        if !report.won {
            if let Some(rival) = flag_house {
                next.latch_result_rival(rival);
            }
        }
        let mut next_control = *control;
        next.begin_result_music(assets, report.won);
        next.leave_control_mode(assets, &mut next_control)?;
        let saved_radar = next.begin_result_ceremony(assets, viewport)?;
        // The flag selector follows source ceremony cleanup in the shared RNG.
        let selector = next.campaign_random_mut().range(0, 3);
        let flag = flag_house
            .map(|house| FlagMotion::new(&assets.campaign.flag, house, selector))
            .transpose()?;
        if let Some(flag) = &flag {
            // A failed drawable admission is not retried by the renderer.
            next.admit_result_flag(assets, flag);
        }
        *sim = next;
        *control = next_control;
        Ok(Self {
            report,
            phase: ResultPhase::Ceremony(Ceremony {
                remaining: Ceremony::DURATION,
                flag,
                viewport,
                track,
                saved_radar,
            }),
            display_tick: sim.tick(),
            last_ceremony_observation: sim.tick(),
            banner_transition: None,
            statistics_transition: None,
        })
    }

    /// Obtain the banner transition for the campaign ending.
    ///
    /// Returns the banner transition if it is available.
    pub fn banner_transition(&self) -> Option<&BannerTransition> {
        self.banner_transition.as_ref()
    }

    /// Obtain the next briefing for the campaign ending.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `held` The controller buttons currently held.
    ///
    /// Returns the resulting `BriefingFlow`, or an error if the operation cannot complete.
    pub fn next_briefing(
        &self,
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        held: u8,
    ) -> Result<briefing::BriefingFlow> {
        let ResultPhase::Returned(Transition::Reload(stage)) = self.phase else {
            return Err(bad("mission results have not returned to the campaign"));
        };
        // The resumed caller checks music before consuming the elapsed
        // display waits since the ceremony's last actor pass.
        sim.resume_result_music(
            assets,
            (self.display_tick - self.last_ceremony_observation) as u16,
        )?;
        briefing::BriefingFlow::begin(assets, sim, self.report.house, stage, false, held)
    }

    /// Obtain the statistics palette for the campaign ending.
    ///
    /// Returns the statistics palette if it is available.
    pub(crate) fn statistics_palette(&self) -> Option<&Palette> {
        match &self.statistics_transition {
            Some(StatisticsTransition::Loading(_)) => Some(&[0; 64]),
            Some(StatisticsTransition::Reveal(fade)) => Some(fade.colors()),
            Some(StatisticsTransition::Closing { displayed, .. }) => Some(displayed),
            _ => None,
        }
    }

    /// A live ceremony projection clocks FIELD effects on the same
    /// retained descriptors it visits for the next frame.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `ack` Whether ack applies to this operation.
    /// - `project` The callback that projects the updated world into display state.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub fn step_projected(
        &mut self,
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        ack: bool,
        project: impl FnOnce(&mut World, Option<&FlagMotion>, u32, u32),
    ) -> Result<()> {
        self.step_inner(assets, sim, ack, |world, flag, credits, tick| {
            project(world, flag, credits, tick);
            true
        })
    }

    /// Step the inner.
    ///
    /// - `assets` The loaded game assets and tables used for this operation.
    /// - `sim` The sim to update.
    /// - `ack` Whether ack applies to this operation.
    /// - `observe` The observe used by this operation.
    ///
    /// Returns success after the operation completes, or the error that interrupted it.
    pub(crate) fn step_inner(
        &mut self,
        assets: &GameAssets,
        sim: &mut MissionSimulation,
        ack: bool,
        observe: impl FnOnce(&mut World, Option<&FlagMotion>, u32, u32) -> bool,
    ) -> Result<()> {
        if matches!(self.phase, ResultPhase::Returned(_)) {
            return Ok(());
        }
        sim.result_sound_tick();
        self.display_tick += 1;
        match &mut self.phase {
            ResultPhase::Ceremony(ceremony) => {
                let mut flag = ceremony.flag;
                if let Some(flag) = &mut flag {
                    flag.step();
                }
                sim.advance_result_ceremony(
                    assets,
                    self.display_tick,
                    ceremony.viewport,
                    flag.as_ref(),
                    observe,
                )?;
                ceremony.flag = flag;
                if ceremony.remaining == Ceremony::DURATION {
                    sim.start_result_track(assets, ceremony.track);
                }
                ceremony.remaining -= 1;
                if ceremony.remaining == 0 {
                    self.last_ceremony_observation = self.display_tick;
                    self.banner_transition = Some(BannerTransition::BattlefieldFade {
                        fade: PaletteFade::new(
                            assets.battlefield.atlas.palette,
                            [0; 64],
                            MISSION_FADE_DELAY,
                        ),
                        flag: ceremony.flag,
                        saved_radar: ceremony.saved_radar,
                    });
                    self.phase = ResultPhase::Banner(BannerState::default());
                }
            }
            ResultPhase::Banner(banner) => {
                match self.banner_transition.as_mut() {
                    Some(BannerTransition::BattlefieldFade {
                        fade,
                        flag,
                        saved_radar,
                    }) => {
                        if let Some(flag) = flag {
                            flag.step();
                        }
                        sim.project_result_fade(assets, flag.as_ref(), observe);
                        if fade.observe() {
                            sim.restore_result_radar(*saved_radar);
                            // The banner's equal-black wait still uses the
                            // timed ceremony callback with the display off.
                            self.banner_transition = Some(BannerTransition::Blanking {
                                remaining: MISSION_FADE_DELAY,
                                flag: *flag,
                            });
                        }
                    }
                    Some(BannerTransition::Blanking { remaining, flag }) => {
                        if let Some(flag) = flag {
                            flag.step();
                        }
                        sim.project_result_fade(assets, flag.as_ref(), observe);
                        *remaining -= 1;
                        if *remaining == 0 {
                            sim.finish_result_ceremony();
                            self.report = MissionReport::capture(&assets.campaign, sim)?;
                            if !sim.has_runtime_clock() {
                                self.report.update_elapsed(
                                    self.report.elapsed_ticks + u32::from(Ceremony::DURATION),
                                );
                            }
                            let art = &assets.campaign.banners[usize::from(self.report.won)];
                            self.banner_transition = Some(BannerTransition::Loading(
                                art.load_observations(&assets.screens),
                            ));
                        }
                    }
                    Some(BannerTransition::Loading(remaining)) => {
                        *remaining -= 1;
                        if *remaining == 0 {
                            self.banner_transition =
                                Some(BannerTransition::Reveal(MISSION_FADE_DELAY));
                        }
                    }
                    Some(BannerTransition::Reveal(remaining)) => {
                        *remaining -= 1;
                        if *remaining == 0 {
                            self.banner_transition = None;
                        }
                    }
                    Some(BannerTransition::BannerFade { fade, displayed }) => {
                        *displayed = *fade.colors();
                        if fade.observe() {
                            self.banner_transition = None;
                            sim.begin_result_message_music(
                                assets,
                                self.report.won && self.report.stage == 9,
                            );
                            self.phase =
                                ResultPhase::Message(Box::new(briefing::ResultMessage::begin(
                                    &assets.campaign.briefing,
                                    self.report.house,
                                    self.report.stage,
                                    self.report.won,
                                    sim.session_display_tick(),
                                )?));
                        }
                    }
                    None => {
                        let first_poll = banner.frame == 0;
                        let previous_background = banner.background;
                        banner.step();
                        if ack {
                            let art = &assets.campaign.banners[usize::from(self.report.won)];
                            let mut colors = art.background_palette(&assets.screens)?;
                            let mut displayed = colors;
                            displayed[48..].copy_from_slice(&art.sprite_palette);
                            colors[48..].copy_from_slice(&art.fade_palette);
                            let mut fade = PaletteFade::new(colors, [0; 64], MISSION_FADE_DELAY);
                            // Black first waits for any just-queued art.
                            // Otherwise this is the first palette wait.
                            if !first_poll && banner.background == previous_background {
                                displayed = *fade.colors();
                                fade.observe();
                            }
                            self.banner_transition =
                                Some(BannerTransition::BannerFade { fade, displayed });
                        }
                    }
                }
            }
            ResultPhase::Message(message) => {
                // The banner restores the timed callback before both
                // black waits. The Mentat loader then clears it.
                if message.observes_ceremony_clock() {
                    sim.observe_result_clock();
                }
                match message.step(&assets.campaign.briefing, sim.campaign_random_mut(), ack)? {
                    briefing::ResultMessageStep::Active => {}
                    briefing::ResultMessageStep::StopEntrySound => {
                        sim.result_cue(assets, crate::audio::dispatch::Cue::Stop(41));
                    }
                    briefing::ResultMessageStep::Cleared => {
                        if sim.has_runtime_clock() {
                            self.report.update_elapsed(sim.elapsed_ticks() as u32);
                        }
                        self.phase = ResultPhase::Statistics(Box::new(StatisticsScreen::begin(
                            &assets.campaign,
                            self.report.clone(),
                        )));
                        self.statistics_transition =
                            Some(StatisticsTransition::Loading(MISSION_FADE_DELAY + 8));
                    }
                }
            }
            ResultPhase::Statistics(stats) => {
                if let Some(transition) = self.statistics_transition.as_mut() {
                    match transition {
                        StatisticsTransition::Loading(remaining) => {
                            *remaining -= 1;
                            if *remaining == 0 {
                                self.statistics_transition =
                                    Some(StatisticsTransition::Reveal(PaletteFade::new(
                                        [0; 64],
                                        assets.campaign.statistics_palette,
                                        MISSION_FADE_DELAY,
                                    )));
                            }
                        }
                        StatisticsTransition::Reveal(fade) => {
                            if fade.observe() {
                                // Font and summary window follow the backdrop reveal.
                                self.statistics_transition =
                                    Some(StatisticsTransition::Uploading(2));
                            }
                        }
                        StatisticsTransition::Uploading(remaining) => {
                            *remaining -= 1;
                            if *remaining == 0 {
                                self.statistics_transition = None;
                            }
                        }
                        StatisticsTransition::Closing { fade, displayed } => {
                            *displayed = *fade.colors();
                            if fade.observe() {
                                sim.finish_result_music(assets);
                                self.statistics_transition = None;
                                self.phase = ResultPhase::Returned(
                                    if self.report.won && self.report.stage == 9 {
                                        Transition::EnterFinale
                                    } else {
                                        Transition::Reload(
                                            self.report.stage + u8::from(self.report.won),
                                        )
                                    },
                                );
                            }
                        }
                    }
                    return Ok(());
                }
                let password_visible = stats.password_visible;
                if stats.step(&assets.campaign, ack) {
                    sim.result_cue(assets, crate::audio::dispatch::Cue::Effect(52));
                }
                if stats.progress == StatisticsProgress::Returned {
                    sim.result_cue(assets, crate::audio::dispatch::Cue::DirectUngated(41));
                    let displayed = assets.campaign.statistics_palette;
                    self.statistics_transition = Some(StatisticsTransition::Closing {
                        fade: PaletteFade::new(displayed, [0; 64], MISSION_FADE_DELAY),
                        displayed,
                    });
                } else if stats.progress == StatisticsProgress::CopyPause
                    || (!password_visible && stats.password_visible)
                {
                    self.statistics_transition = Some(StatisticsTransition::Uploading(1));
                }
            }
            ResultPhase::Returned(_) => {} // coverage-exclude: A returned result exits before the phase dispatch.
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{BuildingKind, Cell, HealthRatio, Setup, StructureMode, StructureSpawn},
        test_fixtures,
        world::scripts::GameRandom,
    };

    #[test]
    fn late_defeat_uses_the_fallback_rival_only_without_a_qualifying_record() {
        let assets = test_fixtures::assets();
        for (house, rival, fallback, music) in [
            (House::Harkonnen, House::Atreides, House::Ordos, 3),
            (House::Ordos, House::Harkonnen, House::Atreides, 2),
            (House::Atreides, House::Ordos, House::Harkonnen, 4),
        ] {
            for with_rival in [false, true] {
                let mut setup = vec![Setup::Map(1)];
                let colony = Cell { x: 32, y: 36 };
                if with_rival {
                    setup.push(Setup::Structure(StructureSpawn {
                        owner: rival,
                        kind: BuildingKind::from_id(9).unwrap(),
                        cell: colony,
                        mode: StructureMode::FindOrCreate {
                            scenario_id: 29,
                            declared_health: HealthRatio::from_raw(256),
                        },
                    }));
                }
                let mut world = World::initialize(
                    test_fixtures::mission(house, 8, setup),
                    &assets.catalog,
                    &assets.battlefield,
                    &assets.world_rules,
                    &assets.programs,
                )
                .unwrap();
                world.set_result_rival(rival);
                assert_eq!(world.has_rival_structure_record(rival), with_rival);
                let opponent = if with_rival { rival } else { fallback };
                assert_eq!(
                    ending_music(&world, false).unwrap(),
                    (Some(opponent), music)
                );
                if let Some(id) = world.map.at(colony).building {
                    world.demolish_building(&assets, id).unwrap();
                    assert!(world.building(id).is_none());
                    assert!(world.has_rival_structure_record(rival));
                    assert_eq!(ending_music(&world, false).unwrap(), (Some(rival), music));
                }
            }
        }
    }

    #[test]
    fn mission_results_require_a_finished_pass_and_reserve_the_final_rank_for_victory() {
        let assets = test_fixtures::assets();
        let world = World::from_assets(&assets, House::Atreides, 8).unwrap();
        let simulation =
            MissionSimulation::new(world, GameRandom::new([121, 65, 137]), 0, u64::MAX);
        assert!(MissionReport::capture(&assets.campaign, &simulation)
            .unwrap_err()
            .to_string()
            .contains("mission still running"));
        assert!(assets.campaign.rank(u16::MAX, false, 9).is_err());
        assert!(assets.campaign.rank(u16::MAX, true, 8).is_err());
        assert!(assets.campaign.rank(u16::MAX, true, 9).is_ok());
        assert!(assets.campaign.rank(u16::MAX - 1, false, 8).is_ok());
    }

    #[test]
    fn ending_music_checks_the_mission_owner_and_preserves_an_unmapped_rival() {
        use crate::mission::HouseSetup;

        let assets = test_fixtures::assets();
        let mission = test_fixtures::mission(
            House::Atreides,
            8,
            vec![
                Setup::Map(1),
                Setup::House(HouseSetup {
                    house: House::Fremen,
                    human: false,
                    initial_credits: 583,
                    credit_goal: 96,
                    unit_limit: 6,
                }),
            ],
        );
        let mut world = World::initialize(
            mission,
            &assets.catalog,
            &assets.battlefield,
            &assets.world_rules,
            &assets.programs,
        )
        .unwrap();
        assert!(!world.has_rival_structure_record(House::Fremen));
        assert_eq!(
            ending_music(&world, false).unwrap(),
            (Some(House::Fremen), 4)
        );
        world.mission.house = House::Fremen;
        assert!(ending_music(&world, false)
            .unwrap_err()
            .to_string()
            .contains("noncampaign house"));
    }

    #[test]
    fn result_observations_validate_the_next_view_and_keep_returned_state_still() {
        use crate::presentation::campaign as raster;
        use crate::presentation::live::Camera;

        let assets = test_fixtures::assets();
        let house = House::Atreides;
        let mut world = World::from_assets(&assets, house, 8).unwrap();
        world.mission.conditions.victory_flags = 4;
        world.mission.conditions.ending_flags = 4;
        world.houses[house.id()].credit_goal = 0;
        let viewport = Camera::new(&world).viewport();
        let mut simulation =
            MissionSimulation::new(world, GameRandom::new([67, 143, 98]), 0, u64::MAX);
        assert!((1..=600).any(|tick| {
            simulation.advance(&assets, tick, viewport);
            simulation.outcome() == MissionOutcome::Victory
        }));
        let mut ending = CampaignEnding::begin_at_with_control(
            &assets,
            &mut simulation,
            viewport,
            &mut Control::default(),
        )
        .unwrap();
        assert!(raster::result(&assets, &ending)
            .unwrap_err()
            .to_string()
            .contains("ceremony needs the live battlefield"));
        let mut statistics = StatisticsScreen::begin(&assets.campaign, ending.report.clone());
        statistics.background.fill(1);
        let untransitioned = raster::statistics(&assets, &statistics).unwrap();
        ending.phase = ResultPhase::Statistics(Box::new(statistics));
        assert_eq!(raster::result(&assets, &ending).unwrap(), untransitioned);
        let random = simulation.random();
        let early = ending
            .next_briefing(&assets, &mut simulation, 0)
            .unwrap_err();
        assert!(early
            .to_string()
            .contains("mission results have not returned"));
        assert_eq!(simulation.random(), random);

        ending.phase = ResultPhase::Banner(BannerState::default());
        ending.banner_transition = Some(BannerTransition::BannerFade {
            fade: PaletteFade::new([0; 64], [0; 64], 1),
            displayed: [0; 64],
        });
        ending.report.stage = 10;
        let error = ending
            .step_inner(&assets, &mut simulation, false, |_, _, _, _| false)
            .unwrap_err();
        assert!(error.to_string().contains("briefing stage"));
        assert!(matches!(ending.phase, ResultPhase::Banner(_)));

        ending.phase = ResultPhase::Returned(Transition::Reload(9));
        assert!(raster::result(&assets, &ending)
            .unwrap_err()
            .to_string()
            .contains("result already acknowledged"));
        let tick = simulation.session_display_tick();
        let mut projected = false;
        ending
            .step_projected(&assets, &mut simulation, true, |_, _, _, _| {
                // coverage-exclude-start: A returned result never requests another projection.
                projected = true
            })
            // coverage-exclude-end
            .unwrap();
        assert!(!projected);
        assert_eq!(simulation.session_display_tick(), tick);
        assert!(matches!(
            ending.phase,
            ResultPhase::Returned(Transition::Reload(9))
        ));
    }
}
