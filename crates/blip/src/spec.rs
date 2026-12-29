//! Runs a game's rules (`<game>.spec` in the blip-spec repository) against the game.
//!
//! A spec says what the game does in words and numbers any version of the game can be held to; blip-spec's FORMAT.md has the
//! format. A game's `spec.rs` test connects the words to its own state through [`Rules`], and [`check`] plays every rule:
//!
//! ```ignore
//! #[test]
//! fn keeps_the_rules() { blip::spec::check("serpent", Table::new); }
//! ```

/// How a spec's words reach one game. Every method answers whether the game knows the word: a word it does not know
/// fails the rule, so nothing in a spec goes unchecked.
pub trait Rules {
    /// Set the scene: make `fact` be `value`.
    fn given(&mut self, fact: &str, value: f64) -> bool;
    /// Do something, as the player or the game would; `value` is 1 when the spec names none.
    fn when(&mut self, act: &str, value: f64) -> bool;
    /// Let the game run for `secs` seconds.
    fn wait(&mut self, secs: f64);
    /// What `fact` is now.
    fn fact(&self, fact: &str) -> Option<f64>;
    /// The least and the most of a fact that is a matter of chance, such as the seconds to the next danger: `then` holds
    /// for both.
    fn range(&self, _fact: &str) -> Option<(f64, f64)> { None }
    /// The number of the game that `tune` lines call `number`, in the unit they count it in.
    fn tuned(&mut self, _number: &str) -> Option<&mut f32> { None }
    /// What is at a place of the scene's map, counted from 1 at its top left: one of the words of the spec's `key`, or
    /// "nothing". None: the game has no such map.
    fn place(&self, _row: i32, _column: i32) -> Option<&'static str> { None }
}

/// A fact that is so or not, as a spec counts it: 1 or 0.
pub fn yes(so: bool) -> f64 { f64::from(so) }

/// Each case is played with this many different seeds, so a rule about something random is not passed by luck.
const SEEDS: u64 = 3;

/// One line of a rule: its keyword, the comparison, and the words and the value for each case (one of either: the same
/// for all).
struct Step<'a> { line: usize, verb: &'a str, words: Vec<&'a str>, op: &'a str, values: Vec<f64> }

impl Step<'_> {
    fn cases(&self) -> usize { self.words.len().max(self.values.len()) }
}

/// What `all` holds for `case`.
fn of<T: Copy>(all: &[T], case: usize) -> T { all[case.min(all.len() - 1)] }

/// A rule, or a scene: the sentence or the name it goes by, and its steps. A scene may draw its map.
struct Rule<'a> { line: usize, name: &'a str, steps: Vec<Step<'a>>, map: Vec<&'a str> }

/// A spec: its rules and scenes, what each character of its maps means, and the facts its players go by.
struct Spec<'a> { rules: Vec<Rule<'a>>, key: Vec<(char, &'a str)>, heads: Vec<(usize, &'a str)> }

/// The release of [blip-spec](https://github.com/jacobandresen/blip-spec) the games keep.
const VERSION: &str = "v1.3.0";

/// The text of one of blip-spec's files: from the directory `BLIP_SPEC` names, or else from the release, fetched with git
/// into `target/` the first time.
fn read(name: &str) -> String {
    use std::path::{Path, PathBuf};
    let dir = std::env::var_os("BLIP_SPEC").map_or_else(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/blip-spec").join(VERSION);
        if !dir.is_dir() { fetch(&dir); }
        dir
    }, PathBuf::from);
    let file = dir.join(name).with_extension("spec");
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()))
}

/// Fetch the release into `dir`, under another name until it is whole.
fn fetch(dir: &std::path::Path) {
    let part = dir.with_file_name(format!("{VERSION}-{}", std::process::id()));
    let cloned = std::process::Command::new("git")
        .args(["-c", "advice.detachedHead=false", "clone", "--quiet", "--depth", "1", "--branch", VERSION])
        .arg("https://github.com/jacobandresen/blip-spec").arg(&part).status();
    assert!(cloned.is_ok_and(|s| s.success()), "cannot fetch blip-spec {VERSION}: set BLIP_SPEC to a checkout of it");
    // Another test may have been first; its copy is the same.
    if std::fs::rename(&part, dir).is_err() { let _ = std::fs::remove_dir_all(&part); }
}

/// A shared file's text in a game's own words: `own` says what each shared word is there, a word or some steps.
fn reword(text: &str, own: &[(String, String)]) -> String {
    let word = |w: &str| own.iter().find(|(shared, _)| shared == w).map_or(w.to_owned(), |(_, own)| own.clone());
    let line = |raw: &str| {
        let line = raw.split('#').next().unwrap_or("").trim();
        let Some((verb @ ("given" | "when" | "then"), rest)) = line.split_once(' ') else { return line.to_owned() };
        let (words, op, values) = match operator(rest) {
            Some((at, op)) => (&rest[..at], op, &rest[at + op.len() + 2..]),
            None => (rest, "", ""),
        };
        let words = word(words.trim());
        if words.starts_with("given ") || words.starts_with("when ") { return words.replace(';', "\n"); }
        let values: Vec<String> = values.split('|').map(|v| word(v.trim())).collect();
        format!("{verb} {words} {op} {}", values.join(" | ")).trim_end().to_owned()
    };
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// A spec with the rules of the files it shares after its own; `read` gives a shared file's text.
fn with_shared(text: &str, read: impl Fn(&str) -> String) -> String {
    let mut all = text.to_owned();
    let mut lines = text.lines().map(|l| l.split('#').next().unwrap_or("").trim()).peekable();
    while let Some(line) = lines.next() {
        let Some(name) = line.strip_prefix("shares ") else { continue };
        let mut own = Vec::new();
        while let Some((shared, means)) = lines.peek().and_then(|l| l.strip_prefix("where ")).and_then(|l| l.split_once(" is ")) {
            own.push((shared.trim().to_owned(), means.trim().to_owned()));
            lines.next();
        }
        all += &format!("\n{}", reword(&read(&format!("shared/{}", name.trim().replace(' ', "-"))), &own));
    }
    all
}

/// Play every rule of `game`'s spec on a game `fresh` from the start, and fail listing each rule the game breaks.
pub fn check<R: Rules>(game: &str, fresh: impl Fn() -> R) { check_text(&with_shared(&read(game), read), fresh); }

fn check_text<R: Rules>(text: &str, fresh: impl Fn() -> R) {
    let Spec { rules, key, heads } = parse(text).unwrap_or_else(|e| panic!("{e}"));
    let known = |fact: &str| {
        let _desk = crate::testing::desk();
        fresh().fact(fact).is_some()
    };
    let unknown = heads.iter().filter(|h| !known(h.1)).map(|h| format!("  line {}: the game has no fact \"{}\"", h.0, h.1));
    let broken: Vec<String> = unknown.chain(rules.iter().filter_map(|rule| play(rule, &key, &fresh).err())).collect();
    assert!(broken.is_empty(), "{} of {} rules broken:\n{}", broken.len(), rules.len(), broken.join("\n"));
}

fn play<R: Rules>(rule: &Rule, key: &[(char, &str)], fresh: &impl Fn() -> R) -> Result<(), String> {
    let cases = rule.steps.iter().map(Step::cases).max().unwrap_or(1);
    for case in 0..cases {
        for seed in 1..=SEEDS {
            let _random = crate::testing::seeded(seed);
            let _desk = crate::testing::desk();
            // The level of AI is chosen before the game starts.
            rule.steps.iter().filter_map(|step| crate::AiLevel::named(of(&step.words, case))).for_each(crate::ai_level::set);
            let mut game = fresh();
            for step in &rule.steps {
                if step.verb == "map" {
                    look(&game, rule, key).map_err(|why| format!("  line {}: {} (case {}): {why}", step.line, rule.name, case + 1))?;
                    continue;
                }
                take(&mut game, step, of(&step.words, case), of(&step.values, case))
                    .map_err(|why| format!("  line {}: {} (case {}): {why}", step.line, rule.name, case + 1))?;
            }
        }
    }
    Ok(())
}

fn take<R: Rules>(game: &mut R, step: &Step, words: &str, value: f64) -> Result<(), String> {
    let unknown = |what: &str| format!("the game has no {what} \"{words}\"");
    match step.verb {
        "given" if crate::AiLevel::named(words).is_some() => Ok(()),
        "given" => game.given(words, value).then_some(()).ok_or_else(|| unknown("given")),
        "when" => game.when(words, value).then_some(()).ok_or_else(|| unknown("when")),
        "wait" => { game.wait(value); Ok(()) }
        // The game's own value is one the spec names, and it takes the others.
        "tune" => {
            let number = game.tuned(words).ok_or_else(|| unknown("number"))?;
            let is = f64::from(std::mem::replace(number, value as f32));
            if step.values.iter().any(|&v| holds(is, "~", v)) { Ok(()) } else { Err(format!("{words} is {is}, which the spec does not name")) }
        }
        _ => {
            let (lo, hi) = game.range(words).or_else(|| game.fact(words).map(|is| (is, is))).ok_or_else(|| unknown("fact"))?;
            for is in [lo, hi] { if !holds(is, step.op, value) { return Err(format!("{words} is {is}, not {} {value}", step.op)); } }
            Ok(())
        }
    }
}

/// Compare the scene's map with the game's, and with nothing all round it.
fn look<R: Rules>(game: &R, rule: &Rule, key: &[(char, &str)]) -> Result<(), String> {
    let wide = rule.map.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
    for row in 0..=rule.map.len() as i32 + 1 {
        for column in 0..=wide + 1 {
            let drawn = if row == 0 || column == 0 { None } else { rule.map.get(row as usize - 1).and_then(|r| r.chars().nth(column as usize - 1)) };
            let want = key.iter().find(|k| Some(k.0) == drawn).map_or("nothing", |k| k.1);
            let is = game.place(row, column).ok_or("the game has no map")?;
            if is != want { return Err(format!("row {row}, column {column} of the map is {is}, not {want}")); }
        }
    }
    Ok(())
}

fn holds(is: f64, op: &str, value: f64) -> bool {
    let same = (is - value).abs() < 1e-3;
    match op {
        "=" => same,
        "!=" => !same,
        "<" => is < value && !same,
        "<=" => is < value || same,
        ">" => is > value && !same,
        ">=" => is > value || same,
        // About: within a tenth.
        _ => (is - value).abs() <= value.abs() * 0.1 + 1e-3,
    }
}

fn parse(text: &str) -> Result<Spec<'_>, String> {
    let mut rules: Vec<Rule> = Vec::new();
    let (mut key, mut heads) = (Vec::new(), Vec::new());
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        if let Some(row) = raw.trim().strip_prefix('|') {
            let rule = rules.last_mut().ok_or_else(|| format!("line {n}: a map before the first scene"))?;
            let row = row.split_once('|').ok_or_else(|| format!("line {n}: a map's row ends with |"))?.0;
            if let Some(c) = row.chars().find(|&c| c != ' ' && !key.iter().any(|&(k, _)| k == c)) {
                return Err(format!("line {n}: '{c}' is not in the key"));
            }
            if rule.map.is_empty() { rule.steps.push(Step { line: n, verb: "map", words: vec![""], op: "", values: vec![0.0] }); }
            if rule.steps.last().is_none_or(|s| s.verb != "map") { return Err(format!("line {n}: a scene has one map")); }
            rule.map.push(row);
            continue;
        }
        let line = raw.split('#').next().unwrap_or("").trim();
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        match verb {
            "goal" | "toward" | "risk" | "over" => heads.push((n, rest.trim_end_matches(" rises"))),
            // What is shared is played after the game's own rules.
            "" | "game" | "cute" | "shares" | "where" => {}
            "rule" | "scene" => rules.push(Rule { line: n, name: rest, steps: Vec::new(), map: Vec::new() }),
            "tune" => rules.push(Rule { line: n, name: line, steps: vec![parse_step(n, verb, rest)?], map: Vec::new() }),
            "key" => {
                let (c, word) = rest.split_once(' ').ok_or_else(|| format!("line {n}: a key is a character and what it means"))?;
                key.push((c.chars().next().unwrap_or(' '), word.trim()));
            }
            "given" | "when" | "wait" | "then" => {
                let rule = rules.last_mut().ok_or_else(|| format!("line {n}: a step before the first rule"))?;
                rule.steps.push(parse_step(n, verb, rest)?);
            }
            _ => return Err(format!("line {n}: \"{verb}\" is not a step")),
        }
    }
    for rule in &rules {
        if rule.map.is_empty() && !rule.steps.iter().any(|s| ["then", "tune"].contains(&s.verb)) { return Err(format!("line {}: \"{}\" checks nothing", rule.line, rule.name)); }
        let cases = rule.steps.iter().map(Step::cases).max().unwrap_or(1);
        let odd = |n: usize| n != 1 && n != cases;
        if let Some(s) = rule.steps.iter().find(|s| odd(s.words.len()) || odd(s.values.len())) {
            return Err(format!("line {}: not one for each of the {cases} cases", s.line));
        }
    }
    if rules.is_empty() { return Err("a spec without rules".into()); }
    Ok(Spec { rules, key, heads })
}

/// Where a step's comparison stands, and which it is.
fn operator(rest: &str) -> Option<(usize, &str)> {
    let op = rest.split(' ').find(|w| ["=", "!=", "<", "<=", ">", ">=", "~"].contains(w))?;
    rest.find(&format!(" {op} ")).map(|at| (at, op))
}

fn parse_step<'a>(line: usize, verb: &'a str, rest: &'a str) -> Result<Step<'a>, String> {
    let found = operator(rest);
    let op = found.map(|f| f.1);
    let (words, values) = match found {
        _ if verb == "wait" => ("", rest),
        Some((at, op)) => (&rest[..at], &rest[at + op.len() + 2..]),
        None if verb != "then" => (rest, "1"),
        None => return Err(format!("line {line}: \"{verb}\" needs a value")),
    };
    if verb != "then" && op.is_some_and(|op| op != "=") { return Err(format!("line {line}: only \"then\" compares")); }
    let values = values.split('|').map(|v| number(v.trim()).ok_or_else(|| format!("line {line}: \"{}\" is not a value", v.trim())));
    Ok(Step { line, verb, words: words.split('|').map(str::trim).collect(), op: op.unwrap_or("="), values: values.collect::<Result<_, _>>()? })
}

/// A number, or one of the words every spec shares.
fn number(word: &str) -> Option<f64> {
    Some(match word {
        "no" | "none" => 0.0,
        "yes" | "up" => 1.0,
        "right" => 2.0,
        "down" => 3.0,
        "left" => 4.0,
        _ => word.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A purse: coins go in, and interest comes by the second.
    #[derive(Default)]
    struct Purse { coins: f64, interest: f32 }

    impl Rules for Purse {
        fn given(&mut self, fact: &str, value: f64) -> bool { if fact == "coins" { self.coins = value; } fact == "coins" }
        fn when(&mut self, act: &str, value: f64) -> bool { if act == "pay in" { self.coins += value; } ["pay in", "waste"].contains(&act) }
        fn wait(&mut self, secs: f64) { self.coins += secs; }
        fn fact(&self, fact: &str) -> Option<f64> { (fact == "coins").then_some(self.coins) }
        fn tuned(&mut self, number: &str) -> Option<&mut f32> { (number == "interest").then_some(&mut self.interest) }
        fn place(&self, row: i32, column: i32) -> Option<&'static str> {
            Some(if row == 1 && (1..=self.coins as i32).contains(&column) { "coin" } else { "nothing" })
        }
    }

    fn broken(text: &str) -> bool { std::panic::catch_unwind(|| check_text(text, Purse::default)).is_err() }

    #[test]
    fn a_rule_is_played_for_each_case() {
        check_text("game Purse\nrule It adds up # simply\n  given coins = 1 | 2\n  when pay in\n  when pay in = 3\n  wait 2\n  then coins = 7 | 8\n  then coins ~ 7.5", Purse::default);
        check_text("rule Words go by case too\n  when pay in | waste = 2\n  then coins = 2 | 0", Purse::default);
    }

    #[test]
    fn a_tuned_number_is_the_games_and_has_a_value_the_spec_names() {
        check_text("tune interest = 0 | 5", Purse::default);
        assert!(broken("tune coins = 0 | 5"), "a number the game does not know passed");
        assert!(broken("tune interest = 2 | 5"), "a value the spec does not name passed");
    }

    #[test]
    fn a_scene_is_compared_with_its_map_where_it_stands_and_with_nothing_round_it() {
        let scene = |map: &str| format!("key o coin\nscene Two coins\n  given coins = 2\n{map}");
        check_text(&scene("  |oo |\n  |   |"), Purse::default);
        for map in ["  |o |", "  |ooo|", "  | oo|", "  |ox|", "  |oo"] { assert!(broken(&scene(map)), "{map} passed"); }
        check_text(&scene("  |oo|\n  given coins = 5\n  then coins = 5"), Purse::default);
        assert!(broken(&scene("  |oo|\n  then coins = 2\n  |oo|")), "a second map passed");
    }

    #[test]
    fn a_shared_rule_is_played_in_the_words_of_the_game() {
        let shared = "rule It pays\n  when earn = 2\n  when lose\n  then money = lots\nrule Waiting pays\n  wait 3\n  then money = 3 # a second";
        let own = |money: &str, lots: &str| format!("shares the bank\n  where earn is pay in\n  where lose is given coins = 5; when pay in\n  where money is {money}\n  where lots is {lots}\nrule Own\n  then coins = 0");
        let read = |name: &str| { assert_eq!(name, "shared/the-bank"); shared.to_owned() };
        check_text(&with_shared(&own("coins", "6"), read), Purse::default);
        assert!(broken(&with_shared(&own("coins", "7"), read)), "a broken shared rule passed");
        assert!(broken(&with_shared(&own("gold", "6"), read)), "an unknown word passed");
    }

    #[test]
    fn what_players_are_told_is_a_fact_of_the_game() {
        check_text("game Purse\ngoal coins\nrisk coins rises\ncute none\nrule R\n  then coins = 0", Purse::default);
        assert!(broken("goal gold\nrule R\n  then coins = 0"), "a goal the game does not know passed");
        assert!(broken("goal coins"), "a spec with no rules passed");
    }

    #[test]
    fn a_broken_rule_an_unknown_word_and_a_rule_that_checks_nothing_all_fail() {
        for steps in ["then coins = 1", "then gold = 0", "given gold = 1\nthen coins = 0", "when spend\nthen coins = 0", "when pay in",
            "given coins = 1 | 2\nthen coins = 1 | 2 | 3", "when pay in | waste\nthen coins = 1 | 0 | 0", "then coins", "then coins = lots", "given coins > 1\nthen coins > 1"] {
            assert!(broken(&format!("rule R\n{steps}")), "{steps} passed");
        }
        assert!(broken("# nothing"), "an empty spec passed");
    }
}
