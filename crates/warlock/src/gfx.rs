//! WARLOCK's pictures, made at build time: the cast and what stands about, modelled in the round (figures.rs), and the
//! title's painting (title.rs). The cellar's stone is made on the device (stone.rs).

use blip::image::Image;
use blip::math::{bounds, hash, in_polygon};
use blip::Asset;

#[path = "figures.rs"]
mod figures;
#[path = "title.rs"]
mod title;

pub fn generate() -> Vec<Asset> {
    let (figures, ways) = figures::sheets();
    blip::assets([("title", title::title_art()), ("figures", figures.encode_png_256()), ("ways", ways.encode_png_256())])
}
