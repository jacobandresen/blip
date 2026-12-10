//! The trip (issue #79): fifteen stages in five columns. Every stage but the last column's ends in a fork, left to
//! the stage below-left in the next column and right to the one below-right, so a trip is five stages and there are
//! sixteen routes to five destinations. Left is the gentler, scenic way; right the harder, faster one.
//!
//! A stage is its sections (a stretch of road, its bend and its rise), its look and its traffic.

use crate::props::Kind;
use Kind::*;

/// A stretch of road: its length in segments, its bend (positive turns right; 2 is gentle, 4.5 sharp, 6 and up wants
/// the brake) and its rise in segment lengths over the stretch (negative falls).
#[derive(Clone, Copy, Debug)]
pub struct Sec { pub len: u16, pub curve: f32, pub rise: f32 }

const fn s(len: u16, curve: f32, rise: f32) -> Sec { Sec { len, curve, rise } }

/// What lies beyond the road's shoulders.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Far { Sea, Hills, Forest, Town, Cliffs, Peaks }

/// How a stage looks: the ground, the road, the far silhouette and what stands beside the road. Colours are RGB.
#[derive(Clone, Copy)]
pub struct Look {
    pub grass: [[u8; 3]; 2],
    /// The shoulder between the kerb and the grass: sand, gravel, turf.
    pub verge: [[u8; 3]; 2],
    pub road: [[u8; 3]; 2],
    pub kerb: [[u8; 3]; 2],
    /// Water beyond the verge on this side: -1 left, 1 right, 2 both (a bridge), 0 none.
    pub water: i8,
    pub far: Far,
    pub far_ink: [u8; 3],
    pub near_ink: [u8; 3],
    /// What stands beside the road, picked at random (repeat a kind to make it commoner).
    pub props: &'static [Kind],
    /// What stands out on the water.
    pub sea_props: &'static [Kind],
    /// One prop in this many segments, on each side.
    pub every: u8,
    /// What stands once in the stage, out on the water side near its end: a lighthouse is one of a kind.
    pub landmark: Option<Kind>,
    /// Farmland beyond the verge: fields of crops in rows, hedges between them.
    pub fields: bool,
}

pub struct Stage {
    pub name: &'static str,
    pub look: Look,
    pub sections: &'static [Sec],
    /// Traffic: cars per hundred segments, and their speeds as shares of the top speed.
    pub cars: f32,
    pub car_speed: (f32, f32),
    /// Seconds the checkpoint at this stage's start adds to the clock: the autopilot's clean time over the stage,
    /// averaged over the routes through it (tests::stage_times), times 1.15 plus 4 s, so mistakes cost but a few are
    /// forgiven.
    pub time: f32,
    /// Postcards to collect along the stage.
    pub cards: u8,
}

pub const COLUMNS: usize = 5;

/// The stage at `col`, `row` (row 0 is the leftmost of its column, which has `col + 1` stages).
pub const fn stage_id(col: usize, row: usize) -> usize { col * (col + 1) / 2 + row }

/// The column and row of stage `id`.
pub fn place(id: usize) -> (usize, usize) {
    let mut col = 0;
    while stage_id(col + 1, 0) <= id { col += 1; }
    (col, id - stage_id(col, 0))
}

/// Where the fork at the end of stage `id` leads: left and right. None in the last column.
pub fn next(id: usize) -> Option<(usize, usize)> {
    let (c, r) = place(id);
    (c + 1 < COLUMNS).then(|| (stage_id(c + 1, r), stage_id(c + 1, r + 1)))
}

// ---- looks ------------------------------------------------------------------------------------------------------

const ASPHALT: [[u8; 3]; 2] = [[104, 104, 112], [98, 98, 106]];
/// The shoulder between the asphalt and the verge: a strip of pale concrete, as on a country road (it was a race
/// track's red and white kerb).
const KERB: [[u8; 3]; 2] = [[176, 172, 164], [168, 164, 156]];
const SAND: [[u8; 3]; 2] = [[236, 214, 160], [226, 202, 146]];

const HARBOUR: Look = Look {
    grass: [[112, 186, 84], [102, 174, 76]], verge: [[200, 196, 184], [190, 186, 174]], road: ASPHALT, kerb: KERB,
    water: -1, far: Far::Town, far_ink: [150, 170, 200], near_ink: [92, 150, 96],
    props: &[House, Cottage, Lamp, Lamp, Bush, Cottage], sea_props: &[Boat, Buoy, Boat], every: 9, landmark: None, fields: false,
};
const DUNES: Look = Look {
    grass: [[232, 210, 150], [222, 198, 140]], verge: SAND, road: ASPHALT, kerb: KERB,
    water: -1, far: Far::Sea, far_ink: [150, 176, 206], near_ink: [214, 192, 130],
    props: &[DuneGrass, DuneGrass, Hut, Umbrella, DuneGrass, Palm], sea_props: &[Buoy, Boat], every: 7, landmark: None, fields: false,
};
const WINDMOOR: Look = Look {
    grass: [[128, 196, 92], [118, 184, 84]], verge: [[146, 200, 104], [136, 190, 96]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Hills, far_ink: [130, 176, 150], near_ink: [100, 168, 96],
    props: &[Turbine, Bush, Sheep, Sheep, Bush, Turbine, Birch], sea_props: &[], every: 10, landmark: None, fields: true,
};
const CLIFFS: Look = Look {
    grass: [[120, 172, 96], [110, 162, 88]], verge: [[176, 168, 150], [166, 158, 140]], road: ASPHALT, kerb: KERB,
    water: 1, far: Far::Cliffs, far_ink: [168, 160, 150], near_ink: [140, 132, 122],
    props: &[Boulder, Rock, Bush, Heather, Boulder], sea_props: &[Boat, Buoy], every: 8, landmark: None, fields: false,
};
const PINES: Look = Look {
    grass: [[84, 150, 80], [76, 140, 72]], verge: [[150, 120, 86], [140, 112, 80]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Forest, far_ink: [70, 120, 90], near_ink: [52, 104, 70],
    props: &[Pine, Pine, Pine, Birch, Rock, Pine], sea_props: &[], every: 4, landmark: None, fields: false,
};
const ORCHARD: Look = Look {
    grass: [[140, 200, 90], [130, 190, 82]], verge: [[176, 210, 120], [166, 200, 112]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Hills, far_ink: [150, 190, 160], near_ink: [120, 178, 96],
    props: &[Apple, Apple, Apple, Cottage, Bush, Sheep], sea_props: &[], every: 6, landmark: None, fields: true,
};
const BRIDGES: Look = Look {
    grass: [[90, 160, 200], [82, 150, 192]], verge: [[200, 200, 196], [190, 190, 186]], road: ASPHALT, kerb: KERB,
    water: 2, far: Far::Sea, far_ink: [130, 170, 150], near_ink: [100, 150, 110],
    props: &[Post], sea_props: &[Boat, Buoy, Buoy], every: 3, landmark: Some(Lighthouse), fields: false,
};
const LANTERN: Look = Look {
    grass: [[112, 180, 92], [104, 170, 84]], verge: [[204, 190, 170], [194, 180, 160]], road: [[112, 104, 100], [106, 98, 94]],
    kerb: KERB, water: -1, far: Far::Town, far_ink: [196, 160, 150], near_ink: [96, 150, 92],
    props: &[Cottage, House, Lamp, Cottage, Lamp, Bush], sea_props: &[Boat, Boat, Buoy], every: 6, landmark: None, fields: false,
};
const CHALK: Look = Look {
    grass: [[150, 204, 100], [140, 194, 92]], verge: [[236, 234, 222], [226, 224, 212]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Hills, far_ink: [176, 208, 150], near_ink: [140, 196, 104],
    props: &[Sheep, Sheep, Bush, Rock, Sheep, Birch], sea_props: &[], every: 8, landmark: None, fields: true,
};
const HEATH: Look = Look {
    grass: [[128, 112, 96], [120, 104, 90]], verge: [[160, 144, 108], [152, 136, 100]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Hills, far_ink: [160, 140, 180], near_ink: [128, 100, 140],
    props: &[Heather, Heather, Birch, Rock, Heather, Birch], sea_props: &[], every: 5, landmark: None, fields: false,
};
const ISLE: Look = Look {
    grass: [[240, 218, 168], [230, 206, 156]], verge: SAND, road: ASPHALT, kerb: KERB,
    water: 2, far: Far::Sea, far_ink: [200, 140, 150], near_ink: [100, 150, 110],
    props: &[Palm, Palm, Umbrella, Palm, Hut], sea_props: &[Boat, Buoy], every: 6, landmark: None, fields: false,
};
const POINT: Look = Look {
    grass: [[122, 170, 98], [112, 160, 90]], verge: [[180, 170, 150], [170, 160, 140]], road: ASPHALT, kerb: KERB,
    water: 1, far: Far::Cliffs, far_ink: [190, 150, 150], near_ink: [150, 128, 120],
    props: &[Boulder, Heather, Rock, Bush], sea_props: &[Boat, Buoy], every: 8, landmark: Some(Lighthouse), fields: false,
};
const LAKE: Look = Look {
    grass: [[90, 156, 90], [82, 146, 82]], verge: [[160, 130, 96], [150, 122, 90]], road: ASPHALT, kerb: KERB,
    water: -1, far: Far::Forest, far_ink: [100, 120, 130], near_ink: [60, 110, 80],
    props: &[Pine, Birch, Pine, Rock, Cottage, Pine], sea_props: &[Boat, Buoy], every: 5, landmark: None, fields: false,
};
const PEAK: Look = Look {
    grass: [[130, 180, 110], [120, 170, 102]], verge: [[190, 184, 170], [180, 174, 160]], road: ASPHALT, kerb: KERB,
    water: 0, far: Far::Peaks, far_ink: [170, 150, 180], near_ink: [110, 150, 110],
    props: &[Pine, Rock, Boulder, Pine, Heather], sea_props: &[], every: 6, landmark: None, fields: false,
};
const MARINA: Look = Look {
    grass: [[120, 184, 96], [110, 174, 88]], verge: [[206, 200, 190], [196, 190, 180]], road: ASPHALT,
    kerb: KERB, water: 1, far: Far::Town, far_ink: [210, 150, 140], near_ink: [100, 150, 100],
    props: &[Palm, Lamp, House, Lamp, Palm, Cottage], sea_props: &[Boat, Boat, Boat, Buoy], every: 6, landmark: None, fields: false,
};

// ---- the stages -------------------------------------------------------------------------------------------------
// Column 0: one stage to learn the car. Columns 1-4 add bends, crests and traffic; right is the harder way each time.

pub const STAGES: [Stage; 15] = [
    // 0: column 0
    Stage { name: "SALTHAVEN", look: HARBOUR, cars: 0.8, car_speed: (0.38, 0.55), time: 0.0, cards: 2, sections: &[
        s(120, 0.0, 0.0), s(100, 1.5, 0.0), s(80, 0.0, 10.0), s(120, -2.0, -10.0), s(100, 0.0, 0.0), s(140, 3.0, 15.0),
        s(80, 0.0, -15.0), s(120, -3.0, 0.0), s(100, 1.0, 20.0), s(100, 0.0, -20.0), s(140, 2.5, 0.0), s(80, -1.5, 10.0),
        s(120, 0.0, -10.0), s(100, -2.5, 0.0), s(120, 0.0, 0.0),
    ]},
    // 1-2: column 1
    Stage { name: "DUNE ROAD", look: DUNES, cars: 1.0, car_speed: (0.40, 0.58), time: 51.0, cards: 3, sections: &[
        s(100, 0.0, 0.0), s(160, -2.0, 10.0), s(120, 0.0, -10.0), s(140, 2.5, 0.0), s(100, 0.0, 15.0), s(120, -3.0, -15.0),
        s(160, 1.5, 0.0), s(100, 0.0, 20.0), s(100, 0.0, -20.0), s(140, -2.5, 0.0), s(120, 3.0, 10.0), s(100, 0.0, -10.0),
        s(160, -1.5, 0.0), s(120, 0.0, 0.0),
    ]},
    Stage { name: "WINDMOOR", look: WINDMOOR, cars: 1.1, car_speed: (0.40, 0.58), time: 51.0, cards: 3, sections: &[
        s(100, 0.0, 30.0), s(80, 0.0, -30.0), s(120, 3.0, 20.0), s(100, -3.0, -20.0), s(100, 0.0, 40.0), s(100, 0.0, -40.0),
        s(140, 4.0, 0.0), s(80, 0.0, 25.0), s(120, -3.5, -25.0), s(100, 0.0, 30.0), s(100, 2.0, -30.0), s(120, -4.0, 0.0),
        s(100, 0.0, 20.0), s(140, 3.0, -20.0), s(100, 0.0, 0.0),
    ]},
    // 3-5: column 2
    Stage { name: "GULL CLIFFS", look: CLIFFS, cars: 1.0, car_speed: (0.38, 0.55), time: 57.0, cards: 3, sections: &[
        s(100, 0.0, 20.0), s(120, 4.0, 0.0), s(80, 0.0, -10.0), s(120, -4.5, 10.0), s(100, 0.0, 0.0), s(100, 5.0, -20.0),
        s(80, -2.0, 0.0), s(120, -5.0, 20.0), s(100, 0.0, 0.0), s(140, 3.5, -15.0), s(100, -3.5, 15.0), s(80, 0.0, -20.0),
        s(120, 4.5, 0.0), s(100, 0.0, 0.0), s(120, -2.5, 0.0),
    ]},
    Stage { name: "PINEWOOD", look: PINES, cars: 1.2, car_speed: (0.40, 0.58), time: 53.0, cards: 3, sections: &[
        s(100, 0.0, 0.0), s(80, 3.0, 10.0), s(80, -3.0, -10.0), s(80, 3.5, 0.0), s(80, -3.5, 15.0), s(120, 0.0, -15.0),
        s(100, 4.0, 0.0), s(100, -4.0, 0.0), s(120, 0.0, 20.0), s(80, 3.0, -20.0), s(80, -3.0, 0.0), s(100, 4.5, 10.0),
        s(100, -4.5, -10.0), s(120, 0.0, 0.0), s(100, 2.5, 0.0), s(100, -2.5, 0.0),
    ]},
    Stage { name: "APPLE VALE", look: ORCHARD, cars: 1.5, car_speed: (0.38, 0.56), time: 48.0, cards: 3, sections: &[
        s(100, 0.0, 25.0), s(100, 0.0, -25.0), s(120, 2.0, 30.0), s(100, 0.0, -30.0), s(120, -2.5, 0.0), s(100, 0.0, 35.0),
        s(100, 0.0, -35.0), s(140, 3.0, 0.0), s(100, 0.0, 30.0), s(100, -3.0, -30.0), s(120, 0.0, 20.0), s(120, 2.5, -20.0),
        s(100, 0.0, 0.0), s(120, -2.0, 25.0), s(100, 0.0, -25.0),
    ]},
    // 6-9: column 3
    Stage { name: "SEVEN BRIDGES", look: BRIDGES, cars: 1.8, car_speed: (0.40, 0.60), time: 48.0, cards: 3, sections: &[
        s(160, 0.0, 10.0), s(100, 1.5, -10.0), s(160, 0.0, 0.0), s(120, -2.0, 15.0), s(160, 0.0, -15.0), s(100, 2.5, 0.0),
        s(160, 0.0, 10.0), s(120, -2.5, -10.0), s(160, 0.0, 0.0), s(100, 2.0, 15.0), s(160, 0.0, -15.0), s(120, -1.5, 0.0),
        s(140, 0.0, 0.0),
    ]},
    Stage { name: "LANTERN BAY", look: LANTERN, cars: 1.4, car_speed: (0.36, 0.52), time: 60.0, cards: 3, sections: &[
        s(100, 0.0, 0.0), s(80, 5.0, 0.0), s(80, 0.0, 15.0), s(80, -5.5, -15.0), s(100, 0.0, 0.0), s(80, 6.0, 10.0),
        s(60, 0.0, -10.0), s(80, -6.0, 0.0), s(120, 0.0, 20.0), s(100, 4.0, -20.0), s(80, -4.0, 0.0), s(100, 0.0, 0.0),
        s(80, 5.5, 15.0), s(80, -5.5, -15.0), s(100, 0.0, 0.0), s(100, 3.0, 0.0), s(100, 0.0, 0.0),
    ]},
    Stage { name: "CHALK DOWNS", look: CHALK, cars: 1.4, car_speed: (0.40, 0.58), time: 51.0, cards: 3, sections: &[
        s(100, 0.0, 50.0), s(100, 0.0, -50.0), s(120, 3.0, 40.0), s(100, 0.0, -40.0), s(100, -3.5, 60.0), s(100, 0.0, -60.0),
        s(120, 4.0, 0.0), s(100, 0.0, 45.0), s(100, 0.0, -45.0), s(120, -4.0, 30.0), s(100, 3.0, -30.0), s(100, 0.0, 55.0),
        s(100, 0.0, -55.0), s(120, -3.0, 0.0), s(100, 0.0, 0.0),
    ]},
    // 61 s, not 58: with oncoming traffic in the left lane (#164) overtaking waits for gaps, and the hard way right ran
    // out of time a few metres short of the last checkpoint (granted 51 s against a clean 51.7 s).
    Stage { name: "HEATHER RIDGE", look: HEATH, cars: 1.6, car_speed: (0.42, 0.60), time: 61.0, cards: 3, sections: &[
        s(100, 0.0, 20.0), s(160, 3.0, -20.0), s(160, -3.5, 30.0), s(120, 0.0, -30.0), s(160, 4.0, 20.0), s(160, -4.5, -20.0),
        s(100, 0.0, 30.0), s(140, 5.0, -30.0), s(140, -5.0, 0.0), s(120, 0.0, 25.0), s(160, 3.5, -25.0), s(100, 0.0, 0.0),
    ]},
    // 10-14: column 4, the destinations
    Stage { name: "SUNSET ISLE", look: ISLE, cars: 1.4, car_speed: (0.38, 0.56), time: 45.0, cards: 3, sections: &[
        s(140, 0.0, 0.0), s(140, -2.0, 10.0), s(120, 0.0, -10.0), s(140, 2.5, 0.0), s(120, 0.0, 15.0), s(140, -3.0, -15.0),
        s(140, 0.0, 0.0), s(120, 2.0, 10.0), s(140, 0.0, -10.0), s(140, -2.5, 0.0), s(120, 3.0, 0.0), s(140, 0.0, 0.0),
    ]},
    Stage { name: "LIGHTHOUSE POINT", look: POINT, cars: 1.5, car_speed: (0.38, 0.55), time: 52.0, cards: 3, sections: &[
        s(100, 0.0, 20.0), s(100, 4.5, -10.0), s(100, -4.5, 10.0), s(80, 0.0, -20.0), s(100, 5.5, 0.0), s(100, -2.0, 20.0),
        s(100, -5.0, -20.0), s(100, 0.0, 0.0), s(120, 4.0, 15.0), s(100, -4.0, -15.0), s(100, 0.0, 25.0), s(100, 5.0, -25.0),
        s(120, 0.0, 0.0), s(100, -3.0, 0.0), s(100, 0.0, 0.0),
    ]},
    Stage { name: "SILVER LAKE", look: LAKE, cars: 1.6, car_speed: (0.40, 0.58), time: 52.0, cards: 3, sections: &[
        s(100, 0.0, 0.0), s(120, -3.0, 10.0), s(120, 3.0, -10.0), s(100, 0.0, 20.0), s(120, -4.0, -20.0), s(120, 4.0, 0.0),
        s(100, 0.0, 15.0), s(100, -3.5, -15.0), s(120, 0.0, 0.0), s(120, 4.5, 20.0), s(120, -4.5, -20.0), s(100, 0.0, 0.0),
        s(140, 2.5, 0.0), s(100, 0.0, 0.0),
    ]},
    Stage { name: "SKYLARK PEAK", look: PEAK, cars: 1.6, car_speed: (0.40, 0.58), time: 54.0, cards: 3, sections: &[
        s(100, 0.0, 40.0), s(100, 4.0, 40.0), s(100, -4.5, 30.0), s(80, 0.0, -20.0), s(100, 5.0, 40.0), s(100, -5.0, 30.0),
        s(100, 0.0, -60.0), s(100, 5.5, -30.0), s(100, -5.5, -30.0), s(100, 0.0, 40.0), s(100, 4.0, -20.0), s(100, -4.0, -40.0),
        s(100, 0.0, 30.0), s(120, 3.0, -30.0), s(100, 0.0, 0.0),
    ]},
    Stage { name: "GOLDEN MARINA", look: MARINA, cars: 2.0, car_speed: (0.42, 0.62), time: 58.0, cards: 3, sections: &[
        s(100, 0.0, 0.0), s(120, 3.5, 15.0), s(100, -3.5, -15.0), s(120, 0.0, 0.0), s(100, 5.0, 10.0), s(100, -5.0, -10.0),
        s(120, 0.0, 20.0), s(120, 4.5, -20.0), s(120, -4.5, 0.0), s(100, 0.0, 15.0), s(120, 5.5, -15.0), s(120, -3.0, 0.0),
        s(120, 0.0, 10.0), s(100, 2.5, -10.0), s(120, 0.0, 0.0),
    ]},
];

/// The time on the clock at the start: Salthaven from a standing start, measured as the stages' times are.
pub const START_TIME: f32 = 52.0 * TIME_SHARE;
/// The hard settings (asked for: "make the game much harder"): every stage's clock cut to this share, and this much
/// more traffic everywhere.
pub const TIME_SHARE: f32 = 0.88;
pub const TRAFFIC: f32 = 1.5;
