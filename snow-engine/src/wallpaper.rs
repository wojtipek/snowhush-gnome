use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use snowhush_core::wallpaper::{Network, Scene, Shown, cache_name};

const READING: Duration = Duration::from_secs(180);

#[derive(Clone, Debug, PartialEq)]
pub struct Wallpaper {
    pub path: PathBuf,
    pub modified: Option<SystemTime>,
    pub bytes: u64,
    pub placement: String,
    pub fill: [f32; 3],
}

impl Wallpaper {
    pub fn new(path: PathBuf, placement: &str, fill: [f32; 3]) -> Option<Wallpaper> {
        let metadata = std::fs::metadata(&path).ok().filter(|metadata| metadata.is_file())?;
        let placement = match placement {
            "stretch" | "fit" | "center" | "tile" => placement,
            _ => "fill",
        };
        Some(Wallpaper { modified: metadata.modified().ok(), bytes: metadata.len(), path, placement: placement.to_string(), fill })
    }

    fn kept(&self, size: (u32, u32), column_width: f32) -> Option<PathBuf> {
        let modified = self.modified.and_then(|time| time.duration_since(SystemTime::UNIX_EPOCH).ok()).map_or(0, |since| since.as_nanos());
        let name = cache_name(&[
            &self.path.to_string_lossy(),
            &format!("{}x{}", size.0, size.1),
            &self.placement,
            &format!("{:?}", self.fill),
            &modified.to_string(),
            &self.bytes.to_string(),
            &column_width.to_string(),
        ]);
        Some(folder()?.join("wallpaper").join(name))
    }

    fn remembered(&self, size: (u32, u32), column_width: f32) -> Option<Scene> {
        Scene::from_bytes(&std::fs::read(self.kept(size, column_width)?).ok()?)
    }

    pub fn read_apart(&self, size: (u32, u32), column_width: f32) -> Option<Scene> {
        if let Some(kept) = self.remembered(size, column_width) {
            return Some(kept);
        }
        if std::env::var("SNOWHUSH_TEST_DEPTH").is_ok_and(|value| value == "1") {
            return self.read_for_test(size, column_width);
        }
        let out = self.kept(size, column_width)?;
        let helper = crate::helper::path()?;
        let fill = format!("{},{},{}", self.fill[0], self.fill[1], self.fill[2]);
        let mut reader = Command::new(helper)
            .arg("wallpaper")
            .arg(&self.path)
            .args([self.placement.as_str(), &fill, &size.0.to_string(), &size.1.to_string(), &column_width.to_string()])
            .arg(&out)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .ok()?;
        let started = Instant::now();
        loop {
            match reader.try_wait() {
                Ok(Some(_)) => break,
                Ok(None) if started.elapsed() < READING => std::thread::sleep(Duration::from_millis(200)),
                _ => {
                    let _ = reader.kill();
                    let _ = reader.wait();
                    crate::log!("tapeta: odczyt {} trwał za długo", self.path.display());
                    break;
                }
            }
        }
        self.remembered(size, column_width)
    }

    fn read_for_test(&self, size: (u32, u32), column_width: f32) -> Option<Scene> {
        let picture = crate::png::decode(&std::fs::read(&self.path).ok()?).ok()?;
        let (width, height) = (size.0 as usize, size.1 as usize);
        let mut pixels = vec![255u8; width * height * 4];
        for y in 0..height {
            for x in 0..width {
                let sx = x * picture.width as usize / width.max(1);
                let sy = y * picture.height as usize / height.max(1);
                let from = (sy * picture.width as usize + sx) * 4;
                let to = (y * width + x) * 4;
                pixels[to..to + 3].copy_from_slice(&picture.pixels[from..from + 3]);
            }
        }
        let shown = Shown { width, height, pixels };
        snowhush_core::wallpaper::scene(&shown, &mut TestDepth, column_width)
    }
}

struct TestDepth;

impl Network for TestDepth {
    fn size(&self) -> (usize, usize) {
        (64, 64)
    }

    fn depth(&mut self, shown: &Shown, part: [usize; 4]) -> Option<Vec<f32>> {
        let [left, top, width, height] = part;
        let mut values = Vec::with_capacity(64 * 64);
        for y in 0..64 {
            for x in 0..64 {
                let sx = (left + x * width / 64).min(shown.width - 1);
                let sy = (top + y * height / 64).min(shown.height - 1);
                let at = (sy * shown.width + sx) * 4;
                let lightness = (shown.pixels[at] as f32 + shown.pixels[at + 1] as f32 + shown.pixels[at + 2] as f32) / 765.0;
                values.push(sy as f32 / shown.height as f32 + (1.0 - lightness) * 0.4);
            }
        }
        Some(values)
    }
}

fn folder() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME")
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .map(|cache| cache.join("snowhush-gnome"))
}
