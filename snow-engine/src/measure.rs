use std::path::Path;
use std::time::{Duration, Instant};

const SWITCH: &str = "/tmp/snowhush-pomiar";

#[repr(C)]
struct Timespec {
    seconds: i64,
    nanos: i64,
}

unsafe extern "C" {
    fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
}

pub fn now_us() -> i64 {
    let mut time = Timespec { seconds: 0, nanos: 0 };
    unsafe { clock_gettime(1, &mut time) };
    time.seconds * 1_000_000 + time.nanos / 1000
}

struct Record {
    moved: i64,
    sent: i64,
    received: i64,
    generation: u64,
    waited: bool,
    drawn: Option<i64>,
    committed: Option<i64>,
    shown: Option<i64>,
}

#[derive(Default)]
pub struct Measure {
    on: bool,
    checked: Option<Instant>,
    stamp: Option<(i64, i64)>,
    records: Vec<Record>,
    callbacks: Vec<i64>,
}

impl Measure {
    pub fn check(&mut self, now: Instant) {
        if self.checked.is_some_and(|at| now.duration_since(at) < Duration::from_secs(1)) {
            return;
        }
        self.checked = Some(now);
        let on = Path::new(SWITCH).exists();
        if on != self.on {
            crate::log!("pomiar {}", if on { "włączony" } else { "wyłączony" });
        }
        self.on = on;
    }

    pub fn on(&self) -> bool {
        self.on
    }

    pub fn stamp(&mut self, moved: i64, sent: i64) {
        if self.on {
            self.stamp = Some((moved, sent));
        }
    }

    pub fn received(&mut self, generation: u64, waited: bool) {
        if let Some((moved, sent)) = self.stamp.take()
            && self.records.len() < 5000
        {
            self.records.push(Record { moved, sent, received: now_us(), generation, waited, drawn: None, committed: None, shown: None });
        }
    }

    pub fn drew(&mut self, generation: u64, began: i64) {
        let committed = now_us();
        for record in self.records.iter_mut().filter(|r| r.drawn.is_none() && r.generation <= generation && r.received <= began) {
            record.drawn = Some(began);
            record.committed = Some(committed);
        }
    }

    pub fn shown(&mut self) {
        if !self.on {
            return;
        }
        let at = now_us();
        self.callbacks.push(at);
        for record in self.records.iter_mut().filter(|r| r.committed.is_some() && r.shown.is_none()) {
            record.shown = Some(at);
        }
    }

    pub fn finish(&mut self) {
        let done: Vec<&Record> = self.records.iter().filter(|r| r.shown.is_some()).collect();
        if done.len() >= 5 {
            let ms = |pick: &dyn Fn(&Record) -> i64| {
                let mut values: Vec<i64> = done.iter().map(|r| pick(r)).collect();
                values.sort_unstable();
                let at = |q: f64| values[((values.len() - 1) as f64 * q).round() as usize] as f64 / 1000.0;
                format!("{:.1}/{:.1}", at(0.5), at(0.9))
            };
            let mut gaps: Vec<i64> = self.callbacks.windows(2).map(|w| w[1] - w[0]).filter(|&g| g > 2000 && g < 100_000).collect();
            gaps.sort_unstable();
            let refresh = gaps.get(gaps.len() / 2).map_or(0.0, |&g| g as f64 / 1000.0);
            let waited = done.iter().filter(|r| r.waited).count() * 100 / done.len();
            crate::log!(
                "pomiar (mediana/90%, ms) próbek={} | ruch→wysłanie {} | wysłanie→odbiór {} | odbiór→rysowanie {} | rysowanie→oddanie {} | oddanie→pokazanie {} | RAZEM {} | czekał na GNOME {}% | klatka ekranu {:.1}",
                done.len(),
                ms(&|r| r.sent - r.moved),
                ms(&|r| r.received - r.sent),
                ms(&|r| r.drawn.unwrap() - r.received),
                ms(&|r| r.committed.unwrap() - r.drawn.unwrap()),
                ms(&|r| r.shown.unwrap() - r.committed.unwrap()),
                ms(&|r| r.shown.unwrap() - r.moved),
                waited,
                refresh
            );
        }
        self.records.clear();
        self.callbacks.clear();
        self.stamp = None;
    }
}
