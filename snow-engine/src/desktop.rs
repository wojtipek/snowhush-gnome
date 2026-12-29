use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

const LEAD: f32 = 0.016;
const LEAD_RANGE: (f32, f32) = (0.004, 0.04);
const EXPECTED: f32 = 0.02;
const STILL_AFTER: Duration = Duration::from_millis(60);
const MAX_SPEED: f32 = 6000.0;

use snowhush_core::geometry::{Rect, V2};
use snowhush_core::simulation::{Mode, WindowSurface};
use snowhush_core::wind::{self, Wind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HalloweenDays {
    Season,
    Always,
    Off,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u64,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub flags: u32,
}

pub const FLAG_MAXIMIZED: u32 = 1;
pub const FLAG_FULLSCREEN: u32 = 2;
pub const FLAG_COVER_ONLY: u32 = 4;
pub const FLAG_ROUNDED: u32 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Monitor {
    pub index: usize,
    pub area: Area,
    pub bounds: Area,
    pub scale: f32,
    pub shelf: i32,
}

impl Monitor {
    pub fn ground_at_edge(&self) -> bool {
        self.shelf <= 0 && self.area.y + self.area.height >= self.bounds.y + self.bounds.height
    }
}

pub fn walls(monitor: &Monitor, all: &[Monitor]) -> (bool, bool) {
    let (area, b) = (monitor.area, monitor.bounds);
    let beside = |x: i32, left_edge: bool| {
        all.iter().any(|other| {
            let o = other.bounds;
            o != b && o.y < b.y + b.height && o.y + o.height > b.y && if left_edge { o.x + o.width == x } else { o.x == x }
        })
    };
    (area.x != b.x || !beside(b.x, true), area.x + area.width != b.x + b.width || !beside(b.x + b.width, false))
}

#[cfg(test)]
mod cover_tests {
    use super::*;

    fn window(id: u64, x: i32, y: i32, width: i32, height: i32) -> Window {
        Window { id, x, y, width, height, flags: 0 }
    }

    #[test]
    fn a_dragged_window_is_drawn_where_it_is_heading_and_settles_when_it_stops() {
        let mut desktop = Desktop::new();
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        desktop.report(true, vec![window(7, 100, 200, 400, 300)], at(0));
        assert_eq!(desktop.windows[0].x, 100);
        desktop.report(true, vec![window(7, 116, 200, 400, 300)], at(16));
        let led = desktop.windows[0].x;
        assert!(led > 116 && led <= 140, "{led}");
        desktop.predict(at(24));
        assert!(desktop.windows[0].x > led);
        desktop.predict(at(120));
        assert_eq!(desktop.windows[0].x, 116, "stoi w miejscu");
        assert!(!desktop.predicting());
        desktop.report(false, vec![window(7, 130, 200, 400, 300)], at(130));
        assert_eq!(desktop.windows[0].x, 130, "po puszczeniu bez przewidywania");
    }

    #[test]
    fn only_a_topmost_window_over_the_whole_area_covers_it() {
        let area = Area { x: 0, y: 32, width: 1920, height: 1048 };
        let mut desktop = Desktop::new();
        desktop.windows = vec![window(1, 0, 32, 1920, 1048)];
        assert!(desktop.top_covers(&area, 0));
        desktop.windows = vec![window(2, 100, 100, 400, 300), window(1, 0, 32, 1920, 1048)];
        assert!(!desktop.top_covers(&area, 0), "okno nad zmaksymalizowanym ma śnieg na krawędzi");
        desktop.windows = vec![window(3, 2000, 0, 800, 600), window(1, 0, 32, 1920, 1048)];
        assert!(desktop.top_covers(&area, 0), "okno na innym monitorze nie przeszkadza");
        desktop.windows = vec![window(1, 0, 32, 1900, 1048)];
        assert!(!desktop.top_covers(&area, 0));
        desktop.windows = vec![];
        assert!(!desktop.top_covers(&area, 0));
        desktop.windows = vec![window(1, 0, 32, 1920, 984)];
        assert!(!desktop.top_covers(&area, 0));
        assert!(desktop.top_covers(&area, 64), "zmaksymalizowane okno nad stałym dokiem zakrywa śnieg, resztę zasłania dok");
    }
}

#[cfg(test)]
mod walls_tests {
    use super::*;

    fn monitor(index: usize, x: i32, width: i32, dock_left: i32) -> Monitor {
        let bounds = Area { x, y: 0, width, height: 1080 };
        Monitor { index, area: Area { x: x + dock_left, y: 32, width: width - dock_left, height: 1048 }, bounds, scale: 1.0, shelf: 0 }
    }

    #[test]
    fn single_monitor_has_both_walls() {
        let m = monitor(0, 0, 1920, 0);
        assert_eq!(walls(&m, &[m.clone()]), (true, true));
    }

    #[test]
    fn neighbours_open_the_shared_edge() {
        let (a, b) = (monitor(0, 0, 1920, 0), monitor(1, 1920, 2560, 0));
        let all = [a.clone(), b.clone()];
        assert_eq!(walls(&a, &all), (true, false));
        assert_eq!(walls(&b, &all), (false, true));
    }

    #[test]
    fn side_dock_closes_the_shared_edge() {
        let (a, b) = (monitor(0, 0, 1920, 0), monitor(1, 1920, 2560, 64));
        assert_eq!(walls(&b, &[a, b.clone()]), (true, true));
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub intensity: f32,
    pub opacity: f32,
    pub ground: bool,
    pub melt: bool,
    pub snow_on_windows: bool,
    pub over_windows: bool,
    pub calm_fps: u32,
    pub sharp: bool,
    pub halloween: HalloweenDays,
    pub new_year: HalloweenDays,
    pub wallpaper: bool,
    pub depth: bool,
    pub picture_level: u32,
    pub fight_throws: u32,
    pub wind: Wind,
    pub wind_random: bool,
    pub idle_slowdown: bool,
    pub rest_when_hidden: bool,
    pub battery_slowdown: bool,
    pub modes: Vec<Mode>,
}

impl Settings {
    pub fn blowing(&self) -> V2 {
        if self.wind_random { wind::wandering_now() } else { self.wind.vector() }
    }

    pub fn accumulates(&self) -> bool {
        self.ground || self.snow_on_windows || self.wallpaper
    }
}

impl Settings {
    pub fn reads_wallpaper(&self) -> bool {
        self.wallpaper || self.depth
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            intensity: 0.5,
            opacity: 1.0,
            ground: true,
            melt: true,
            snow_on_windows: true,
            over_windows: true,
            calm_fps: 20,
            sharp: false,
            halloween: HalloweenDays::Season,
            new_year: HalloweenDays::Season,
            wallpaper: false,
            depth: true,
            picture_level: 0,
            fight_throws: 0,
            wind: Wind::CALM,
            wind_random: false,
            idle_slowdown: false,
            rest_when_hidden: false,
            battery_slowdown: false,
            modes: vec![Mode::Snow],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Full,
    Battery,
    Saver,
}

pub struct Desktop {
    pub windows: Vec<Window>,
    reported: Vec<Window>,
    reported_at: Option<Instant>,
    speeds: HashMap<u64, (f32, f32)>,
    lead: f32,
    pub reports: u64,
    pub elsewhere: HashSet<u64>,
    pub generation: u64,
    pub moving: bool,
    pub started_moving: bool,
    pub cursor: Option<(f32, f32)>,
    pub all_covered: bool,
    pub fullscreen: HashSet<usize>,
    pub paused: bool,
    pub idle: bool,
    pub monitors: Vec<Monitor>,
}

impl Desktop {
    pub fn report(&mut self, moving: bool, list: Vec<Window>, now: Instant) {
        let since = self.reported_at.map(|at| now.duration_since(at).as_secs_f32());
        let mut speeds = HashMap::new();
        if moving && let Some(since) = since.filter(|&s| s > 0.002 && s < 0.1) {
            for window in &list {
                let Some(old) = self.reported.iter().find(|w| w.id == window.id) else { continue };
                if (old.width, old.height) != (window.width, window.height) {
                    continue;
                }
                let measured = ((window.x - old.x) as f32 / since, (window.y - old.y) as f32 / since);
                let previous = self.speeds.get(&window.id).copied().unwrap_or(measured);
                let blend = |a: f32, b: f32| (a * 0.6 + b * 0.4).clamp(-MAX_SPEED, MAX_SPEED);
                speeds.insert(window.id, (blend(measured.0, previous.0), blend(measured.1, previous.1)));
            }
        }
        self.speeds = speeds;
        self.reports += 1;
        self.reported = list;
        self.reported_at = Some(now);
        self.predict(now);
    }

    pub fn presented_after(&mut self, delay: Duration) {
        let seconds = delay.as_secs_f32();
        if seconds > LEAD_RANGE.0 && seconds < 0.1 {
            self.lead = (self.lead * 0.9 + seconds * 0.1).clamp(LEAD_RANGE.0, LEAD_RANGE.1);
        }
    }

    pub fn predicting(&self) -> bool {
        !self.speeds.is_empty()
    }

    pub fn predict(&mut self, now: Instant) {
        let since = self.reported_at.map_or(Duration::MAX, |at| now.duration_since(at));
        if since > STILL_AFTER {
            self.speeds.clear();
        }
        let waited = since.as_secs_f32().min(STILL_AFTER.as_secs_f32());
        let trust = 1.0 - ((waited - EXPECTED) / (STILL_AFTER.as_secs_f32() - EXPECTED)).clamp(0.0, 1.0);
        let ahead = (waited + self.lead) * trust;
        let windows: Vec<Window> = self
            .reported
            .iter()
            .map(|window| match self.speeds.get(&window.id) {
                Some(&(vx, vy)) => Window { x: window.x + (vx * ahead).round() as i32, y: window.y + (vy * ahead).round() as i32, ..window.clone() },
                None => window.clone(),
            })
            .collect();
        if windows != self.windows {
            self.windows = windows;
            self.generation += 1;
        }
    }

    pub fn new() -> Desktop {
        Desktop {
            windows: Vec::new(),
            reported: Vec::new(),
            reported_at: None,
            speeds: HashMap::new(),
            lead: LEAD,
            reports: 0,
            elsewhere: HashSet::new(),
            generation: 0,
            moving: false,
            started_moving: false,
            cursor: None,
            all_covered: false,
            fullscreen: HashSet::new(),
            idle: false,
            monitors: Vec::new(),
            paused: false,
        }
    }

    pub fn take_started_moving(&mut self) -> bool {
        std::mem::take(&mut self.started_moving)
    }

    pub fn owner(&self, window: &Window) -> Option<usize> {
        let share = |m: &Monitor| {
            let a = m.area;
            if window.y < a.y || window.y >= a.y + a.height {
                return 0;
            }
            ((window.x + window.width).min(a.x + a.width) - window.x.max(a.x)).max(0)
        };
        self.monitors.iter().map(|m| (m.index, share(m))).filter(|(_, s)| *s > 0).max_by_key(|(_, s)| *s).map(|(i, _)| i)
    }

    fn below_display(&self, index: usize, window: &Window) -> bool {
        let Some(m) = self.monitors.iter().find(|m| m.index == index) else { return false };
        let (a, b) = (m.area, m.bounds);
        a.y == b.y
            && window.y >= a.y
            && window.y < a.y + 6
            && self.monitors.iter().any(|o| {
                o.index != index && o.bounds.y + o.bounds.height == b.y && o.bounds.x < window.x + window.width && o.bounds.x + o.bounds.width > window.x
            })
    }

    pub fn surfaces(&self, area: &Area, size: (f32, f32), index: Option<usize>) -> Vec<WindowSurface> {
        let (width, height) = size;
        let sx = width / area.width.max(1) as f32;
        let sy = height / area.height.max(1) as f32;
        let (left, top, right, bottom) = (area.x, area.y, area.x + area.width, area.y + area.height);
        let mut blockers: Vec<Rect> = Vec::new();
        let mut surfaces = Vec::new();
        for window in &self.windows {
            let (wl, wt, wr, wb) = (window.x, window.y, window.x + window.width, window.y + window.height);
            let frame = Rect {
                x: (wl - left) as f32 * sx,
                y: (bottom - wb) as f32 * sy,
                width: window.width as f32 * sx,
                height: window.height as f32 * sy,
            };
            if wr <= left || wl >= right || wb <= top || wt >= bottom {
                blockers.push(frame);
                continue;
            }
            let here = index.is_none_or(|i| self.owner(window).is_none_or(|o| o == i));
            let room_above = ((wt - top) as f32 * sy >= 6.0 && frame.max_y() < height) || index.is_some_and(|i| self.below_display(i, window));
            let on_screen = frame.max_x() > 0.0 && frame.min_x() < width && frame.max_y() > 0.0;
            let fills_screen = frame.width * frame.height >= width * height * 0.9;
            let cover_only = window.flags & FLAG_COVER_ONLY != 0;
            if here && room_above && on_screen && !fills_screen && !cover_only && frame.width >= 80.0 && frame.height >= 40.0 {
                let radius = corner_radius(window).min(frame.width / 2.0).min(frame.height / 2.0);
                let region = Rect { x: frame.x, y: frame.max_y() - radius, width: frame.width, height: 40.0 + radius };
                surfaces.push(WindowSurface {
                    id: window.id as isize,
                    frame,
                    blockers: blockers.iter().filter(|b| intersects(b, &region)).copied().collect(),
                    cover: blockers.iter().filter(|b| intersects(b, &frame)).copied().collect(),
                    corner_radius: radius,
                    corner_exponent: 2.0,
                });
            }
            blockers.push(frame);
        }
        surfaces
    }

    pub fn masks(&self, area: &Area, size: (f32, f32)) -> Vec<[f32; 4]> {
        let sx = size.0 / area.width.max(1) as f32;
        let sy = size.1 / area.height.max(1) as f32;
        let bottom = area.y + area.height;
        self.windows
            .iter()
            .filter(|w| w.x + w.width > area.x && w.x < area.x + area.width && w.y + w.height > area.y && w.y < bottom)
            .map(|w| {
                [
                    (w.x - area.x) as f32 * sx,
                    (bottom - (w.y + w.height)) as f32 * sy,
                    (w.x + w.width - area.x) as f32 * sx,
                    (bottom - w.y) as f32 * sy,
                ]
            })
            .take(32)
            .collect()
    }

    pub fn covered(&self, monitor: usize) -> bool {
        self.paused || self.all_covered || self.fullscreen.contains(&monitor)
    }

    pub fn top_covers(&self, area: &Area, shelf: i32) -> bool {
        let top = self.windows.iter().find(|w| {
            w.x < area.x + area.width && w.x + w.width > area.x && w.y < area.y + area.height && w.y + w.height > area.y
        });
        top.is_some_and(|w| w.x <= area.x && w.y <= area.y && w.x + w.width >= area.x + area.width && w.y + w.height >= area.y + area.height - shelf.max(0))
    }

    pub fn exists(&self, id: u64) -> bool {
        self.elsewhere.contains(&id) || self.windows.iter().any(|window| window.id == id)
    }

    pub fn is_elsewhere(&self, id: u64) -> bool {
        self.elsewhere.contains(&id)
    }
}

fn corner_radius(window: &Window) -> f32 {
    if window.flags & (FLAG_MAXIMIZED | FLAG_FULLSCREEN) != 0 {
        0.0
    } else if window.flags & FLAG_ROUNDED != 0 {
        12.0
    } else {
        8.0
    }
}

fn intersects(a: &Rect, b: &Rect) -> bool {
    a.min_x() < b.max_x() && b.min_x() < a.max_x() && a.min_y() < b.max_y() && b.min_y() < a.max_y()
}


