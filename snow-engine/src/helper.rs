use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use snowhush_core::snowman::writing::{Run, Set, Typesetter, Weight};

const RETRY: Duration = Duration::from_secs(30);

pub fn path() -> Option<PathBuf> {
    let found = std::env::current_exe().ok()?.parent()?.join("snowhush-helper");
    found.is_file().then_some(found)
}

pub struct Helper {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    sender: Sender<String>,
    failed_at: Option<Instant>,
    warned: bool,
}

impl Helper {
    pub fn new() -> Helper {
        let (sender, lines) = mpsc::channel();
        Helper { child: None, stdin: None, lines, sender, failed_at: None, warned: false }
    }

    fn ensure(&mut self) -> bool {
        if let Some(child) = &mut self.child {
            if matches!(child.try_wait(), Ok(None)) {
                return true;
            }
            crate::log!("pomocnik zakończył pracę");
            self.child = None;
            self.stdin = None;
            self.failed_at = Some(Instant::now());
        }
        if self.failed_at.is_some_and(|at| at.elapsed() < RETRY) {
            return false;
        }
        let Some(path) = path() else {
            if !self.warned {
                self.warned = true;
                crate::log!("brak pomocnika snowhush-helper: bez napisów i bez gry ze znajomymi");
            }
            self.failed_at = Some(Instant::now());
            return false;
        };
        let spawned = Command::new(path).arg("serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit()).spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(error) => {
                crate::log!("pomocnik nie wystartował: {error}");
                self.failed_at = Some(Instant::now());
                return false;
            }
        };
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            let _ = child.kill();
            return false;
        };
        let sender = self.sender.clone();
        let _ = std::thread::Builder::new().name("helper".into()).spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        self.child = Some(child);
        self.stdin = Some(stdin);
        true
    }

    pub fn send(&mut self, line: &str) -> bool {
        if !self.ensure() {
            return false;
        }
        let Some(stdin) = &mut self.stdin else { return false };
        let written = stdin.write_all(line.as_bytes()).and_then(|()| stdin.write_all(b"\n")).and_then(|()| stdin.flush());
        if written.is_err() {
            self.stdin = None;
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            self.failed_at = Some(Instant::now());
            return false;
        }
        true
    }

    pub fn take(&mut self) -> Vec<String> {
        self.lines.try_iter().collect()
    }

    pub fn stop(&mut self) {
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            let deadline = Instant::now() + Duration::from_millis(500);
            while Instant::now() < deadline {
                if matches!(child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn clean(text: &str) -> String {
    text.chars().map(|c| if c == '\t' || c == '\n' || c == '\r' { ' ' } else { c }).collect()
}

#[derive(Default)]
pub struct Fonts {
    known: HashMap<String, Option<Set>>,
    asked: HashSet<String>,
    ids: HashMap<u64, String>,
    next: u64,
    pub outgoing: Vec<String>,
    pub generation: u64,
}

fn key(run: &Run, scale: f32) -> String {
    let weight = match run.weight {
        Weight::Bold => "bold",
        Weight::Semibold => "semibold",
    };
    format!("{weight}\t{}\t{scale}\t{}", run.size, clean(&run.text))
}

fn copy(set: &Set) -> Set {
    Set { width: set.width, height: set.height, baseline: set.baseline, coverage: set.coverage.clone() }
}

impl Typesetter for Fonts {
    fn set(&mut self, run: &Run, scale: f32) -> Option<Set> {
        let key = key(run, scale);
        if let Some(found) = self.known.get(&key) {
            return found.as_ref().map(copy);
        }
        if self.asked.insert(key.clone()) {
            self.next += 1;
            self.outgoing.push(format!("set\t{}\t{key}", self.next));
            self.ids.insert(self.next, key);
        }
        None
    }
}

impl Fonts {
    pub fn take_answer(&mut self, parts: &[&str]) -> bool {
        let Some(id) = parts.get(1).and_then(|id| id.parse::<u64>().ok()) else { return false };
        let Some(key) = self.ids.remove(&id) else { return false };
        let set = match parts {
            [_, _, width, height, baseline, hex] => (|| {
                let (width, height, baseline) = (width.parse().ok()?, height.parse().ok()?, baseline.parse().ok()?);
                let coverage: Vec<u8> =
                    (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()).collect::<Option<_>>()?;
                (coverage.len() == width * height).then_some(Set { width, height, baseline, coverage })
            })(),
            _ => None,
        };
        self.known.insert(key, set);
        self.generation += 1;
        true
    }

    pub fn forget_asked(&mut self) {
        self.asked.retain(|key| self.known.contains_key(key));
        self.ids.clear();
    }

    pub fn let_go(&mut self) {
        if self.known.len() > 200 {
            self.known.clear();
            self.asked.clear();
            self.generation += 1;
        }
    }
}
