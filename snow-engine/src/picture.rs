use std::sync::mpsc;
use std::time::{Duration, Instant};

use snowhush_core::geometry::V2;
use snowhush_core::simulation::{COLUMN_WIDTH, SnowSimulation};
use snowhush_core::snowman::room::Room;
use snowhush_core::snowman::writing;
use snowhush_core::snowman::{Drawing, Fight, Ground};
use snowhush_core::wallpaper::Scene;

use crate::desktop::{Area, Monitor};
use crate::egl::{EGLSurface, Egl};
use crate::helper::Fonts;
use crate::render::{Lying, Painting, Renderer};
use crate::wallpaper::Wallpaper;
use crate::wl::{Wayland, WlWindow};

const REDRAW: Duration = Duration::from_millis(150);
const MOVING: Duration = Duration::from_millis(33);
const APP_ID: &str = "org.snowhush.Overlay";

pub fn title(index: usize) -> String {
    format!("snowhush-wallpaper-{index}")
}

pub struct PictureSnow {
    index: usize,
    window: WlWindow,
    surface: EGLSurface,
    wallpaper: Option<Wallpaper>,
    reading: Option<(Wallpaper, mpsc::Receiver<Option<Scene>>)>,
    read: Option<Wallpaper>,
    read_size: (u32, u32),
    scene: Option<Scene>,
    painting: Option<Painting>,
    given: Option<([f32; 4], [f32; 2])>,
    drawn_version: Option<u64>,
    drawn_at: Instant,
    showing: bool,
    fight: Option<Fight>,
    offset: V2,
    pub visible: bool,
    started: Instant,
    taking: Vec<[i32; 4]>,
    said: Vec<String>,
    generation: u64,
    view: [f32; 2],
    presented_at: Instant,
    practiced: Instant,
}

impl PictureSnow {
    pub fn new(wayland: &Wayland, egl: &Egl, monitor: &Monitor) -> Result<PictureSnow, String> {
        let bounds = monitor.bounds;
        let size = (bounds.width.max(1), bounds.height.max(1));
        let mut window = wayland.create_window(&title(monitor.index), APP_ID, size);
        window.set_fallback_size(size);
        window.set_buffer_scale((monitor.scale.ceil() as i32).clamp(1, 3));
        let surface = egl.create_window_surface(window.egl_window)?;
        egl.make_current(surface)?;
        egl.no_vsync();
        crate::log!("monitor {}: warstwa tapety {}×{}", monitor.index, size.0, size.1);
        Ok(PictureSnow {
            index: monitor.index,
            window,
            surface,
            wallpaper: None,
            reading: None,
            read: None,
            read_size: (0, 0),
            scene: None,
            painting: None,
            given: None,
            drawn_version: None,
            drawn_at: Instant::now(),
            showing: false,
            fight: None,
            offset: V2::ZERO,
            visible: true,
            started: Instant::now(),
            taking: Vec::new(),
            said: Vec::new(),
            generation: 0,
            view: [size.0 as f32, size.1 as f32],
            presented_at: Instant::now(),
            practiced: Instant::now(),
        })
    }

    pub fn handle_configure(&mut self, renderer: &mut Renderer, egl: &Egl) {
        if let Some((width, height)) = self.window.take_configure() {
            self.view = [width as f32, height as f32];
            self.drawn_version = None;
            self.taking.clear();
            self.showing = true;
            self.clear(renderer, egl);
        }
    }

    pub fn show(&mut self, wallpaper: Option<Wallpaper>, renderer: &Renderer, simulation: &mut SnowSimulation) {
        if wallpaper == self.wallpaper {
            return;
        }
        crate::log!("monitor {}: tapeta {:?}", self.index, wallpaper.as_ref().map(|wallpaper| &wallpaper.path));
        let other = matches!((&self.wallpaper, &wallpaper), (Some(old), Some(new)) if old.path != new.path);
        self.wallpaper = wallpaper;
        self.forget(renderer, simulation);
        if other {
            simulation.restore_picture(0.0);
        }
    }

    fn forget(&mut self, renderer: &Renderer, simulation: &mut SnowSimulation) {
        self.read = None;
        self.scene = None;
        self.given = None;
        self.fight = None;
        simulation.set_keeps_awake(false);
        if let Some(painting) = self.painting.take() {
            renderer.unpaint(painting);
        }
        simulation.set_picture(None, None);
        self.showing = false;
        self.drawn_version = None;
    }

    fn clear(&mut self, renderer: &mut Renderer, egl: &Egl) {
        if self.showing && egl.make_current(self.surface).is_ok() {
            renderer.clear_surface(self.window.buffer_size());
            let _ = egl.swap(self.surface);
        }
        self.showing = false;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        renderer: &mut Renderer,
        egl: &Egl,
        wayland: &Wayland,
        simulation: &mut SnowSimulation,
        monitor: &Monitor,
        frost: bool,
        fighting: bool,
        room: &mut Room,
        main: bool,
        hint: &str,
        fonts: &mut Fonts,
        now: Instant,
    ) {
        let bounds = monitor.bounds;
        let area = monitor.area;
        self.take_reading(renderer, simulation, &bounds);
        let Some(scene) = &self.scene else { return };
        let view = self.view;
        let place = [(area.x - bounds.x) as f32, (area.y - bounds.y) as f32, simulation.width(), simulation.height()];
        if self.given.map(|(given, _)| given) != Some(place) {
            let (terrain, light, origin) = scene.cropped(place);
            simulation.set_picture(Some(&terrain), Some(&light));
            self.given = Some((place, origin));
        }
        self.offset = V2::new(place[0], view[1] - place[1] - place[3]);
        let fighting = fighting && simulation.picture_depth;
        if fighting && self.fight.is_none() {
            let screen = V2::new(view[0], view[1]);
            let ground = Ground::new(scene, screen).unwrap_or_else(|| Ground::strip(scene, screen, self.offset.y));
            crate::log!("monitor {}: bitwa na śnieżki {}", self.index, if ground.in_front { "na pasie u dołu" } else { "na ziemi z tapety" });
            let seed = now.duration_since(self.started).as_nanos() as u64 ^ 0xA5A5_5A5A;
            self.fight = Fight::new(ground, self.seconds(now), seed);
        } else if !fighting {
            self.fight = None;
        }
        simulation.set_keeps_awake(self.fight.is_some());
        let mut moved = false;
        let seconds = self.seconds(now);
        let offset = self.offset;
        if let Some(fight) = &mut self.fight {
            fight.follow(room, main, seconds);
            let covers: Vec<[f32; 4]> =
                simulation.covers.iter().map(|c| [c[0] + offset.x, c[1] + offset.y, c[2] + offset.x, c[3] + offset.y]).collect();
            moved = fight.step(seconds, simulation, offset, &covers, self.visible, room);
        }
        let snowmen = self.fight.as_ref().map(|fight| fight.drawings(room)).unwrap_or_default();
        let words = if self.fight.is_some() { writing::shown(&snowmen, room, hint, main, view) } else { Vec::new() };
        let said: Vec<String> = words.iter().map(|shown| shown.writing.key.clone()).collect();
        let changed = said != self.said || fonts.generation != self.generation;
        self.said = said;
        self.generation = fonts.generation;
        let generation = fonts.generation;
        let cleared = simulation.take_picture_cleared();
        let (level, veil) = (simulation.picture_level(), simulation.picture_veil());
        let snow = frost && !cleared && (level > 0.0 || veil > 0.0 || simulation.has_picture_dabs());
        let size = self.window.buffer_size();
        let moved = moved && now.duration_since(self.presented_at) >= MOVING;
        if moved || changed {
            self.presented_at = now;
        }
        if self.painting.is_none() {
            return;
        }
        if !snow {
            if let Some(painting) = &mut self.painting {
                renderer.uncache(painting);
            }
            self.drawn_version = None;
            if snowmen.is_empty() && words.is_empty() {
                if self.showing {
                    self.clear(renderer, egl);
                }
            } else if (moved || changed || !self.showing) && egl.make_current(self.surface).is_ok() {
                let painting = self.painting.as_mut().expect("painted");
                self.showing = renderer.present_picture(size, painting, view, &snowmen, &words, fonts, generation).is_ok()
                    && egl.swap(self.surface).is_ok();
            }
        } else {
            let version = simulation.picture_version();
            if self.drawn_version != Some(version) && now - self.drawn_at >= REDRAW {
                let (dabs, specks, dabs_size, dabs_version) = simulation.picture_dabs();
                let origin = self.given.map_or([0.0; 2], |(_, origin)| origin);
                let cell = scene.terrain.cell as f32;
                let dabs_area = [origin[0], origin[1], dabs_size.0 as f32 * cell, dabs_size.1 as f32 * cell];
                let lying = Lying { level, veil, dabs, specks, dabs_size, dabs_version, dabs_area };
                let painting = self.painting.as_mut().expect("painted");
                let drawn = egl.make_current(self.surface).and_then(|()| {
                    renderer.draw_picture(size, painting, &lying, view, &snowmen, &words, fonts, generation)?;
                    egl.swap(self.surface)
                });
                match drawn {
                    Ok(()) => {
                        self.showing = true;
                        self.drawn_version = Some(version);
                        self.drawn_at = now;
                    }
                    Err(error) => crate::log!("monitor {}: śnieg na tapecie nienarysowany: {error}", self.index),
                }
            } else if (moved || changed) && egl.make_current(self.surface).is_ok() {
                let painting = self.painting.as_mut().expect("painted");
                let _ = renderer.present_picture(size, painting, view, &snowmen, &words, fonts, generation);
                let _ = egl.swap(self.surface);
            }
        }
        self.take_clicks_over(&snowmen, view[1], wayland);
        if let Some(first) = snowmen.first()
            && now.duration_since(self.practiced) > Duration::from_secs(2)
            && std::env::var("SNOWHUSH_FIGHT_PRACTICE").is_ok_and(|value| value == "1")
        {
            self.practiced = now;
            let [left, bottom, right, top] = first.reach;
            let middle = ((left + right) / 2.0, view[1] - (bottom + (top - bottom) * 0.47));
            self.click(middle, simulation, now);
        }
    }

    fn seconds(&self, now: Instant) -> f64 {
        now.duration_since(self.started).as_secs_f64()
    }

    fn take_reading(&mut self, renderer: &mut Renderer, simulation: &mut SnowSimulation, bounds: &Area) {
        if let Some((wallpaper, found)) = &self.reading {
            match found.try_recv() {
                Ok(scene) => {
                    let wallpaper = wallpaper.clone();
                    self.reading = None;
                    if Some(&wallpaper) == self.wallpaper.as_ref() {
                        self.take(scene, renderer, simulation);
                        self.read = Some(wallpaper);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => self.reading = None,
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let size = (bounds.width.max(1) as u32, bounds.height.max(1) as u32);
        if self.reading.is_none()
            && (self.read.as_ref() != self.wallpaper.as_ref() || self.read_size != size)
            && let Some(wallpaper) = self.wallpaper.clone()
        {
            self.read_size = size;
            let (sender, found) = mpsc::channel();
            let reading = wallpaper.clone();
            let index = self.index;
            let started = std::thread::Builder::new().name("wallpaper".into()).spawn(move || {
                let scene = reading.read_apart(size, COLUMN_WIDTH);
                if scene.is_none() {
                    crate::log!("monitor {index}: nic nie odczytano z {}", reading.path.display());
                }
                let _ = sender.send(scene);
            });
            if started.is_ok() {
                self.reading = Some((wallpaper, found));
            }
        }
    }

    fn take_clicks_over(&mut self, snowmen: &[Drawing], height: f32, wayland: &Wayland) {
        let taking: Vec<[i32; 4]> = snowmen
            .iter()
            .map(|figure| {
                let [left, bottom, right, top] = figure.reach;
                [left.floor() as i32, (height - top).floor() as i32, (right - left).ceil() as i32, (top - bottom).ceil() as i32]
            })
            .collect();
        if taking == self.taking {
            return;
        }
        wayland.set_input_region(&self.window, &taking);
        self.taking = taking;
    }

    pub fn owns(&self, surface: *mut std::ffi::c_void) -> bool {
        self.window.owns(surface)
    }

    pub fn reach(&self) -> &[[i32; 4]] {
        &self.taking
    }

    pub fn thrown(&mut self, from: &str, at: &str, me: &str, simulation: &mut SnowSimulation) {
        if let Some(fight) = &mut self.fight {
            fight.thrown(from, at, me, simulation);
        }
    }

    pub fn take_hits(&mut self) -> Vec<String> {
        self.fight.as_mut().map(Fight::take_hits).unwrap_or_default()
    }

    pub fn click(&mut self, point: (f32, f32), simulation: &mut SnowSimulation, now: Instant) -> bool {
        let seconds = self.seconds(now);
        let height = self.view[1];
        let offset = self.offset;
        let Some(fight) = &mut self.fight else { return false };
        let at = V2::new(point.0, height - point.1);
        let near = fight.aim_near(at, fight.ground().near_at(at));
        crate::log!("monitor {}: śnieżka rzucona w {:.0}, {:.0}", self.index, at.x, at.y);
        fight.throw_ball(at, near, seconds, simulation, offset);
        true
    }

    fn take(&mut self, scene: Option<Scene>, renderer: &mut Renderer, simulation: &mut SnowSimulation) {
        self.forget(renderer, simulation);
        let Some(scene) = scene else { return };
        crate::log!("monitor {}: tapeta odczytana, grzbietów: {}", self.index, scene.ridges.len());
        match renderer.paint(&scene, COLUMN_WIDTH) {
            Ok(painting) => self.painting = Some(painting),
            Err(error) => crate::log!("monitor {}: tapeta nieprzyjęta: {error}", self.index),
        }
        self.scene = Some(scene);
    }

    pub fn release(mut self, renderer: &mut Renderer, egl: &Egl, wayland: &Wayland) {
        if let Some(painting) = self.painting.take() {
            renderer.unpaint(painting);
        }
        if !self.surface.is_null() {
            egl.destroy_surface(self.surface);
        }
        wayland.destroy_window(self.window);
    }
}
