use rustyline::completion::{Completer, Pair};
use rustyline::Context;
use rustyline::Helper;
use rustyline::Highlighter;
use rustyline::Hinter;
use rustyline::Validator;

pub struct GeeksCompleter {
    pub commands: Vec<String>,
    pub modules: Vec<String>,
}

impl Completer for GeeksCompleter {
    type Candidate = Pair;

    fn complete(&self, line: &str, pos: usize, _ctx: &Context<'_>) -> rustyline::Result<(usize, Vec<Pair>)> {
        let prefix = &line[..pos];
        if let Some(rest) = prefix.strip_prefix("use ") {
            let matches = self
                .modules
                .iter()
                .filter(|m| m.starts_with(rest))
                .map(|m| Pair {
                    display: m.clone(),
                    replacement: m.clone(),
                })
                .collect();
            return Ok((4, matches));
        }

        let matches = self
            .commands
            .iter()
            .filter(|c| c.starts_with(prefix))
            .map(|c| Pair {
                display: c.clone(),
                replacement: c.clone(),
            })
            .collect();
        Ok((0, matches))
    }
}

impl Hinter for GeeksCompleter {
    type Hint = String;
}

impl Highlighter for GeeksCompleter {}
impl Validator for GeeksCompleter {}
impl Helper for GeeksCompleter {}
