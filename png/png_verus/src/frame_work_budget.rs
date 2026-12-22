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
#[cfg(verus_only)]
use crate::model;
#[cfg(verus_only)]
use crate::frame_transport_model as transport;
#[cfg(verus_only)]
use crate::walk_model::Frame;
#[cfg(verus_only)]
use crate::document_model as m;
#[cfg(verus_only)]
use crate::iterator_data_model as idm;
#[cfg(verus_only)]
use crate::policy::Policy;

verus! {

/// The PHYSICAL fcTL-anchored span of frame n: the bytes from the frame's
/// control offset (its fcTL chunk) up to where its data reader halts. Equals
/// `38 + (reader_stop − frame_start)` since the fcTL chunk is 38 bytes
/// (`frame_start_offset`), hence ≥ 38 whenever the site is valid. This is the
/// span the decode-work composition (`per_call_image_fits`) consumes as `delta`,
/// and the span whose DISJOINTNESS across frames gives `Σ ≤ |b|`. It is positive
/// for every validated frame — including an IDAT-based frame 0, whose fcTL-to-
/// next-fcTL span is nonempty — so it is used for the input-span sum, NOT for the
/// frozen charged Δ_n (THEOREMS.md:68, which is 0 for an IDAT-based frame 0).
pub open spec fn physical_delta(b: Seq<u8>, frame: Frame) -> nat {
    (reader_stop(b, transport::frame_start(b, frame), true) - frame.control_offset) as nat
}

/// The frozen charged span Δ_n (THEOREMS.md:68): `0` for an IDAT-based frame (its
/// data is inflated by the constructor, not by call n, so call n inflates no
/// compressed bytes), and the physical span otherwise. The mechanized per-call
/// budget charges this, so an IDAT-reuse call carries no Δ term — matching the
/// frozen Δ_0 = 0. The frozen Δ_n itself is NOT redefined here; this is the
/// mechanized counterpart, and `charged_le_physical` proves it never exceeds the
/// physical span, so the physical disjointness sum still bounds Σ Δ_n ≤ |b|.
pub open spec fn per_call_delta(b: Seq<u8>, frame: Frame) -> nat {
    match frame.source {
        crate::walk_model::Source::Idat => 0,
        crate::walk_model::Source::Fdat(_) => physical_delta(b, frame),
    }
}

/// Charged Δ_n ≤ physical span, pointwise. Either `per_call_delta == 0` (IDAT) or
/// `== physical_delta` (fdAT); both are ≤ the physical span.
pub proof fn charged_le_physical(b: Seq<u8>, frame: Frame)
    ensures per_call_delta(b, frame) <= physical_delta(b, frame),
{}

/// Frame n's pixel area A_n = width·height.
pub open spec fn frame_area(fr: Frame) -> nat { (fr.width as nat) * (fr.height as nat) }

/// A_{n−1}, the preceding frame's pixel area, with A_{−1} = 0 (THEOREMS.md:123).
pub open spec fn prev_area(doc: m::Doc, k: nat) -> nat {
    if k == 0 { 0 } else { frame_area(doc.frames[(k - 1) as int]) }
}

/// N = W·H, the canvas pixel count (the IHDR dimensions): the `Saved` zero fill
/// is `4·N` bytes (THEOREMS.md:79, step S).
pub open spec fn canvas_area(doc: m::Doc) -> nat {
    (doc.ihdr.width as nat) * (doc.ihdr.height as nat)
}

/// The `Saved`-fill indicator term N·[SavedAt_p(b) = Some(k)] (THEOREMS.md:123):
/// `N` exactly on the SavedAt call (`is_saved_at`, iterator_data_model), 0 on
/// every other call. `is_saved_at(b,doc,pol,k)` holds for at most one `k`
/// (`saved_at_unique`), so summed over the call sequence this contributes ≤ N.
pub open spec fn saved_fill(b: Seq<u8>, doc: m::Doc, pol: Policy, k: nat) -> nat {
    if idm::is_saved_at(b, doc, pol, k) { canvas_area(doc) } else { 0 }
}

/// The tight DECODE-work budget for one frame image: `C_CALL·Δ_n + 972·A_n`. The
/// decode of an fdAT frame costs `≤ 1024·Δ_n + 972·A_n` (the 972-per-pixel core
/// from `image_core_fits_ccall`, below the frozen 1024), and an IDAT-reuse call's
/// only paint loop (the `zero_alpha` normalize of the full canvas, N = A_0 steps)
/// costs `≤ 972·A_0` since Δ_0 = 0 and N = A_0 for the full-canvas default frame.
/// Keeping the per-pixel coefficient at 972 — NOT the rounded 1024 — leaves
/// `1024 − 972 = 52` steps/pixel of A_n slack, into which `finish_job` stacks the
/// op==2 `Saved` snapshot of the current rectangle (`rect_cost ≤ 5·A_n`), so the
/// per-call total still fits the frozen `C_CALL·A_n` (astra's slack guidance).
pub open spec fn tight_image_budget(b: Seq<u8>, frame: Frame) -> nat {
    (crate::work::C_CALL as nat) * per_call_delta(b, frame) + 972 * frame_area(frame)
}

/// The decode + op==2 save budget for `finish_job`: `C_CALL·(Δ_n + A_n + A_{n−1})`.
/// `finish_job` charges the prior frame's disposal (`rect_cost ≤ 5·A_{n−1}`), the
/// op==2 snapshot save (`rect_cost ≤ 5·A_n`), and the decode (`tight_image_budget`
/// = C_CALL·Δ_n + 972·A_n). Their sum is `≤ C_CALL·Δ_n + 977·A_n + 5·A_{n−1} ≤
/// C_CALL·(Δ_n + A_n + A_{n−1})`. This is `per_call_bound` minus the `Saved`-fill
/// term, which `ensure_saved` adds one level up in `selected_logged`.
pub open spec fn finish_budget(b: Seq<u8>, doc: m::Doc, k: nat) -> nat {
    (crate::work::C_CALL as nat)
        * (per_call_delta(b, doc.frames[k as int]) + frame_area(doc.frames[k as int]) + prev_area(doc, k))
}

/// The canonical T12 per-call work budget (THEOREMS.md:123):
/// `C_CALL·(Δ_n + A_n + A_{n−1} + N·[SavedAt_p(b) = Some(n)])`, with A_{−1} = 0.
/// Δ_n is the frozen charged span (`per_call_delta`, 0 for an IDAT-based frame),
/// A_n = width·height, A_{n−1} the preceding frame's area, and the final term the
/// `Saved` zero fill charged to the single SavedAt call. This is the full counted
/// work one `try_next` is allowed to advance; the iterator records its actual
/// advance into the erased `last_call_core/seg` observation and the chain proves
/// it stays under this bound on every path. No per-call `C_FIXED`: an inflating
/// frame's physical span carries ≥ 38 fcTL bytes whose coefficient slack absorbs
/// the fixed inflate/segment cost (`fixed_absorbed`), and an IDAT-reuse call runs
/// no inflate.
pub open spec fn per_call_bound(b: Seq<u8>, doc: m::Doc, pol: Policy, k: nat) -> nat {
    (crate::work::C_CALL as nat)
        * (per_call_delta(b, doc.frames[k as int]) + frame_area(doc.frames[k as int])
            + prev_area(doc, k) + saved_fill(b, doc, pol, k))
}

/// `finish_budget ≤ per_call_bound`: the full per-call bound is the finish budget
/// plus the non-negative `Saved`-fill term.
pub proof fn finish_le_per_call(b: Seq<u8>, doc: m::Doc, pol: Policy, k: nat)
    ensures finish_budget(b, doc, k) <= per_call_bound(b, doc, pol, k),
{
    let c = crate::work::C_CALL as nat;
    let base = per_call_delta(b, doc.frames[k as int]) + frame_area(doc.frames[k as int]) + prev_area(doc, k);
    assert(c * base <= c * (base + saved_fill(b, doc, pol, k))) by (nonlinear_arith);
}

/// `per_call_bound = finish_budget + C_CALL·saved_fill`: the full per-call bound
/// splits into the decode/disposal/save part (`finish_job`) and the `Saved`-fill
/// part (`ensure_saved`, charged one level up in `selected_logged`). Lets the
/// selected-call chain compose the two deltas into the frozen per-call bound.
pub proof fn per_call_split(b: Seq<u8>, doc: m::Doc, pol: Policy, k: nat)
    ensures per_call_bound(b, doc, pol, k)
        == finish_budget(b, doc, k) + (crate::work::C_CALL as nat) * saved_fill(b, doc, pol, k),
{
    let c = crate::work::C_CALL as nat;
    let base = per_call_delta(b, doc.frames[k as int]) + frame_area(doc.frames[k as int]) + prev_area(doc, k);
    let s = saved_fill(b, doc, pol, k);
    assert(c * (base + s) == c * base + c * s) by (nonlinear_arith);
}

/// `rect_cost(w,h) = h + 4·w·h ≤ 5·(w·h)` whenever `w ≥ 1` (`h ≤ w·h`). The paint
/// primitives charge `rect_cost` per rectangle (`clear_rect`/`copy_rect`); this
/// bounds a rectangle charge by 5× its area, so a disposal (prev rect) fits
/// `5·A_{n−1}` and a save (current rect) fits `5·A_n`.
pub proof fn rect_cost_le_5area(w: nat, h: nat)
    requires w >= 1,
    ensures crate::png::rect_cost(w, h) <= 5 * (w * h),
{
    // Unfold the open spec outside the nonlinear context, then the pure
    // arithmetic h + 4·w·h ≤ 5·w·h (⟺ h ≤ w·h) under w ≥ 1.
    assert(crate::png::rect_cost(w, h) == h + 4 * w * h);
    assert(h + 4 * w * h <= 5 * (w * h)) by (nonlinear_arith) requires w >= 1;
}

/// `finish_job`'s per-call composition. The disposal + op==2 save charge (exact
/// core delta `disposal + save` from `dispose_and_save`, no segment change) plus
/// the decode's tight delta (`tight_image_budget` from `draw_selected`) fits the
/// `finish_budget = C_CALL·(Δ_n + A_n + A_{n−1})`. Arithmetic:
/// `after ≤ before + disposal + save + C_CALL·Δ + 972·A ≤ before + C_CALL·Δ +
/// 977·A + 5·A_{n−1} ≤ before + C_CALL·(Δ + A + A_{n−1})` (977 ≤ 1024, 5 ≤ 1024).
pub proof fn finish_compose(
    before: crate::work::Work, after: crate::work::Work,
    b: Seq<u8>, doc: m::Doc, k: nat, disposal: nat, save: nat,
)
    requires
        k < doc.frames.len(),
        after.steps() <= before.steps() + disposal + save + tight_image_budget(b, doc.frames[k as int]),
        disposal <= 5 * prev_area(doc, k),
        save <= 5 * frame_area(doc.frames[k as int]),
    ensures
        after.steps() <= before.steps() + finish_budget(b, doc, k),
{
    let c = crate::work::C_CALL as nat;
    assert(c == 1024) by (compute);
    let del = per_call_delta(b, doc.frames[k as int]);
    let a = frame_area(doc.frames[k as int]);
    let ap = prev_area(doc, k);
    // tight_image_budget == c*del + 972*a.
    assert(tight_image_budget(b, doc.frames[k as int]) == c * del + 972 * a);
    // Sum the pieces, then the per-term coefficient inequality.
    assert(977 * a + 5 * ap <= 1024 * a + 1024 * ap) by (nonlinear_arith);
    assert(5 * a + 972 * a == 977 * a) by (nonlinear_arith);
    assert(finish_budget(b, doc, k) == c * del + 1024 * a + 1024 * ap) by (nonlinear_arith)
        requires c == 1024, finish_budget(b, doc, k) == c * (del + a + ap);
}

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

/// The absorption arithmetic (THEOREMS.md:123). The per-call fixed work —
/// `C_INFL_FIXED` (inflate setup) plus the `128` image setup plus one `C_SEG`
/// from the inflate reader's `+1` segment advance — carries NO per-call
/// additive constant in the canonical T12 form. It is covered by the slack in
/// Δ's coefficient instead: every inflating frame call's charged span Δ
/// contains at least a 38-byte fcTL chunk, and the Δ coefficient keeps
/// `C_CALL − C_IN − C_SEG` steps of headroom per span byte, so
/// `(C_CALL − C_IN − C_SEG)·38 ≥ C_INFL_FIXED + 128 + C_SEG` (concretely
/// `511·38 = 19418 ≥ 4225`). A per-call `+ C_FIXED` would be unsound (fused
/// calls could never sum to it); this shows none is needed.
pub proof fn fixed_absorbed()
    ensures
        (crate::work::C_CALL - inflate_verus::limits::C_IN - inflate_verus::limits::C_SEG) * 38
            >= inflate_verus::limits::C_INFL_FIXED + 128 + inflate_verus::limits::C_SEG,
{
    assert(crate::work::C_CALL == 1024) by (compute);
    assert(inflate_verus::limits::C_IN == 512) by (compute);
    assert(inflate_verus::limits::C_SEG == 1) by (compute);
    assert(inflate_verus::limits::C_INFL_FIXED == 4096) by (compute);
}

/// The per-call composition lemma. Given one image decode's `work::image_bound`
/// over `z` compressed input bytes in `segments` segments producing a `w×h`
/// image (setup 128, as `image::decode_image_work` exports), and the two span
/// relations the iterator supplies for frame n's reader — `z ≤ Δ` (the
/// compressed bytes lie in the frame's fcTL span) and `12·segments ≤ Δ`
/// (L-SEG-PNG: every chunk occupies ≥ 12 container bytes) with `Δ ≥ 38` (the
/// span contains the 38-byte fcTL chunk) — the call's total work delta fits the
/// canonical frozen per-call budget `C_CALL·(Δ + A)` with `A = w·h`. This is the
/// cross-module machinery the Phase-E per-call postcondition plugs the reader
/// facts into; it is pure Work algebra and imports nothing from the iterator.
///
/// Arithmetic (all terms are constant·variable, hence linear): the core delta
/// is `≤ C_IN·z + 972·A + C_INFL_FIXED + 128 ≤ 512·Δ + 972·A + 4224`
/// (`image_core_fits_ccall`, `z ≤ Δ`); the segment delta is
/// `≤ C_SEG·(segments+1) = segments + 1 ≤ Δ + 1` (`segments ≤ 12·segments ≤ Δ`).
/// Their sum is `≤ 512·Δ + 972·A + Δ + 4225`. Since `511·Δ ≥ 511·38 = 19418 ≥
/// 4225`, the `Δ + 4225` fits a second `512·Δ`, and `972·A ≤ 1024·A`, giving
/// `≤ 1024·Δ + 1024·A = C_CALL·(Δ + A)`.
pub proof fn per_call_image_fits(
    before: crate::work::Work,
    after: crate::work::Work,
    interlace: u8,
    bits: nat,
    w: nat,
    h: nat,
    z: nat,
    segments: nat,
    delta: nat,
)
    requires
        interlace <= 1,
        bits <= 64,
        w >= 1,
        h >= 1,
        crate::work::image_bound(before, after, z,
            layout::raw(interlace, bits, w, h), segments, 128),
        z <= delta,
        12 * segments <= delta,
        delta >= 38,
    ensures
        // Tight form: the decode core keeps its 972-per-pixel coefficient, so the
        // per-call composition in `finish_job` can stack the op==2 save's
        // `rect_cost ≤ 5·A_n` into the 52·A_n slack under the frozen C_CALL·A_n.
        after.steps() <= before.steps() + (crate::work::C_CALL as nat) * delta + 972 * (w * h),
        after.steps() <= before.steps() + (crate::work::C_CALL as nat) * (delta + w * h),
{
    image_core_fits_ccall(before, after, interlace, bits, w, h, z, segments, 128);
    assert(inflate_verus::limits::C_IN == 512) by (compute);
    assert(inflate_verus::limits::C_SEG == 1) by (compute);
    assert(inflate_verus::limits::C_INFL_FIXED == 4096) by (compute);
    assert((crate::work::C_CALL as nat) == 1024) by (compute);
    let a: nat = w * h;
    let ca = after.core_steps@;
    let sa = after.seg_steps@;
    let cb = before.core_steps@;
    let sb = before.seg_steps@;
    // Extracted from image_core_fits_ccall's tight core form and the seg form.
    assert(ca <= cb + 512 * z + 972 * a + 4096 + 128);
    assert(sa <= sb + (segments + 1));
    // segments <= 12*segments <= delta.
    assert(segments <= delta) by (nonlinear_arith)
        requires 12 * segments <= delta;
    // 972*A <= 1024*A.
    assert(1024 * a >= 972 * a) by (nonlinear_arith);
    // 512*z <= 512*delta.
    assert(512 * delta >= 512 * z) by (nonlinear_arith)
        requires z <= delta;
    // Tight close: ca+sa <= cb+sb + 512z + 972a + 4225 + segments
    //   <= cb+sb + 512*delta + 972a + delta + 4225  (512z<=512delta, segments<=delta)
    //   <= cb+sb + 1024*delta + 972a                (513*delta+4225<=1024*delta).
    assert(513 * delta + 4225 <= 1024 * delta) by (nonlinear_arith)
        requires delta >= 38;
    assert(after.steps() == ca + sa);
    assert(before.steps() == cb + sb);
    assert(ca + sa <= cb + sb + 1024 * delta + 972 * a);
    // Rounded form follows (972a <= 1024a).
    assert(1024 * (delta + a) == 1024 * delta + 1024 * a) by (nonlinear_arith);
    assert(ca + sa <= cb + sb + 1024 * delta + 1024 * a);
    assert((crate::work::C_CALL as nat) * (delta + w * h) == 1024 * (delta + a)) by (nonlinear_arith)
        requires (crate::work::C_CALL as nat) == 1024, a == w * h;
    assert((crate::work::C_CALL as nat) * delta == 1024 * delta) by (nonlinear_arith)
        requires (crate::work::C_CALL as nat) == 1024;
}

/// Milestone 0 per-call composition WITH the moved selector advance. The decode
/// (`before -> mid`) satisfies the same `image_bound` as `per_call_image_fits`;
/// then a CORE-ONLY selector advance (`mid -> after`) of `adv` steps — one per
/// trailing in-frame reader chunk scanned from the drained reader boundary up to
/// the next fcTL — is folded in. The advance walks a SUFFIX of frame n's own
/// reader chunks plus the terminal returning iteration, so `adv <= segments + 1`
/// (`segments = seg_count`), and with `12*segments <= delta` the whole call still
/// fits `C_CALL*(delta + A)`: core `<= 512z + 972A + 4224`, seg `<= segments + 1`,
/// advance `<= segments + 1`; their sum is `<= 512*delta + 972A + 4226 + 2*delta
/// = 514*delta + 972A + 4226` and `514*delta + 4226 <= 1024*delta` for
/// `delta >= 38` (510*38 = 19380 >= 4226), `972A <= 1024A`. This is the arithmetic
/// the boundary council named: the moved scan is absorbed by the existing
/// Δ-coefficient slack, no constant moves.
pub proof fn per_call_image_fits_advance(
    before: crate::work::Work,
    mid: crate::work::Work,
    after: crate::work::Work,
    interlace: u8,
    bits: nat,
    w: nat,
    h: nat,
    z: nat,
    segments: nat,
    delta: nat,
    adv: nat,
)
    requires
        interlace <= 1,
        bits <= 64,
        w >= 1,
        h >= 1,
        crate::work::image_bound(before, mid, z,
            layout::raw(interlace, bits, w, h), segments, 128),
        z <= delta,
        12 * segments <= delta,
        delta >= 38,
        after.core_steps@ == mid.core_steps@ + adv,
        after.seg_steps@ == mid.seg_steps@,
        adv <= segments + 1,
    ensures
        // Tight form (see `per_call_image_fits`): keeps the 972-per-pixel core so
        // the op==2 save stacks into the A_n slack.
        after.steps() <= before.steps() + (crate::work::C_CALL as nat) * delta + 972 * (w * h),
        after.steps() <= before.steps() + (crate::work::C_CALL as nat) * (delta + w * h),
{
    image_core_fits_ccall(before, mid, interlace, bits, w, h, z, segments, 128);
    assert(inflate_verus::limits::C_IN == 512) by (compute);
    assert(inflate_verus::limits::C_SEG == 1) by (compute);
    assert(inflate_verus::limits::C_INFL_FIXED == 4096) by (compute);
    assert((crate::work::C_CALL as nat) == 1024) by (compute);
    let a: nat = w * h;
    let ca = after.core_steps@;
    let sa = after.seg_steps@;
    let cm = mid.core_steps@;
    let sm = mid.seg_steps@;
    let cb = before.core_steps@;
    let sb = before.seg_steps@;
    // Decode core (tight) and seg bounds from image_core_fits_ccall.
    assert(cm <= cb + 512 * z + 972 * a + 4096 + 128);
    assert(sm <= sb + (segments + 1));
    assert(ca == cm + adv);
    assert(sa == sm);
    // segments <= delta/12 <= delta; adv <= segments+1 <= delta+1; 512z <= 512delta.
    assert(segments <= delta) by (nonlinear_arith)
        requires 12 * segments <= delta;
    assert(adv <= delta + 1) by (nonlinear_arith)
        requires adv <= segments + 1, segments <= delta;
    assert(512 * delta >= 512 * z) by (nonlinear_arith)
        requires z <= delta;
    assert(1024 * a >= 972 * a) by (nonlinear_arith);
    // 514*delta + 4226 <= 1024*delta  (510*delta >= 510*38 = 19380 >= 4226).
    assert(514 * delta + 4226 <= 1024 * delta) by (nonlinear_arith)
        requires delta >= 38;
    assert(after.steps() == ca + sa);
    assert(before.steps() == cb + sb);
    // Tight: ca+sa = cm+adv+sm <= (cb+512z+972a+4224) + (delta+1) + (sb+segments+1)
    //   <= cb+sb + 512delta + 972a + delta + segments + 4226
    //   <= cb+sb + 514*delta + 972a + 4226 <= cb+sb + 1024*delta + 972a.
    assert(ca + sa <= cb + sb + 1024 * delta + 972 * a);
    assert(ca + sa <= cb + sb + 1024 * delta + 1024 * a);
    assert((crate::work::C_CALL as nat) * (delta + w * h) == 1024 * (delta + a)) by (nonlinear_arith)
        requires (crate::work::C_CALL as nat) == 1024, a == w * h;
    assert((crate::work::C_CALL as nat) * delta == 1024 * delta) by (nonlinear_arith)
        requires (crate::work::C_CALL as nat) == 1024;
}

/// The position at which the frame data reader halts. It walks the in-frame
/// chunks from `p` (IDAT for a still/default frame, fdAT for an animation frame)
/// and stops at the first chunk that is not in-frame — the next fcTL, the IEND,
/// or a framing error. This is frame n's span endpoint `stop_n`: both the
/// reader's compressed input and its segment count lie inside `[p, stop_n)`.
pub open spec fn reader_stop(b: Seq<u8>, p: nat, fdat: bool) -> nat
    decreases b.len() - p,
{
    match model::reader_chunk(b, p, fdat) {
        None => p,
        Some(c) => {
            proof { model::reader_chunk_bounds(b, p, fdat); }
            reader_stop(b, c.next, fdat)
        },
    }
}

/// `reader_stop` lies in `[p, |b|]` for an in-bounds start.
pub proof fn reader_stop_bounds(b: Seq<u8>, p: nat, fdat: bool)
    requires p <= b.len(),
    ensures p <= reader_stop(b, p, fdat) <= b.len(),
    decreases b.len() - p,
{
    model::reader_chunk_bounds(b, p, fdat);
    match model::reader_chunk(b, p, fdat) {
        None => {},
        Some(c) => { reader_stop_bounds(b, c.next, fdat); },
    }
}

/// The tight Δ_n span relation. The reader's total compressed input
/// (`reader_bytes`) and twelve times its segment count (`reader_count`, ≥ 12
/// container bytes per chunk by L-SEG-PNG) both fit in the frame's OWN span
/// `[p, reader_stop)` — not merely the tail `[p, |b|)` that `model::reader_shape`
/// bounds them by. This tightness is what lets adjacent frame spans stay
/// disjoint so `Σ_n Δ_n ≤ |b|` in the step-3 sum. `reader_span` bounds the DATA
/// span `reader_stop − p` (p = frame_start): it supplies `z ≤ reader_stop − p`
/// and `12·seg_count ≤ reader_stop − p`. The CHARGED per-call span is the
/// fcTL-anchored `Δ_n = reader_stop − control_offset = 38 + (reader_stop − p)`
/// (p = control_offset + 38), which is ≥ 38 always and gives `z ≤ Δ_n`,
/// `12·seg_count ≤ Δ_n` with the slack per_call_image_fits's `Δ ≥ 38` needs.
pub proof fn reader_span(b: Seq<u8>, p: nat, fdat: bool)
    requires p <= b.len(),
    ensures
        model::reader_bytes(b, p, fdat).len() <= reader_stop(b, p, fdat) - p,
        12 * model::reader_count(b, p, fdat) <= reader_stop(b, p, fdat) - p,
        p <= reader_stop(b, p, fdat) <= b.len(),
    decreases b.len() - p,
{
    reader_stop_bounds(b, p, fdat);
    model::reader_chunk_bounds(b, p, fdat);
    match model::reader_chunk(b, p, fdat) {
        None => {},
        Some(c) => {
            model::reader_chunk_bounds(b, p, fdat);
            reader_stop_bounds(b, c.next, fdat);
            reader_span(b, c.next, fdat);
        },
    }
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

// ----------------------------------------------------------------------------
// Step 3 capstone: the T12 SUMMED work bound, by induction OVER THE CALL
// SEQUENCE, entirely outside the wf_p predicates (council Q-B ruling). These are
// pure spec/proof functions over abstract nat sequences; nothing in the crate
// imports this module, so adding them cannot perturb any existing proof's
// triggers or resource budget.
//
// The summed statement (THEOREMS.md:123):
//     steps(try_new) + Σ_n steps(call n) ≤ C_WORK·(|b| + R + N + P) + C_FIXED
// with C_WORK = 2·C_CALL = 2048 and C_FIXED = 64·C_CALL = 65536. Per THEOREMS.md:28
// `P` is the SUM of A_k over the frames whose data MFr inflates — the frame-area
// sum, NOT a byte span. The capstone composes four inputs:
//   • the per-call postcondition step 2 landed on `try_next`:
//       last_call_core + last_call_seg ≤ pending_call_bound = C_CALL·(Δ_n + A_n)
//     (`per_call_bound`), supplied here as the abstract hypothesis
//       call_steps[k] ≤ C_CALL·(delta[k] + area[k]);
//   • Σ_n Δ_n ≤ |b| by SPAN DISJOINTNESS (`delta_sum_disjoint_bounded`);
//   • Σ_n A_n ≤ P, holding when the sum runs over MFr's inflated frames (the
//     definition of P); the step-5 instantiation sums over ALL recorded frames
//     instead, which can exceed P — gap (b), OPEN (see step 5);
//   • the constructor charge steps(try_new) ≤ C_CALL·(|b| + R + N) + C_FIXED.
// C_WORK = 2·C_CALL absorbs the sum: C_CALL·(|b|+R+N) + C_CALL·(|b|+P) =
// C_CALL·(2|b|+R+N+P) ≤ 2·C_CALL·(|b|+R+N+P).
//
// CAVEAT (carried from step 2 and the frozen caveats): the LANDED per-call bound
// is C_CALL·(Δ_n + A_n) only. The canonical A_{n−1} (prior-frame disposal/
// restore) and N·[SavedAt=n] (Saved zero-fill) terms are SLACK — canvas/
// disposal/normalization work is recorded only into the `activity` ghost trace,
// never into the `work` counter. With the full canonical per-call bound each A_k
// would appear at most twice (A_n in call n, A_{n−1} in call n+1), giving Σ ≤ 2P;
// the landed bound charges each A_k exactly once, so over the INFLATED prefix
// `Σ area[k] ≤ P` (that restriction is gap (b), OPEN — see step 5; the sum over ALL
// recorded frames can exceed P). Either way C_WORK = 2·C_CALL closes the sum. These
// lemmas take `area` abstractly, so they cover whichever instrumentation supplies
// the per-call bound; the hypothesis `Σ area ≤ p` is discharged abstractly here.

/// Prefix sum of the first `n` entries of a nat sequence.
pub open spec fn seq_sum(s: Seq<nat>, n: nat) -> nat
    decreases n,
{
    if n == 0 { 0 } else { seq_sum(s, (n - 1) as nat) + s[(n - 1) as int] }
}

/// Σ_{k<n} call_steps[k] ≤ C_CALL·(Σδ + ΣA + Σprev + Σsaved) over the first n
/// entries, given the canonical per-call postcondition shape
/// `call_steps[k] ≤ C_CALL·(delta[k]+area[k]+prev[k]+saved[k])` (THEOREMS.md:123,
/// the four terms Δ_n, A_n, A_{n−1}, N·[SavedAt]) for every k < n. Straight
/// induction: the prefix sum of a pointwise-bounded sequence is bounded by the
/// prefix sum of the bounds, and C_CALL distributes.
pub proof fn call_steps_sum_bounded(
    call_steps: Seq<nat>, delta: Seq<nat>, area: Seq<nat>, prev: Seq<nat>, saved: Seq<nat>, n: nat,
)
    requires
        n <= call_steps.len(),
        n <= delta.len(),
        n <= area.len(),
        n <= prev.len(),
        n <= saved.len(),
        forall|k: int| 0 <= k < n ==>
            (#[trigger] call_steps[k]) <= (crate::work::C_CALL as nat) * (delta[k] + area[k] + prev[k] + saved[k]),
    ensures
        seq_sum(call_steps, n)
            <= (crate::work::C_CALL as nat)
                * (seq_sum(delta, n) + seq_sum(area, n) + seq_sum(prev, n) + seq_sum(saved, n)),
    decreases n,
{
    if n > 0 {
        let m = (n - 1) as nat;
        call_steps_sum_bounded(call_steps, delta, area, prev, saved, m);
        let c = crate::work::C_CALL as nat;
        assert(seq_sum(call_steps, n) == seq_sum(call_steps, m) + call_steps[m as int]);
        assert(seq_sum(delta, n) == seq_sum(delta, m) + delta[m as int]);
        assert(seq_sum(area, n) == seq_sum(area, m) + area[m as int]);
        assert(seq_sum(prev, n) == seq_sum(prev, m) + prev[m as int]);
        assert(seq_sum(saved, n) == seq_sum(saved, m) + saved[m as int]);
        // per-call hypothesis at k = m
        assert(call_steps[m as int] <= c * (delta[m as int] + area[m as int] + prev[m as int] + saved[m as int]));
        // C_CALL distributes over the split prefix sums.
        assert(c * (seq_sum(delta, m) + seq_sum(area, m) + seq_sum(prev, m) + seq_sum(saved, m))
            + c * (delta[m as int] + area[m as int] + prev[m as int] + saved[m as int])
            == c * (seq_sum(delta, n) + seq_sum(area, n) + seq_sum(prev, n) + seq_sum(saved, n))) by (nonlinear_arith)
            requires
                seq_sum(delta, n) == seq_sum(delta, m) + delta[m as int],
                seq_sum(area, n) == seq_sum(area, m) + area[m as int],
                seq_sum(prev, n) == seq_sum(prev, m) + prev[m as int],
                seq_sum(saved, n) == seq_sum(saved, m) + saved[m as int];
    }
}

/// σ_n input-span bound by SPAN DISJOINTNESS. Frame n's charged span is
/// [ctrl[n], stop[n]) with Δ_n = delta[n] = stop[n] − ctrl[n] (stated additively
/// as ctrl[k]+delta[k] == stop[k] to avoid truncated nat subtraction). Adjacent
/// spans are ordered and disjoint (stop[k] ≤ ctrl[k+1]: frame k's data ends at or
/// before frame k+1's fcTL). The inter-frame gaps ctrl[k+1] − stop[k] ≥ 0 drop
/// out of the sum, so Σ_{k<n} delta[k] + ctrl[0] ≤ stop[n−1], the final endpoint
/// (IEND). With stop[n−1] ≤ limit (= |b|) this gives Σ delta ≤ limit. A
/// zero-charge call simply repeats the boundary (ctrl[k] = stop[k], delta[k] = 0);
/// this is why cursor advances are NOT equated with Δ_n — the relation is carried
/// through ctrl/stop, not a monotone-cursor telescope.
pub proof fn delta_sum_disjoint_bounded(
    ctrl: Seq<nat>, stop: Seq<nat>, delta: Seq<nat>, n: nat, limit: nat,
)
    requires
        n <= ctrl.len(),
        n <= stop.len(),
        n <= delta.len(),
        forall|k: int| 0 <= k < n ==> #[trigger] ctrl[k] + delta[k] == stop[k],
        forall|k: int| 0 <= k && k + 1 < n ==> #[trigger] stop[k] <= ctrl[k + 1],
        n > 0 ==> stop[(n - 1) as int] <= limit,
    ensures
        n > 0 ==> seq_sum(delta, n) + ctrl[0] <= stop[(n - 1) as int],
        seq_sum(delta, n) <= limit,
    decreases n,
{
    if n > 0 {
        let m = (n - 1) as nat;
        assert(seq_sum(delta, n) == seq_sum(delta, m) + delta[m as int]);
        assert(ctrl[m as int] + delta[m as int] == stop[m as int]);
        if m == 0 {
            // n == 1: seq_sum(delta,1) + ctrl[0] = delta[0] + ctrl[0] = stop[0].
        } else {
            // Recurse on the prefix of length m, endpoint stop[m-1].
            delta_sum_disjoint_bounded(ctrl, stop, delta, m, stop[(m - 1) as int]);
            // IH: seq_sum(delta,m) + ctrl[0] <= stop[m-1]; disjointness: stop[m-1] <= ctrl[m].
            assert(stop[(m - 1) as int] <= ctrl[m as int]);
            // seq_sum(delta,n)+ctrl[0] = (seq_sum(delta,m)+ctrl[0]) + delta[m]
            //   <= stop[m-1] + delta[m] <= ctrl[m] + delta[m] = stop[m] = stop[n-1].
        }
    }
}

/// The T12 SUMMED work bound (THEOREMS.md:123), proved by induction over the call
/// sequence, entirely outside the wf_p predicates. `call_steps[k]` is call k's
/// recorded work (last_call_core + last_call_seg, the whole advance of its fresh
/// per-call counter); `delta[k] = Δ_k`, `area[k] = A_k`. Given the step-2 per-call
/// postcondition as the pointwise bound, the σ_n span bound `Σ delta ≤ bl` (= |b|,
/// from `delta_sum_disjoint_bounded`), the area sum `Σ area ≤ p` (abstract here; `p`
/// is the frozen `P` of THEOREMS.md:28 only when the sum runs over MFr's inflated
/// frames — gap (b), OPEN) and the constructor charge, the total fits
/// `C_WORK·(bl + r + nn + p) + C_FIXED` with C_WORK = 2·C_CALL.
pub proof fn summed_work_bound(
    call_steps: Seq<nat>, delta: Seq<nat>, area: Seq<nat>, prev: Seq<nat>, saved: Seq<nat>, n: nat,
    bl: nat, r: nat, nn: nat, p: nat, try_new_steps: nat,
)
    requires
        n <= call_steps.len(),
        n <= delta.len(),
        n <= area.len(),
        n <= prev.len(),
        n <= saved.len(),
        forall|k: int| 0 <= k < n ==>
            (#[trigger] call_steps[k]) <= (crate::work::C_CALL as nat) * (delta[k] + area[k] + prev[k] + saved[k]),
        seq_sum(delta, n) <= bl,
        seq_sum(area, n) <= p,
        // shifted areas ≤ P: Σ A_{k−1} ≤ Σ A_k ≤ P (each A_k appears ≤ twice).
        seq_sum(prev, n) <= p,
        // SavedAt indicator ≤ N: the `Saved` fill is charged on the single SavedAt call.
        seq_sum(saved, n) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (bl + r + nn) + (crate::work::C_FIXED as nat),
    ensures
        try_new_steps + seq_sum(call_steps, n)
            <= (crate::work::C_WORK as nat) * (bl + r + nn + p) + (crate::work::C_FIXED as nat),
{
    call_steps_sum_bounded(call_steps, delta, area, prev, saved, n);
    let c = crate::work::C_CALL as nat;
    assert((crate::work::C_WORK as nat) == 2 * c) by (compute);
    // Σ call_steps ≤ c·(Σδ + Σarea + Σprev + Σsaved) ≤ c·(bl + p + p + nn).
    assert(c * (seq_sum(delta, n) + seq_sum(area, n) + seq_sum(prev, n) + seq_sum(saved, n))
        <= c * (bl + p + p + nn)) by (nonlinear_arith)
        requires
            seq_sum(delta, n) <= bl,
            seq_sum(area, n) <= p,
            seq_sum(prev, n) <= p,
            seq_sum(saved, n) <= nn;
    // c·(bl+r+nn) + c·(bl+2p+nn) = c·(2bl+r+2nn+2p) ≤ 2c·(bl+r+nn+p) (since r ≤ 2r).
    assert(c * (bl + r + nn) + c * (bl + p + p + nn) <= 2 * c * (bl + r + nn + p)) by (nonlinear_arith);
    assert((crate::work::C_WORK as nat) * (bl + r + nn + p) == 2 * c * (bl + r + nn + p))
        by (nonlinear_arith)
        requires (crate::work::C_WORK as nat) == 2 * c;
}

// ----------------------------------------------------------------------------
// Step 4: INSTANTIATE the step-3 capstone over the iterator's actual finite call
// sequence — the concrete `doc.frames` of a completed walk (`transport::result`),
// NOT abstract nat sequences. Still entirely outside every wf_p predicate and in
// the zero-blast-radius sibling module; no stored numeric total, no new concrete
// field. The load-bearing new fact is `reader_stop_is_next_frame`: frame n's data
// reader halts exactly at the next fcTL (or IEND), so adjacent frame spans abut
// and `Σ Δ_n ≤ |b|` holds against the REAL document, discharging the step-3
// capstone's `Σ delta ≤ bl` hypothesis from the `frame_transport_model` ordering
// chain rather than assuming it.

/// Load-bearing span lemma. The frame-data reader (`reader_stop`, fdat path) walks
/// the in-frame chunks from `p` and halts at the first chunk that is NOT in-frame;
/// `next_frame` performs the same walk and reports where it lands. So whenever
/// `next_frame(b, p) = Some(q)` (the walk reaches an fcTL at `q`), the reader halts
/// at exactly that `q`. Proved by induction mirroring both walks on `model::frame`:
/// the in-frame chunk step is `reader_chunk_next_frame` (one chunk leaves
/// `next_frame` unchanged), the fcTL stop is the `Some(p)` base case. This is the
/// fact that turns the `linked` ordering chain into the step-3 disjointness
/// `stop[k] = ctrl[k+1]`.
pub proof fn reader_stop_is_next_frame(b: Seq<u8>, p: nat, q: nat)
    requires transport::next_frame(b, p) == Some(q),
    ensures reader_stop(b, p, true) == q,
    decreases b.len() - p,
{
    match model::frame(b, p) {
        Err(_) => { },
        Ok(c) => {
            if c.ty == seq![b'I', b'E', b'N', b'D'] {
            } else if c.ty == seq![b'f', b'c', b'T', b'L'] {
                // next_frame(b,p) == Some(p), so q == p; reader_chunk is None here,
                // so reader_stop(b,p,true) == p == q.
            } else {
                model::reader_chunk_bounds(b, p, true);
                assert(model::reader_chunk(b, p, true).is_some());
                transport::reader_chunk_next_frame(b, p, true);
                // next_frame(b, c.next) == next_frame(b, p) == Some(q).
                reader_stop_is_next_frame(b, c.next, q);
            }
        },
    }
}

/// The frame span charged to call `k`, stated as the ordered triple the step-3
/// capstone consumes: `ctrl[k]` = frame k's fcTL offset, `stop[k]` = where its data
/// reader halts, `delta[k]` = Δ_k = `stop[k] − ctrl[k]`.
pub open spec fn ctrl_seq(doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| doc.frames[k].control_offset)
}
pub open spec fn stop_seq(b: Seq<u8>, doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| reader_stop(b, transport::frame_start(b, doc.frames[k]), true))
}
/// The PHYSICAL span sequence, used for the disjointness sum `Σ ≤ |b|`. The
/// charged Δ_k (`per_call_delta`) is ≤ this pointwise (`charged_le_physical`), so
/// the charged sum is bounded by the physical sum.
pub open spec fn delta_seq(b: Seq<u8>, doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| physical_delta(b, doc.frames[k]))
}
/// The CHARGED span sequence Δ_k (`per_call_delta`, 0 for an IDAT frame), the
/// term the per-call budget uses.
pub open spec fn charged_delta_seq(b: Seq<u8>, doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| per_call_delta(b, doc.frames[k]))
}
/// The frame-area sequence A_k = w_k·h_k (THEOREMS.md:28). Its prefix sum is the
/// `P` contribution of the visited frames.
pub open spec fn area_seq(doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| frame_area(doc.frames[k]))
}
/// The preceding-frame-area sequence A_{k−1} (A_{−1} = 0, THEOREMS.md:123).
pub open spec fn prev_seq(doc: m::Doc) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| prev_area(doc, k as nat))
}
/// The `Saved`-fill sequence N·[is_saved_at(k)] (THEOREMS.md:123).
pub open spec fn saved_seq(b: Seq<u8>, doc: m::Doc, pol: Policy) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| saved_fill(b, doc, pol, k as nat))
}
/// The per-call BUDGET sequence `per_call_bound(b, doc, pol, k)`.
pub open spec fn per_call_bound_seq(b: Seq<u8>, doc: m::Doc, pol: Policy) -> Seq<nat> {
    Seq::new(doc.frames.len(), |k: int| per_call_bound(b, doc, pol, k as nat))
}

/// Index the per-call budget sequence: `per_call_bound_seq[k] == per_call_bound(k)`
/// for `k < |doc.frames|`. Lets callers keep `per_call_bound_seq`/`per_call_bound`
/// opaque in their own proof scope and recover the one entry they charge.
pub proof fn per_call_bound_seq_index(b: Seq<u8>, doc: m::Doc, pol: Policy, k: nat)
    requires k < doc.frames.len(),
    ensures per_call_bound_seq(b, doc, pol)[k as int] == per_call_bound(b, doc, pol, k),
{}

/// `Σ_{k<n} Δ_k ≤ Σ_{k<n} physical_delta_k`: the charged span never exceeds the
/// physical span pointwise (`charged_le_physical`), so the prefix sums are ordered.
pub proof fn charged_sum_le_physical(b: Seq<u8>, doc: m::Doc, n: nat)
    requires n <= doc.frames.len(),
    ensures seq_sum(charged_delta_seq(b, doc), n) <= seq_sum(delta_seq(b, doc), n),
    decreases n,
{
    if n > 0 {
        let m = (n - 1) as nat;
        charged_sum_le_physical(b, doc, m);
        charged_le_physical(b, doc.frames[m as int]);
        assert(charged_delta_seq(b, doc)[m as int] == per_call_delta(b, doc.frames[m as int]));
        assert(delta_seq(b, doc)[m as int] == physical_delta(b, doc.frames[m as int]));
    }
}

/// `Σ_{k<n} A_{k−1} = Σ_{k<n−1} A_k` (the prev prefix is the area prefix shifted
/// down one index): `prev_seq[k] = A_{k−1}` (0 at k=0) and `area_seq[k−1] = A_{k−1}`,
/// so the two prefix sums telescope to the same value over `[0, n−1)`.
pub proof fn prev_sum_eq_area_shift(doc: m::Doc, n: nat)
    requires n <= doc.frames.len(),
    ensures seq_sum(prev_seq(doc), n) == if n == 0 { 0nat } else { seq_sum(area_seq(doc), (n - 1) as nat) },
    decreases n,
{
    if n > 0 {
        let m = (n - 1) as nat;
        prev_sum_eq_area_shift(doc, m);
        assert(seq_sum(prev_seq(doc), n) == seq_sum(prev_seq(doc), m) + prev_seq(doc)[m as int]);
        if m == 0 {
            assert(prev_seq(doc)[m as int] == 0);
        } else {
            // prev_seq[m] = A_{m−1} = area_seq[m−1]; IH: prev_sum(m) = area_sum(m−1).
            assert(prev_seq(doc)[m as int] == area_seq(doc)[(m - 1) as int]);
            assert(seq_sum(area_seq(doc), m) == seq_sum(area_seq(doc), (m - 1) as nat) + area_seq(doc)[(m - 1) as int]);
        }
    }
}

/// `Σ_{k<n} A_{k−1} ≤ Σ_{k<n} A_k` (shifted areas ≤ P): the prev prefix equals the
/// area prefix over `[0, n−1)` (`prev_sum_eq_area_shift`), which is ≤ the area
/// prefix over `[0, n)` because the dropped term `A_{n−1} ≥ 0`.
pub proof fn prev_sum_le_area(doc: m::Doc, n: nat)
    requires n <= doc.frames.len(),
    ensures seq_sum(prev_seq(doc), n) <= seq_sum(area_seq(doc), n),
{
    prev_sum_eq_area_shift(doc, n);
    if n > 0 {
        assert(seq_sum(area_seq(doc), n) == seq_sum(area_seq(doc), (n - 1) as nat) + area_seq(doc)[(n - 1) as int]);
    }
}

/// `Σ_{k<n} N·[is_saved_at(k)] ≤ N`: `is_saved_at` holds for at most one `k`
/// (`saved_at_unique`), so the `Saved`-fill sequence has at most one nonzero
/// entry, each equal to N; summed it is ≤ N.
pub proof fn saved_sum_le_canvas(b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat)
    requires n <= doc.frames.len(),
    ensures seq_sum(saved_seq(b, doc, pol), n) <= canvas_area(doc),
    decreases n,
{
    if n > 0 {
        let m = (n - 1) as nat;
        assert(seq_sum(saved_seq(b, doc, pol), n) == seq_sum(saved_seq(b, doc, pol), m) + saved_seq(b, doc, pol)[m as int]);
        if idm::is_saved_at(b, doc, pol, m) {
            // No earlier k < m is a SavedAt (uniqueness), so the prefix sum is 0.
            assert(seq_sum(saved_seq(b, doc, pol), m) == 0) by {
                saved_prefix_zero(b, doc, pol, m);
            }
            assert(saved_seq(b, doc, pol)[m as int] == canvas_area(doc));
        } else {
            saved_sum_le_canvas(b, doc, pol, m);
            assert(saved_seq(b, doc, pol)[m as int] == 0);
        }
    }
}

/// If no `k < n` is a `SavedAt`, every `Saved`-fill entry below `n` is 0, so the
/// prefix sum is 0.
pub proof fn saved_zero_prefix(b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat)
    requires forall|j: nat| j < n ==> !idm::is_saved_at(b, doc, pol, j), n <= doc.frames.len(),
    ensures seq_sum(saved_seq(b, doc, pol), n) == 0,
    decreases n,
{
    if n > 0 {
        let j = (n - 1) as nat;
        assert(seq_sum(saved_seq(b, doc, pol), n) == seq_sum(saved_seq(b, doc, pol), j) + saved_seq(b, doc, pol)[j as int]);
        assert(!idm::is_saved_at(b, doc, pol, j));
        assert(saved_seq(b, doc, pol)[j as int] == 0);
        saved_zero_prefix(b, doc, pol, j);
    }
}

/// If `is_saved_at(b,doc,pol,m)` holds, every earlier `k < m` is not a `SavedAt`
/// (uniqueness, `saved_at_unique`), so the prefix sum below `m` is 0.
pub proof fn saved_prefix_zero(b: Seq<u8>, doc: m::Doc, pol: Policy, m: nat)
    requires idm::is_saved_at(b, doc, pol, m), m <= doc.frames.len(),
    ensures seq_sum(saved_seq(b, doc, pol), m) == 0,
{
    assert forall|j: nat| j < m implies !idm::is_saved_at(b, doc, pol, j) by {
        if idm::is_saved_at(b, doc, pol, j) {
            idm::saved_at_unique(b, doc, pol, m, j);
        }
    }
    saved_zero_prefix(b, doc, pol, m);
}

/// Per-call span shape, from the walk invariant `result`: a validated fcTL site is
/// 38 bytes (`frame_start_offset`), the reader cannot halt before its own data
/// start (`reader_stop_bounds`), so `ctrl[k] + Δ_k = stop[k]` additively (no
/// truncated subtraction) and `stop[k] ≤ |b|`.
pub proof fn per_call_span_shape(b: Seq<u8>, doc: m::Doc, root: nat, k: nat)
    requires transport::result(b, doc, root), k < doc.frames.len(),
    ensures
        doc.frames[k as int].control_offset + physical_delta(b, doc.frames[k as int])
            == reader_stop(b, transport::frame_start(b, doc.frames[k as int]), true),
        reader_stop(b, transport::frame_start(b, doc.frames[k as int]), true) <= b.len(),
{
    let fr = doc.frames[k as int];
    assert(transport::valid_site(b, fr));
    transport::frame_start_offset(b, fr);
    // valid_site ⇒ frame(b, control_offset) = Ok(c), c.len = 26, so
    // c.next = control_offset + 38 ≤ |b|; frame_start(b,fr) = c.next.
    assert(transport::frame_start(b, fr) <= b.len());
    reader_stop_bounds(b, transport::frame_start(b, fr), true);
    // reader_stop ≥ frame_start = control_offset + 38 ≥ control_offset, so the
    // nat subtraction in per_call_delta is exact.
}

/// Span disjointness, the step-3 load-bearing hypothesis, discharged from the
/// `frame_transport_model` ordering chain. `result` ⇒ `linked`, whose per-frame
/// clause gives `next_frame(b, frame_start(b, frames[k])) = Some(frames[k+1]
/// .control_offset)`; `reader_stop_is_next_frame` turns that into the exact
/// `stop[k] = ctrl[k+1]`.
pub proof fn per_call_span_disjoint(b: Seq<u8>, doc: m::Doc, root: nat, k: nat)
    requires transport::result(b, doc, root), k + 1 < doc.frames.len(),
    ensures
        reader_stop(b, transport::frame_start(b, doc.frames[k as int]), true)
            == doc.frames[(k + 1) as int].control_offset,
{
    assert(transport::linked(b, doc.frames, root, b.len()));
    // linked's forall at i = k+1.
    assert(transport::next_frame(b, transport::frame_start(b, doc.frames[k as int]))
        == Some(doc.frames[(k + 1) as int].control_offset));
    reader_stop_is_next_frame(b, transport::frame_start(b, doc.frames[k as int]),
        doc.frames[(k + 1) as int].control_offset);
}

/// Σ Δ_n ≤ |b| over the REAL document frames (checkpoint 2). Builds the ctrl/stop/
/// delta sequences from `doc.frames`, discharges the three step-3 disjointness
/// hypotheses pointwise via `per_call_span_shape`/`per_call_span_disjoint`, and
/// feeds `delta_sum_disjoint_bounded` with `limit = |b|`.
pub proof fn delta_sum_le_input(b: Seq<u8>, doc: m::Doc, root: nat, n: nat)
    requires transport::result(b, doc, root), n <= doc.frames.len(),
    ensures seq_sum(delta_seq(b, doc), n) <= b.len(),
{
    let ctrl = ctrl_seq(doc);
    let stop = stop_seq(b, doc);
    let delta = delta_seq(b, doc);
    assert forall|k: int| 0 <= k < n implies
        #[trigger] ctrl[k] + delta[k] == stop[k] by {
        per_call_span_shape(b, doc, root, k as nat);
    }
    assert forall|k: int| 0 <= k && k + 1 < n implies
        #[trigger] stop[k] <= ctrl[k + 1] by {
        per_call_span_disjoint(b, doc, root, k as nat);
    }
    if n > 0 {
        per_call_span_shape(b, doc, root, (n - 1) as nat);
    }
    delta_sum_disjoint_bounded(ctrl, stop, delta, n, b.len());
}

/// Step 4 capstone: the T12 SUMMED work bound over the iterator's actual finite
/// call sequence. `call_steps[k]` is call k's recorded work; the hypothesis
/// `call_steps[k] ≤ per_call_bound(b, frames[k])` is EXACTLY the per-call
/// postcondition step 2 landed on public `try_next`
/// (`last_call_core()+last_call_seg() ≤ pending_call_bound()`). This lemma
/// discharges the step-3 capstone's `Σ delta ≤ |b|` from the real document
/// (`delta_sum_le_input`), identifies `per_call_bound` with `C_CALL·(Δ_k + A_k)`,
/// and feeds `summed_work_bound`, yielding
///     try_new_steps + Σ_{k<n} call_steps[k]
///         ≤ C_WORK·(|b| + R + N + P) + C_FIXED
/// with `P` any upper bound on `Σ_{k<n} A_k` (the frozen `P`, THEOREMS.md:28, is
/// such a bound only when the sum is restricted to `MFr`'s inflated frames — gap
/// (b), OPEN) and the constructor charge `try_new_steps ≤ C_CALL·(|b|+R+N)+C_FIXED`.
///
/// GAP (honest): this consumes `call_steps` abstractly with the per-call bound as
/// hypothesis, so it bounds whatever actual per-call works a caller supplies; it
/// does NOT itself construct that `call_steps` sequence from the iterator's ghost
/// history (that needs a ghost call trace on the iterator — deliberately not added,
/// to avoid any wf_p numeric total). Likewise `p` is an abstract upper bound on
/// `Σ A_k`; identifying it with the model's `P = Σ_{MFr} A_k` is a model-level step.
pub proof fn summed_work_bound_doc(
    b: Seq<u8>, doc: m::Doc, root: nat, pol: Policy, n: nat,
    call_steps: Seq<nat>, r: nat, nn: nat, p: nat, try_new_steps: nat,
)
    requires
        transport::result(b, doc, root),
        n <= doc.frames.len(),
        n <= call_steps.len(),
        forall|k: int| 0 <= k < n ==>
            (#[trigger] call_steps[k]) <= per_call_bound(b, doc, pol, k as nat),
        seq_sum(area_seq(doc), n) <= p,
        canvas_area(doc) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
    ensures
        try_new_steps + seq_sum(call_steps, n)
            <= (crate::work::C_WORK as nat) * (b.len() + r + nn + p) + (crate::work::C_FIXED as nat),
{
    let cdelta = charged_delta_seq(b, doc);
    let area = area_seq(doc);
    let prev = prev_seq(doc);
    let saved = saved_seq(b, doc, pol);
    // Σ charged Δ ≤ Σ physical Δ ≤ |b| (disjointness).
    delta_sum_le_input(b, doc, root, n);
    charged_sum_le_physical(b, doc, n);
    assert(seq_sum(cdelta, n) <= b.len());
    // Σ A_{k−1} ≤ Σ A_k ≤ p; Σ N·[saved] ≤ N ≤ nn.
    prev_sum_le_area(doc, n);
    saved_sum_le_canvas(b, doc, pol, n);
    assert(seq_sum(prev, n) <= p);
    assert(seq_sum(saved, n) <= nn);
    // per_call_bound(b, doc, pol, k) == C_CALL·(Δ_k + A_k + A_{k−1} + N·[saved]).
    assert forall|k: int| 0 <= k < n implies
        (#[trigger] call_steps[k]) <= (crate::work::C_CALL as nat) * (cdelta[k] + area[k] + prev[k] + saved[k]) by {
        assert(cdelta[k] == per_call_delta(b, doc.frames[k]));
        assert(area[k] == frame_area(doc.frames[k]));
        assert(prev[k] == prev_area(doc, k as nat));
        assert(saved[k] == saved_fill(b, doc, pol, k as nat));
        assert(per_call_bound(b, doc, pol, k as nat)
            == (crate::work::C_CALL as nat) * (cdelta[k] + area[k] + prev[k] + saved[k]));
    }
    summed_work_bound(call_steps, cdelta, area, prev, saved, n, b.len(), r, nn, p, try_new_steps);
}

// ----------------------------------------------------------------------------
// Step 5: discharge step 4's abstract hypotheses internally where it can be done
// SOUNDLY, via the preferred route (council Q-B: sum outside wf_p), in this
// zero-blast-radius sibling module. No new iterator field, no wf_p predicate
// touched, no frozen constant changed — see the LEDGER step-5 entry.
//
//   Gap (b) is OPEN. The step-5 capstone states the summed bound with
//     `area_total(doc)`, the frame-area sum over ALL `doc.frames`. This is NOT the
//     frozen `P = Σ_{MFr} A_k` (THEOREMS.md:28) and is not in general `≤ P`: `P`
//     sums only over the frames whose data `MFr` inflates. `MFr`'s `suffix`
//     recursion (`iterator_data_model`, lines 26-38) recurses only on `Some(Ok(_))`
//     and stops at the first frame whose data fails, so for an animated stream with
//     a mid-stream frame-data error the frames recorded after the failure are in
//     `doc.frames` (and in `area_total`) but not in `P`, giving `area_total > P`
//     (counterexample in `area_total`). Note the earlier claim that an animated
//     stream inflates EVERY `k < count(doc) = |doc.frames|` was the false step: a
//     constructor can succeed with a frame recorded whose data later fails to
//     inflate. Tying the area sum to `P` needs the reachability facts — a `Policy`,
//     and `iterator_data_model`'s `suffix`/`reached`/`End` — that this structural
//     lemma, which takes only `transport::result`, does not have. Closing it means
//     restricting the area sum to the inflated prefix `[0, reached)` (where
//     `reached` is `MFr`'s inflated-frame count, the failing frame included) and
//     proving `seq_sum(area_seq(doc), reached) == P`; the frames past `reached` have
//     `A_n = 0` (THEOREMS.md:123) and their fused calls cost 0, so they drop from
//     both sides. Not done this session — see the LEDGER step-5 entry.
//
//   Gap (a): make `call_steps` concrete as a pure function of the document WITHOUT a
//     stored total. `per_call_bound_seq(b, doc)` is the per-call BUDGET frame-
//     function `k ↦ per_call_bound(b, doc.frames[k])`. Summing it discharges the
//     capstone's per-call hypothesis by reflexivity. The tie to an actual run's
//     recorded work is termwise and covers INDEXED frame calls only: the public
//     `try_next` postcondition `last_call_core()+last_call_seg() ≤
//     pending_call_bound()` holds UNCONDITIONALLY (M4 removed the earlier
//     `frame_index().is_some()` guard). For a non-animated `Kind::Single` call
//     `frame_index()==None`, so `pending_call_bound()==0` and that bound exports the
//     Single call's zero recorded work at the public boundary; its `A_0 = N` charge
//     is carried by the constructor `N` term in the M4 non-animated summed clause
//     (`summed_work_bound_single`, P=N), not as a per-call budget entry here. No
//     ghost call trace is introduced, so no numeric total enters any wf_p predicate.

/// Prefix sums over a nat sequence are monotone in the prefix length: every entry
/// is a `nat` (≥ 0), so extending the prefix can only add non-negative terms.
pub proof fn seq_sum_monotone(s: Seq<nat>, n: nat, mm: nat)
    requires n <= mm,
    ensures seq_sum(s, n) <= seq_sum(s, mm),
    decreases mm,
{
    if mm > n {
        seq_sum_monotone(s, n, (mm - 1) as nat);
        // seq_sum(s, mm) == seq_sum(s, mm-1) + s[mm-1] >= seq_sum(s, mm-1) >= seq_sum(s, n).
        assert(seq_sum(s, mm) == seq_sum(s, (mm - 1) as nat) + s[(mm - 1) as int]);
    }
}

/// The frame-area sum over ALL of `doc.frames`: `Σ_{k<|doc.frames|} w_k·h_k`.
///
/// This is NOT in general `≤` the frozen `P = Σ_{MFr} A_k` (THEOREMS.md:28), which
/// sums `A_k` only over the frames whose data `MFr` actually inflates. `MFr`'s
/// `suffix` recursion (`iterator_data_model`) recurses only on `Some(Ok(_))` and
/// stops at the first frame whose data fails: it inflates frames `0..f` and the
/// failing frame `f` (its inflation is attempted), then stops, so `P = Σ_{k≤f} A_k`.
/// Every frame recorded after `f` is still in `doc.frames` — the walk records a
/// frame from its fcTL before its data is read — so it is counted here but not in
/// `P`. Counterexample: an animated stream with a valid default IDAT and two
/// structurally valid fdAT frames whose frame 0 has invalid zlib data has
/// `doc.frames.len() == 2` and `area_total = A_0 + A_1`, while `MFr` inflates only
/// frame 0, so `P = A_0`: `area_total > P`. Tying this sum to `P` therefore needs
/// the reachability facts (a `Policy`, and `iterator_data_model`'s
/// `suffix`/`reached`/`End`) that this structural lemma does not take. GAP (b) is
/// OPEN; see the step-5 header comment and the LEDGER step-5 entry.
pub open spec fn area_total(doc: m::Doc) -> nat {
    seq_sum(area_seq(doc), doc.frames.len())
}

/// The area prefix of the first `n` recorded frames never exceeds the full
/// frame-area sum. Direct prefix-sum monotonicity. This lets `summed_work_bound_doc`
/// be instantiated with `p = area_total(doc)`, giving the summed bound stated with
/// `area_total` — NOT with the frozen `P`, which `area_total` over-counts when the
/// first frame-data error occurs before the last recorded frame (see `area_total`).
/// Gap (b) is OPEN.
pub proof fn area_prefix_le_total(doc: m::Doc, n: nat)
    requires n <= doc.frames.len(),
    ensures seq_sum(area_seq(doc), n) <= area_total(doc),
{
    seq_sum_monotone(area_seq(doc), n, doc.frames.len());
}

/// The per-call BUDGET frame-function over a document prefix — NOT a trace of an
/// actual run: `call_steps[k] = per_call_bound(b, doc.frames[k]) = C_CALL·(Δ_k +
/// A_k)`, a budget sum over `doc.frames` taken OUTSIDE every wf_p predicate
/// (council Q-B).
///
/// The tie from this budget to actual recorded work is termwise and holds only for
/// INDEXED frame calls. `try_next`'s public postcondition
/// `last_call_core()+last_call_seg() ≤ pending_call_bound()` now holds
/// UNCONDITIONALLY (M4 removed the `old(self).frame_index().is_some()` guard). A
/// successful non-animated `Kind::Single` call has `index() == None`
/// (`FrameState::index`), so `pending_call_bound()==0` and the public bound gives it
/// a zero-charge guarantee directly — it is still tied to no entry in THIS budget
/// sequence; its `A_0 = N` charge rides the still/constructor `nn = N` term in the
/// M4 non-animated summed clause, handled separately, not a per-call budget entry.
/// So summing this sequence bounds the recorded work of the indexed animation calls,
/// not a mechanized full run.
/// Step-5 capstone: the T12 SUMMED BUDGET bound over a document prefix. Given the
/// `frame_transport_model` ordering invariant `result(b, doc, root)`, a prefix
/// length `n ≤ |doc.frames|`, and the constructor charge, it proves
///
///     try_new_steps + Σ_{k<n} per_call_bound(b, doc.frames[k])
///         ≤ C_WORK·(|b| + R + N + area_total(doc)) + C_FIXED
///
/// This is the bound stated with `area_total(doc)`, the frame-area sum over ALL
/// `doc.frames`. It does NOT claim `area_total(doc) ≤ P` and does NOT imply the
/// frozen `C_WORK·(|b|+R+N+P)+C_FIXED`: `area_total` over-counts `P` when the first
/// frame-data error occurs before the last recorded frame (see `area_total` for the
/// counterexample).
/// GAP (b) is OPEN — tying the area sum to the frozen `P` needs the reachability
/// facts (`Policy`, `iterator_data_model::suffix`/`reached`) that this structural
/// lemma, taking only `transport::result`, does not have.
///
/// The per-call summand `per_call_bound(b, doc.frames[k])` is the budget step-2
/// landed on public `try_next` (png.rs:2047), whose termwise tie to actual recorded
/// work holds only for INDEXED frame calls (`frame_index().is_some()`); see
/// `per_call_bound_seq`. So this bounds the summed budget of the indexed animation
/// calls, not a mechanized Σ over an actual full run. `call_steps` is instantiated
/// with `per_call_bound_seq` (per-call hypothesis by reflexivity) and `p =
/// area_total(doc)` (via `area_prefix_le_total`).
pub proof fn summed_work_bound_frames(
    b: Seq<u8>, doc: m::Doc, root: nat, pol: Policy, n: nat, r: nat, nn: nat, try_new_steps: nat,
)
    requires
        transport::result(b, doc, root),
        n <= doc.frames.len(),
        canvas_area(doc) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
    ensures
        try_new_steps + seq_sum(per_call_bound_seq(b, doc, pol), n)
            <= (crate::work::C_WORK as nat) * (b.len() + r + nn + area_total(doc))
                + (crate::work::C_FIXED as nat),
{
    let call_steps = per_call_bound_seq(b, doc, pol);
    area_prefix_le_total(doc, n);
    assert forall|k: int| 0 <= k < n implies
        (#[trigger] call_steps[k]) <= per_call_bound(b, doc, pol, k as nat) by {
        assert(call_steps[k] == per_call_bound(b, doc, pol, k as nat));
    }
    summed_work_bound_doc(b, doc, root, pol, n, call_steps, r, nn, area_total(doc), try_new_steps);
}

// ----------------------------------------------------------------------------
// Step 5 fix — gap (b): tie the area sum to the FROZEN P (THEOREMS.md:28), in the
// SUCCESSFUL-CONSTRUCTOR ANIMATED domain only. The other MFr domains are accounted
// separately below; no unqualified exact-P claim is made.
//
// THEOREMS.md:28 defines `P` as `Σ A_k over the frames whose data MFr inflates`.
// MFr inflates a frame's data only AFTER its CONSTRUCTOR GATE succeeds: the walk
// (`MWF_p`) completes AND the default image's data inflates (T10 precedence: the
// default IDAT is decoded before any fdAT frame). `MFr_data_p` (iterator_data_model
// lines 294-307) makes this explicit — a walk error, a default-image `Some(Err)` or
// a default-image `None` all yield `ConstructorError`/`OutsideDomain` BEFORE the
// `suffix` walk is entered, so MFr inflates NO animation frame and `P = 0`.
//
// Only once the gate succeeds does MFr enter `suffix(b, doc, p, 0)`
// (`iterator_data_model` lines 26-38), its per-frame reachability: it recurses only
// on `Some(Ok(_))`, so it inflates the success frames `0..f` AND the first frame `f`
// whose data fails to inflate (`Some(Err)`: inflation was ATTEMPTED), then stops. A
// `None` stop (`End::OutsideDomain`) ends the walk and the frames recorded after it
// are NOT inflated. Hence, IN THE GATE-SUCCESS DOMAIN, the inflated-frame count is
//     reached = suffix(0).frames + [suffix(0).end is Format]
// and the frozen `P = Σ_{k < reached} A_k`. `area_total(doc)` (the sum over ALL
// recorded `doc.frames`) over-counts this `P` by exactly the frames recorded after
// the first data error — that is gap (b). Summing only over `reached` drops them,
// matching THEOREMS.md:123's "A_n = 0 for a frame not reached and fused calls cost
// 0, so they drop from both the work sum and P": a fused post-`reached` call
// records 0 actual steps, so the actual total over the whole call sequence equals
// the total over the `reached` prefix, which the summed BUDGET over `reached`
// bounds.
//
// The CONSTRUCTOR GATE is why `reached_count`/`frozen_p`, which are read off
// `suffix` and do NOT themselves consult the default-image success, equal the real
// `P` ONLY in the gate-success domain. `suffix` walks the fdAT frames from index 0
// regardless of the default image; so on a structurally-valid animated stream with a
// CORRUPT DEFAULT IDAT and valid fdAT frames, `frozen_p > 0` while MFr's real `P = 0`
// (it returned `ConstructorError`). The capstone below therefore REQUIRES
// `idm::from_walk` AND `idm::default_success`; the correspondence
// (`frozen_p_is_mfr_inflated`) ties `frozen_p` to MFr's inflated frames through the
// `canonical_saved_at` bridge (iterator_data_model lines 317-324) only in that
// domain. The constructor-failure domain is handled by
// `summed_work_bound_constructor_failure`: `P = 0`, and the whole public cost is the
// constructor charge `steps(try_new) ≤ C_CALL·(|b|+R+N)+C_FIXED` — no animation
// capstone there.
//
// The `None`/`OutsideDomain` stop (THEOREMS.md:28 "frames whose data is inflated"):
// `frame_data` is `None` either because no stream could be extracted
// (`document_model::frame_stream` = None) OR because inflate itself reported
// `OutsideDomain` on an extracted stream (`raster_model::data` lines 136-143, the
// `InflateStatus::OutsideDomain` arm returns `None` AFTER extraction). Either way the
// frame yields no modeled success-or-error, so it is not among MFr's inflated frames
// and adds nothing to `P` — and `OutsideDomain` is the not-a-reachable-domain marker
// (THEOREMS.md:32), never a public terminal in T-ITER. The earlier "no stream
// extracted" rationale was wrong (extraction can precede an `OutsideDomain`); the
// conclusion (adds nothing to `P`) is unchanged and unambiguous. No council ambiguity.
//
// Scope: the exact-P capstone covers the ANIMATED case (`doc.actl.is_some()`), where
// `count(doc) == doc.frames.len()` so MFr's frame indices are exactly `area_seq`/
// `per_call_bound_seq`'s indices, and where gap (b) lives (the counterexample is an
// animated stream with a mid-stream data error), AND the constructor gate succeeds.
// The empty-acTL stream (`actl.is_some()`, no frames) is the degenerate sub-case:
// `reached_count = 0`, `frozen_p = 0`, empty call sum. A NON-ANIMATED stream's single
// default frame carries area N on the constructor `nn = N` term, with no
// `per_call_bound_seq` entry (its `Step::Single` call has `frame_index() == None`, so
// step-2's per-call postcondition does not reach it): that domain is OPEN/out of
// scope here (see the step-5 header above). All pure spec/proof in this sibling
// module; the step-5 lemmas are not imported — adding them is a local obligation.

/// The `suffix`-reached frame count from `start`: the success prefix
/// `suffix(start).frames`, plus one when the walk stopped on an ATTEMPTED failing
/// frame (`End::Format`); an `End::OutsideDomain`/`End::Iend` stop adds nothing.
/// This equals MFr's inflated-frame count only once the CONSTRUCTOR GATE has
/// succeeded (`default_success`); `suffix` does not itself consult the default-image
/// success (see the step-5-fix header and `frozen_p_is_mfr_inflated`).
pub open spec fn reached_from(b: Seq<u8>, doc: m::Doc, p: Policy, start: nat) -> nat {
    let proj = idm::suffix(b, doc, p, start);
    match proj.end {
        idm::End::Format(_) => (proj.frames + 1) as nat,
        _ => proj.frames,
    }
}

/// The `suffix`-reached frame count from index 0 — the number of frames MFr inflates
/// (THEOREMS.md:28), the attempted failing frame included and the frames recorded
/// after it excluded, WHEN the constructor gate has succeeded (`default_success`);
/// outside that domain MFr inflates nothing and this over-counts (see
/// `frozen_p_is_mfr_inflated`).
pub open spec fn reached_count(b: Seq<u8>, doc: m::Doc, p: Policy) -> nat {
    reached_from(b, doc, p, 0)
}

/// The area-sequence prefix sum over the `suffix`-reached frame count,
/// `Σ_{k < reached_count} A_k`. In the SUCCESSFUL-CONSTRUCTOR domain
/// (`from_walk ∧ default_success`) this is the frozen `P = Σ A_k over frames MFr
/// inflates` (THEOREMS.md:28): `p_correspondence` proves it equals the structural
/// `p_inflated_from(0)`, and `frozen_p_is_mfr_inflated` ties that to MFr's actual
/// inflated frames via `canonical_saved_at`. Outside that domain MFr inflates no
/// frame (`P = 0`) and this over-counts; the capstone that labels it `P` requires
/// the gate.
pub open spec fn frozen_p(b: Seq<u8>, doc: m::Doc, p: Policy) -> nat {
    seq_sum(area_seq(doc), reached_count(b, doc, p))
}

/// `Σ A_k over the frames `suffix` inflates`, written as the suffix-mirroring
/// recursion itself: add `A_k` across the `Some(Ok)` success frames and the one
/// `Some(Err)` attempted frame, stop at `None` or past `count`. A `None` stop is
/// `frame_data = None` — no stream extracted (`frame_stream` = None) OR inflate
/// reporting `OutsideDomain` on an extracted stream (`raster_model::data`:136-143);
/// either way nothing modeled is produced, so it adds nothing. In the
/// successful-constructor domain this is THEOREMS.md:28's `P` read off
/// `iterator_data_model::suffix` directly; `p_correspondence` proves it equals the
/// prefix-sum form `frozen_p`.
pub open spec fn p_inflated_from(b: Seq<u8>, doc: m::Doc, p: Policy, start: nat) -> nat
    decreases idm::count(doc) - start,
{
    if start >= idm::count(doc) {
        0
    } else {
        match idm::frame_data(b, doc, p, start) {
            Some(Ok(_)) => (doc.frames[start as int].width as nat) * (doc.frames[start as int].height as nat)
                + p_inflated_from(b, doc, p, (start + 1) as nat),
            Some(Err(_)) => (doc.frames[start as int].width as nat) * (doc.frames[start as int].height as nat),
            None => 0,
        }
    }
}

/// `reached ≤ count(doc)`: the success prefix is `≤ count` (`summary_bounds`), and
/// an attempted failing frame (`End::Format`) sits strictly below `count`, so the
/// `+1` stays `≤ count`. Needed so the `area_seq`/`per_call_bound_seq` prefix of
/// length `reached` stays in bounds.
pub proof fn reached_le_count(b: Seq<u8>, doc: m::Doc, p: Policy, start: nat)
    requires start <= idm::count(doc),
    ensures reached_from(b, doc, p, start) <= idm::count(doc),
    decreases idm::count(doc) - start,
{
    idm::suffix_step(b, doc, p, start);
    idm::summary_bounds(b, doc, p, start);
    if start < idm::count(doc) {
        match idm::frame_data(b, doc, p, start) {
            Some(Ok(_)) => {
                assert(idm::suffix(b, doc, p, start) == idm::suffix(b, doc, p, (start + 1) as nat));
                reached_le_count(b, doc, p, (start + 1) as nat);
            },
            _ => {},
        }
    }
}

/// Correspondence core: `Σ_{k<reached_from(start)} A_k == Σ_{k<start} A_k +
/// p_inflated_from(start)`. Suffix-mirroring induction: a `Some(Ok)` frame adds its
/// `A_start` and recurses with `suffix(start) == suffix(start+1)`, so
/// `reached_from` is unchanged; a `Some(Err)` frame adds `A_start` and lands
/// `reached_from(start) = start+1`; a `None` adds nothing with `reached_from(start)
/// = start`. `doc.actl.is_some()` gives `count == |doc.frames|`, so every index
/// `< reached_from ≤ count` is a valid `area_seq` index.
pub proof fn p_struct_prefix(b: Seq<u8>, doc: m::Doc, p: Policy, start: nat)
    requires doc.actl.is_some(), start <= idm::count(doc),
    ensures seq_sum(area_seq(doc), reached_from(b, doc, p, start))
        == seq_sum(area_seq(doc), start) + p_inflated_from(b, doc, p, start),
    decreases idm::count(doc) - start,
{
    reveal_with_fuel(p_inflated_from, 2);
    let n = idm::count(doc);
    assert(n == doc.frames.len());
    idm::suffix_step(b, doc, p, start);
    idm::summary_bounds(b, doc, p, start);
    if start < n {
        assert(area_seq(doc)[start as int]
            == (doc.frames[start as int].width as nat) * (doc.frames[start as int].height as nat));
        assert(seq_sum(area_seq(doc), (start + 1) as nat)
            == seq_sum(area_seq(doc), start) + area_seq(doc)[start as int]);
        match idm::frame_data(b, doc, p, start) {
            Some(Ok(_)) => {
                assert(idm::suffix(b, doc, p, start) == idm::suffix(b, doc, p, (start + 1) as nat));
                p_struct_prefix(b, doc, p, (start + 1) as nat);
            },
            Some(Err(_)) => {},
            None => {},
        }
    }
}

/// `frozen_p == p_inflated_from(0)`: the prefix-sum `P` equals the structural
/// `Σ A_k over frames MFr inflates`. Direct from `p_struct_prefix` at `start = 0`
/// (`seq_sum(area_seq, 0) == 0`). This is the tie to THEOREMS.md:28.
pub proof fn p_correspondence(b: Seq<u8>, doc: m::Doc, p: Policy)
    requires doc.actl.is_some(),
    ensures frozen_p(b, doc, p) == p_inflated_from(b, doc, p, 0),
{
    p_struct_prefix(b, doc, p, 0);
}

/// The CONSTRUCTOR-GATE tie: in the successful-constructor domain (`from_walk ∧
/// default_success`), MFr enters the `suffix` walk from index 0, so `reached_count`/
/// `frozen_p` — read off that same `suffix` — genuinely count MFr's inflated frames
/// and their area. `canonical_saved_at` (iterator_data_model:317-324) gives
/// `MFr_data_p(b, p) == Frames(MFr_data(b, doc, p))` with `MFr_data = suffix(0)`; so
/// the frames MFr inflates are exactly those `reached_from(b, doc, p, 0)` counts, and
/// `p_correspondence` makes `frozen_p = p_inflated_from(0)` the area over them. This
/// is why `summed_work_bound_frames_p`'s RHS `frozen_p` is the real `P` (THEOREMS.md:28)
/// in this domain and only here: outside the gate, `MFr_data_p` is
/// `ConstructorError`/`OutsideDomain`, MFr inflates no frame (`P = 0`), while `suffix`
/// — which does not consult the default image — still walks the fdAT frames, so
/// `frozen_p` can exceed the real `P`.
pub proof fn frozen_p_is_mfr_inflated(b: Seq<u8>, doc: m::Doc, p: Policy)
    requires
        idm::from_walk(b, doc, p),
        idm::default_success(b, doc, p),
        doc.actl.is_some(),
    ensures
        match idm::MFr_data_p(b, p) {
            idm::Outcome::Frames(proj) => proj == idm::MFr_data(b, doc, p),
            _ => false,
        },
        frozen_p(b, doc, p) == p_inflated_from(b, doc, p, 0),
{
    idm::canonical_saved_at(b, doc, p);
    p_correspondence(b, doc, p);
}

/// Step-5-fix capstone: the T12 SUMMED BUDGET bound with the EXACT frozen RHS
/// (THEOREMS.md:123), for an animated stream WHOSE CONSTRUCTOR GATE SUCCEEDED.
/// Summing the per-call budget over MFr's inflated prefix `reached_count` — not over
/// all `doc.frames` — gives
///
///     try_new_steps + Σ_{k<reached} per_call_bound(b, doc.frames[k])
///         ≤ C_WORK·(|b| + R + N + P) + C_FIXED
///
/// with `P = frozen_p(b, doc, p) = Σ_{k<reached} A_k` (THEOREMS.md:28). The
/// preconditions `idm::from_walk` (doc is the walk's constructor document) and
/// `idm::default_success` (the default image inflated) are the CONSTRUCTOR GATE: only
/// inside this domain does MFr enter the `suffix` walk, so only here does `frozen_p`
/// equal the real `P = Σ A_k over frames MFr inflates`. `frozen_p_is_mfr_inflated`
/// discharges that correspondence through the `canonical_saved_at` bridge; without
/// the gate, MFr returns `ConstructorError` and inflates no frame (real `P = 0`,
/// while `frozen_p` can be positive — the overclaim this fix removes). That
/// constructor-failure domain is handled by `summed_work_bound_constructor_failure`,
/// not here.
///
/// The frames recorded after `reached` have fused, zero-cost calls (THEOREMS.md:123),
/// so the actual total over the whole call sequence equals the total over the
/// `reached` prefix, which this budget bounds. This is `summed_work_bound_frames`
/// with `n = reached` and `p = frozen_p` (the hypothesis `Σ area ≤ p` holds with
/// EQUALITY, not the over-counting `area_total`): gap (b) closed in this domain.
/// `reached ≤ |doc.frames|` by `reached_le_count`.
pub proof fn summed_work_bound_frames_p(
    b: Seq<u8>, doc: m::Doc, root: nat, p: Policy, r: nat, nn: nat, try_new_steps: nat,
)
    requires
        transport::result(b, doc, root),
        doc.actl.is_some(),
        idm::from_walk(b, doc, p),
        idm::default_success(b, doc, p),
        canvas_area(doc) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
    ensures
        try_new_steps + seq_sum(per_call_bound_seq(b, doc, p), reached_count(b, doc, p))
            <= (crate::work::C_WORK as nat) * (b.len() + r + nn + frozen_p(b, doc, p))
                + (crate::work::C_FIXED as nat),
{
    reached_le_count(b, doc, p, 0);
    assert(idm::count(doc) == doc.frames.len());
    let call_steps = per_call_bound_seq(b, doc, p);
    let rc = reached_count(b, doc, p);
    assert(rc <= doc.frames.len());
    assert forall|k: int| 0 <= k < rc implies
        (#[trigger] call_steps[k]) <= per_call_bound(b, doc, p, k as nat) by {
        assert(call_steps[k] == per_call_bound(b, doc, p, k as nat));
    }
    summed_work_bound_doc(b, doc, root, p, rc, call_steps, r, nn, frozen_p(b, doc, p), try_new_steps);
}

/// Constructor-failure accounting (the domain `summed_work_bound_frames_p` excludes).
/// When the CONSTRUCTOR GATE fails — a walk error, or the default image data failing
/// (`MFr_data_p` is `ConstructorError`/`OutsideDomain`, iterator_data_model:294-307) —
/// MFr inflates NO animation frame (T10 precedence: the default IDAT is decoded before
/// any fdAT frame), so the frozen `P = Σ A_k over frames MFr inflates` is `0` and no
/// per-frame call runs. The whole public cost is then the constructor charge
/// `steps(try_new) ≤ C_CALL·(|b|+R+N)+C_FIXED`, which already fits the T12 summed form
/// `C_WORK·(|b|+R+N+P)+C_FIXED` at `P = 0`, since `C_CALL ≤ C_WORK = 2·C_CALL`. This is
/// the accounting for that domain; it deliberately does NOT invoke the animation-frame
/// capstone (there is no inflated frame to sum over). `frozen_p`/`reached_count` are
/// not the real `P` here — they are read off `suffix`, which ignores the default-image
/// gate — which is exactly why this case is handled separately and not through
/// `summed_work_bound_frames_p`.
pub proof fn summed_work_bound_constructor_failure(
    b: Seq<u8>, r: nat, nn: nat, try_new_steps: nat,
)
    requires
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
    ensures
        // P = 0: no animation frame is inflated, so the constructor charge is the
        // whole cost and it fits the summed form with the frozen P term absent.
        try_new_steps
            <= (crate::work::C_WORK as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
{
    let c = crate::work::C_CALL as nat;
    assert((crate::work::C_WORK as nat) == 2 * c) by (compute);
    assert(c * (b.len() + r + nn) <= (crate::work::C_WORK as nat) * (b.len() + r + nn))
        by (nonlinear_arith)
        requires (crate::work::C_WORK as nat) == 2 * c;
}

/// Gap (b) (T12 M4): the NON-ANIMATED summed clause, `P = N`. A stream without
/// `acTL` yields one default frame, frame 0, with `A_0 = N` (THEOREMS.md:28) whose
/// data `MFr` inflated inside the CONSTRUCTOR (T10 precedence: the default IDAT is
/// decoded before `try_next` runs), so `Δ_0 = 0` (THEOREMS.md:68) and the single
/// `try_next` call's own recorded decode work is zero (`terminal_logged`, png.rs).
/// Every later call is fused and costs 0. Hence the whole finite call sum is just
/// the single call's charge, which THEOREMS.md:28 accounts to the frozen `P = A_0 =
/// N` — the SECOND `N` term below, distinct from the constructor's own `N`.
///
/// This lemma composes the three pieces of the frozen summed form
/// `steps(try_new) + Σ_n steps(call n) ≤ C_WORK·(|b|+R+N+P)+C_FIXED` for this domain:
/// `try_new_steps` (the constructor charge `≤ C_CALL·(|b|+R+N)+C_FIXED`), the single
/// call's recorded work `single_steps` (accounted to `P = N`, so `≤ nn`; the actual
/// run supplies `0` via the public `try_next` bound, whose `pending_call_bound()` is
/// `0` for the `frame_index()==None` Single call), and `fused_steps == 0`. At `P = N`
/// the RHS is `C_WORK·(|b|+R+2N)+C_FIXED`, which the sum fits because
/// `C_WORK = 2·C_CALL` and `(C_CALL+1)·nn ≤ 2·C_WORK·nn` (so the constructor's `C_CALL·nn`
/// plus the `≤ nn` single-call charge stays under the `C_WORK·2N` envelope).
pub proof fn summed_work_bound_single(
    bl: nat, r: nat, nn: nat, try_new_steps: nat, single_steps: nat, fused_steps: nat,
)
    requires
        try_new_steps
            <= (crate::work::C_CALL as nat) * (bl + r + nn) + (crate::work::C_FIXED as nat),
        single_steps <= nn,
        fused_steps == 0,
    ensures
        try_new_steps + single_steps + fused_steps
            <= (crate::work::C_WORK as nat) * (bl + r + 2 * nn) + (crate::work::C_FIXED as nat),
{
    let c = crate::work::C_CALL as nat;
    let w = crate::work::C_WORK as nat;
    assert(c == 1024) by (compute);
    assert(w == 2 * c) by (compute);
    // The constructor charge C_CALL·(bl+r+nn) splits termwise and each term, plus the
    // ≤ nn single-call charge, is dominated by the C_WORK = 2·C_CALL envelope at 2·nn.
    assert(c * (bl + r + nn) == c * bl + c * r + c * nn) by (nonlinear_arith);
    assert(c * bl <= w * bl) by (nonlinear_arith) requires w == 2 * c;
    assert(c * r <= w * r) by (nonlinear_arith) requires w == 2 * c;
    assert(c * nn + nn <= w * (2 * nn)) by (nonlinear_arith) requires c == 1024, w == 2 * c;
    assert(w * bl + w * r + w * (2 * nn) == w * (bl + r + 2 * nn)) by (nonlinear_arith);
}

/// Gap (c) (T12 M3): the constructor-charge arithmetic. The threaded `Work`
/// counter over the whole constructor prefix is bounded component-wise —
/// `core ≤ 544·|b| + 109·R + 12·N + 4743` (walk+R4 `32|b|+512`, Raw/Output
/// `7+R+8N`, default decode `512|Z|+108R+4096+128` with `|Z| ≤ |b|`, canvas
/// clear `4N`) and `seg ≤ |b| + 1` (the decode's `seg_count + 1`, with
/// `12·seg_count ≤ |b|`). Each coefficient sits below `C_CALL = 1024` and the
/// constant below `C_FIXED = 65536`, so the sum fits `C_CALL·(|b|+R+N)+C_FIXED`
/// (THEOREMS.md:123). This is the discharge of the free `try_new_steps`
/// hypothesis of the summed lemmas: the public constructor exports
/// `ctor_steps() = core + seg` as a receiver fact (`Frames::ctor_charge`) at
/// `r = raw_len`, `nn = canvas_area`.
pub proof fn constructor_charge_arith(bl: nat, r: nat, nn: nat, core: nat, seg: nat)
    requires
        core <= 544*bl + 109*r + 12*nn + 4743,
        seg <= bl + 1,
    ensures
        core + seg <= (crate::work::C_CALL as nat) * (bl + r + nn) + (crate::work::C_FIXED as nat),
{
    let c = crate::work::C_CALL as nat;
    assert(c == 1024) by (compute);
    assert((crate::work::C_FIXED as nat) == 65536) by (compute);
    // core + seg ≤ 545·bl + 109·r + 12·nn + 4744, each term dominated by c·(·).
    assert(545*bl <= c*bl) by (nonlinear_arith) requires c==1024;
    assert(109*r <= c*r) by (nonlinear_arith) requires c==1024;
    assert(12*nn <= c*nn) by (nonlinear_arith) requires c==1024;
    assert(c*bl + c*r + c*nn == c*(bl+r+nn)) by (nonlinear_arith);
}

/// Gap (c) (T12 M3) — the constructor-FAILURE capstone. When the constructor
/// returns `Err` (walk/format failure, a Raw/Output reservation OOM, or the
/// default image's data failing), it has still done real work: the walk (and
/// its R4 re-walk), plus — on an allocation/data error after a successful
/// walk — the Raw/Output fills and the default decode. No animation frame is
/// inflated (`P = 0`, T10 precedence), so the whole public cost is the
/// constructor charge, which fits the summed form at `P = 0`.
///
/// Unlike `summed_work_bound_constructor_failure` (the generic building block
/// that REQUIRES the constructor charge), this capstone takes the ACTUAL
/// threaded counter's component bounds — `core ≤ 544·|b| + 109·r + 12·nn +
/// 4743` and `seg ≤ |b| + 1` (for a walk-only failure `r = nn = 0`; for an
/// allocation/data error, `r`/`nn` are the walked shape) — and DISCHARGES the
/// charge internally via `constructor_charge_arith`. So the free `try_new_steps
/// ≤ C_CALL·(|b|+r+nn)+C_FIXED` hypothesis is GONE: the EXEC error-return sites
/// supply the mechanical counter bounds, which the actual counter satisfies.
pub proof fn constructor_failure_capstone(b: Seq<u8>, r: nat, nn: nat, core: nat, seg: nat)
    requires
        core <= 544*b.len() + 109*r + 12*nn + 4743,
        seg <= b.len() + 1,
    ensures
        core + seg <= (crate::work::C_WORK as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
{
    constructor_charge_arith(b.len() as nat, r, nn, core, seg);
    summed_work_bound_constructor_failure(b, r, nn, core + seg);
}

/// Σ split at a zero tail: if every entry in `[m, n)` is zero, the prefix sum of
/// length `n` equals the prefix sum of length `m`. Straight induction peeling the
/// top entry, which is zero whenever `n > m`.
pub proof fn seq_sum_zero_tail(s: Seq<nat>, m: nat, n: nat)
    requires
        m <= n,
        forall|i: int| m <= i < n ==> (#[trigger] s[i]) == 0,
    ensures seq_sum(s, n) == seq_sum(s, m),
    decreases n,
{
    if n > m {
        seq_sum_zero_tail(s, m, (n - 1) as nat);
        assert(seq_sum(s, n) == seq_sum(s, (n - 1) as nat) + s[(n - 1) as int]);
        assert(s[(n - 1) as int] == 0);
    }
}

/// Σ termwise domination: a sequence pointwise ≤ another over the first `n`
/// entries has a prefix sum ≤ the other's. Straight induction peeling the top
/// entry.
pub proof fn seq_sum_dominated(s: Seq<nat>, t: Seq<nat>, n: nat)
    requires forall|i: int| 0 <= i < n ==> (#[trigger] s[i]) <= t[i],
    ensures seq_sum(s, n) <= seq_sum(t, n),
    decreases n,
{
    if n > 0 {
        seq_sum_dominated(s, t, (n - 1) as nat);
        assert(seq_sum(s, n) == seq_sum(s, (n - 1) as nat) + s[(n - 1) as int]);
        assert(seq_sum(t, n) == seq_sum(t, (n - 1) as nat) + t[(n - 1) as int]);
    }
}

/// Σ is insensitive to a push past its length: appending one entry to `s`
/// leaves the prefix sum of any length `n ≤ s.len()` unchanged, because that
/// prefix reads only the first `n` entries and `push` touches none of them.
/// Straight induction peeling the top entry; `push` preserves `s[i]` for
/// `i < s.len()`.
pub proof fn seq_sum_push(s: Seq<nat>, x: nat, n: nat)
    requires n <= s.len(),
    ensures seq_sum(s.push(x), n) == seq_sum(s, n),
    decreases n,
{
    if n > 0 {
        seq_sum_push(s, x, (n - 1) as nat);
        assert(s.push(x)[(n - 1) as int] == s[(n - 1) as int]);
    }
}

/// Running-sum extend-by-a-charged-call step (T12 M5 driver): given the prefix
/// sum of `s` (length exactly `n`) is at most the budget prefix sum, and the new
/// entry `x` is at most the budget at index `n`, appending `x` keeps the sum at
/// most the budget prefix sum of length `n+1`. Bundles the two `seq_sum` peels
/// and `seq_sum_push` so the driver loop calls one opaque lemma instead of
/// unfolding `seq_sum` inline (solver-load control, no `hide`).
pub proof fn seq_sum_extend(s: Seq<nat>, pcb: Seq<nat>, x: nat, n: nat)
    requires
        n == s.len(),
        seq_sum(s, n) <= seq_sum(pcb, n),
        x <= pcb[n as int],
    ensures seq_sum(s.push(x), (n + 1) as nat) <= seq_sum(pcb, (n + 1) as nat),
{
    seq_sum_push(s, x, n);
    assert(s.push(x)[n as int] == x);
    assert(seq_sum(s.push(x), (n + 1) as nat) == seq_sum(s.push(x), n) + s.push(x)[n as int]);
    assert(seq_sum(pcb, (n + 1) as nat) == seq_sum(pcb, n) + pcb[n as int]);
}

/// Running-sum extend-by-a-zero-call step (T12 M5 driver, Iend/OOM terminal):
/// appending a proved-zero entry leaves the prefix sum, which the budget prefix
/// sum bounds and monotonicity lifts to the reached_count budget sum
/// (`n <= rc`). One opaque lemma for the two zero terminals.
pub proof fn seq_sum_extend_zero(s: Seq<nat>, pcb: Seq<nat>, n: nat, rc: nat)
    requires
        n == s.len(),
        n <= rc,
        seq_sum(s, n) <= seq_sum(pcb, n),
    ensures seq_sum(s.push(0nat), (n + 1) as nat) <= seq_sum(pcb, rc),
{
    seq_sum_push(s, 0nat, n);
    assert(s.push(0nat)[n as int] == 0nat);
    assert(seq_sum(s.push(0nat), (n + 1) as nat)
        == seq_sum(s.push(0nat), n) + s.push(0nat)[n as int]);
    seq_sum_monotone(pcb, n, rc);
}

/// `seq_sum(s, 0) == 0`. A trivial base-case lemma the driver uses to establish
/// its running-sum invariant before the loop while `seq_sum` is HIDDEN there
/// (profiling showed `seq_sum`'s unfolding feeds a vstd seq-subrange broadcast
/// storm, so the driver keeps it opaque and leans on these lemmas instead).
pub proof fn seq_sum_zero(s: Seq<nat>)
    ensures seq_sum(s, 0) == 0,
{
}

/// `budget_prefix`: `Σ_{k<n} per_call_bound(b, doc, pol, k)` as a direct `nat`
/// recursion, NOT a `seq_sum` over the `Seq::new` `per_call_bound_seq`. The
/// driver's running-budget invariant uses this so the loop carries no `Seq::new`
/// term — indexing one in a loop invariant sets off vstd's broadcast
/// `lemma_seq_subrange_index` storm (profiled as the dominant rlimit cost). The
/// `budget_prefix == seq_sum(per_call_bound_seq, n)` bridge (`budget_prefix_eq`)
/// reconnects to the M4 summed envelope at the terminal, in its own query.
pub open spec fn budget_prefix(b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat) -> nat
    decreases n,
{
    if n == 0 {
        0
    } else {
        budget_prefix(b, doc, pol, (n - 1) as nat) + per_call_bound(b, doc, pol, (n - 1) as nat)
    }
}

/// `budget_prefix(.., 0) == 0`. Base case for the driver's pre-loop invariant
/// while `budget_prefix` is hidden there.
pub proof fn budget_prefix_zero(b: Seq<u8>, doc: m::Doc, pol: Policy)
    ensures budget_prefix(b, doc, pol, 0) == 0,
{
}

/// `budget_prefix` is monotone in `n`: more calls never lower the summed budget
/// (every `per_call_bound` summand is a `nat`). Straight induction.
pub proof fn budget_prefix_monotone(b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat, mm: nat)
    requires n <= mm,
    ensures budget_prefix(b, doc, pol, n) <= budget_prefix(b, doc, pol, mm),
    decreases mm,
{
    if mm > n {
        budget_prefix_monotone(b, doc, pol, n, (mm - 1) as nat);
    }
}

/// `budget_prefix(.., n) == seq_sum(per_call_bound_seq, n)` for `n` within the
/// frame count: the direct `nat` recursion agrees termwise with the `seq_sum`
/// over `per_call_bound_seq` (`per_call_bound_seq_index` identifies entry `k`).
/// Lets the terminal discharge trade the driver's `budget_prefix` hypothesis for
/// the `seq_sum(per_call_bound_seq, ..)` the M4 `summed_work_bound_frames_p`
/// speaks, away from the driver loop.
pub proof fn budget_prefix_eq(b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat)
    requires n <= doc.frames.len(),
    ensures budget_prefix(b, doc, pol, n) == seq_sum(per_call_bound_seq(b, doc, pol), n),
    decreases n,
{
    if n > 0 {
        budget_prefix_eq(b, doc, pol, (n - 1) as nat);
        per_call_bound_seq_index(b, doc, pol, (n - 1) as nat);
        assert(seq_sum(per_call_bound_seq(b, doc, pol), n)
            == seq_sum(per_call_bound_seq(b, doc, pol), (n - 1) as nat)
                + per_call_bound_seq(b, doc, pol)[(n - 1) as int]);
    }
}

/// Running-budget extend by a charged call: the `budget_prefix` analogue of
/// `seq_sum_extend`, used by the driver with `seq_sum`/`budget_prefix` hidden.
pub proof fn budget_extend(s: Seq<nat>, b: Seq<u8>, doc: m::Doc, pol: Policy, x: nat, n: nat)
    requires
        n == s.len(),
        seq_sum(s, n) <= budget_prefix(b, doc, pol, n),
        x <= per_call_bound(b, doc, pol, n),
    ensures seq_sum(s.push(x), (n + 1) as nat) <= budget_prefix(b, doc, pol, (n + 1) as nat),
{
    seq_sum_push(s, x, n);
    assert(s.push(x)[n as int] == x);
    assert(seq_sum(s.push(x), (n + 1) as nat) == seq_sum(s.push(x), n) + s.push(x)[n as int]);
}

/// Running-budget extend by a zero call (Iend/OOM terminal), lifted to the
/// reached_count budget by monotonicity.
pub proof fn budget_extend_zero(s: Seq<nat>, b: Seq<u8>, doc: m::Doc, pol: Policy, n: nat, rc: nat)
    requires
        n == s.len(),
        n <= rc,
        seq_sum(s, n) <= budget_prefix(b, doc, pol, n),
    ensures seq_sum(s.push(0nat), (n + 1) as nat) <= budget_prefix(b, doc, pol, rc),
{
    seq_sum_push(s, 0nat, n);
    assert(s.push(0nat)[n as int] == 0nat);
    assert(seq_sum(s.push(0nat), (n + 1) as nat)
        == seq_sum(s.push(0nat), n) + s.push(0nat)[n as int]);
    budget_prefix_monotone(b, doc, pol, n, rc);
}

/// Σ-of-ACTUALS running step (T12 M5, nat-accumulator witness): a running total
/// `recorded` of the ACTUAL per-call counted work, at most the summed budget
/// over the calls so far, stays within budget after one more charged call whose
/// real work `x` is at most that call's per-call budget. This is the storm-free
/// `nat` analogue of `budget_extend` — no `Seq`, so the driver loop carries no
/// Seq term for vstd's broadcast subrange lemma to storm on. `budget_prefix`
/// peels one step: `budget_prefix(n+1) == budget_prefix(n) + per_call_bound(n)`.
pub proof fn budget_step(b: Seq<u8>, doc: m::Doc, pol: Policy, recorded: nat, x: nat, n: nat)
    requires
        recorded <= budget_prefix(b, doc, pol, n),
        x <= per_call_bound(b, doc, pol, n),
    ensures recorded + x <= budget_prefix(b, doc, pol, (n + 1) as nat),
{
}

// ----------------------------------------------------------------------------
// E2 bridge lemmas (T12 M5): tie the RUNTIME call history (the `prefix` of
// successfully inflated frames and the terminal `frame_data` outcome) to the
// mathematical `reached_count`. These let the driver capstone discharge the
// `j ≤ reached_count` and terminal split-point facts of `trace_sum_bound` from
// what `try_next` postconditions and `iterator_wf` expose. Pure sibling proofs
// over `iterator_data_model`'s `suffix`/`frame_data`; nothing new is revealed.

/// `suffix` collapses over an all-success prefix: if frames `[start, n)` all
/// inflate (`frame_ok`), `suffix` from `start` equals `suffix` from `n`. Each
/// successful frame makes `suffix(k) == suffix(k+1)` (`suffix_step`).
pub proof fn suffix_collapse(b: Seq<u8>, doc: m::Doc, p: Policy, start: nat, n: nat)
    requires
        start <= n <= idm::count(doc),
        forall|i: nat| start <= i < n ==> #[trigger] idm::frame_ok(b, doc, p, i),
    ensures idm::suffix(b, doc, p, start) == idm::suffix(b, doc, p, n),
    decreases n - start,
{
    if start < n {
        idm::suffix_step(b, doc, p, start);
        assert(idm::frame_ok(b, doc, p, start));
        match idm::frame_data(b, doc, p, start) {
            Some(Ok(_)) => {
                assert(idm::suffix(b, doc, p, start) == idm::suffix(b, doc, p, start + 1));
                suffix_collapse(b, doc, p, start + 1, n);
            },
            _ => {
                assert(!idm::frame_ok(b, doc, p, start));
            },
        }
    }
}

/// A run that has inflated the first `n` frames has reached at least `n`:
/// `prefix(0,n)` gives `n ≤ reached_count`. Collapse `suffix(0) == suffix(n)`,
/// and `summary_bounds` gives `n ≤ suffix(n).frames`; `reached_from(0)` is at
/// least `suffix(0).frames`.
pub proof fn reached_covers_prefix(b: Seq<u8>, doc: m::Doc, p: Policy, n: nat)
    requires n <= idm::count(doc), idm::prefix(b, doc, p, n),
    ensures n <= reached_count(b, doc, p),
{
    assert forall|i: nat| 0 <= i < n implies #[trigger] idm::frame_ok(b, doc, p, i) by {}
    suffix_collapse(b, doc, p, 0, n);
    idm::summary_bounds(b, doc, p, n);
}

/// A run that inflated `[0,n)` then hit a DATA ERROR at frame `n` (`n < count`)
/// has `reached_count == n+1` — the attempted failing frame is included
/// (`End::Format` adds one). Collapse `suffix(0) == suffix(n)`; `suffix_step` at
/// `n` with a `Some(Err)` outcome lands `Projection{frames:n, end:Format(e)}`.
pub proof fn reached_at_format(b: Seq<u8>, doc: m::Doc, p: Policy, n: nat, e: crate::png::Error)
    requires
        idm::prefix(b, doc, p, n), n < idm::count(doc),
        idm::frame_data(b, doc, p, n) == Some(Result::<(), crate::png::Error>::Err(e)),
    ensures reached_count(b, doc, p) == n + 1,
{
    suffix_collapse(b, doc, p, 0, n);
    idm::suffix_step(b, doc, p, n);
}

/// A run that inflated ALL `count` frames (reached Iend) has `reached_count ==
/// count`. Collapse `suffix(0) == suffix(count)`; `suffix_step` past the end
/// lands `Projection{frames:count, end:Iend}`.
pub proof fn reached_at_end(b: Seq<u8>, doc: m::Doc, p: Policy)
    requires idm::prefix(b, doc, p, idm::count(doc)),
    ensures reached_count(b, doc, p) == idm::count(doc),
{
    suffix_collapse(b, doc, p, 0, idm::count(doc));
    idm::suffix_step(b, doc, p, idm::count(doc));
}

/// Gap (a) (T12 M5) — the a-posteriori Σ-of-ACTUALS bound. `trace` is a finite
/// call trace whose entry `k` is call `k`'s ACTUAL recorded work
/// (`last_call_core + last_call_seg`), threaded append-only through `try_next`.
/// Given the public transition facts of a successful-constructor animated run,
/// the constructor charge plus the WHOLE recorded sum fits the frozen T12 summed
/// envelope `C_WORK·(|b|+R+N+P)+C_FIXED` with `P = frozen_p(b,doc,p)`. This is
/// the object plan:97-106 calls for: not a disconnected existential, but the
/// actual recorded sum of a concrete run tied to the budget the per-call
/// postcondition already proves.
///
/// The one driver-supplied hypothesis is `recorded ≤ budget_prefix(reached_count)`:
/// the whole ACTUAL recorded sum is at most the summed per-call budget over the
/// reached prefix. `recorded` is the driver's `nat` accumulator — the running
/// total of each concrete call's real counted work (`last_call_core +
/// last_call_seg`), a private erased observation, NOT a free nat. The driver
/// establishes the hypothesis from its running-budget loop invariant and the
/// terminal step (the single terminal/fused call adds zero — Iend/OOM — or is
/// bounded by its own per-call budget — Format — via E1/E2). Keeping the whole
/// per-call argument on the driver side lets this lemma stay a thin transitivity
/// over `summed_work_bound_frames_p`, whose RHS already carries the exact frozen
/// `P`. Policy-indexed via `p` and `frozen_p(b,doc,p)`; the STRICT corollary is
/// the instantiation `p := STRICT`.
///
/// Proof: `budget_prefix_eq` identifies `budget_prefix(reached_count)` with
/// `seq_sum(per_call_bound_seq, reached_count)` (reached_count within the frame
/// count, `reached_le_count`); `summed_work_bound_frames_p` gives `try_new_steps
/// + seq_sum(pcb, reached_count) ≤ RHS`; the hypothesis bounds `recorded` by that
/// same sum; transitivity closes it. (This is the `nat`-accumulator witness of
/// the Σ-of-actuals object: it replaces the earlier pushed-`Seq` witness, whose
/// per-iteration `Seq::push` set off a vstd broadcast subrange trigger storm that
/// blew the driver loop's rlimit — plan:125 "client-side history extension".)
pub proof fn trace_sum_bound(
    b: Seq<u8>, doc: m::Doc, root: nat, p: Policy, r: nat, nn: nat, try_new_steps: nat,
    recorded: nat,
)
    requires
        transport::result(b, doc, root),
        doc.actl.is_some(),
        idm::from_walk(b, doc, p),
        idm::default_success(b, doc, p),
        canvas_area(doc) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
        recorded <= budget_prefix(b, doc, p, reached_count(b, doc, p)),
    ensures
        try_new_steps + recorded
            <= (crate::work::C_WORK as nat) * (b.len() + r + nn + frozen_p(b, doc, p))
                + (crate::work::C_FIXED as nat),
{
    // Bridge the driver's budget_prefix hypothesis to the seq_sum over
    // per_call_bound_seq that the M4 summed envelope speaks (reached_count is
    // within the frame count), then add the constructor charge.
    reached_le_count(b, doc, p, 0);
    budget_prefix_eq(b, doc, p, reached_count(b, doc, p));
    summed_work_bound_frames_p(b, doc, root, p, r, nn, try_new_steps);
}

/// STRICT corollary (Q2 boundary) — the LITERAL frozen reading of the
/// Σ-of-actuals object: `trace_sum_bound` at `p == STRICT`, with `P ==
/// frozen_p(b, doc, STRICT)` and `N == canvas_area(doc)`. This is the frozen T12
/// summed object (THEOREMS.md:123) specialized to the STRICT policy — the only
/// sound reading per the boundary council (the literal bare `N,R,P` reading is
/// unsound; the policy-indexed form is canonical, and `p := STRICT` recovers the
/// frozen constants). It is NOT, and must not be read as, the owner-gated "T12
/// holds for every record" sign-off CLAIM (which quantifies over all records and
/// awaits the owner's Q2 decision); it is one policy instance of the proved
/// policy-indexed theorem.
pub proof fn trace_sum_bound_strict(
    b: Seq<u8>, doc: m::Doc, root: nat, r: nat, nn: nat, try_new_steps: nat,
    recorded: nat,
)
    requires
        transport::result(b, doc, root),
        doc.actl.is_some(),
        idm::from_walk(b, doc, crate::policy::STRICT),
        idm::default_success(b, doc, crate::policy::STRICT),
        canvas_area(doc) <= nn,
        try_new_steps
            <= (crate::work::C_CALL as nat) * (b.len() + r + nn) + (crate::work::C_FIXED as nat),
        recorded
            <= budget_prefix(b, doc, crate::policy::STRICT,
                reached_count(b, doc, crate::policy::STRICT)),
    ensures
        try_new_steps + recorded
            <= (crate::work::C_WORK as nat)
                * (b.len() + r + nn + frozen_p(b, doc, crate::policy::STRICT))
                + (crate::work::C_FIXED as nat),
{
    trace_sum_bound(b, doc, root, crate::policy::STRICT, r, nn, try_new_steps, recorded);
}

} // verus!
