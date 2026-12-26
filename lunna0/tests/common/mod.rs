#![allow(dead_code)]
use lunna::engine::{DEFAULT_BUDGET, Engine};
use lunna::json::{Json, obj};
use lunna::syntax;

pub fn declare(e: &mut Engine, source: &str, budget: u64) -> Json {
    e.apply(&obj([("op", "declare".into()), ("source", source.into()), ("budget", budget.into())])).unwrap()
}

/// Judges a text and returns the last result, with the stack that `main.rs` reserves.
pub fn last(text: &str) -> Json {
    let text = text.to_string();
    with_stack(move || judge(&text))
}

fn judge(text: &str) -> Json {
    let mut e = Engine::default();
    let all: Vec<Json> =
        syntax::split(text).iter().map(|(_, s)| declare(&mut e, s, DEFAULT_BUDGET)).collect();
    all.last().unwrap().clone()
}

#[track_caller]
pub fn accept(text: &str) {
    let r = last(text);
    assert_eq!(r.str("verdict"), Some("admitted"), "{r}");
}

#[track_caller]
pub fn reject(code: &str, text: &str) {
    let r = last(text);
    assert_eq!((r.str("verdict"), r.str("code")), (Some("rejected"), Some(code)), "{r}");
}

/// Runs this with the stack that `main.rs` reserves, for what may go up to the limit.
pub fn with_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new().stack_size(1 << 30).spawn(f).unwrap().join().unwrap()
}
