//! The session, and what it takes to start over when it breaks. A mistake in the engine must not take the keyboard down:
//! what was typed becomes text as it is, and a new session goes on from what was last saved.
use crate::{bin::Container, pinyin::Scheme, session::{Lang, Session}};
use std::{fs, io::{self, Write}, panic::{catch_unwind, AssertUnwindSafe}, path::{Path, PathBuf}, sync::Once};

/// Where in the source it broke, one line each time, the newest last. Never what was typed.
const LOG: &str = "engine-errors.txt"; const LOG_MOST: usize = 4096;

/// The dictionaries, each a file of its own. Only the one of the language that is typed has to be there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dict { Zh = 0, En = 1, Ja = 2, Hant = 3, /** More simplified Chinese, of anime and games. */ Moe = 16, /** Japanese names offered while typing Chinese. */ Jp = 17 }
impl Dict {
    /// In the order in which they are to be loaded: what adds to Chinese goes before it.
    pub const ALL: [Self; 6] = [Self::Moe, Self::Jp, Self::Zh, Self::En, Self::Ja, Self::Hant];
    pub fn of(n: i32) -> Option<Self> { Self::ALL.into_iter().find(|d| *d as i32 == n) }
    pub fn file(self) -> &'static str { match self { Self::Zh => "zh.bin", Self::En => "en.bin", Self::Ja => "ja.bin", Self::Hant => "hant.bin", Self::Moe => "moe.bin", Self::Jp => "jp.bin" } }
}

/// What the user can choose.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Config {
    /// How simplified and traditional Chinese are typed.
    pub scheme: Scheme, pub hant: Scheme,
    /// Sounds that are not told apart, see `pinyin::fuzzy`.
    pub fuzzy: u32,
    /// Take slips of the finger into account.
    pub typos: bool,
    pub emoji: bool, /** English words among Chinese ones. */ pub mix_english: bool,
    /// Japanese while typing Chinese, 千葉 for qianye. 0: none, 1: first when typed alone, 2: preferred in sentences too.
    pub japanese: u8,
    pub learn: bool, /** Words to go on with when nothing is being typed. */ pub predict: bool, /** In English. */ pub autocorrect: bool,
    /// Minutes that the local time is ahead of UTC, for words such as jintian, which offer the date.
    pub tz_minutes: i32,
}
impl Default for Config { fn default() -> Self { Self { scheme: Scheme::Full, hant: Scheme::Zhuyin, fuzzy: 0, typos: true, emoji: true, mix_english: true, japanese: 1, learn: true, predict: true, autocorrect: true, tz_minutes: 0 } } }

pub struct Host { s: Session, dir: PathBuf, loaded: Vec<(Dict, PathBuf)>, config: Config, lang: Option<Lang> }

fn load(s: &mut Session, d: Dict, p: &Path) -> io::Result<()> { let c = Container::open(p)?; match d { Dict::Moe => { s.add_pack(c); Ok(()) } Dict::Jp => s.add_japan(c), _ => s.load(Lang::from_u8(d as u8), c) } }
fn configure(s: &mut Session, c: Config) {
    s.configure(c.scheme, c.hant, c.fuzzy, c.typos); for z in s.chinese() { z.emoji = c.emoji; z.japanese = c.japanese; }
    s.mix_english = c.mix_english; s.set_learning(c.learn); s.set_predict(c.predict); if let Some(e) = &mut s.en { e.autocorrect = c.autocorrect; } s.tz_minutes = c.tz_minutes;
}
/// Runs `f`; None if it broke.
pub fn guarded<T>(f: impl FnOnce() -> T) -> Option<T> { catch_unwind(AssertUnwindSafe(f)).ok() }
/// A source file without the folders of whoever built it: from its crate on.
fn place(f: &str) -> &str { f.rfind("crates/").map_or(f, |i| &f[i..]) }
/// Has every break noted in a file in `dir`, by its place in the source: messages may quote the text.
fn note_breaks(dir: &Path) {
    static ONCE: Once = Once::new(); let p = dir.join(LOG);
    ONCE.call_once(|| std::panic::set_hook(Box::new(move |i| { let Some(l) = i.location() else { return };
        if fs::metadata(&p).is_ok_and(|m| m.len() > LOG_MOST as u64) { if let Ok(s) = fs::read_to_string(&p) { let v: Vec<&str> = s.lines().collect(); let _ = fs::write(&p, v[v.len() / 2..].join("\n") + "\n"); } }
        if let Ok(mut f) = fs::File::options().create(true).append(true).open(&p) { let _ = writeln!(f, "{}:{}:{}", place(l.file()), l.line(), l.column()); } })));
}

impl Host {
    /// `dir`: where what was learned is kept, and nobody else writes.
    pub fn new(dir: PathBuf) -> Self { note_breaks(&dir); Self { s: Session::new(&dir), dir, loaded: vec![], config: Config::default(), lang: None } }
    /// Takes effect at once, with the settings there are. What was being typed in Chinese is dropped.
    pub fn load(&mut self, d: Dict, p: PathBuf) -> bool { let c = self.config; let ok = self.run(false, |s| { let ok = load(s, d, &p).is_ok(); configure(s, c); ok }); if ok { self.loaded.retain(|x| x.0 != d); self.loaded.push((d, p)); } ok }
    /// Loads every dictionary that is in `dir` under its usual name. Returns which.
    pub fn load_all(&mut self, dir: &Path) -> Vec<Dict> { Dict::ALL.into_iter().filter(|d| { let p = dir.join(d.file()); p.exists() && self.load(*d, p) }).collect() }
    pub fn configure(&mut self, c: Config) { self.config = c; self.run((), |s| configure(s, c)); }
    pub fn config(&self) -> Config { self.config }
    pub fn set_lang(&mut self, l: Lang) { self.lang = Some(l); self.run((), |s| s.set_lang(l)); }
    /// The answer of the session, or `broken` if it could not give one and there is a new session now.
    pub fn run<T>(&mut self, broken: T, f: impl FnOnce(&mut Session) -> T) -> T { let s = &mut self.s; match guarded(|| f(s)) { Some(r) => r, None => { self.start_over(); broken } } }
    fn start_over(&mut self) {
        let s = &self.s; let left = guarded(|| s.pending().to_string()).unwrap_or_default() + &guarded(|| s.unfinished()).unwrap_or_default(); let (keys, firsts, high, habit) = (s.keys, s.firsts, s.high, s.habit);
        // The old one goes first: it may still be writing down what the new one is about to read.
        let old = std::mem::replace(&mut self.s, Session::new(&self.dir)); let _ = guarded(|| drop(old)); let (dir, loaded, config, lang) = (&self.dir, &self.loaded, self.config, self.lang);
        // If not even that works, letters go into the text as they are typed, which is what a session without dictionaries does.
        if let Some(s) = guarded(|| { let mut s = Session::new(dir); for (d, p) in loaded { let _ = load(&mut s, *d, p); } configure(&mut s, config); if let Some(l) = lang { s.set_lang(l); } s }) { self.s = s; }
        self.s.keys = keys; self.s.firsts = firsts; self.s.high = high; self.s.habit = habit; self.s.put(&left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn text(h: &mut Host) -> (bool, String) { let mut b = vec![0u16; 4096]; h.run(0, |s| s.write(0, 5, &mut b)); (b[0] & 1 != 0, String::from_utf16_lossy(&b[3..3 + b[2] as usize])) }
    fn first(h: &mut Host) -> String { h.run(None, |s| s.text(0)).unwrap_or_default() }
    #[test] fn goes_on_after_a_break() {
        let dir = std::env::temp_dir().join(format!("ayano-host-{}", std::process::id())); let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap(); let mut h = Host::new(dir.clone());
        // Without any dictionary keys are not taken, before and after.
        assert!(!h.run(true, |s| s.key('a', &[]))); h.run((), |_| panic!("我的密码")); assert!(!h.run(true, |s| s.key('a', &[])));
        let log = fs::read_to_string(dir.join(LOG)).unwrap(); assert!(log.contains("host.rs:") && !log.contains("密码"), "{log}");
        for _ in 0..400 { h.run((), |_| panic!()); } assert!(fs::metadata(dir.join(LOG)).unwrap().len() < 2 * LOG_MOST as u64);
        let Some(d) = std::env::var_os("AYANO_DICT").map(PathBuf::from) else { return };
        assert_eq!(h.load_all(&d), Dict::ALL); assert!(!h.load(Dict::Zh, d.join("none.bin")));
        h.configure(Config { tz_minutes: 540, ..Config::default() }); h.set_lang(Lang::Zh); let ty = |h: &mut Host, t: &str| for c in t.chars() { assert!(h.run(true, |s| s.key(c, &[]))); };
        // What was learned and saved is still there, and so are the settings.
        ty(&mut h, "shishi"); let other = h.run(None, |s| s.text(3)).unwrap(); h.run(false, |s| s.select(3)); text(&mut h); h.run((), |s| s.save().unwrap()); ty(&mut h, "shishi"); assert_eq!(first(&mut h), other); h.run((), |s| s.reset());
        // What was typed is not lost: text that was chosen stays, letters become text.
        ty(&mut h, "jintianwanshang"); assert!(h.run(false, |s| s.keep(0, 2))); assert!(!h.run(false, |_| panic!())); assert_eq!(text(&mut h), (false, "今天wanshang".into())); assert_eq!(text(&mut h), (false, "".into()));
        ty(&mut h, "shishi"); assert_eq!(first(&mut h), other); assert_eq!(h.run(0, |s| s.tz_minutes), 540);
        for (l, t) in [(Lang::En, "hello"), (Lang::Ja, "toukyou"), (Lang::Hant, "ㄊㄞˊㄨㄢ")] { h.set_lang(l); text(&mut h); ty(&mut h, t); h.run((), |_| panic!()); let (on, left) = text(&mut h); assert!(!on && !left.is_empty()); assert_eq!(h.run(Lang::Zh, |s| s.lang()), l); }
        fs::remove_dir_all(dir).unwrap();
    }
}
