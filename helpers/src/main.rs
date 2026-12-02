mod fonts;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime};

use snowhush_core::snowman::writing::{Run, Typesetter, Weight};
use snowhush_core::wallpaper::Shown;
use snowhush_net::{Event, play};

const KEPT: usize = 16;
const SETTINGS: &str = "https://snowhush.app/relay.json";

#[macro_export]
macro_rules! log {
    ($($arg:tt)*) => {{
        eprintln!("snowhush-helper: {}", format!($($arg)*));
    }};
}

fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    let code = match arguments.get(1).map(String::as_str) {
        Some("wallpaper") => read_wallpaper(&arguments[2..]),
        Some("serve") => serve(),
        _ => {
            eprintln!("snowhush-helper wallpaper PLIK UKŁAD R,G,B SZER WYS KOLUMNA WYJŚCIE | serve");
            2
        }
    };
    std::process::exit(code);
}

fn read_wallpaper(arguments: &[String]) -> i32 {
    let [path, placement, fill, width, height, column_width, out] = arguments else { return 2 };
    let fill: Vec<f32> = fill.split(',').filter_map(|part| part.parse().ok()).collect();
    let (Ok(width), Ok(height), Ok(column_width)) = (width.parse::<u32>(), height.parse::<u32>(), column_width.parse::<f32>()) else { return 2 };
    lower_priority();
    let started = Instant::now();
    let fill = [fill.first().copied().unwrap_or(0.0), fill.get(1).copied().unwrap_or(0.0), fill.get(2).copied().unwrap_or(0.0)];
    let Some(shown) = shown(Path::new(path), placement, fill, width, height) else {
        log!("tapeta: nie można otworzyć {path}");
        return 1;
    };
    let scene = match snowhush_depth::read(&shown, column_width) {
        Ok(scene) => scene,
        Err(error) => {
            log!("tapeta: odczyt {path} nieudany: {error}");
            return 1;
        }
    };
    let out = PathBuf::from(out);
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
        forget_old(parent);
    }
    let partial = out.with_extension("partial");
    if std::fs::write(&partial, scene.to_bytes()).and_then(|()| std::fs::rename(&partial, &out)).is_err() {
        return 1;
    }
    log!("tapeta: {path} odczytana w {:.1} s, grzbietów: {}", started.elapsed().as_secs_f32(), scene.ridges.len());
    0
}

unsafe extern "C" {
    fn setpriority(which: i32, who: u32, prio: i32) -> i32;
}

fn lower_priority() {
    unsafe {
        setpriority(0, 0, 15);
    }
}

fn forget_old(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut files: Vec<(PathBuf, SystemTime)> =
        entries.filter_map(|entry| entry.ok()).filter_map(|entry| Some((entry.path(), entry.metadata().ok()?.modified().ok()?))).collect();
    files.sort_by(|a, b| b.1.cmp(&a.1));
    for (file, _) in files.into_iter().skip(KEPT) {
        let _ = std::fs::remove_file(file);
    }
}

fn shown(path: &Path, placement: &str, fill: [f32; 3], width: u32, height: u32) -> Option<Shown> {
    let picture = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?.to_rgb8();
    let (pw, ph) = (picture.width() as f32, picture.height() as f32);
    if pw < 1.0 || ph < 1.0 || width == 0 || height == 0 {
        return None;
    }
    let (w, h) = (width as f32, height as f32);
    let tile = placement == "tile";
    let (left, top, drawn_w, drawn_h) = match placement {
        "stretch" => (0.0, 0.0, w, h),
        "center" | "tile" => ((w - pw) / 2.0, (h - ph) / 2.0, pw, ph),
        _ => {
            let scale = if placement == "fit" { (w / pw).min(h / ph) } else { (w / pw).max(h / ph) };
            let (dw, dh) = (pw * scale, ph * scale);
            ((w - dw) / 2.0, (h - dh) / 2.0, dw, dh)
        }
    };
    let resized =
        image::imageops::resize(&picture, drawn_w.round().max(1.0) as u32, drawn_h.round().max(1.0) as u32, image::imageops::FilterType::Triangle);
    drop(picture);
    let background = fill.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    let mut pixels = vec![255u8; (width * height * 4) as usize];
    let (rw, rh) = (resized.width() as i64, resized.height() as i64);
    let (ox, oy) = (left.round() as i64, top.round() as i64);
    for y in 0..height as i64 {
        for x in 0..width as i64 {
            let (sx, sy) = (x - ox, y - oy);
            let colour = if tile {
                resized.get_pixel(sx.rem_euclid(rw) as u32, sy.rem_euclid(rh) as u32).0
            } else if sx >= 0 && sy >= 0 && sx < rw && sy < rh {
                resized.get_pixel(sx as u32, sy as u32).0
            } else {
                background
            };
            let i = ((y * width as i64 + x) * 4) as usize;
            pixels[i..i + 3].copy_from_slice(&colour);
        }
    }
    Some(Shown { width: width as usize, height: height as usize, pixels })
}

fn name() -> String {
    let user = std::env::var("USER").unwrap_or_default();
    let full = Command::new("getent")
        .args(["passwd", &user])
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|line| line.split(':').nth(4).map(|gecos| gecos.split(',').next().unwrap_or_default().to_string()))
        .filter(|full| !full.trim().is_empty());
    let name = full.unwrap_or(user);
    name.split_whitespace().next().filter(|first| !first.is_empty()).unwrap_or("Snowman").to_string()
}

fn settings() -> (Option<String>, bool) {
    if let Ok(own) = std::env::var("SNOWHUSH_RELAY") {
        return (Some(own), true);
    }
    let said = Command::new("curl")
        .args(["--fail", "--silent", "--location", "--max-time", "3", SETTINGS])
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| serde_json::from_slice::<serde_json::Value>(&output.stdout).ok());
    let relay = said.as_ref().and_then(|said| said["relay"].as_str()).filter(|relay| relay.starts_with("https://")).map(str::to_string);
    let online = said.as_ref().and_then(|said| said["online"].as_bool()).unwrap_or(true);
    (relay, online)
}

fn clean(text: &str) -> String {
    text.chars().map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c }).collect()
}

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(line.as_bytes());
    let _ = out.write_all(b"\n");
    let _ = out.flush();
}

fn weight(text: &str) -> Weight {
    if text == "bold" { Weight::Bold } else { Weight::Semibold }
}

fn serve() -> i32 {
    let (sender, requests) = mpsc::channel::<Option<String>>();
    let reader = sender.clone();
    let _ = std::thread::Builder::new().name("stdin".into()).spawn(move || {
        for line in std::io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if reader.send(Some(line)).is_err() {
                return;
            }
        }
        let _ = reader.send(None);
    });
    let (opened_sender, opened) = mpsc::channel::<(Option<String>, Option<String>, bool)>();
    let mut fonts = fonts::Fonts::default();
    let mut last_set = Instant::now();
    loop {
        match requests.recv_timeout(Duration::from_millis(40)) {
            Ok(Some(line)) => {
                let parts: Vec<&str> = line.split('\t').collect();
                match parts.as_slice() {
                    ["host"] | ["join", _] => {
                        let ticket = parts.get(1).map(|ticket| ticket.trim().trim_start_matches("snowhush://join/").to_string());
                        let sender = opened_sender.clone();
                        let _ = std::thread::Builder::new().name("settings".into()).spawn(move || {
                            let (relay, online) = settings();
                            let _ = sender.send((ticket, relay, online));
                        });
                    }
                    ["throw", at] => play::throw(at),
                    ["leave"] => play::leave(),
                    ["set", id, weight_name, size, scale, text] => {
                        let (Ok(size), Ok(scale)) = (size.parse::<f32>(), scale.parse::<f32>()) else { continue };
                        let run = Run { text: text.to_string(), size, weight: weight(weight_name) };
                        last_set = Instant::now();
                        match fonts.set(&run, scale) {
                            Some(set) => {
                                let hex: String = set.coverage.iter().map(|value| format!("{value:02x}")).collect();
                                say(&format!("set\t{id}\t{}\t{}\t{}\t{hex}", set.width, set.height, set.baseline));
                            }
                            None => say(&format!("set\t{id}\t-")),
                        }
                    }
                    _ => log!("niezrozumiałe: {line}"),
                }
            }
            Ok(None) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                play::leave_now();
                return 0;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if last_set.elapsed() > Duration::from_secs(30) {
            fonts.let_go();
        }
        while let Ok((ticket, relay, online)) = opened.try_recv() {
            if !online {
                say("unavailable");
                continue;
            }
            let name = name();
            match ticket {
                Some(ticket) => play::join(&ticket, &name, relay.as_deref()),
                None => play::host(&name, relay.as_deref()),
            }
        }
        while let Some(event) = play::next() {
            let line = match event {
                Event::Room { ticket, me } => format!("room\t{}\t{}", clean(&ticket), clean(&me)),
                Event::Joined { me } => format!("joined\t{}", clean(&me)),
                Event::Player { id, name } => format!("player\t{}\t{}", clean(&id), clean(&name)),
                Event::Left { id } => format!("left\t{}", clean(&id)),
                Event::Throw { from, at } => format!("throw\t{}\t{}", clean(&from), clean(&at)),
                Event::Closed { reason } => {
                    play::leave();
                    format!("closed\t{}", clean(&reason))
                }
                Event::Error { message } => {
                    log!("bitwa: {message}");
                    play::leave();
                    "error".to_string()
                }
            };
            say(&line);
        }
    }
}
