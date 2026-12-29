use crate::desktop::{Area, HalloweenDays, Monitor, Power, Window};
use snowhush_core::simulation::Mode;

#[derive(Debug, PartialEq)]
pub enum Command {
    Monitors(Vec<Monitor>),
    Windows { moving: bool, list: Vec<Window> },
    Elsewhere(Vec<u64>),
    Workspace,
    Cursor(Option<(f32, f32)>),
    Covered { all: bool, fullscreen: Vec<usize> },
    Intensity(f32),
    Opacity(f32),
    Ground(bool),
    Melt(bool),
    SnowOnWindows(bool),
    Stamp(i64, i64),
    Drag(Option<u64>),
    StickerOn(u64),
    OverWindows(bool),
    CalmFps(u32),
    Sharp(bool),
    Power(Power),
    ClearSnow(bool),
    Halloween(HalloweenDays),
    NewYear(HalloweenDays),
    Wallpaper(bool),
    Depth(bool),
    PictureLevel(u32),
    FightThrows(u32),
    Wind(u32, u32, bool),
    WallpaperPicture(Option<(String, [f32; 3], String)>),
    FightInvite,
    FightJoin(String),
    FightLeave,
    Click(f32, f32),
    Hint(String),
    Language(String),
    Slide(f32),
    Idle(bool),
    Mode { modes: Vec<Mode>, calm: bool },
    SetMode(Vec<Mode>),
    IdleSlowdown(bool),
    RestWhenHidden(bool),
    BatterySlowdown(bool),
    Pause(bool),
    Quit,
}

pub fn parse(line: &str) -> Result<Command, String> {
    let mut words = line.split_whitespace();
    let verb = words.next().ok_or("pusta linia")?;
    let rest: Vec<&str> = words.collect();
    let bad = || format!("niezrozumiałe polecenie: {line}");
    let flag = |word: Option<&&str>| match word {
        Some(&"1") | Some(&"true") => Ok(true),
        Some(&"0") | Some(&"false") => Ok(false),
        _ => Err(bad()),
    };
    match verb {
        "monitors" => rest.iter().map(|entry| parse_monitor(entry).ok_or_else(bad)).collect::<Result<_, _>>().map(Command::Monitors),
        "windows" => {
            let moving = flag(rest.first())?;
            let list = rest.iter().skip(1).map(|entry| parse_window(entry).ok_or_else(bad)).collect::<Result<_, _>>()?;
            Ok(Command::Windows { moving, list })
        }
        "drag" => match rest.first().and_then(|v| v.parse::<u64>().ok()) {
            Some(id) => Ok(Command::Drag((id != 0).then_some(id))),
            None => Err(bad()),
        },
        "sticker" => match rest.first().and_then(|v| v.parse::<u64>().ok()) {
            Some(id) => Ok(Command::StickerOn(id)),
            None => Err(bad()),
        },
        "stamp" => match (rest.first().and_then(|v| v.parse().ok()), rest.get(1).and_then(|v| v.parse().ok())) {
            (Some(moved), Some(sent)) => Ok(Command::Stamp(moved, sent)),
            _ => Err(bad()),
        },
        "elsewhere" => rest.iter().map(|id| id.parse().map_err(|_| bad())).collect::<Result<_, _>>().map(Command::Elsewhere),
        "workspace" => Ok(Command::Workspace),
        "slide" => rest.first().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).map(Command::Slide).ok_or_else(bad),
        "cursor" => match rest.as_slice() {
            ["none"] => Ok(Command::Cursor(None)),
            [x, y] => Ok(Command::Cursor(Some((x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?)))),
            _ => Err(bad()),
        },
        "covered" => {
            let all = flag(rest.first())?;
            let fullscreen = rest.iter().skip(1).map(|i| i.parse().map_err(|_| bad())).collect::<Result<_, _>>()?;
            Ok(Command::Covered { all, fullscreen })
        }
        "set" => match rest.as_slice() {
            ["intensity", value] => fraction(value).map(Command::Intensity).ok_or_else(bad),
            ["opacity", value] => fraction(value).map(|v| Command::Opacity(v.max(0.1))).ok_or_else(bad),
            ["ground", _] | ["accumulate", _] => flag(rest.get(1)).map(Command::Ground),
            ["melt", _] => flag(rest.get(1)).map(Command::Melt),
            ["snow-on-windows", _] => flag(rest.get(1)).map(Command::SnowOnWindows),
            ["over-windows", _] => flag(rest.get(1)).map(Command::OverWindows),
            ["calm-fps", value] => value.parse::<u32>().map(|v| Command::CalmFps(v.clamp(10, 60))).map_err(|_| bad()),
            ["sharp", _] => flag(rest.get(1)).map(Command::Sharp),
            ["new-year", value] => days(value).map(Command::NewYear).ok_or_else(bad),
            ["wallpaper", _] => flag(rest.get(1)).map(Command::Wallpaper),
            ["hint", ..] => Ok(Command::Hint(line.splitn(3, ' ').nth(2).unwrap_or_default().to_string())),
            ["language", code] => Ok(Command::Language(code.to_string())),
            ["depth", _] => flag(rest.get(1)).map(Command::Depth),
            ["picture-level", value] => value.parse::<u32>().map(|v| Command::PictureLevel(v.min(2000))).map_err(|_| bad()),
            ["wind", strength, direction, random] => match (strength.parse::<u32>(), direction.parse::<u32>(), *random) {
                (Ok(s), Ok(d), "0" | "1") => Ok(Command::Wind(s, d, *random == "1")),
                _ => Err(bad()),
            },
            ["fight-throws", value] => value.parse::<u32>().map(|v| Command::FightThrows(v.min(3))).map_err(|_| bad()),
            ["halloween", value] => match *value {
                "season" | "1" => Ok(Command::Halloween(HalloweenDays::Season)),
                "always" => Ok(Command::Halloween(HalloweenDays::Always)),
                "off" | "0" => Ok(Command::Halloween(HalloweenDays::Off)),
                _ => Err(bad()),
            },
            ["idle-slowdown", _] => flag(rest.get(1)).map(Command::IdleSlowdown),
            ["rest-when-hidden", _] => flag(rest.get(1)).map(Command::RestWhenHidden),
            ["battery-slowdown", _] => flag(rest.get(1)).map(Command::BatterySlowdown),
            ["mode", value] => parse_modes(value).map(Command::SetMode).ok_or_else(bad),
            _ => Err(bad()),
        },
        "power" => match rest.as_slice() {
            ["saver"] => Ok(Command::Power(Power::Saver)),
            ["normal"] | ["full"] => Ok(Command::Power(Power::Full)),
            _ => Err(bad()),
        },
        "clear" => flag(rest.first()).map(Command::ClearSnow),
        "wallpaper" => match rest.as_slice() {
            ["none"] => Ok(Command::WallpaperPicture(None)),
            [placement, fill, ..] => {
                let fill: Vec<f32> = fill.split(',').map(|v| v.parse().map_err(|_| bad())).collect::<Result<_, _>>()?;
                let [r, g, b] = fill[..] else { return Err(bad()) };
                let path = line.splitn(4, ' ').nth(3).ok_or_else(bad)?.to_string();
                Ok(Command::WallpaperPicture(Some((placement.to_string(), [r, g, b], path))))
            }
            _ => Err(bad()),
        },
        "fight" => match rest.as_slice() {
            ["invite"] => Ok(Command::FightInvite),
            ["join", ..] => Ok(Command::FightJoin(line.splitn(3, ' ').nth(2).unwrap_or_default().to_string())),
            ["leave"] => Ok(Command::FightLeave),
            _ => Err(bad()),
        },
        "click" => match rest.as_slice() {
            [x, y] => Ok(Command::Click(x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?)),
            _ => Err(bad()),
        },
        "idle" => flag(rest.first()).map(Command::Idle),
        "mode" => match rest[..] {
            [mode, calm] => {
                let modes = parse_modes(mode).ok_or_else(bad)?;
                flag(Some(&calm)).map(|calm| Command::Mode { modes, calm })
            }
            _ => Err(bad()),
        },
        "pause" => flag(rest.first()).map(Command::Pause),
        "quit" => Ok(Command::Quit),
        _ => Err(bad()),
    }
}

fn days(text: &str) -> Option<HalloweenDays> {
    match text {
        "season" | "1" => Some(HalloweenDays::Season),
        "always" => Some(HalloweenDays::Always),
        "off" | "0" => Some(HalloweenDays::Off),
        _ => None,
    }
}

fn fraction(text: &str) -> Option<f32> {
    text.parse::<f32>().ok().filter(|v| v.is_finite()).map(|v| v.clamp(0.0, 1.0))
}

fn parse_modes(text: &str) -> Option<Vec<Mode>> {
    let modes: Vec<Mode> = text.split(',').map(parse_mode).collect::<Option<_>>()?;
    let distinct = modes.len() < 2 || modes[0] != modes[1];
    (!modes.is_empty() && modes.len() <= 2 && distinct).then_some(modes)
}

fn parse_mode(text: &str) -> Option<Mode> {
    match text {
        "snow" => Some(Mode::Snow),
        "autumn" => Some(Mode::Autumn),
        "rain" => Some(Mode::Rain),
        "blossom" => Some(Mode::Blossom),
        _ => None,
    }
}

fn numbers(text: &str) -> Option<Vec<f64>> {
    text.split(',').map(|n| n.parse().ok()).collect()
}

fn parse_monitor(entry: &str) -> Option<Monitor> {
    let (index, values) = entry.split_once(':')?;
    let v = numbers(values)?;
    if !(v.len() == 5 || v.len() == 9 || v.len() == 10) || v[2] <= 0.0 || v[3] <= 0.0 {
        return None;
    }
    let area = Area { x: v[0] as i32, y: v[1] as i32, width: v[2] as i32, height: v[3] as i32 };
    let bounds = if v.len() >= 9 { Area { x: v[5] as i32, y: v[6] as i32, width: v[7] as i32, height: v[8] as i32 } } else { area };
    let shelf = v.get(9).map_or(0, |&shelf| shelf.max(0.0) as i32);
    Some(Monitor { index: index.parse().ok()?, area, bounds, scale: v[4].clamp(0.5, 4.0) as f32, shelf })
}

fn parse_window(entry: &str) -> Option<Window> {
    let (id, values) = entry.split_once(':')?;
    let v = numbers(values)?;
    if v.len() != 5 {
        return None;
    }
    Some(Window { id: id.parse().ok()?, x: v[0] as i32, y: v[1] as i32, width: v[2] as i32, height: v[3] as i32, flags: v[4] as u32 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_command() {
        assert_eq!(parse("drag 42").unwrap(), Command::Drag(Some(42)));
        assert_eq!(parse("drag 0").unwrap(), Command::Drag(None));
        assert_eq!(parse("sticker 42").unwrap(), Command::StickerOn(42));
        assert_eq!(parse("set wind 50 270 0").unwrap(), Command::Wind(50, 270, false));
        assert_eq!(parse("set wind 0 90 1").unwrap(), Command::Wind(0, 90, true));
        assert!(parse("set wind 50 270").is_err());
        assert_eq!(
            parse("monitors 0:0,32,1920,1048,1.25").unwrap(),
            Command::Monitors(vec![Monitor {
                index: 0,
                area: Area { x: 0, y: 32, width: 1920, height: 1048 },
                bounds: Area { x: 0, y: 32, width: 1920, height: 1048 },
                scale: 1.25,
                shelf: 0
            }])
        );
        assert_eq!(
            parse("windows 1 7:10,20,300,400,8").unwrap(),
            Command::Windows { moving: true, list: vec![Window { id: 7, x: 10, y: 20, width: 300, height: 400, flags: 8 }] }
        );
        assert_eq!(
            parse("monitors 0:0,32,1920,1048,1,0,0,1920,1080").unwrap(),
            Command::Monitors(vec![Monitor {
                index: 0,
                area: Area { x: 0, y: 32, width: 1920, height: 1048 },
                bounds: Area { x: 0, y: 0, width: 1920, height: 1080 },
                scale: 1.0,
                shelf: 0
            }])
        );
        assert_eq!(
            parse("monitors 0:0,32,1920,1048,1,0,0,1920,1080,64").unwrap(),
            Command::Monitors(vec![Monitor {
                index: 0,
                area: Area { x: 0, y: 32, width: 1920, height: 1048 },
                bounds: Area { x: 0, y: 0, width: 1920, height: 1080 },
                scale: 1.0,
                shelf: 64
            }])
        );
        assert_eq!(parse("clear 0").unwrap(), Command::ClearSnow(false));
        assert_eq!(parse("set halloween 0").unwrap(), Command::Halloween(HalloweenDays::Off));
        assert_eq!(parse("set halloween always").unwrap(), Command::Halloween(HalloweenDays::Always));
        assert_eq!(parse("set halloween season").unwrap(), Command::Halloween(HalloweenDays::Season));
        assert_eq!(parse("set new-year always").unwrap(), Command::NewYear(HalloweenDays::Always));
        assert_eq!(parse("set wallpaper 1").unwrap(), Command::Wallpaper(true));
        assert_eq!(parse("set depth 0").unwrap(), Command::Depth(false));
        assert_eq!(parse("set picture-level 5000").unwrap(), Command::PictureLevel(2000));
        assert_eq!(
            parse("wallpaper fill 0.1,0.2,0.3 /home/a/My Pictures/góry 1.jpg").unwrap(),
            Command::WallpaperPicture(Some(("fill".into(), [0.1, 0.2, 0.3], "/home/a/My Pictures/góry 1.jpg".into())))
        );
        assert_eq!(parse("wallpaper none").unwrap(), Command::WallpaperPicture(None));
        assert_eq!(parse("fight join snowhush://join/abc").unwrap(), Command::FightJoin("snowhush://join/abc".into()));
        assert_eq!(parse("fight join").unwrap(), Command::FightJoin(String::new()));
        assert_eq!(parse("click 10.5 20").unwrap(), Command::Click(10.5, 20.0));
        assert_eq!(parse("set hint Kliknij bałwana").unwrap(), Command::Hint("Kliknij bałwana".into()));
        assert_eq!(parse("mode rain 0").unwrap(), Command::Mode { modes: vec![Mode::Rain], calm: false });
        assert_eq!(parse("set mode rain").unwrap(), Command::SetMode(vec![Mode::Rain]));
        assert_eq!(parse("set mode blossom").unwrap(), Command::SetMode(vec![Mode::Blossom]));
        assert_eq!(parse("slide -6000").unwrap(), Command::Slide(-6000.0));
        assert_eq!(parse("idle 1").unwrap(), Command::Idle(true));
        assert_eq!(parse("mode autumn 0").unwrap(), Command::Mode { modes: vec![Mode::Autumn], calm: false });
        assert_eq!(parse("mode snow 1").unwrap(), Command::Mode { modes: vec![Mode::Snow], calm: true });
        assert!(parse("mode winter 0").is_err());
        assert_eq!(parse("set idle-slowdown 1").unwrap(), Command::IdleSlowdown(true));
        assert_eq!(parse("set rest-when-hidden 0").unwrap(), Command::RestWhenHidden(false));
        assert_eq!(parse("set battery-slowdown 1").unwrap(), Command::BatterySlowdown(true));
        assert!(parse("slide nan").is_err());
        assert_eq!(parse("clear 1").unwrap(), Command::ClearSnow(true));
        assert_eq!(parse("windows 0").unwrap(), Command::Windows { moving: false, list: vec![] });
        assert_eq!(parse("elsewhere 3 4").unwrap(), Command::Elsewhere(vec![3, 4]));
        assert_eq!(parse("cursor 1.5 2").unwrap(), Command::Cursor(Some((1.5, 2.0))));
        assert_eq!(parse("cursor none").unwrap(), Command::Cursor(None));
        assert_eq!(parse("covered 0 1").unwrap(), Command::Covered { all: false, fullscreen: vec![1] });
        assert_eq!(parse("set intensity 0.75").unwrap(), Command::Intensity(0.75));
        assert_eq!(parse("set opacity 0").unwrap(), Command::Opacity(0.1));
        assert_eq!(parse("mode snow,rain 0").unwrap(), Command::Mode { modes: vec![Mode::Snow, Mode::Rain], calm: false });
        assert!(parse("mode snow,snow 0").is_err());
        assert!(parse("set intensity nan").is_err());
        assert_eq!(parse("set melt 0").unwrap(), Command::Melt(false));
        assert_eq!(parse("set snow-on-windows 1").unwrap(), Command::SnowOnWindows(true));
        assert_eq!(parse("set ground 0").unwrap(), Command::Ground(false));
        assert_eq!(parse("set over-windows 0").unwrap(), Command::OverWindows(false));
        assert_eq!(parse("set calm-fps 20").unwrap(), Command::CalmFps(20));
        assert_eq!(parse("set calm-fps 500").unwrap(), Command::CalmFps(60));
        assert_eq!(parse("power saver").unwrap(), Command::Power(Power::Saver));
        assert_eq!(parse("quit").unwrap(), Command::Quit);
        assert!(parse("windows x").is_err());
        assert!(parse("set mode snow,rain,autumn").is_err());
        assert!(parse("monitors 0:1,2,3").is_err());
    }
}
