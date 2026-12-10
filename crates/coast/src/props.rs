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
    pub const ALL: [Kind; 24] = [
        Kind::Pine, Kind::Birch, Kind::Palm, Kind::Apple, Kind::Bush, Kind::Heather, Kind::DuneGrass, Kind::House,
        Kind::Cottage, Kind::Hut, Kind::Lighthouse, Kind::Turbine, Kind::Rock, Kind::Boulder, Kind::Umbrella, Kind::Lamp,
        Kind::ChevronL, Kind::ChevronR, Kind::Sheep, Kind::Boat, Kind::Post, Kind::Buoy, Kind::Marker, Kind::Pole,
    ];

    pub fn info(self) -> Info {
        match self {
            Kind::Pine => info("PINE", 0.62, true, true),
            Kind::Birch => info("BIRCH", 0.46, true, true),
            Kind::Palm => info("PALM", 0.75, true, true),
            Kind::Apple => info("APPLE", 0.62, true, true),
            Kind::Bush => info("BUSH", 0.42, false, true),
            Kind::Heather => info("HEATHER", 0.5, false, false),
            Kind::DuneGrass => info("DUNEGRASS", 0.34, false, false),
            Kind::House => info("HOUSE", 1.3, true, true),
            Kind::Cottage => info("COTTAGE", 1.05, true, true),
            Kind::Hut => info("HUT", 0.46, true, true),
            Kind::Lighthouse => info("LIGHTHOUSE", 1.1, true, true),
            Kind::Turbine => info("TURBINE", 0.36, true, true),
            Kind::Rock => info("ROCK", 0.42, false, true),
            Kind::Boulder => info("BOULDER", 0.8, false, true),
            Kind::Umbrella => info("UMBRELLA", 0.42, false, true),
            Kind::Lamp => info("LAMP", 0.16, true, true),
            Kind::ChevronL => info("CHEVRON_L", 0.3, false, true),
            Kind::ChevronR => info("CHEVRON_R", 0.3, false, true),
            Kind::Sheep => info("SHEEP", 0.24, false, true),
            Kind::Boat => info("BOAT", 0.6, true, true),
            Kind::Post => info("POST", 0.06, false, false),
            Kind::Buoy => info("BUOY", 0.14, false, true),
            Kind::Marker => info("MARKER", 0.05, false, false),
            Kind::Pole => info("POLE", 0.08, false, false),
        }
    }

    /// Its place in `ALL`, which is the order of the pictures.
    pub fn index(self) -> usize { Kind::ALL.iter().position(|&k| k == self).unwrap_or(0) }
}
