//! Sounds packed to about a third for the download: a game's effects are most of its size, and a sound hardly zips.
//!
//! Blocks of 64 samples, each guessed from the two samples before by one of `GUESS`, with what the guess missed kept
//! in as few bits as hold the block's noise `NOISE_DB` under its own level. `pack` runs in the build script, `unpack`
//! gives the engine its WAV back.

use crate::wav::{encode_at, pcm_samples};

const MAGIC: &[u8; 4] = b"BLP1";
const BLOCK: usize = 64;
/// How far under a block's own loudness its noise stays.
const NOISE_DB: f32 = 42.0;
/// Noise nobody hears however quiet the sound: 2 steps of 16-bit sound.
const FLOOR: f32 = 2.0;
/// The weights of the last two samples, in 1/64: none, the last one, and lines and bends of falling pitch.
const GUESS: [(i32, i32); 8] = [(0, 0), (60, 0), (98, -55), (115, -52), (112, -60), (122, -60), (125, -62), (127, -63)];

fn guess(g: usize, a: i32, b: i32) -> i32 { (GUESS[g].0 * a + GUESS[g].1 * b) >> 6 }

/// One block coded with guess `g`, `bits` a sample and steps of `1 << shift`: its codes, the last two samples as the
/// player will have them, and the squared noise.
fn code(block: &[i16], g: usize, bits: u32, shift: u32, mut a: i32, mut b: i32) -> ([i32; BLOCK], i32, i32, f32) {
    let top = (1 << (bits - 1)) - 1;
    let (mut codes, mut noise) = ([0; BLOCK], 0.0);
    for (c, &s) in codes.iter_mut().zip(block) {
        let p = guess(g, a, b);
        *c = ((s as i32 - p + ((1 << shift) >> 1)) >> shift).clamp(-top - 1, top);
        let v = (p + (*c << shift)).clamp(-32768, 32767);
        noise += ((s as i32 - v) as f32).powi(2);
        (a, b) = (v, a);
    }
    (codes, a, b, noise)
}

/// A 16-bit mono WAV, packed.
pub fn pack(wav: &[u8]) -> Vec<u8> {
    let pcm: Vec<i16> = pcm_samples(wav).collect();
    let mut out = MAGIC.to_vec();
    out.extend_from_slice(&wav[24..28]);
    out.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    let (mut a, mut b) = (0, 0);
    for block in pcm.chunks(BLOCK) {
        let n = block.len() as f32;
        let power = block.iter().map(|&s| (s as f32).powi(2)).sum::<f32>();
        let limit = (power * 10f32.powf(-NOISE_DB / 10.0)).max(n * FLOOR * FLOOR);
        if power <= limit {
            out.extend([0, 0]);
            (a, b) = (0, 0);
            continue;
        }
        let best = (2..=12).find_map(|bits| {
            (0..GUESS.len()).flat_map(|g| (0..=14).map(move |shift| (g, shift)))
                .map(|(g, shift)| (g, shift, code(block, g, bits, shift, a, b)))
                .min_by(|x, y| x.2.3.total_cmp(&y.2.3))
                .filter(|(.., c)| c.3 <= limit || bits == 12)
                .map(|(g, shift, c)| (bits, g, shift, c))
        });
        let (bits, g, shift, (codes, na, nb, _)) = best.expect("twelve bits hold anything");
        (a, b) = (na, nb);
        out.extend([g as u8 | (bits as u8) << 4, shift as u8]);
        let (mut acc, mut held) = (0u32, 0);
        for c in codes {
            acc |= (c as u32 & ((1 << bits) - 1)) << held;
            held += bits;
            while held >= 8 { out.push(acc as u8); acc >>= 8; held -= 8; }
        }
    }
    out
}

/// The WAV `pack` was given, as near as `NOISE_DB`; None when `data` is not packed.
pub fn unpack(data: &[u8]) -> Option<Vec<u8>> {
    let word = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    if data.get(..4)? != MAGIC { return None; }
    let (rate, len) = (word(4)?, word(8)? as usize);
    let mut pcm: Vec<i16> = Vec::with_capacity(len + BLOCK);
    let (mut at, mut a, mut b) = (12, 0, 0);
    while pcm.len() < len {
        let (head, shift) = (*data.get(at)?, *data.get(at + 1)?);
        at += 2;
        let (g, bits) = ((head & 7) as usize, (head >> 4) as u32);
        if bits == 0 {
            pcm.extend([0; BLOCK]);
            (a, b) = (0, 0);
            continue;
        }
        let (mut acc, mut held) = (0u32, 0);
        for _ in 0..BLOCK {
            while held < bits { acc |= (*data.get(at)? as u32) << held; at += 1; held += 8; }
            let c = ((acc << (32 - bits)) as i32) >> (32 - bits);
            acc >>= bits;
            held -= bits;
            let v = (guess(g, a, b) + (c << shift)).clamp(-32768, 32767);
            pcm.push(v as i16);
            (a, b) = (v, a);
        }
    }
    pcm.truncate(len);
    Some(encode_at(&pcm, rate))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wav::Rng;

    /// A falling tone, then noise, then silence.
    fn sound() -> Vec<i16> {
        let mut rng = Rng(7);
        (0..30_011).map(|i| {
            let t = i as f32 / 44_100.0;
            match i {
                0..12_000 => ((2000.0 * t - 2500.0 * t * t).sin() * 20_000.0 * (1.0 - t)) as i16,
                12_000..24_000 => ((rng.next_f32() - 0.5) * 30_000.0) as i16,
                _ => 0,
            }
        }).collect()
    }

    #[test]
    fn a_sound_comes_back_as_long_and_nearly_the_same() {
        let pcm = sound();
        let packed = pack(&encode_at(&pcm, 22_050));
        let wav = unpack(&packed).expect("packed");
        assert_eq!(wav[24..28], 22_050u32.to_le_bytes());
        let back: Vec<i16> = pcm_samples(&wav).collect();
        assert_eq!(back.len(), pcm.len());
        for (i, (x, y)) in pcm.chunks(BLOCK).zip(back.chunks(BLOCK)).enumerate() {
            let power: f32 = x.iter().map(|&s| (s as f32).powi(2)).sum();
            let noise: f32 = x.iter().zip(y).map(|(&s, &v)| (s as f32 - v as f32).powi(2)).sum();
            assert!(noise <= (power * 10f32.powf(-4.0)).max(x.len() as f32 * FLOOR * FLOOR), "block {i}: {noise} of {power}");
        }
        assert!(back[24_064..].iter().all(|&s| s == 0));
    }

    #[test]
    fn what_is_not_packed_or_cut_short_is_refused() {
        let wav = encode_at(&sound(), 44_100);
        assert!(unpack(&wav).is_none());
        let packed = pack(&wav);
        assert!(unpack(&packed[..packed.len() / 2]).is_none());
    }
}
