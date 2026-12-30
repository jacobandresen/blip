//! A game's levels, drawn as text: the `levels.md` of its spec, kept in the game's crate and read as the game starts.
//!
//! ````text
//! ### Round 1: The first steps
//!
//! ```
//! #  o   #
//! ########
//! ```
//! ````
//!
//! The file is blip-spec's, word for word (`crate::spec::check` compares them); what a sign means is in its table.

/// A level: what its heading calls it, and its drawing, every row as wide as the widest.
#[derive(Clone, Debug)]
pub struct Level {
    /// The heading's words.
    pub name: String,
    /// The drawing, from the top.
    pub rows: Vec<String>,
}

impl Level {
    /// The heading's words after its colon, or all of them, as a title: `"THE FIRST STEPS"`.
    pub fn title(&self) -> String { self.name.rsplit(": ").next().unwrap_or_default().to_uppercase() }

    /// Where the drawing has `sign`: (column, row) from 0, row by row.
    pub fn find(&self, sign: char) -> Vec<(i32, i32)> {
        let on = |(r, row): (usize, &String)| row.chars().enumerate().filter(|c| c.1 == sign).map(|(c, _)| (c as i32, r as i32)).collect::<Vec<_>>();
        self.rows.iter().enumerate().flat_map(on).collect()
    }

    /// The level seen in a mirror, left for right.
    pub fn mirrored(&self) -> Self { Self { name: self.name.clone(), rows: self.rows.iter().map(|r| r.chars().rev().collect()).collect() } }
}

/// The levels that `text` draws, in its order.
pub fn read(text: &str) -> Vec<Level> {
    let mut levels: Vec<Level> = Vec::new();
    let mut drawing = false;
    for line in text.lines() {
        if line.starts_with("```") { drawing = !drawing; }
        else if let Some(name) = line.strip_prefix("### ").filter(|_| !drawing) { levels.push(Level { name: name.trim().into(), rows: Vec::new() }); }
        else if let Some(level) = levels.last_mut().filter(|_| drawing) { level.rows.push(line.into()); }
    }
    for level in &mut levels {
        let wide = level.rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
        for row in &mut level.rows { row.extend(std::iter::repeat_n(' ', wide - row.chars().count())); }
    }
    levels
}

/// The levels of `own`, or natively those of the file `BLIP_LEVELS` names: a version of them to try.
pub fn load(own: &str) -> Vec<Level> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(file) = std::env::var_os("BLIP_LEVELS") {
        return read(&std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("BLIP_LEVELS: {}: {e}", file.display())));
    }
    read(own)
}

/// The levels of the game's own `levels.md`, beside its Cargo.toml:
/// `static LEVELS: LazyLock<Vec<Level>> = LazyLock::new(|| blip::levels!());`
#[macro_export]
macro_rules! levels {
    () => { $crate::levels::load(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/levels.md"))) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_is_a_heading_and_its_drawing_squared_off() {
        let text = "# Hop\n\n| `#` | wall |\n\n### 1: The start\n\n- given level = 1\n\n```\n#\n\n ### o\n```\n\n### Two\n\n```\no#\n```\n";
        let levels = read(text);
        assert_eq!(levels.iter().map(Level::title).collect::<Vec<_>>(), ["THE START", "TWO"]);
        assert_eq!(levels[0].rows, ["#     ", "      ", " ### o"]);
        assert_eq!((levels[0].find('o'), levels[1].mirrored().rows), (vec![(5, 2)], vec!["#o".to_string()]));
    }
}
