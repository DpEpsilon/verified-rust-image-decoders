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

/// R_n ≤ 9·A_n: the raw (inflated, pre-unfilter) scanline byte count of one
/// image is at most nine times its pixel area — these are the decompressed
/// filtered scanline bytes, not the compressed input `z`.
/// `raw ≤ 8·w·h + scanlines` (`raw_scanline_bound`) and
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
        // Tighter form (astra's slack guidance): the image core costs at most
        // 972 steps/pixel, 52 below C_CALL=1024. Composition in steps 2/3 must
        // stack any OTHER per-pixel cost (selector, normalization, disposal) on
        // THIS 972·A term, not on the already-rounded 1024·A, so the per-call
        // total still fits C_CALL·A.
        after.core_steps@ <= before.core_steps@
            + inflate_verus::limits::C_IN * z
            + 972 * (w * h)
            + inflate_verus::limits::C_INFL_FIXED + setup,
        // Rounded form: fits the frozen C_CALL=1024 directly.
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

// ----------------------------------------------------------------------------
// σ_n summation core (step 3): summation OUTSIDE wf_p by span disjointness.
//
// astra/fable (round4): "summation is by span disjointness, not a stored
// potential". The selector cursors are monotone nondecreasing along the call
// sequence (`frame_transport_model::cursor_monotone`) and bounded by `|b|`, so
// the per-call SELECTOR CURSOR ADVANCES c[n+1] − c[n] are disjoint sub-intervals
// of [c[0], c[N]) ⊆ [0, |b|]. Their sum therefore *telescopes* to c[N] − c[0]
// and is bounded by |b| — no stored running counter is needed. These are
// abstract pure-spec lemmas over a monotone cursor sequence `c`.
//
// CAVEAT (astra, 2026-12-18): a cursor advance c[n+1] − c[n] is NOT literally
// T12's Δ_n (the compressed bytes charged to call n). They differ: Δ_0 = 0 for
// an IDAT-based frame 0 while the cursor advance fcTL0→fcTL1 is positive, and
// the cursor telescope has no IEND endpoint. `gap_sum` is correct and used only
// as the input-span bound (Σ ≤ |b|); the step-3 composition must RELATE each
// cursor difference to its Δ_n charge (repeat the boundary for a zero-charge
// call, supply the final IEND endpoint) rather than equate the two. Step 2's
// per-call postcondition supplies the concrete c[n] from the iterator; this
// gives the σ_n input-span sum outside any wf_p-carrying predicate.

/// The summed per-call selector cursor advances along a monotone cursor
/// sequence (the input-span bound; not literally T12's Δ_n — see the caveat
/// above).
pub open spec fn gap_sum(c: Seq<nat>, n: nat) -> int
    decreases n,
{
    if n == 0 { 0 } else { gap_sum(c, (n - 1) as nat) + (c[n as int] as int - c[(n - 1) as int] as int) }
}

/// Telescoping: the summed spans equal the net cursor advance c[n] − c[0].
pub proof fn gap_sum_telescopes(c: Seq<nat>, n: nat)
    requires
        n < c.len(),
        forall|i: int| 0 <= i < n ==> #[trigger] c[i] <= c[i + 1],
    ensures gap_sum(c, n) == c[n as int] as int - c[0] as int,
    decreases n,
{
    if n > 0 {
        gap_sum_telescopes(c, (n - 1) as nat);
    }
}

/// σ_n input-span bound: a monotone cursor sequence whose n-th cursor is at most
/// `limit` (= |b| in the iterator) has summed selector spans in [0, limit]. No
/// stored potential; the bound rides the telescope plus monotonicity.
pub proof fn gap_sum_bounded(c: Seq<nat>, n: nat, limit: nat)
    requires
        n < c.len(),
        forall|i: int| 0 <= i < n ==> #[trigger] c[i] <= c[i + 1],
        c[n as int] <= limit,
    ensures 0 <= gap_sum(c, n) <= limit as int,
    decreases n,
{
    if n > 0 {
        gap_sum_bounded(c, (n - 1) as nat, c[(n - 1) as int]);
        gap_sum_telescopes(c, n);
    }
}

} // verus!
