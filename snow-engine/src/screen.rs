use std::collections::HashSet;
use std::time::{Duration, Instant};

use snowhush_core::geometry::V2;
use snowhush_core::simulation::{Pace, SnowSimulation, WindowId, WindowSurface};

use crate::damage::Damage;
use crate::desktop::{Desktop, Monitor, Power, Settings};
use crate::egl::{EGLSurface, Egl};
use crate::render::{Ambient, Renderer, Scene};
use crate::sticker::Sticker;
use crate::wl::{Wayland, WlWindow};

const FADE_OUT: f32 = 0.25;
const FADE_IN: f32 = 0.35;
pub const AWAY: V2 = V2::new(-10_000.0, -10_000.0);
const REST: Duration = Duration::from_secs(1);
const FRAME_WAIT: Duration = Duration::from_secs(1);
const IDLE_FPS: u32 = 10;
const FOLLOWING_FPS: u32 = 240;
const QUICK_RENDER: Duration = Duration::from_millis(4);
const FOLLOWING: Duration = Duration::from_millis(300);
const BATTERY_CALM_FPS: u32 = 15;
const BATTERY_FASTEST_FPS: u32 = 30;
const RENEW_AFTER: u32 = 3;
const RETRY: Duration = Duration::from_millis(250);
const FAILURE_LOG: Duration = Duration::from_secs(60);
pub const APP_ID: &str = "org.snowhush.Overlay";

pub struct Screen {
    pub monitor: Monitor,
    pub simulation: SnowSimulation,
    pub picture: Option<crate::picture::PictureSnow>,
    pub sticker: Option<Sticker>,
    pub sticker_done: bool,
    pub window: WlWindow,
    surface: EGLSurface,
    pub next_due: Instant,
    last_step: Option<Instant>,
    idle_frames: u32,
    surfaces: Vec<WindowSurface>,
    windows_seen: u64,
    committed_at: Option<Instant>,
    reports_seen: u64,
    render_time: Duration,
    windows_changed_at: Instant,
    covered: bool,
    opacity: f32,
    cleared: bool,
    damage: Damage,
    pub damaged: f32,
    lantern: V2,
    waiting_since: Option<Instant>,
    postponed_from: Option<Instant>,
    hidden: bool,
    must_draw: bool,
    failures: u32,
    failure_logged: Option<Instant>,
}

impl Screen {
    pub fn new(wayland: &Wayland, egl: &Egl, monitor: Monitor, settings: &Settings, now: Instant) -> Result<Screen, String> {
        let size = (monitor.area.width, monitor.area.height);
        let mut window = wayland.create_window(&title(monitor.index), APP_ID, size);
        window.set_fallback_size(size);
        let surface = egl.create_window_surface(window.egl_window)?;
        egl.make_current(surface)?;
        egl.no_vsync();
        let mut simulation = SnowSimulation::new(size.0 as f32, size.1 as f32, settings.intensity);
        simulation.thaws = settings.melt;
        simulation.accumulates = settings.accumulates();
        simulation.ground_settles = settings.ground;
        simulation.ground_at_edge = monitor.ground_at_edge();
        simulation.set_modes(&settings.modes);
        simulation.falling_opacity = settings.opacity;
        simulation.picture_frost = settings.wallpaper;
        simulation.set_wind(settings.blowing());
        simulation.picture_depth = settings.depth;
        simulation.restore_picture(settings.picture_level as f32 / 1000.0);
        crate::log!("monitor {}: obszar {:?}, skala {}", monitor.index, monitor.area, monitor.scale);
        let mut screen = Screen {
            monitor,
            simulation,
            picture: None,
            sticker: None,
            sticker_done: false,
            window,
            surface,
            next_due: now,
            last_step: None,
            idle_frames: 0,
            surfaces: Vec::new(),
            windows_seen: 0,
            committed_at: None,
            reports_seen: 0,
            render_time: Duration::from_millis(16),
            windows_changed_at: now,
            covered: false,
            opacity: 1.0,
            cleared: false,
            damage: Damage::new(),
            damaged: 0.0,
            lantern: AWAY,
            waiting_since: None,
            postponed_from: None,
            hidden: false,
            must_draw: false,
            failures: 0,
            failure_logged: None,
        };
        screen.apply_sharpness(settings.sharp);
        Ok(screen)
    }

    pub fn update_monitor(&mut self, monitor: Monitor, settings: &Settings) {
        if monitor == self.monitor {
            return;
        }
        let size = (monitor.area.width, monitor.area.height);
        self.window.set_fallback_size(size);
        crate::log!("monitor {}: nowy obszar {:?}, skala {}", monitor.index, monitor.area, monitor.scale);
        self.simulation.ground_at_edge = monitor.ground_at_edge();
        self.monitor = monitor;
        self.apply_sharpness(settings.sharp);
    }

    pub fn apply_sharpness(&mut self, sharp: bool) {
        let scale = if sharp { self.monitor.scale.ceil().max(1.0) as i32 } else { 1 };
        self.window.set_buffer_scale(scale);
        self.damage.invalidate();
        self.wake(Instant::now());
    }

    pub fn handle_configure(&mut self) {
        if let Some((width, height)) = self.window.take_configure() {
            let (w, h) = (width as f32, height as f32);
            if (w - self.simulation.width()).abs() > 0.5 || (h - self.simulation.height()).abs() > 0.5 {
                crate::log!("monitor {}: okno {}×{}", self.monitor.index, width, height);
                self.simulation.resize(w, h);
                self.surfaces.clear();
                self.windows_seen = 0;
            }
            self.damage.invalidate();
            self.must_draw = true;
            self.waiting_since = None;
            self.postponed_from = None;
            self.wake(Instant::now());
        }
    }

    pub fn destroy(self, wayland: &Wayland, egl: &Egl) {
        if !self.surface.is_null() {
            egl.destroy_surface(self.surface);
        }
        wayland.destroy_window(self.window);
    }

    pub fn frame_failed(&mut self, egl: &Egl, error: &str, now: Instant) {
        self.failures += 1;
        if self.failure_logged.is_none_or(|at| now.duration_since(at) >= FAILURE_LOG) {
            self.failure_logged = Some(now);
            crate::log!("monitor {}: klatka nieudana, {} z rzędu: {error}", self.monitor.index, self.failures);
        }
        if self.failures.is_multiple_of(RENEW_AFTER) {
            if !self.surface.is_null() {
                egl.destroy_surface(std::mem::replace(&mut self.surface, std::ptr::null_mut()));
            }
            match egl.create_window_surface(self.window.egl_window) {
                Ok(surface) => {
                    self.surface = surface;
                    crate::log!("monitor {}: powierzchnia rysowania utworzona na nowo", self.monitor.index);
                }
                Err(error) => crate::log!("monitor {}: nie można utworzyć powierzchni: {error}", self.monitor.index),
            }
        }
        self.damage.invalidate();
        self.must_draw = true;
        self.waiting_since = None;
        self.postponed_from = None;
        self.next_due = self.next_due.max(now + RETRY);
    }

    pub fn frame_succeeded(&mut self) {
        if self.failures > 0 {
            crate::log!("monitor {}: rysuje znowu po {} nieudanych klatkach", self.monitor.index, self.failures);
            self.failures = 0;
            self.failure_logged = None;
        }
    }

    pub fn check_frame_callback(&mut self) -> Option<Duration> {
        if self.waiting_since.is_some() && !self.window.frame_pending() {
            self.waiting_since = None;
            if let Some(planned) = self.postponed_from.take() {
                self.next_due = planned;
            }
            return Some(self.committed_at.take().map_or(Duration::ZERO, |at| at.elapsed()));
        }
        None
    }

    pub fn waiting(&self) -> bool {
        self.waiting_since.is_some()
    }

    pub fn wake(&mut self, now: Instant) {
        self.next_due = self.next_due.min(now);
    }

    pub fn resume(&mut self) {
        self.last_step = None;
        self.next_due = Instant::now();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        renderer: &mut Renderer,
        egl: &Egl,
        desktop: &Desktop,
        settings: &Settings,
        power: Power,
        (light, night): ([f32; 3], f32),
        time: f32,
        now: Instant,
    ) -> Result<bool, String> {
        if !self.window.configured {
            self.next_due = now + Duration::from_millis(100);
            return Ok(false);
        }
        if self.surface.is_null() {
            return Err("brak powierzchni rysowania".into());
        }
        let hidden =settings.rest_when_hidden && !settings.over_windows && desktop.top_covers(&self.monitor.area, self.monitor.shelf);
        if hidden != self.hidden {
            crate::log!("monitor {}: {}", self.monitor.index, if hidden { "śnieg zasłonięty oknem" } else { "śnieg znów widoczny" });
            self.hidden = hidden;
        }
        let covered = desktop.covered(self.monitor.index) || hidden;
        if covered != self.covered {
            crate::log!("monitor {}: {}", self.monitor.index, if covered { "zasłonięty" } else { "odsłonięty" });
            self.covered = covered;
            if !covered {
                self.resume();
            }
        }
        if covered && self.opacity <= 0.0 {
            if !self.cleared || std::mem::take(&mut self.must_draw) {
                egl.make_current(self.surface)?;
                renderer.clear(self.window.buffer_size());
                egl.swap(self.surface)?;
                self.cleared = true;
                self.damage.invalidate();
            }
            self.next_due = now + Duration::from_millis(250);
            return Ok(false);
        }

        let fresh_report = desktop.moving && desktop.reports != self.reports_seen && self.render_time < QUICK_RENDER;
        self.reports_seen = desktop.reports;
        if let Some(since) = self.waiting_since {
            if !fresh_report && now.duration_since(since) < FRAME_WAIT {
                self.postponed_from = Some(self.postponed_from.map_or(self.next_due, |p| p.min(self.next_due)));
                self.next_due = since + FRAME_WAIT;
                return Ok(false);
            }
            self.waiting_since = None;
            self.postponed_from = None;
        }

        let elapsed = self.last_step.map_or(1.0 / 60.0, |last| now.duration_since(last).as_secs_f32().min(0.25));
        let substeps = (elapsed / 0.05).ceil().max(1.0) as usize;
        let dt = elapsed / substeps as f32;
        self.last_step = Some(now);
        let target = if covered { 0.0 } else { 1.0 };
        let fading = self.opacity != target;
        if fading {
            let step = elapsed / if covered { FADE_OUT } else { FADE_IN };
            self.opacity = if target > self.opacity { (self.opacity + step).min(1.0) } else { (self.opacity - step).max(0.0) };
        }
        if settings.snow_on_windows {
            self.follow(desktop, now);
        }
        let cursor = desktop.cursor.map_or(AWAY, |(x, y)| self.local(x, y));
        let mut changed = false;
        for _ in 0..substeps {
            changed |= self.simulation.step(dt, cursor);
        }
        let (width, height) = (self.simulation.width(), self.simulation.height());
        let reach = crate::render::LANTERN_REACH;
        let near = |p: V2| p.x > -reach && p.x < width + reach && p.y > -reach && p.y < height + reach;
        let lantern_moved = night > 0.0 && (cursor - self.lantern).length() > 0.5 && (near(cursor) || near(self.lantern));
        self.lantern = cursor;
        changed |= lantern_moved || fading || std::mem::take(&mut self.must_draw);

        let mut fastest: u32 = 60;
        let mut calm = if power == Power::Saver { settings.calm_fps.min(24) } else { settings.calm_fps };
        if settings.battery_slowdown && power != Power::Full {
            calm = calm.min(BATTERY_CALM_FPS);
            fastest = fastest.min(BATTERY_FASTEST_FPS);
        }
        let mut rate = match self.simulation.pace() {
            Pace::Calm if !lantern_moved && !fading => calm,
            _ => fastest.max(calm),
        };
        if settings.idle_slowdown && desktop.idle {
            rate = rate.min(IDLE_FPS);
        }
        if settings.snow_on_windows && (desktop.moving || now.duration_since(self.windows_changed_at) < FOLLOWING) {
            rate = FOLLOWING_FPS;
        }
        self.next_due = now + Duration::from_secs_f64(1.0 / rate as f64);
        if self.simulation.is_empty() {
            self.next_due = now + REST;
        }
        self.idle_frames = if changed { 0 } else { self.idle_frames + 1 };
        let visible = self.simulation.has_snow() || self.simulation.sprite_count() > 0;
        if !(changed || (self.simulation.has_snow() && self.idle_frames.is_multiple_of(2))) {
            if !visible && !self.cleared {
                egl.make_current(self.surface)?;
                renderer.clear(self.window.buffer_size());
                egl.swap(self.surface)?;
                self.cleared = true;
                self.damage.invalidate();
            }
            return Ok(false);
        }
        self.cleared = false;
        egl.make_current(self.surface)?;
        let ambient = Ambient { light, shadow_tint: [0.0; 4], night, lantern: cursor };
        let masks = if settings.over_windows {
            Vec::new()
        } else {
            desktop.masks(&self.monitor.area, (self.simulation.width(), self.simulation.height()))
        };
        let size = self.window.buffer_size();
        let scale = self.window.buffer_scale() as f32;
        let hidden = self.sticker.as_ref().filter(|s| s.attached && !s.retiring).and_then(|s| self.frame_of(s.id)).map(|f| Sticker::edge(&f));
        let drawn = renderer.draw(&self.simulation, size, scale, ambient, time, &masks, self.opacity, Scene::Whole { without: hidden })?;
        let rects = if drawn.extras || fading {
            self.damage.invalidate();
            None
        } else {
            self.damage.compute(size, scale, renderer.sprites(drawn.sprites), &drawn.piles)
        };
        self.window.request_frame();
        egl.swap_damaged(self.surface, rects.as_deref())?;
        self.waiting_since = Some(now);
        let committed = Instant::now();
        self.render_time = committed.duration_since(now);
        self.committed_at.get_or_insert(committed);
        self.damaged = self.damage.last_fraction;
        self.draw_sticker(renderer, egl, ambient, time, &masks)?;
        Ok(true)
    }

    fn frame_of(&self, id: u64) -> Option<snowhush_core::geometry::Rect> {
        self.surfaces.iter().find(|surface| surface.id as u64 == id).map(|surface| surface.frame)
    }

    pub fn shows_window(&self, id: u64) -> bool {
        self.frame_of(id).is_some()
    }

    fn draw_sticker(&mut self, renderer: &mut Renderer, egl: &Egl, ambient: Ambient, time: f32, masks: &[[f32; 4]]) -> Result<(), String> {
        let Some(sticker) = &self.sticker else { return Ok(()) };
        if sticker.retiring {
            self.sticker_done = true;
            return Ok(());
        }
        let Some(frame) = self.frame_of(sticker.id) else {
            self.sticker_done = true;
            return Ok(());
        };
        let units = (
            self.simulation.width() / self.monitor.area.width.max(1) as f32,
            self.simulation.height() / self.monitor.area.height.max(1) as f32,
        );
        if !sticker.fits((frame.width / units.0).round() as i32) {
            self.sticker_done = true;
            return Ok(());
        }
        let simulation = &self.simulation;
        if let Some(sticker) = &mut self.sticker {
            sticker.draw(renderer, egl, simulation, &frame, units, ambient, time, masks)?;
        }
        Ok(())
    }

    fn follow(&mut self, desktop: &Desktop, now: Instant) {
        if desktop.generation == self.windows_seen {
            return;
        }
        self.windows_seen = desktop.generation;
        self.simulation.forget_closed(|id| desktop.exists(id as u64));
        let surfaces = desktop.surfaces(&self.monitor.area, (self.simulation.width(), self.simulation.height()), Some(self.monitor.index));
        if surfaces == self.surfaces {
            return;
        }
        let since = now.duration_since(self.windows_changed_at).as_secs_f32();
        let interval = if desktop.moving || since < 0.1 { since.min(0.25) } else { 1.0 / 60.0 };
        let elsewhere: HashSet<WindowId> = self
            .surfaces
            .iter()
            .map(|surface| surface.id)
            .filter(|&id| !surfaces.iter().any(|surface| surface.id == id) && desktop.is_elsewhere(id as u64))
            .collect();
        self.simulation.update_windows(&surfaces, interval, &HashSet::new(), &elsewhere, false);
        self.surfaces = surfaces;
        self.windows_changed_at = now;
    }

    pub fn rewatch(&mut self) {
        self.windows_seen = 0;
    }

    pub fn drop_window_snow(&mut self) {
        self.simulation.update_windows(&[], 0.1, &HashSet::new(), &HashSet::new(), false);
        self.surfaces.clear();
        self.windows_seen = 0;
    }

    pub fn local(&self, x: f32, y: f32) -> V2 {
        let area = &self.monitor.area;
        let sx = self.simulation.width() / area.width.max(1) as f32;
        let sy = self.simulation.height() / area.height.max(1) as f32;
        V2::new((x - area.x as f32) * sx, ((area.y + area.height) as f32 - y) * sy)
    }
}

pub fn title(index: usize) -> String {
    format!("snowhush-overlay-{index}")
}
