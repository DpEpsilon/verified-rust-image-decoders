//! GATE 3 Phase E — numeric budget lemmas (astra's step 1).
//!
//! This is a new, self-contained sibling proof module: nothing in the crate
//! imports it, so it cannot perturb any existing proof's triggers or resource
//! budget (the run-880 "unused lemma pushed `update_frame` past rlimit" hazard
//! was an addition *inside* `frame_transport_model.rs`; isolation avoids it).
//!
//! It proves the coefficient result astra flagged as the single arithmetic
//! hazard that could otherwise force a `C_CALL`/`C_FIXED` bump (a STOP trigger):
//! the per-image raw-byte count `raw` is bounded by `9·A` (A = pixel area),
//! because every nonempty interlace pass has at least one pixel per filter row
//! (`filter_rows ≤ area_prefix`). Substituted into `work::image_bound`'s
//! `(C_OUT+100)=108` raw coefficient this gives `108·9·A = 972·A`, which fits
//! under the frozen `C_CALL = 1024` per-pixel budget with 52 steps/pixel to
//! spare. No constant is changed; the bound rides the existing lemma algebra.
use vstd::prelude::*;
#[cfg(verus_only)]
use crate::layout_model as layout;

verus! {

/// Every filter row that `filter_rows` counts sits in a *nonempty* Adam7 pass
/// (`cols(w,k) > 0`), and a nonempty pass contributes `cols(w,k)·rows(h,k) ≥
/// rows(h,k)` pixels to `area_prefix`. So the running filter-row count never
/// exceeds the running pixel count. This is the "every nonempty pass row has at
/// least one pixel" induction astra named (round4-astra:19).
pub proof fn filter_rows_le_area(w: nat, h: nat, n: nat)
    ensures layout::filter_rows(w, h, n) <= layout::area_prefix(w, h, n),
    decreases n,
{
    reveal_with_fuel(layout::filter_rows, 2);
    reveal_with_fuel(layout::area_prefix, 2);
    if n > 0 {
        let k = (n - 1) as nat;
        filter_rows_le_area(w, h, k);
        let ck = layout::cols(w, k);
        let rk = layout::rows(h, k);
        // the per-pass term: (if ck>0 {rk} else {0}) <= ck*rk
        if ck > 0 {
            assert(rk <= ck * rk) by (nonlinear_arith)
                requires ck >= 1;
        }
    }
}

/// The scanline count (one filter byte per nonempty scanline, summed over all
/// passes) is at most the pixel area `w·h`. Plain images have `h` scanlines and
/// `h ≤ w·h` since `w ≥ 1`; interlaced images reduce to `filter_rows ≤
/// area_prefix = w·h` (`adam7_area`).
pub proof fn scanlines_le_area(interlace: u8, w: nat, h: nat)
    requires interlace <= 1, w >= 1, h >= 1,
    ensures layout::scanlines(interlace, w, h) <= w * h,
{
    if interlace == 0 {
        assert(layout::scanlines(interlace, w, h) == h);
        assert(h <= w * h) by (nonlinear_arith)
            requires w >= 1;
    } else {
        assert(layout::scanlines(interlace, w, h) == layout::filter_rows(w, h, 7));
        filter_rows_le_area(w, h, 7);
        layout::adam7_area(w, h);
    }
}

/// R_n ≤ 9·A_n: the raw (pre-inflate) byte count of one image is at most nine
/// times its pixel area. `raw ≤ 8·w·h + scanlines` (`raw_scanline_bound`) and
/// `scanlines ≤ w·h` give `raw ≤ 9·(w·h)`. This is the coefficient the Phase-E
/// per-call bound needs so the `108·raw` term in `image_bound` stays under
/// `C_CALL·A`.
pub proof fn raw_le_9area(interlace: u8, bits: nat, w: nat, h: nat)
    requires interlace <= 1, bits <= 64, w >= 1, h >= 1,
    ensures layout::raw(interlace, bits, w, h) <= 9 * (w * h),
{
    layout::raw_scanline_bound(interlace, bits, w, h);
    scanlines_le_area(interlace, w, h);
    let r = layout::raw(interlace, bits, w, h);
    let s = layout::scanlines(interlace, w, h);
    assert(r <= 9 * (w * h)) by (nonlinear_arith)
        requires r <= 8 * w * h + s, s <= w * h;
}

/// The numeric budget lemma for one image decode. Given `work::image_bound`
/// over a decode of a `w×h` image from `z` input bytes in `segments` segments,
/// the **core** step delta is bounded by `C_IN·z + C_CALL·(w·h) + C_INFL_FIXED
/// + setup` — i.e. input work plus one `C_CALL` charge per pixel plus the fixed
/// setup — and the **segment** step delta by `C_SEG·(segments+1)`, all with the
/// frozen `C_CALL = 1024` unchanged. The `108·raw` core term collapses to
/// `972·(w·h) ≤ C_CALL·(w·h)` via `raw_le_9area`.
pub proof fn image_core_fits_ccall(
    before: crate::work::Work,
    after: crate::work::Work,
    interlace: u8,
    bits: nat,
    w: nat,
    h: nat,
    z: nat,
    segments: nat,
    setup: nat,
)
    requires
        interlace <= 1,
        bits <= 64,
        w >= 1,
        h >= 1,
        crate::work::image_bound(before, after, z,
            layout::raw(interlace, bits, w, h), segments, setup),
    ensures
        after.core_steps@ <= before.core_steps@
            + inflate_verus::limits::C_IN * z
            + (crate::work::C_CALL as nat) * (w * h)
            + inflate_verus::limits::C_INFL_FIXED + setup,
        after.seg_steps@ <= before.seg_steps@
            + inflate_verus::limits::C_SEG * (segments + 1),
{
    raw_le_9area(interlace, bits, w, h);
    let r = layout::raw(interlace, bits, w, h);
    let a = w * h;
    assert(inflate_verus::limits::C_OUT + 100 == 108) by (compute);
    assert((crate::work::C_CALL as nat) == 1024) by (compute);
    assert(108 * r <= 972 * a) by (nonlinear_arith)
        requires r <= 9 * a;
    assert(972 * a <= 1024 * a) by (nonlinear_arith);
    // (C_OUT+100)*r == 108*r <= 972*a <= 1024*a == C_CALL*a, then linear chain.
}

} // verus!
