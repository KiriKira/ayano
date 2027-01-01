//! The smallest input method there is: types what it is given and prints what comes of it.  type DICT_DIR [zh|en|ja|hant] KEYS...
//! Lower case letters are keys, a digit chooses that candidate, _ is the space bar: cargo run --release --example type -- dict/bin zh nihao_ womenqukaihui1
use ayano::{host::Host, session::Lang};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.len() < 2 { eprintln!("type DICT_DIR [zh|en|ja|hant] KEYS..."); std::process::exit(2); }
    let (lang, keys) = match a[1].as_str() { "zh" => (Lang::Zh, &a[2..]), "en" => (Lang::En, &a[2..]), "ja" => (Lang::Ja, &a[2..]), "hant" => (Lang::Hant, &a[2..]), _ => (Lang::Zh, &a[1..]) };
    // What is learned is kept here. A real input method has a folder of its own for it.
    let user = std::env::temp_dir().join(format!("ayano-type-{}", std::process::id())); std::fs::create_dir_all(&user).unwrap();
    let mut h = Host::new(user.clone()); let n = h.load_all(a[0].as_ref()); if n.is_empty() { eprintln!("no dictionaries in {}, see scripts/dict.py", a[0]); std::process::exit(1); } h.set_lang(lang);
    let mut text = String::new();
    for k in keys { for c in k.chars() {
        let taken = h.run(false, |s| match c { '_' if s.is_composing() => { s.select(0); true } '1'..='9' if s.is_composing() => { s.select(c as usize - '1' as usize); true } _ => s.key(c, &[]) });
        text += &h.run(String::new(), |s| s.take_commit()); if !taken { h.run((), |s| s.committed_other()); text.push(if c == '_' { ' ' } else { c }); }
        let (pre, v) = h.run(Default::default(), |s| (s.preedit(), (0..s.count().min(5)).filter_map(|i| s.text(i)).collect::<Vec<_>>())); println!("{c}  {text}[{pre}]  {}", v.join("  "));
    } }
    drop(h); std::fs::remove_dir_all(user).unwrap();
}
