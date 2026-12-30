use blip::image::Image;
use blip::Asset;

/// A fighter drawn by `export.rs`.
fn posing(name: &str) -> Image {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("art").join(format!("{name}.png"));
    Image::from_png(&std::fs::read(path).expect("poster fighter art"))
}

fn film_poster() -> Vec<u8> {
    let (w, h) = (424, 238);
    let mut image = Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f32 - 214.0) / 245.0;
            let dy = (y as f32 - 119.0) / 170.0;
            let glow = (1.0 - dx * dx - dy * dy).clamp(0.0, 1.0);
            image.set(x as i32, y as i32,
                (20.0 + glow * 76.0) as u8,
                (8.0 + glow * 16.0) as u8,
                (21.0 + glow * 10.0) as u8);
        }
    }
    for i in 0..13 {
        let x = i as f32 * 39.0 - 22.0;
        image.line((x, 0.0), (214.0, 64.0), 1.4, [255, 174, 63, 60]);
        image.line((x, h as f32), (214.0, 119.0), 1.0, [255, 75, 51, 55]);
    }
    for y in (36..174).step_by(8) {
        for x in (4..420).step_by(8) {
            if (x / 8 + y / 8) % 2 == 0 {
                image.circle(x as f32, y as f32, 1.0, [255, 205, 118, 42]);
            }
        }
    }
    // Name, middle, feet, and size.
    let lineup = [
        ("aurelia", 44.0, 221.0, 1.2),
        ("jade", 119.0, 225.0, 1.4),
        ("regent", 380.0, 219.0, 1.2),
        ("mack", 327.0, 225.0, 1.4),
        ("ryuka", 213.0, 216.0, 1.5),
    ];
    for (name, x, feet, size) in lineup {
        image.blit(&posing(name), x - 160.0 * size, feet - 244.0 * size, 320.0 * size, 256.0 * size);
    }
    for y in 176..h {
        for x in 0..w {
            image.blend(x as i32, y as i32, [12, 7, 18, 235]);
        }
    }
    image.text("BRAWLER", 107, 178, 5, [255, 199, 69, 255]);
    image.text("BLIP, 2026", 152, 218, 2, [255, 205, 118, 255]);
    for x in 0..w as i32 {
        image.blend(x, 0, [255, 193, 80, 230]);
        image.blend(x, h as i32 - 1, [255, 193, 80, 230]);
    }
    for y in 0..h as i32 {
        image.blend(0, y, [255, 193, 80, 180]);
        image.blend(w as i32 - 1, y, [255, 193, 80, 180]);
    }
    image.encode_png()
}

pub fn generate() -> Vec<Asset> {
    blip::assets([("film_poster", film_poster())])
}
