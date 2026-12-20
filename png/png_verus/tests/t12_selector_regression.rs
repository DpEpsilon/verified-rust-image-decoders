//! T12 Milestone 0 regression: the late-fcTL-scan mis-attribution bug.
//!
//! Before the fix, `next_fctl` ran on the call AFTER a frame and scanned the
//! previous frame's trailing in-span chunks. Under RecommendedBeta (IgnoreTail)
//! the frame data reader returns on the first complete zlib stream WITHOUT
//! draining trailing empty fdAT chunks, so frame 0's ~200k trailing empty fdAT
//! chunks were scanned on frame 1's call and charged to Δ_1, exceeding the
//! per-call selector budget. STRICT drains (rejects past the Adler), so it is
//! unaffected; the bug is reachable only under a recovering record.
//!
//! This is an executable (non-verified) functional regression: it decodes a
//! 2-frame APNG whose frame 0 carries one valid fdAT followed by 200_000 empty
//! fdAT chunks, under BOTH records, and asserts the decoded frames are correct
//! and identical across records. The per-call WORK bound itself is discharged by
//! the crate's Verus proof (frame_work_budget / draw_selected); this test guards
//! the functional behaviour the moved scan must preserve.

use png_verus::{Frames, Profile};

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xffff_ffff;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    c ^ 0xffff_ffff
}

fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, ty: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut crcd = Vec::with_capacity(4 + data.len());
    crcd.extend_from_slice(ty);
    crcd.extend_from_slice(data);
    out.extend_from_slice(ty);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc32(&crcd).to_be_bytes());
}

/// A minimal zlib stream (one stored DEFLATE block) wrapping `raw`.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x01]; // CMF, FLG
    z.push(0x01); // BFINAL=1, BTYPE=00 (stored)
    let len = raw.len() as u16;
    z.extend_from_slice(&len.to_le_bytes());
    z.extend_from_slice(&(!len).to_le_bytes());
    z.extend_from_slice(raw);
    z.extend_from_slice(&adler32(raw).to_be_bytes());
    z
}

/// Build a 2-frame 1x1 RGB APNG; frame 0 has one real fdAT followed by `empties`
/// empty fdAT chunks (payload = 4-byte sequence number only).
fn build_apng(empties: usize) -> Vec<u8> {
    let mut b = vec![137, 80, 78, 71, 13, 10, 26, 10];
    // IHDR: 1x1, depth 8, color type 2 (RGB), no interlace.
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut b, b"IHDR", &ihdr);
    // acTL: 2 frames, 0 plays.
    let mut actl = Vec::new();
    actl.extend_from_slice(&2u32.to_be_bytes());
    actl.extend_from_slice(&0u32.to_be_bytes());
    chunk(&mut b, b"acTL", &actl);
    // Default image IDAT (1x1 RGB). It precedes the first fcTL, so the default
    // image is NOT part of the animation: both animation frames are fdAT-based,
    // making frame 0 index 0 and frame 1 index 1 (exercising the index>=1
    // selector advance the Milestone-0 fix moves into frame 0's call).
    chunk(&mut b, b"IDAT", &zlib_stored(&[0, 0, 0, 0]));

    let fctl = |seq: u32| -> Vec<u8> {
        let mut c = Vec::new();
        c.extend_from_slice(&seq.to_be_bytes());
        c.extend_from_slice(&1u32.to_be_bytes()); // width
        c.extend_from_slice(&1u32.to_be_bytes()); // height
        c.extend_from_slice(&0u32.to_be_bytes()); // x
        c.extend_from_slice(&0u32.to_be_bytes()); // y
        c.extend_from_slice(&0u16.to_be_bytes()); // delay_num
        c.extend_from_slice(&0u16.to_be_bytes()); // delay_den
        c.push(0); // dispose = NONE
        c.push(0); // blend = SOURCE
        c
    };
    let fdat = |seq: u32, zlib: &[u8]| -> Vec<u8> {
        let mut d = Vec::new();
        d.extend_from_slice(&seq.to_be_bytes());
        d.extend_from_slice(zlib);
        d
    };

    let mut seq = 0u32;
    // Frame 0.
    chunk(&mut b, b"fcTL", &fctl(seq));
    seq += 1;
    chunk(&mut b, b"fdAT", &fdat(seq, &zlib_stored(&[0, 10, 20, 30])));
    seq += 1;
    // Trailing empty fdAT chunks (payload = sequence number only).
    for _ in 0..empties {
        let mut empty = Vec::new();
        empty.extend_from_slice(&seq.to_be_bytes());
        chunk(&mut b, b"fdAT", &empty);
        seq += 1;
    }
    // Frame 1.
    chunk(&mut b, b"fcTL", &fctl(seq));
    seq += 1;
    chunk(&mut b, b"fdAT", &fdat(seq, &zlib_stored(&[0, 40, 50, 60])));
    chunk(&mut b, b"IEND", &[]);
    b
}

fn decode_frames(b: &[u8], profile: Profile) -> Vec<Vec<u8>> {
    let mut d = Frames::try_new_with_policy(b, profile).expect("constructor");
    let mut frames = Vec::new();
    loop {
        match d.try_next() {
            Ok(Some(f)) => frames.push(f.rgba.to_vec()),
            Ok(None) => break,
            Err(e) => panic!("try_next error: {}", e.name()),
        }
    }
    // Fused: further calls return Ok(None).
    assert!(matches!(d.try_next(), Ok(None)), "iterator not fused");
    frames
}

#[test]
fn late_fctl_scan_200k_empty_fdat_recommended_beta() {
    let b = build_apng(200_000);
    let rb = decode_frames(&b, Profile::RecommendedBeta);
    assert_eq!(rb.len(), 2, "expected two frames under RecommendedBeta");
    assert_eq!(rb[0], vec![10, 20, 30, 255]);
    assert_eq!(rb[1], vec![40, 50, 60, 255]);
}

#[test]
fn late_fctl_scan_small_matches_across_records() {
    // A small instance (same shape) must decode identically under STRICT and RB.
    let b = build_apng(3);
    let strict = decode_frames(&b, Profile::Strict);
    let rb = decode_frames(&b, Profile::RecommendedBeta);
    assert_eq!(strict, rb, "STRICT and RecommendedBeta frames must be byte-identical");
    assert_eq!(strict.len(), 2);
    assert_eq!(strict[0], vec![10, 20, 30, 255]);
    assert_eq!(strict[1], vec![40, 50, 60, 255]);
}
