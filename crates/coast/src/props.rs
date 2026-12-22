//! What stands beside the road: each kind's picture, its width in road half-widths, and whether it is tall (tall
//! things never stand on the inside of a bend, where they would hide the road beyond) or solid (solid things stop
//! the car; grass and heather only slow it).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Pine, Birch, Palm, Apple, Bush, Heather, DuneGrass, House, Cottage, Hut, Lighthouse, Turbine, Rock, Boulder,
    Umbrella, Lamp, ChevronL, ChevronR, Sheep, Boat, Post, Buoy, Marker, Pole,
}

pub struct Info { pub name: &'static str, pub w: f32, pub tall: bool, pub solid: bool }

const fn info(name: &'static str, w: f32, tall: bool, solid: bool) -> Info { Info { name, w, tall, solid } }

impl Kind {
    pub const ALL: [Self; 24] = [
        Self::Pine, Self::Birch, Self::Palm, Self::Apple, Self::Bush, Self::Heather, Self::DuneGrass, Self::House,
        Self::Cottage, Self::Hut, Self::Lighthouse, Self::Turbine, Self::Rock, Self::Boulder, Self::Umbrella, Self::Lamp,
        Self::ChevronL, Self::ChevronR, Self::Sheep, Self::Boat, Self::Post, Self::Buoy, Self::Marker, Self::Pole,
    ];

    pub fn info(self) -> Info {
        match self {
            Self::Pine => info("PINE", 0.62, true, true),
            Self::Birch => info("BIRCH", 0.46, true, true),
            Self::Palm => info("PALM", 0.75, true, true),
            Self::Apple => info("APPLE", 0.62, true, true),
            Self::Bush => info("BUSH", 0.42, false, true),
            Self::Heather => info("HEATHER", 0.5, false, false),
            Self::DuneGrass => info("DUNEGRASS", 0.34, false, false),
            Self::House => info("HOUSE", 1.3, true, true),
            Self::Cottage => info("COTTAGE", 1.05, true, true),
            Self::Hut => info("HUT", 0.46, true, true),
            Self::Lighthouse => info("LIGHTHOUSE", 1.1, true, true),
            Self::Turbine => info("TURBINE", 0.36, true, true),
            Self::Rock => info("ROCK", 0.42, false, true),
            Self::Boulder => info("BOULDER", 0.8, false, true),
            Self::Umbrella => info("UMBRELLA", 0.42, false, true),
            Self::Lamp => info("LAMP", 0.16, true, true),
            Self::ChevronL => info("CHEVRON_L", 0.3, false, true),
            Self::ChevronR => info("CHEVRON_R", 0.3, false, true),
            Self::Sheep => info("SHEEP", 0.24, false, true),
            Self::Boat => info("BOAT", 0.6, true, true),
            Self::Post => info("POST", 0.06, false, false),
            Self::Buoy => info("BUOY", 0.14, false, true),
            Self::Marker => info("MARKER", 0.05, false, false),
            Self::Pole => info("POLE", 0.08, false, false),
        }
    }

    /// Its place in `ALL`, which is the order of the pictures.
    pub fn index(self) -> usize { Self::ALL.iter().position(|&k| k == self).unwrap_or(0) }
}
