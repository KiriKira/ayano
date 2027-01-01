//! C interface, described in include/ayano.h. Keep the two alike.
#![allow(clippy::missing_safety_doc)] // the header says what callers have to keep to
use ayano::{host::{guarded, Config, Dict, Host}, pinyin::Scheme, session::{Lang, Session}};
use std::{ffi::{c_char, CStr, CString}, path::{Path, PathBuf}, ptr::null, slice::from_raw_parts};

pub struct Engine { h: Host, /** The string that was returned last. */ said: CString }
impl Engine {
    fn say(&mut self, s: Option<String>) -> *const c_char { let Some(s) = s else { return null() }; self.said = CString::new(s.replace('\0', "")).unwrap_or_default(); self.said.as_ptr() }
}
#[repr(C)] #[derive(Clone, Copy)]
pub struct CConfig { scheme: i32, hant: i32, fuzzy: u32, japanese: i32, tz_minutes: i32, typos: bool, emoji: bool, mix_english: bool, learn: bool, predict: bool, autocorrect: bool }

unsafe fn text<'a>(s: *const c_char) -> Option<&'a str> { if s.is_null() { None } else { CStr::from_ptr(s).to_str().ok() } }
unsafe fn list<'a, T>(p: *const T, n: usize) -> &'a [T] { if p.is_null() { &[] } else { from_raw_parts(p, n) } }
fn scheme(n: i32) -> Option<Scheme> { (0..=6).contains(&n).then(|| Scheme::from_u8(n as u8)) }
unsafe fn run<T>(a: *mut Engine, broken: T, f: impl FnOnce(&mut Session) -> T) -> T { (*a).h.run(broken, f) }

#[no_mangle] pub extern "C" fn ayano_abi() -> i32 { 1 }

#[no_mangle] pub unsafe extern "C" fn ayano_new(user_dir: *const c_char) -> *mut Engine {
    let Some(d) = text(user_dir).map(PathBuf::from) else { return std::ptr::null_mut() };
    guarded(|| Box::into_raw(Box::new(Engine { h: Host::new(d), said: CString::default() }))).unwrap_or(std::ptr::null_mut())
}
#[no_mangle] pub unsafe extern "C" fn ayano_free(a: *mut Engine) { if !a.is_null() { run(a, (), |s| { let _ = s.save(); }); let a = Box::from_raw(a); guarded(|| drop(a)); } }
#[no_mangle] pub unsafe extern "C" fn ayano_load(a: *mut Engine, dict: i32, path: *const c_char) -> bool { let (Some(d), Some(p)) = (Dict::of(dict), text(path)) else { return false }; (*a).h.load(d, p.into()) }
#[no_mangle] pub unsafe extern "C" fn ayano_load_all(a: *mut Engine, dir: *const c_char) -> i32 { text(dir).map_or(0, |d| (*a).h.load_all(Path::new(d)).len() as i32) }
#[no_mangle] pub unsafe extern "C" fn ayano_get_config(a: *mut Engine) -> CConfig {
    let c = (*a).h.config(); CConfig { scheme: c.scheme as i32, hant: c.hant as i32, fuzzy: c.fuzzy, japanese: c.japanese as i32, tz_minutes: c.tz_minutes, typos: c.typos, emoji: c.emoji, mix_english: c.mix_english, learn: c.learn, predict: c.predict, autocorrect: c.autocorrect }
}
#[no_mangle] pub unsafe extern "C" fn ayano_configure(a: *mut Engine, c: *const CConfig) -> bool {
    let Some(c) = c.as_ref().copied() else { return false }; let (Some(zh), Some(hant)) = (scheme(c.scheme), scheme(c.hant)) else { return false };
    (*a).h.configure(Config { scheme: zh, hant, fuzzy: c.fuzzy, typos: c.typos, emoji: c.emoji, mix_english: c.mix_english, japanese: c.japanese.clamp(0, 2) as u8, learn: c.learn, predict: c.predict, autocorrect: c.autocorrect, tz_minutes: c.tz_minutes }); true
}
#[no_mangle] pub unsafe extern "C" fn ayano_set_lang(a: *mut Engine, lang: i32) -> bool { if !(0..=3).contains(&lang) { return false; } let l = Lang::from_u8(lang as u8); (*a).h.set_lang(l); run(a, false, |s| s.loaded(l)) }

#[no_mangle] pub unsafe extern "C" fn ayano_key(a: *mut Engine, c: u32) -> bool { ayano_key_near(a, c, null(), null(), 0) }
#[no_mangle] pub unsafe extern "C" fn ayano_key_near(a: *mut Engine, c: u32, keys: *const u8, costs: *const f32, n: usize) -> bool {
    let Some(c) = char::from_u32(c) else { return false }; let near: Vec<(u8, f32)> = list(keys, n).iter().copied().zip(list(costs, n).iter().copied()).take(4).collect();
    // A key that broke something is among what goes into the text instead, and need not go there again.
    run(a, true, |s| s.key(c, &near))
}
#[no_mangle] pub unsafe extern "C" fn ayano_backspace(a: *mut Engine) -> bool { run(a, false, |s| s.backspace()) }
#[no_mangle] pub unsafe extern "C" fn ayano_is_composing(a: *mut Engine) -> bool { run(a, false, |s| s.is_composing()) }
#[no_mangle] pub unsafe extern "C" fn ayano_preedit(a: *mut Engine) -> *const c_char { let t = run(a, String::new(), |s| s.preedit()); (*a).say(Some(t)) }

#[no_mangle] pub unsafe extern "C" fn ayano_count(a: *mut Engine) -> usize { run(a, 0, |s| s.count()) }
#[no_mangle] pub unsafe extern "C" fn ayano_candidate(a: *mut Engine, i: usize) -> *const c_char { let t = run(a, None, |s| if i < s.count() { s.text(i) } else { None }); (*a).say(t) }
#[no_mangle] pub unsafe extern "C" fn ayano_select(a: *mut Engine, i: usize) -> bool { run(a, false, |s| i < s.count() && s.select(i)) }
#[no_mangle] pub unsafe extern "C" fn ayano_commit_raw(a: *mut Engine) -> bool { run(a, false, |s| s.commit_raw()) }
#[no_mangle] pub unsafe extern "C" fn ayano_take_commit(a: *mut Engine) -> *const c_char { let t = run(a, String::new(), |s| s.take_commit()); (*a).say(Some(t)) }
#[no_mangle] pub unsafe extern "C" fn ayano_forget(a: *mut Engine, i: usize) -> bool { run(a, false, |s| { let ok = i < s.count(); if ok { s.forget(i); } ok }) }

#[no_mangle] pub unsafe extern "C" fn ayano_syllable_count(a: *mut Engine) -> usize { run(a, 0, |s| s.side().0.len()) }
#[no_mangle] pub unsafe extern "C" fn ayano_syllable(a: *mut Engine, i: usize) -> *const c_char { let t = run(a, None, |s| s.side().0.get(i).map(|t| t.to_string())); (*a).say(t) }
#[no_mangle] pub unsafe extern "C" fn ayano_pick_syllable(a: *mut Engine, i: usize) -> bool { run(a, false, |s| i < s.side().0.len() && s.syllable(i)) }

#[no_mangle] pub unsafe extern "C" fn ayano_reset(a: *mut Engine) { run(a, (), |s| s.reset()) }
#[no_mangle] pub unsafe extern "C" fn ayano_committed_other(a: *mut Engine) { run(a, (), |s| s.committed_other()) }
#[no_mangle] pub unsafe extern "C" fn ayano_set_context(a: *mut Engine, before: *const c_char) { let t = text(before); run(a, (), |s| s.set_context(t)) }
#[no_mangle] pub unsafe extern "C" fn ayano_erased(a: *mut Engine, n: usize) { run(a, (), |s| s.erased(n)) }

#[no_mangle] pub unsafe extern "C" fn ayano_keys(a: *mut Engine, xy: *const f32, high: f32) { let b = list(xy, 52); run(a, (), |s| { s.high = high; for (k, c) in s.keys.iter_mut().zip(b.chunks_exact(2)) { *k = (c[0], c[1]); } }) }
#[no_mangle] pub unsafe extern "C" fn ayano_glide(a: *mut Engine, xy: *const f32, ms: *const f32, n: usize, caps: bool) -> bool {
    let n = n.min(4096); let p: Vec<(f32, f32)> = list(xy, n * 2).chunks_exact(2).map(|c| (c[0], c[1])).collect(); let t = list(ms, n); run(a, true, |s| s.glide_timed(&p, t, caps))
}
#[no_mangle] pub unsafe extern "C" fn ayano_end_glide(a: *mut Engine) { run(a, (), |s| s.end_glide()) }

#[no_mangle] pub unsafe extern "C" fn ayano_save(a: *mut Engine) -> bool { run(a, false, |s| s.save().is_ok()) }
#[no_mangle] pub unsafe extern "C" fn ayano_save_soon(a: *mut Engine) { run(a, (), |s| s.save_soon()) }
#[no_mangle] pub unsafe extern "C" fn ayano_rest(a: *mut Engine) { run(a, (), |s| s.release()) }
#[no_mangle] pub unsafe extern "C" fn ayano_clear_learned(a: *mut Engine) -> bool { run(a, false, |s| { s.clear_learned(); s.save().is_ok() }) }
