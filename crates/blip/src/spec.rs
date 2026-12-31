//! Runs a game's rules (`games/<game>/` in the blip-spec repository) against the game.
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
    /// What is at a place of the level's drawing, counted from 1 at its top left: what the spec's signs mean, or
    /// "nothing". None: the game has no such map.
    fn place(&self, _row: i32, _column: i32) -> Option<&'static str> { None }
}

/// A fact that is so or not, as a spec counts it: 1 or 0.
pub fn yes(so: bool) -> f64 { f64::from(so) }

/// Each case is played with this many different seeds, so a rule about something random is not passed by luck.
const SEEDS: u64 = 3;

/// What one line of a rule, or one cell of its table, asks for; `case`: only in that row's case.
struct Step { at: String, verb: String, words: String, op: String, value: f64, most: Option<f64>, case: Option<usize> }

/// A rule, or a level: the sentence or the name it goes by, its steps in order, and its drawing.
struct Rule { at: String, name: String, cases: usize, steps: Vec<Step>, map: Vec<String> }

/// What a shared file's words are in the game that shares it: a word, or some steps.
type Own = [(String, String)];

/// A spec with all its files: its rules, what each sign of its drawings means, the facts its players go by, and what it shares.
#[derive(Default)]
struct Spec { rules: Vec<Rule>, key: Vec<(char, String)>, heads: Vec<(String, String)>, shares: Vec<(String, Vec<(String, String)>)> }

/// The release of [blip-spec](https://github.com/jacobandresen/blip-spec) the games keep.
const VERSION: &str = "v2.1.0";

/// The text of one of blip-spec's files: from the directory `BLIP_SPEC` names, or else from the release, fetched with git
/// into `target/` the first time.
fn read(name: &str) -> Result<String, String> {
    use std::path::{Path, PathBuf};
    let dir = std::env::var_os("BLIP_SPEC").map_or_else(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/blip-spec").join(VERSION);
        if !dir.is_dir() { fetch(&dir); }
        dir
    }, PathBuf::from);
    let file = dir.join(format!("{name}.md"));
    std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))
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

/// Play every rule of `game`'s spec on a game `fresh` from the start, and fail listing each rule the game breaks. A game
/// that draws its levels from a `levels.md` of its own ([`crate::levels`]) has the spec's.
pub fn check<R: Rules>(game: &str, fresh: impl Fn() -> R) {
    if let Ok(own) = std::fs::read_to_string("levels.md") {
        assert!(read(&format!("games/{game}/levels")).is_ok_and(|spec| spec == own), "crates/{game}/levels.md is not blip-spec's: copy it from there");
    }
    check_text(&read(&format!("games/{game}/rules")).unwrap_or_else(|e| panic!("{e}")), |name| match name {
        "levels" => read(&format!("games/{game}/levels")).ok(),
        shared => read(shared).ok(),
    }, fresh);
}

fn check_text<R: Rules>(text: &str, read: impl Fn(&str) -> Option<String>, fresh: impl Fn() -> R) {
    let Spec { rules, key, heads, .. } = parse(text, read).unwrap_or_else(|e| panic!("{e}"));
    let known = |fact: &str| {
        let _desk = crate::testing::desk();
        fresh().fact(fact).is_some()
    };
    let unknown = heads.iter().filter(|h| !known(&h.1)).map(|h| format!("  {}: the game has no fact \"{}\"", h.0, h.1));
    let broken: Vec<String> = unknown.chain(rules.iter().filter_map(|rule| play(rule, &key, &fresh).err())).collect();
    assert!(broken.is_empty(), "{} of {} rules broken:\n{}", broken.len(), rules.len(), broken.join("\n"));
}

fn play<R: Rules>(rule: &Rule, key: &[(char, String)], fresh: &impl Fn() -> R) -> Result<(), String> {
    for case in 0..rule.cases {
        let steps = || rule.steps.iter().filter(|s| s.case.is_none_or(|c| c == case));
        for seed in 1..=SEEDS {
            let _random = crate::testing::seeded(seed);
            let _desk = crate::testing::desk();
            // The level of AI is chosen before the game starts.
            steps().filter_map(|step| crate::AiLevel::named(&step.words)).for_each(crate::ai_level::set);
            let mut game = fresh();
            for step in steps() {
                take(&mut game, step, rule, key).map_err(|why| format!("  {}: {} (case {}): {why}", step.at, rule.name, case + 1))?;
            }
        }
    }
    Ok(())
}

fn take<R: Rules>(game: &mut R, step: &Step, rule: &Rule, key: &[(char, String)]) -> Result<(), String> {
    let Step { words, value, .. } = step;
    let unknown = |what: &str| format!("the game has no {what} \"{words}\"");
    match step.verb.as_str() {
        "map" => look(game, &rule.map, key),
        "given" if crate::AiLevel::named(words).is_some() => Ok(()),
        "given" => game.given(words, *value).then_some(()).ok_or_else(|| unknown("given")),
        "when" => game.when(words, *value).then_some(()).ok_or_else(|| unknown("when")),
        "wait" => { game.wait(*value); Ok(()) }
        // The game's own value is one the spec names, and it takes the others.
        "tune" => {
            let number = game.tuned(words).ok_or_else(|| unknown("number"))?;
            let is = f64::from(std::mem::replace(number, *value as f32));
            if rule.steps.iter().any(|s| holds(is, "~", s.value)) { Ok(()) } else { Err(format!("{words} is {is}, which the spec does not name")) }
        }
        _ => {
            let (lo, hi) = game.range(words).or_else(|| game.fact(words).map(|is| (is, is))).ok_or_else(|| unknown("fact"))?;
            let asked = [(step.op.as_str(), *value), ("<=", step.most.unwrap_or(f64::INFINITY))];
            for is in [lo, hi] { for (op, v) in asked { if !holds(is, op, v) { return Err(format!("{words} is {is}, not {op} {v}")); } } }
            Ok(())
        }
    }
}

/// Compare the drawing with the game's map, and with nothing all round it.
fn look<R: Rules>(game: &R, map: &[String], key: &[(char, String)]) -> Result<(), String> {
    let wide = map.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
    for row in 0..=map.len() as i32 + 1 {
        for column in 0..=wide + 1 {
            let drawn = if row == 0 || column == 0 { None } else { map.get(row as usize - 1).and_then(|r| r.chars().nth(column as usize - 1)) };
            let want = key.iter().find(|k| Some(k.0) == drawn).map_or("nothing", |k| k.1.as_str());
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

/// Read a spec: `text` is its rules.md, and `read` gives the text of another file, "levels" or "shared/...".
fn parse(text: &str, read: impl Fn(&str) -> Option<String>) -> Result<Spec, String> {
    let mut spec = Spec::default();
    spec.add("rules", text, &[])?;
    if let Some(levels) = read("levels") { spec.add("levels", &levels, &[])?; }
    for (name, own) in std::mem::take(&mut spec.shares) {
        let file = format!("shared/{}", name.replace(' ', "-"));
        spec.add(&file, &read(&file).ok_or_else(|| format!("no {file}.md"))?, &own)?;
    }
    if let Some(rule) = spec.rules.iter().find(|r| !r.steps.iter().any(|s| ["then", "tune", "map"].contains(&s.verb.as_str()))) {
        return Err(format!("{}: \"{}\" checks nothing", rule.at, rule.name));
    }
    if spec.rules.is_empty() { return Err("a spec without rules".into()); }
    Ok(spec)
}

/// Where in a file the reader is: in a rule, in a drawing, and under which heads of a table.
#[derive(Default)]
struct Place<'a> { rule: bool, drawing: bool, heads: Vec<&'a str>, tabled: bool }

impl Spec {
    /// Add one of the spec's files; `own`: what its words are in this game.
    fn add(&mut self, file: &str, text: &str, own: &Own) -> Result<(), String> {
        let mut place = Place::default();
        for (i, line) in text.lines().enumerate() {
            let at = format!("{file}.md:{}", i + 1);
            self.line(line.trim_end(), &at, own, &mut place).map_err(|why| format!("{at}: {why}"))?;
        }
        if place.drawing { Err(format!("{file}.md: a drawing without an end")) } else { Ok(()) }
    }

    fn line<'a>(&mut self, line: &'a str, at: &str, own: &Own, place: &mut Place<'a>) -> Result<(), String> {
        let rule = if place.rule { self.rules.last_mut() } else { None };
        if line.starts_with("```") {
            place.drawing = !place.drawing;
            if !place.drawing { return Ok(()); }
            let rule = rule.filter(|r| r.steps.iter().all(|s| s.verb != "map")).ok_or("a drawing belongs to a rule, and a rule has one")?;
            rule.steps.push(Step { at: at.into(), verb: "map".into(), words: String::new(), op: String::new(), value: 0.0, most: None, case: None });
            return Ok(());
        }
        if place.drawing {
            if let Some(c) = line.chars().find(|&c| c != ' ' && !self.key.iter().any(|k| k.0 == c)) { return Err(format!("'{c}' is not in the key")); }
            if let Some(rule) = rule { rule.map.push(line.to_owned()); }
            return Ok(());
        }
        let line = line.trim();
        if !line.starts_with('|') { place.heads.clear(); }
        if let Some(name) = line.strip_prefix("### ") {
            *place = Place { rule: true, ..Place::default() };
            self.rules.push(Rule { at: at.into(), name: name.into(), cases: 1, steps: Vec::new(), map: Vec::new() });
        } else if line.is_empty() || line.starts_with('#') {
            place.rule &= !line.starts_with('#');
        } else if let Some(row) = line.strip_prefix('|') {
            let cells: Vec<&str> = row.strip_suffix('|').unwrap_or(row).split('|').map(str::trim).collect();
            if cells.iter().all(|c| c.contains('-') && c.trim_matches(':').chars().all(|c| c == '-')) { return Ok(()); }
            if place.heads.is_empty() {
                place.heads = cells;
                let Some(rule) = rule else { return Ok(()) };
                if std::mem::replace(&mut place.tabled, true) { return Err("a rule has one table".into()); }
                rule.cases = 0;
            } else if let Some(rule) = rule {
                if cells.len() != place.heads.len() { return Err(format!("{} cells under {}", cells.len(), place.heads.len())); }
                for (head, cell) in place.heads.iter().zip(cells).filter(|(_, cell)| !cell.is_empty()) {
                    let is = if head.contains(' ') && !OPS.contains(&cell.split(' ').next().unwrap_or("")) { " = " } else { " " };
                    rule.steps.extend(steps(&format!("{head}{is}{cell}"), at, Some(rule.cases), own)?);
                }
                rule.cases += 1;
            } else if place.heads[0] == "Sign" {
                self.key.push((cells[0].trim_matches('`').chars().next().unwrap_or(' '), cells[1].into()));
            }
        } else if let (true, Some(step)) = (place.rule, line.strip_prefix("- ")) {
            if let Some(rule) = rule { rule.steps.extend(steps(step, at, None, own)?); }
        } else if let Some(said) = line.strip_prefix("- where ") {
            let (shared, means) = said.split_once(" is ").ok_or("\"where\" says what a shared word is here")?;
            self.shares.last_mut().ok_or("\"where\" follows \"shares\"")?.1.push((shared.into(), means.into()));
        } else if let Some(head) = line.strip_prefix("- ") {
            self.head(head, at)?;
        } else if rule.is_some_and(|r| !r.steps.is_empty()) {
            return Err("neither a step nor a table".into());
        }
        Ok(())
    }

    /// What a line outside the rules says of the whole game.
    fn head(&mut self, line: &str, at: &str) -> Result<(), String> {
        let (name, said) = line.split_once(": ").unwrap_or((line, ""));
        match name {
            "goal" | "toward" | "risk" | "over" => self.heads.push((at.into(), said.trim_end_matches(" rises").into())),
            "cute" => {}
            "shares" => self.shares.push((said.into(), Vec::new())),
            _ => {
                let number_of = name.strip_prefix("tune ").ok_or_else(|| format!("\"{name}\" says nothing of a game"))?;
                let values = said.split(',').map(|v| number(v.trim())).collect::<Result<Vec<_>, _>>()?;
                let step = |(case, &value): (usize, &f64)| Step { at: at.into(), verb: "tune".into(), words: number_of.into(), op: String::new(), value, most: None, case: Some(case) };
                self.rules.push(Rule { at: at.into(), name: line.into(), cases: values.len(), steps: values.iter().enumerate().map(step).collect(), map: Vec::new() });
            }
        }
        Ok(())
    }
}

/// How a `then` may compare.
const OPS: [&str; 7] = ["=", "!=", "<", "<=", ">", ">=", "~"];

/// What one line, or a cell with the head above it, asks for: a step, or the steps that stand for it in the game that shares it.
fn steps(line: &str, at: &str, case: Option<usize>, own: &Own) -> Result<Vec<Step>, String> {
    let word = |w: &str| own.iter().find(|(shared, _)| shared == w).map_or(w.to_owned(), |(_, own)| own.clone());
    let (verb, rest) = line.split_once(' ').filter(|(verb, _)| ["given", "when", "wait", "then"].contains(verb)).ok_or_else(|| format!("\"{line}\" is not a step"))?;
    let op = if verb == "wait" { None } else { rest.split(' ').find(|w| OPS.contains(w)) };
    let (words, value) = match op.map(|op| rest.split_once(&format!(" {op} ")).ok_or("no value")).transpose()? {
        _ if verb == "wait" => (String::new(), rest.to_owned()),
        Some((words, value)) => (word(words.trim()), word(value.trim())),
        None if verb == "then" => return Err("\"then\" needs a value".into()),
        None => (word(rest), "1".to_owned()),
    };
    if words.starts_with("given ") || words.starts_with("when ") {
        return Ok(words.split(';').map(|s| steps(s.trim(), at, case, &[])).collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect());
    }
    let (least, most) = value.split_once(" to ").map_or((value.as_str(), None), |(least, most)| (least, Some(most)));
    if verb != "then" && op.is_some_and(|op| op != "=") { return Err("only \"then\" compares".into()); }
    if most.is_some() && (verb != "then" || op != Some("=")) { return Err("only \"then\" with = has a range".into()); }
    let op = if most.is_some() { ">=" } else { op.unwrap_or("=") };
    Ok(vec![Step { at: at.into(), verb: verb.into(), words, op: op.into(), value: number(least)?, most: most.map(number).transpose()?, case }])
}

/// A number, or one of the words every spec shares.
fn number(word: &str) -> Result<f64, String> {
    Ok(match word {
        "no" | "none" => 0.0,
        "yes" | "up" => 1.0,
        "right" => 2.0,
        "down" => 3.0,
        "left" => 4.0,
        _ => word.parse().map_err(|_| format!("\"{word}\" is not a value"))?,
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

    fn check_alone(text: &str) { check_text(text, |_| None, Purse::default); }

    fn broken(text: &str) -> bool { std::panic::catch_unwind(|| check_alone(text)).is_err() }

    #[test]
    fn a_rule_is_played_for_each_row_of_its_table_from_left_to_right() {
        check_alone("# Purse\n### It adds up\nSimply.\n\n| given coins | when | when pay in |\n|--:|--|--|\n| 1 | pay in | 3 |\n| 2 | | 3 |\n\n- wait 2\n- then coins = 7\n- then coins ~ 7.5\n- then coins = 6 to 8");
        check_alone("### Cells go by case\n| when | then coins |\n|--|--|\n| pay in = 2 | 2 |\n| waste | < 1 |");
        assert!(broken("### R\n| given coins | then coins |\n|--|--|\n| 1 | 1 |\n| 2 | 3 |"), "a broken case passed");
        assert!(broken("### R\n- given coins = 5\n- then coins = 1 to 4"), "a value past the range passed");
    }

    #[test]
    fn a_tuned_number_is_the_games_and_has_a_value_the_spec_names() {
        check_alone("- tune interest: 0, 5");
        assert!(broken("- tune coins: 0, 5"), "a number the game does not know passed");
        assert!(broken("- tune interest: 2, 5"), "a value the spec does not name passed");
    }

    #[test]
    fn a_level_is_compared_with_its_drawing_where_it_stands_and_with_nothing_round_it() {
        let level = |map: &str| {
            let text = format!("| Sign | Means |\n|--|--|\n| `o` | coin |\n\n### Two coins\n- given coins = 2\n{map}");
            check_text("### R\n- then coins = 0", |name| (name == "levels").then(|| text.clone()), Purse::default);
        };
        level("```\noo \n\n```");
        level("```\noo\n```\n- given coins = 5\n- then coins = 5");
        for map in ["```\no\n```", "```\nooo\n```", "```\n oo\n```", "```\nox\n```", "```\noo", "```\noo\n```\n```\noo\n```"] {
            assert!(std::panic::catch_unwind(|| level(map)).is_err(), "{map} passed");
        }
    }

    #[test]
    fn a_shared_rule_is_played_in_the_words_of_the_game() {
        let shared = "### It pays\n- when earn = 2\n- when lose\n- then money = lots\n### Waiting pays\n| wait | then money |\n|--|--|\n| 3 | 3 |";
        let bank = |money: &str, lots: &str| {
            let own = format!("- shares: the bank\n  - where earn is pay in\n  - where lose is given coins = 5; when pay in\n  - where money is {money}\n  - where lots is {lots}\n### Own\n- then coins = 0");
            std::panic::catch_unwind(|| check_text(&own, |name| (name == "shared/the-bank").then(|| shared.to_owned()), Purse::default)).is_ok()
        };
        assert_eq!([bank("coins", "6"), bank("coins", "7"), bank("gold", "6")], [true, false, false]);
    }

    #[test]
    fn what_players_are_told_is_a_fact_of_the_game() {
        check_alone("# Purse\n- goal: coins\n- risk: coins rises\n- cute: none\n### R\n- then coins = 0");
        assert!(broken("- goal: gold\n### R\n- then coins = 0"), "a goal the game does not know passed");
        assert!(broken("- goal: coins"), "a spec with no rules passed");
    }

    #[test]
    fn a_broken_rule_an_unknown_word_and_a_rule_that_checks_nothing_all_fail() {
        for steps in ["- then coins = 1", "- then gold = 0", "- given gold = 1\n- then coins = 0", "- when spend\n- then coins = 0", "- when pay in",
            "| given coins | then coins |\n|--|--|\n| 1 |", "- then coins", "- then coins = lots", "- given coins > 1\n- then coins > 1", "- then coins = 0\nand more"] {
            assert!(broken(&format!("### R\n{steps}")), "{steps} passed");
        }
        assert!(broken("# nothing"), "an empty spec passed");
    }
}
