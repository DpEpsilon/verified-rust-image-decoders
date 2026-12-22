# png_verus ledger

## T12 Milestone 5 — trace capstone, gap (a) closed (2026-12-22)

**M5 adds the Σ-of-actuals capstone: a concrete full-decode driver whose accumulated ACTUAL per-call work is proved ≤ the frozen policy-indexed envelope, closing the last plan gap; both targets verify clean. Hold for coordinator acceptance (Astra-approved after one API-hygiene fix).** Full host **1054** and i686 **1055** each verify **7,561 goals, zero errors**, `accepted=True`, against byte-identical source (`source_sha256` matches across targets), unchanged binding pins and vstd pins, `--no-cheating`, default solver budget, 256 MiB stacks, 8 threads, 2,400 s liveness-only backstop (`solver_limits_changed=False`). The checkpoint adds **26 goals** to committed M4 (`f1f6c0d`, 7,535/0). No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed; `work.rs` unchanged (`C_CALL`/`C_WORK`/`C_FIXED` intact); `frame_state.rs` unchanged. Changed source vs M4: `png.rs`, `frame_work_budget.rs` (`git diff f1f6c0d`). No proof holes; public `try_next` and all four public constructors EXEC signatures byte-identical; no numeric charge inside `wf`/`iterator_wf`/`strict_iterator_wf`.

The capstone is a new in-crate driver `animated_trace_capstone(mut self)` (png.rs) that loops a narrowing wrapper `try_next_counted()` over the public `try_next` to exhaustion. The Σ-of-actuals witness is a driver-LOCAL `let ghost mut recorded: nat` (not a field — categorically outside all three wf predicates). Each loop arm does `recorded = old_recorded + x` with `x = (last_call_core()+last_call_seg()) as nat` of exactly one concrete `try_next_counted()` return — never a free nat; `x ≤ per_call_bound(..)` is forced by the call's own per-call postcondition via bridge E1 (`frame_index()==Some(returned)`). The loop invariant `recorded ≤ budget_prefix(returned)` is preserved on every arm — `budget_step` on the charged `Ok(Some)`/`Format` arms, `budget_prefix_monotone` on the zero-work arms (image-end/OOM/single/exhausted/fused, where `x` is provably 0). At termination the E2 bridges (`reached_covers_prefix`, `reached_at_format`) lift it to `recorded ≤ budget_prefix(reached_count)`, with the charged-`Format` case establishing the strict `reached_count == returned + 1` (a Format failure does not increment `returned`, so `returned ≤ reached_count` alone would be too weak); `trace_sum_bound` then closes to the M4 envelope. Capstone statement, policy-indexed `p`: **`ctor_steps() + recorded ≤ C_WORK·(|b| + R + N + frozen_p(b,doc,p)) + C_FIXED`** (`R = raw_len()`, `N = canvas_area(doc)`), with the STRICT corollary via `trace_sum_bound_strict` (`p := STRICT`). **No "every record" sign-off claim is made** — that awaits the owner's Q2 decision. THEOREMS.md:7 is met: the receiver is concrete and the calls are real, not a disconnected existential.

Object-shape note. The plan (`t12-fullfix-plan.md:98`) specified an append-only `Ghost<Seq<nat>>` summed by `seq_sum`. That form made the driver loop storm a default-active vstd seq-subrange broadcast (`lemma_seq_subrange_index`, ~26k instantiations) past the per-query rlimit, un-clearable by any rlimit-neutral lever (profiled, not guessed). The delivered `recorded: nat` accumulator is the SAME Σ-of-actuals object — each increment a concrete call's real counted work — via the private-erased-field mechanism the plan's own flexibility clause (`:125`) permits; it carries no Seq in the loop and so does not trip the broadcast. Content is identical; only per-entry addressability of the ghost witness is traded away.

`finish_job` split (rlimit-neutral). `finish_job`'s own query was a pre-existing near-rlimit case (the `paint::MK` frame-composition postcondition, whose `open` exit-unfold storms vstd `lemma_array_index`/`lemma_seq_new_index` over the `Seq::new`/per-pixel terms); green at M4, it was tipped marginally over by M5's crate growth (confirmed independent of the capstone's object shape — it rlimited with both the Seq driver and the nat driver — and NOT fixed by closing the one new `open` axiom `budget_prefix`). Verus's AIR fuel-declaration bug blocks `hide(MK)` and `spinoff_prover` on `finish_job`, so the usual isolations were unavailable. Cleared by splitting on the per-FUNCTION rlimit budget: a new private `finish_job_work` bears all exec work and ensures MK's ingredients (`paint::progress` + `composite::drawing_frame` over the correct before/after canvas states); the thin `finish_job` wrapper calls it, then `proof { if r.is_ok() { mk_intro(..) } }` assembles MK. Each half then has a full budget. `finish_job`'s EXTERNAL contract (signature + requires + ensures incl. the `MK` postcondition) is byte-identical to M4 — callers (`finish_iteration`) see no change. No rlimit bump, no `spinoff_prover` on `finish_job`, no `MK`/frozen-contract change.

Astra adversarial review (scoped to `git diff f1f6c0d` of `png.rs`+`frame_work_budget.rs`): **no material proof defect** — confirmed the Σ-of-actuals tie is genuine (each exit invokes the proved bound on the actual accumulator; charged-Format gives `reached_count == returned + 1`), `finish_job` and `try_next` contracts are identical to base apart from comments/whitespace, and `mk_intro` correctly reconstructs `MK` from the forwarded ingredients in both the disposed-reference and zero-canvas reuse branches. Its one Medium (high-confidence): the proof-only driver `animated_trace_capstone` shipped as a `pub fn` on the unconditionally-exported `Frames`, i.e. a production entry point that consumes the receiver and discards every decode error. Fixed by gating `animated_trace_capstone` and its sole-caller helper `try_next_counted` with `#[cfg(verus_only)]` (the crate's convention for proof-only artifacts, declared in `Cargo.toml` `check-cfg`): both are still fully verified under the gate (count held at 7,561), and absent from a production `cargo build` (verified: non-verus `cargo build --lib` exit 0, no warning or export naming either method). The host/i686 gates above are on the post-fix tree; the two `#[cfg(verus_only)]` lines are the only delta from the proof-complete run-1052/1053 tree.

This closes gap (a); with M3 (gap c) and M4 (gap b) the policy-indexed T12 chain is structurally complete through the STRICT corollary. The remaining step is the owner's Q2 "holds for every record" sign-off (owner-gated, non-blocking). Evidence: `evidence/direct-gate3-m5-capstone-host-1054.json`, `evidence/direct-gate3-m5-capstone-i686-1055.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,459 OK).

## T12 Milestone 4 — non-animated Single call, gap (b) closed (2026-12-21)

**M4 exposes a public `try_next` work bound for the non-animated `Kind::Single` call (previously vacuous) and states the non-animated summed clause; both targets verify clean. Hold for coordinator acceptance (Astra-approved, one pass).** Full host **1026** and i686 **1027** each verify **7,535 goals, zero errors**, `accepted=True`, against byte-identical source (`source_sha256` matches across targets), unchanged binding pins and vstd pins, `--no-cheating`, default solver budget, 256 MiB stacks, 8 threads, 2,400 s liveness-only backstop (`solver_limits_changed=False`). The checkpoint adds **7 goals** to committed M3 (`a40f0cc`, 7,528/0). No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed; `work.rs` unchanged. Changed source vs M3: `png.rs`, `frame_work_budget.rs` (`git diff a40f0cc`). No proof holes; public `try_next` and all four public constructors EXEC signatures byte-identical (only `try_next`/`next_logged` ENSURES changed — a contract change, the point of M4); no numeric charge inside `wf`/`iterator_wf`/`strict_iterator_wf`.

The gap (inherited, flagged by Astra in M2): the public `try_next` per-call postcondition was guarded by `old(self).frame_index().is_some()`, which is `None` for a non-animated Single PNG (no acTL), so the first successful Single call returned `Ok(Some)` under a vacuous bound. M4 removes the `frame_index().is_some()` conjunct from the per-call ensures on BOTH `next_logged` and public `try_next`, so the bound `final(self).last_call_core()+last_call_seg() ≤ old(self).pending_call_bound()` now holds UNCONDITIONALLY. `pending_call_bound()` is `match state.index() { Some(k)=>per_call_bound(..k), None=>0 }`, so for the Single call (`index()==None`) it reads `counters ≤ 0` — the correct zero charge, now stated for a reachable call. The discharge needed no body edit: `terminal_logged` already ensures `last_call_core()==0 && last_call_seg()==0` unconditionally (png.rs:3347, `requires old(work) counters==0` and never charges), and `next_logged`'s `Step::Single` arm returns `terminal_logged(true,..)`, so `0 ≤ 0` holds; the guard was the sole thing making the bound vacuous. Astra confirmed the Single path does genuine zero work (`FrameState` Single→Done bypasses selection; counter starts and stays 0; no loop/fill/copy), so the strengthened implication applies non-vacuously and masks no undercount. Guard removal is sound on every path: only `Step::Frame` can return `Format` and it requires a prior `Some(index)`; `Done` returns `Ok(None)`; separate zero clauses cover `Ok(None)`/OOM.

Non-animated summed clause (P=N): `frame_work_budget::summed_work_bound_single(bl,r,nn,try_new_steps,single_steps,fused_steps)` (requires `try_new_steps ≤ C_CALL·(bl+r+nn)+C_FIXED`, `single_steps ≤ nn`, `fused_steps==0`; ensures `try_new_steps+single_steps+fused_steps ≤ C_WORK·(bl+r+2nn)+C_FIXED`), and `Frames::constructor_success_capstone_single(&self,doc,single_steps,fused_steps)` (requires `self.ctor_charge()`, `doc.actl.is_none()`, `single_steps ≤ canvas_area(doc)`, `fused_steps==0`; ensures `ctor_steps()+single_steps+fused_steps ≤ C_WORK·(|b|+R+2·canvas_area(doc))+C_FIXED`). The 2N arises from the constructor N plus the single-frame P=N. Astra's ruling: these are legitimate reusable BUDGET lemmas under THEOREMS.md:7 — they require the caller to supply the bounded Single/fused charges and assert nothing about a concrete run; the actual-work tie (that `single_steps` is the exported 0 on a real Single receiver) is deferred to M5's trace capstone, which is the correct M4/M5 boundary. The public per-call Single bound (the vacuity) IS closed; the concrete summed-T12 sign-off is reserved for M5. Astra noted the M5 integration detail that `frame_index`/`pending_call_bound` are closed specs, so M5 must prove/export a bridge lemma tying a non-animated receiver to zero pending work before instantiating the sum with observed counters.

Two stale comments Astra flagged (`frame_work_budget.rs` ~:1158 and ~:1217) that still described the removed guard were corrected in the same change (comment-only; goal count unchanged at 7,535 — the host/i686 gates above are on the comment-corrected tree). Evidence: `evidence/direct-gate3-m4-single-host-1026.json`, `evidence/direct-gate3-m4-single-i686-1027.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,457 OK).

## T12 Milestone 3 — constructor charge, gap (c) closed (2026-12-21)

**M3 exports a proved constructor-work bound and discharges the free `try_new_steps` hypothesis in the summed capstones on BOTH outcomes; both targets verify clean. Hold for coordinator acceptance (Astra-approved after one review cycle).** Full host **1019** and i686 **1020** each verify **7,528 goals, zero errors**, `accepted=True`, against byte-identical source (`source_sha256` matches across targets), unchanged binding pins and vstd pins, with `--no-cheating`, the default solver budget, 256 MiB worker stacks, 8 threads and the 2,400 s liveness-only wall backstop (`solver_limits_changed=False`). The checkpoint adds **13 goals** to committed M2 (`c4469eb`, 7,515/0). No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed; `work.rs` unchanged (`C_CALL`/`C_WORK`/`C_FIXED` intact); `image.rs` unchanged (reuses the existing `decode_image_work`). Changed source vs M2: `png.rs`, `frame_work_budget.rs`, `walk.rs`, `callers.rs` (`git diff c4469eb`). No proof holes; public `try_next` and all four public constructors (`try_new`, `try_new_with_policy`, `try_new_logged`, `try_new_with_policy_logged`) byte-identical; no numeric charge inside `wf`/`iterator_wf`/`strict_iterator_wf`.

The constructor threaded ONE `Work` through its whole prefix, replacing the discarded local counter: `walk::frames_work`/`callers::frames_work` thread `work` through `walk_work` across BOTH passes — the first walk and the `apng_errors==Static` R4 re-walk — exporting a policy-UNIFORM core bound `32|b|+512` (an upper bound over the two runs, NOT equality of runs); the old `walk::frames`/`callers::frames` are thin wrappers (fresh `Work`) so existing witness/model callers keep their signatures. `prepare_image_work`'s frames branch calls `callers::frames_work` and exports an UNCONDITIONAL frames core bound via `frames_shape(b,pol)` (the walked shape, or `(0,0)` on a walk/format failure). `with_trace` creates one `Work`, threads it through `prepare_image_work`, then `decode_image_work` (replacing the discarding `decode_image`), then `zero_all` for the conditional canvas clear; the accumulated counter is snapshotted into two NEW ghost fields `ctor_core`/`ctor_seg` on `Frames` (`Ghost<nat>`, outside every wf predicate — the M2 `last_call_core`/`last_call_seg` pattern). Component bounds: prepare (frames) core ≤ `32|b|+519+R+8N`; `decode_image_work` core += `512|Z|+108R+4096+128` (|Z|≤|b|) and seg += `seg_count+1` (`12·seg_count≤|b|` from the IDAT reader); `zero_all` += `4N`. Assembled: core ≤ `544|b|+109R+12N+4743`, seg ≤ `|b|+1`. `frame_work_budget::constructor_charge_arith` proves `core+seg ≤ C_CALL·(|b|+R+N)+C_FIXED` from those (each coefficient < 1024, constant < 65536 — large headroom). `Frames::ctor_charge()` (new `pub open spec`) states `ctor_steps() ≤ C_CALL·(|b| + raw_len() + canvas_area(model_document())) + C_FIXED`; it is a proved `Ok`-postcondition of all four public constructors, established at the `with_trace` success return (png.rs:2260) from the actual counter via `constructor_charge_arith` and propagated unchanged through `with_logged`/`with_record`.

Discharge of the free `try_new_steps` hypothesis in the summed capstones, on BOTH outcomes (THEOREMS.md:123/:172 all-outcomes):
- SUCCESS — `Frames::constructor_success_capstone(&self,doc,root)` requires `self.ctor_charge()` (NOT a free nat) and ensures the full summed animated bound `ctor_steps() + seq_sum(per_call_bound_seq, reached_count) ≤ C_WORK·(|b|+R+N+P)+C_FIXED`; its body invokes the generic `summed_work_bound_frames_p` with the receiver's actual `ctor_steps()`/`raw_len()`/`canvas_area(doc)`. The generic lemma keeps its free hypothesis as a reusable building block; the capstone is the receiver-bound corollary where that hypothesis is replaced by the constructor-guaranteed `ctor_charge()`. Export-only (no internal call site) is sound here — the success bound rides on the returned receiver's postcondition, whereas the failure bound must be proved at the `Err` return (no receiver escapes).
- FAILURE — `frame_work_budget::constructor_failure_capstone(b,r,nn,core,seg)` requires the mechanical counter bounds (core ≤ `544|b|+109R+12N+4743`, seg ≤ `|b|+1`), applies `constructor_charge_arith` then `summed_work_bound_constructor_failure`, and ensures `core+seg ≤ C_WORK·(|b|+r+nn)+C_FIXED` (P=0). It is INVOKED at BOTH `with_trace` `Err` returns with the ACTUAL counter before the local `work` is dropped — png.rs:2147 (prepare/walk-failure, `r=nn=0` via `frames_shape`) and png.rs:2204 (default-image-data error, `r,nn` = walked shape). Astra confirmed the `(0,0)`-vs-walked-shape split is correct: only a failed walk gets `(0,0)`; Output-OOM-after-Raw retains the completed Raw fill, and default-IDAT failure retains both fills plus the decode's core/segment work.

Astra adversarial review: FIRST pass (on the pre-fix tree, gate green at 7,525/0) found the discharge was NOT wired — a High (constructor-`Err` outcomes unbounded: every new `Err` postcondition was `true`, so `summed_work_bound_constructor_failure` still required the bound it should establish) and a Medium (no code invoked `summed_work_bound_frames_p` with the receiver's values, so the generic lemma still accepted `try_new_steps=0`). Both were inherited gaps, not new undercounts — Astra confirmed the success COUNTING was sound (both walk passes share the counter incl. the R4 retry; reserve/decode/4N-clear precede the snapshot; the zero-valued `from_decoded` belongs to a witness, not the public constructors). The worker fixed both (the two capstones above); the SECOND Astra pass confirmed both closed with no new material defect ("Ship M3 for this scope"). A sandbox reboot interrupted the fix's gate mid-run; the on-disk edits survived (per-module verify run 1016, 329/0, reproduced the tree before the clean re-gate), nothing was committed, and the host/i686 gates above are the post-reboot full runs. Evidence: `evidence/direct-gate3-m3-ctor-host-1019.json`, `evidence/direct-gate3-m3-ctor-i686-1020.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,455 OK).

## T12 Milestone 2 — canonical per-call bound, atomic switch (2026-12-20)

**M2 redefines the per-call bound to its canonical form and switches the real work counter to carry the total; both targets verify clean. Hold for coordinator acceptance (Astra-reviewed, clean for scope).** Full host **1003** and i686 **1004** each verify **7,515 goals, zero errors**, `accepted=True`, against byte-identical source (`source_sha256` matches across targets), unchanged binding pins and vstd pins, with `--no-cheating`, the default solver budget, 256 MiB worker stacks, 8 threads and a 2,400 s liveness-only wall backstop (`wall_timeout_is_liveness_only=True`, `solver_limits_changed=False`). The checkpoint adds **24 goals** to committed M1 (`9c97dc5`, 7,491/0). No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed; `work.rs` unchanged (`C_CALL`/`C_WORK`/`C_FIXED` intact). Changed source vs M1: `png.rs` and `frame_work_budget.rs` only (`git diff 9c97dc5`). No proof holes (no assume/admit/external_body/no_verify); public `try_next(&mut self) -> Result<Option<FrameView<'_>>,TryError>` signature unchanged; no numeric charge inside `wf`/`iterator_wf`/`strict_iterator_wf`.

Canonical bound (in `frame_work_budget.rs`): `per_call_bound(b,doc,pol,k) = C_CALL·(per_call_delta(b,doc.frames[k]) + frame_area(k) + prev_area(k) + saved_fill(b,doc,pol,k))`, with `frame_area = A_n = w·h`, `prev_area = A_{n−1}` (0 at k=0), `saved_fill = N = W·H` when the policy-indexed `is_saved_at(b,doc,pol,k)` holds else 0. `is_saved_at` is POLICY-INDEXED (`reached ∧ qualifies ∧ no earlier qualifier`); the STRICT corollary is the literal frozen case. **No "every record" sign-off claim is made** — that awaits the owner's Q2 decision.

The Δ_0 case is fixed WITHOUT touching the frozen Δ_n: the mechanized span is split into `physical_delta` (always the physical fcTL-to-stop span, ≥38, used for the disjointness input-span sum Σ ≤ |b|) and `per_call_delta` (match on `frame.source`: `Idat ⇒ 0`, `Fdat ⇒ physical_delta`), matching THEOREMS.md:68 (an IDAT-based frame 0's data is inflated by the constructor, not charged to call n). `charged_le_physical` proves `per_call_delta ≤ physical_delta` pointwise, so the physical disjointness sum still bounds Σ Δ_n ≤ |b|. On the decode path the source is established `Fdat` (from `source_partition` plus `FrameJob::wf`'s reader-present clause), so `per_call_delta` reduces to physical there.

The atomic switch feeds the postcondition-bearing `work`, not scratch: `ensure_saved` charges the Saved fill (`canvas.len() = 4N ≤ C_CALL·saved_fill`) into the real `work`; `dispose_and_save` charges disposal (`rect_cost A_{n−1}`) + op==2 save (`rect_cost A_n`) into the real `work` inside `finish_job`; the `draw_selected` reuse path forwards `normalize_reused` (A_0 = N). The M0/M1 `Work::new()` scratch counters are gone. The per-call postcondition (`last_call_core + last_call_seg ≤ pending_call_bound`, guarded by `frame_index().is_some()`) is re-proved on every path: animated decode (972·A_n + save ≤ C_CALL·A_n), IDAT reuse (N = A_0), disposal (≤5·A_{n−1}), SavedAt (4N ≤ C_CALL·N), format-error (decode-only, no advance), OOM (zero-work: `ensure_saved` charges 0 on failed reserve), and fused/terminal/Single (`frame_index()==None` ⇒ postcondition vacuous, charges 0).

`finish_job`'s query was already near the rlimit at M1; the composition initially exceeded it, and `#[verifier::spinoff_prover]` on `finish_job` itself triggered a Verus AIR bug ("undeclared variable fuel…walk_state.wf") in combination with the pre-existing `hide(Doc::wf)`. Resolved by factoring, NOT by raising any limit: `finish_job` proves only the RAW additive bound (opaque `rect_cost` + `tight_image_budget`), and the area-bound + `finish_compose` arithmetic live in `finish_area_bounds` (a new `spinoff_prover` sibling) and `finish_iteration` (a thin wrapper that owns the composition and has solver headroom). `reveal`/`hide`/`spinoff_prover` only — no solver-limit change.

Astra adversarial review (scoped to the `git diff 9c97dc5` of `png.rs`+`frame_work_budget.rs`) found **no concrete undercount** in the changed paths: rectangle/normalization charges follow their actual loops, successful Saved allocation charges the fill length, OOM returns before painting, IDAT reuse does not rescan the span, the fdAT branch proves charged==physical span and the sum compares charged spans pointwise to disjoint physical spans, and the finish helpers compose the same counter across disposal/snapshot/decode including format errors. Its one Medium — the public work guarantee is vacuous on the first successful call of a non-animated `Single` PNG (no acTL): `index()` is `None`, so `try_next` returns `Ok(Some)` under neither the guarded bound nor a zero-work clause, because `next_logged` drops `terminal_logged`'s counters-zero fact before `try_next` can export it — is an **inherited contract gap, not a runtime undercount**. The `frame_index().is_some()` guard (png.rs:2118, :3239) is byte-identical to pre-M2 (`9c97dc5`:2118,:3076), so M2 neither introduced nor widened it. This is gap(b), the scope of Milestone 4; carried there. Astra's warning "do not claim an every-path public postcondition until the Single guarantee reaches `try_next`" is consistent with M2 making no every-record claim.

Evidence: `evidence/direct-gate3-m2-canonical-host-1003.json`, `evidence/direct-gate3-m2-canonical-i686-1004.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,453 OK).

## T12 Milestone 1 — paint-layer instrumentation (2026-12-20)

**M1 instruments the paint layer with a ghost `Work` threaded per THEOREMS.md:68, each primitive carrying a machine-checked charge-equals-count ensures; both targets verify clean. Hold for coordinator acceptance (Astra-approved).** Full host **990** and i686 **991** each verify **7,491 goals, zero errors**, `accepted=True`, against unchanged source, binding pins and vstd pins, with `--no-cheating`, the default solver budget, 256 MiB worker stacks and 8 threads. The checkpoint adds **7 goals** to committed M0 (`7725714`, 7,484/0). Host wall time **~1,296 s**, i686 **~1,314 s**. No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed; `work.rs` unchanged. Changed source: `png.rs` only (`git diff 7725714`).

The new charges are routed into fresh `Work::new()` scratch counters at the three call sites (`finish_job`→`dispose_and_save`, `draw_selected` reuse branch→`normalize_reused`, `selected_logged`→`ensure_saved`), kept PARALLEL to the M0 per-call postcondition `C_CALL·(Δ_n+A_n)` and `finish_job` forwarding, both of which are left byte-identical. This follows the plan-review ordering note: instrument and prove the per-primitive lemmas first, defer the atomic TOTAL-forwarding switch and the canonical `per_call_bound` redefinition to Milestone 2.

Primitives and their charge-equals-count ensures: `clear_rect`/`copy_rect` charge `rect_cost(w,h) = h + 4·w·h` (one outer-row iter + the 4·w per-row byte fill); `zero_alpha_rgb`/`normalize_reused` charge `N` on blend, 0 otherwise; `ensure_saved` charges `4·N` only on the successful Saved fill (failed reservation / Saved-OOM charge 0); `dispose_and_save` is split into `dispose_prev` (disposal, A_{n−1}) and `save_snapshot` (op==2 snapshot, A_n), each a `spinoff_prover` helper query (the pre-existing function sat near the rlimit; factoring resolved the solver load — no limit raised), their aggregate charge composing exactly. `rect_cost` is a new `pub open spec fn` in `png.rs` (not `work.rs`), hidden in the composing fns to keep the `4·w·h` product out of their queries. The `pol==STRICT` guard on `prepare_image_work`'s core bound is lifted to an unguarded bound stated against the actually-returned document (lenient recovery), with the STRICT `still_shape` form as its corollary. `next_fctl` needed no M1 change (M0's `advance_to_fctl` already charges per in-span reader chunk).

Astra adversarial review found one Medium correspondence gap (now closed): the `zero_all` fill was bulk-precharged `bytes` at the caller, checking the charge against the slice width rather than the decoder-owned loop's iteration count (THEOREMS.md:7 bar). Fixed by threading `work` into `zero_all` and charging `work.core(1)` inside its loop with invariant `core_steps == entry + i` and ensures `+ out.len()`, removing the caller bulk charge; `clear_rect`'s `rect_cost` still composes; the constructor canvas-clear uses a fresh scratch. Re-gated 990/991 (count unchanged — the fix relocates where the fill charge is taken). Astra re-confirmed the finding closed, no new issue. No proof holes (no assume/admit/external_body); public `try_next` signature unchanged; no numeric charge inside `wf`/`iterator_wf`/`strict_iterator_wf`. Evidence: `evidence/direct-gate3-m1-paint-host-0990.json`, `evidence/direct-gate3-m1-paint-i686-0991.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,451 OK).

## T12 Milestone 0 — late-fcTL-scan fix + positional pin (2026-12-20)

**M0 is committed (`64788f9`) and Astra-approved. This follow-up gated edit corrects the three stale accounting comments Astra flagged; both targets re-verify clean. Hold for coordinator acceptance.** Full host **982** and i686 **983** each verify **7,484 goals, zero errors**, `accepted=True`, against unchanged source, binding pins and vstd pins, with `--no-cheating`, the default solver budget, 256 MiB worker stacks and 8 threads. The goal count is unchanged from committed M0 (comment-only source change) and adds **12 goals** to accepted baseline `3f13684` (7,472/0). Host wall time is **1,174.29 s (19m34s)**; i686 is **1,190.61 s (19m51s)** — both under the 1,500 s process cap (the earlier 980/981 runs were slower on a cold build cache). No timeout, solver option, rlimit, constant, vstd pin, RUST_MIN_STACK or frozen text changed. Changed source vs committed M0: `reader.rs` and `png.rs`, comment-only (verified by `git diff 64788f9`); `witness_frame.rs` byte-identical. Evidence: `evidence/direct-gate3-m0-host-0982.json`, `evidence/direct-gate3-m0-i686-0983.json`, hashed in `evidence/SHA256SUMS` (`sha256sum -c` all 1,449 OK); superseded `-0980`/`-0981` removed.

The bug (real): `next_fctl` ran on the call AFTER a frame, scanning from the previous frame's reader stop to the next fcTL. Under RecommendedBeta (IgnoreTail), the frame data reader returns on the first complete zlib stream without draining the trailing in-span empty fdAT/IDAT chunks, so frame n's trailing empty chunks were scanned on call n+1 and charged to Δ_{n+1}, exceeding the per-call selector budget. A frame-0 fdAT span of one valid chunk followed by 200,000 empty fdAT chunks drove >200k selector iterations on call 1 against a ~104k budget. STRICT drains past the Adler, so it never hit the mis-attribution.

The fix is internal — no frozen-text, wf-numeric, solver or public-signature change. The selector scan moved INTO the successful frame's own call: `draw_selected` now calls the private `advance_past_frame` helper after the decode drains, advancing from the drained boundary to the next fcTL and charging each trailing chunk to THIS call's `work`. The entry selector loop is gone; `select_control` reads the pinned control directly (`frame_at`+parse). The positional pin lives in `Frames::source_wf` as `state.pinned` (every committed live Anim cursor sits exactly on its own fcTL), established at construction and `commit_source`, threaded through `begin_next`/`select`. It is purely positional — no numeric charge in any wf predicate — and refines the existential re-walk cursor through `advance_pin` (`resume_cursor_wf`+`select_frame`+`fctl_fixed_point`). `advance_to_fctl` charges at loop entry so the terminal returning iteration is counted: its core increment is `reader_count + 1`, equal to the concrete loop-body-iteration count THEOREMS.md:68 requires (one per reader chunk plus the returning iteration), preserving the counter↔model-steps correspondence (THEOREMS.md:7). The per-call `work` postcondition stays `C_CALL·(Δ_n + A_n)`; the moved advance walks a suffix of frame n's own reader chunks plus the returning iteration (`adv ≤ seg_count + 1`, `12·seg_count ≤ Δ_n`), absorbed by the existing span-coefficient slack via `per_call_image_fits_advance` (`514·Δ + 4226 ≤ 1024·Δ` for `Δ ≥ 38`; no constant moved).

`draw_selected` sat at the solver's default rlimit at baseline; the moved advance pushed it over. The advance lives in its own `spinoff_prover` helper query, each sub-obligation (reader-count bound, per-call work bound, frames↔frame_ranges bridge, boundary/pin) in an isolated `assert ... by` block, and `draw_selected` keeps the recursive reader/next-frame and per-call-work specs opaque (`hide`), revealing each only inside the block that discharges it. No rlimit was raised.

Changed source: `png.rs` (advance helper, `draw_selected` restructure, hides), `reader.rs` (`advance_to_fctl`, `remaining_le_count`, the drained-state `reader_chunk` conjunct, `is_fdat` on `start_pos_preserved`), `frame_state.rs` (`pinned`, pinned `select`/`select_control`, `resume_state` pin), `frame_capture.rs` (`advance_pin`), `frame_work_budget.rs` (`per_call_image_fits_advance`), `frame_model.rs` (`measure_data` forwards `source_frame`; the measurement loop re-pins its resume at the STRICT-drained boundary, mirroring `finish_job`). No proof holes (no assume/admit/external_body).

`tests/t12_selector_regression.rs` (executable, non-verified) decodes a 2-frame fdAT APNG under both records: 200,000 trailing empty fdAT chunks under RecommendedBeta yields the two correct frames (the old counterexample), and a 3-empty instance is byte-identical under STRICT and RecommendedBeta. Both animation frames are fdAT-based, so frame 1 is index 1 — runtime non-vacuity of the moved advance and the index≥1 pin.

Stale comments corrected (this gated edit): `reader.rs:220` (now: the advance charges `reader_count + 1`, bounded by `seg_count + 1`), `reader.rs:363` (now: ONE core step at loop entry per body iteration — one per reader chunk plus the terminal returning iteration — total `reader_count + 1`), and `png.rs:2394` (now: `adv ≤ seg_count + 1`). All comment-only; the entry-charge accounting itself was fixed and gated in committed M0 `64788f9`.

Still deferred for a dedicated effort: the Verus index≥1 non-vacuity witness in `witness_frame.rs` (still drives to index 0 via a purely structural, empty-data model walk). A faithful index≥1 witness is NOT a small extension — the coordinator's requirement is a live Anim index ≥ 1 reached via a NON-draining inflate with the moved advance exercised non-vacuously, which needs (a) a new multi-frame byte fixture whose frame 0 carries a complete zlib stream followed by trailing in-span chunks, (b) a full hand-proof of the 2-frame model drive (`accepted()`) with every `by (compute)` byte/CRC fact, and (c) a successful early-Ok inflate that leaves frame 0's reader non-drained so `advance_to_fctl` scans ≥1 chunk before re-pinning the index-1 resume. The existing witness explicitly does only structural transport/counting (empty compressed fields), so a non-draining-inflate witness is a new successful-decode leaf, not an edit of it. Scoped out of this gated edit per the coordinator's fallback to avoid unbounded time; `tests/t12_selector_regression.rs` covers index≥1 and the moved advance at runtime (200k trailing empty fdATs under RecommendedBeta yield both correct frames) meanwhile. The owner deferred the full STRICT/RecommendedBeta differential corpus (`tools/probe_diff.py`): the policy-draft oracles and git-ignored vector files are absent from this workspace; the regression test's small instance is a targeted differential. Astra adversarial review approved the M0 fix (HIGH off-by-one closed by the entry charge; no new material defect; 980/981 confirmed 7,484/0 with all hashes matching).

## M6 T10 — Strict operational precedence (2026-11-27)

**T10 is proved for Strict; HOLD for coordinator acceptance.** Full host **852** and i686 **855** each verify **7,375 goals, zero errors**, against identical **114-file inventories**, including every existing witness leaf. The checkpoint adds **46 goals** to accepted `3694dfd`. Both runs use full-crate `--no-cheating`, the default **30,000,000 solver budget**, 256 MiB worker stacks and unchanged **3,600-second process caps**. Host wall time is **3,287.59 seconds (54m48s)**; i686 wall time is **3,287.65 seconds (54m48s)**. One serial host+i686 replay costs **6,575.24 seconds (1h49m35s)**. The host warning fired at 48 minutes; neither target reached the mandatory 58-minute stop. No timeout, solver budget, gate, limit or cache changed.

`precedence_model` proves the first failing data point and its converse: the complete bounded inflate result precedes short-image length checking, then nonempty passes and rows follow stream order, with each row's filter check before its palette-index check. The defining-module document observations and `precedence_walk` exclude the ICC profile-cap error from the unchanged whole walk. `precedence` composes these observations with the accepted complete MS/MS16, constructor, iterator and MI contracts. Its arbitrary `Error` parameters cover all **62 frozen errors** without inventing a numeric priority order. Constructor errors remain walk/default-data errors; iterator errors identify the first failing frame after the successful prefix. `IccProfileTooLarge` is excluded from still, constructor and iterator results and can originate only in ICC measurement.

The reservation consequences use actual sealed logs and the accepted request order. Raw and Output cannot displace a walk error; any displaced still/default-image error has a default-data point. Saved occurs only at canonical reached `SavedAt` and cannot displace a default-data or earlier-frame error. IccWindow follows a successful walk and precedes measurement. Icc follows successful measurement; the existing L-LIMIT-MONO corollary proves its exact-sized second pass succeeds, so Icc cannot displace a format error. Complete still equality excludes partial returned images. The public terminal-step/log/idle-work contracts and the accepted arbitrary finite-fusion theorem exclude a second iterator error and later native work.

`precedence_public` makes real logged still8, still16, frame-constructor and ICC calls and an arbitrary reachable native `try_next` call. A proof-only defining-module observer exposes the established iterator history; it does not measure future frames. Every existing native algorithm, model definition, public contract, totality certificate and witness remains unchanged. No allocation-success antecedent or trust declaration was added. Native runtime **853** passes release/fault/council tests, cap/allocation self-tests and no_std; frozen conformance remains **846/848**, with exactly the two prescribed E7 skips. Public-error control **854** passes **72/72**. The source control independently matches the closed frozen error inventory, rejects duplicate/omitted/unexpected inventories and preserves all **1,393 historical evidence hashes**. Final-control and integrity evidence must pass before this checkpoint is handed back; `evidence/m6-t10-packet.json` and `evidence/m6-t10-proof-map.json` bind those gates and the proof anchors.

The first full host attempt **848** finished in **3,340.55 seconds (55m41s)** with 7,374 verified and one failed postcondition in the newly added finite-fusion wrapper; it earns no verification credit. Explicit instantiation of the accepted theorem's conjuncts repaired that wrapper, and diagnostic **851** passed 15/0 without credit before the fresh full gates above. The failed attempt and its exact source remain under `/home/ws/m6-t10/3694dfd-20261127/failed-host-0848/`; all durable drivers remain under `/home/ws/m6-t10/3694dfd-20261127/`.

M6 is not signed off. Mutation sets, CAPS-SYM and the owner decision on their aggregate full-crate cost remain pending. Named-policy iterator 2b remains paused. No protected/QUESTIONS edit, witness reclassification, cache build, commit or push occurred.

## M6 E6-M4-A7 — all 36 interlace records complete (2026-11-27)

**All 36 A7 records are complete at M6; hold for coordinator acceptance.** The 31 remaining records extend reviewed C1 additively. Full host **839** and i686 **842** each verify **7,329, zero errors**, against identical 110-file inventories with every existing generated leaf, `--no-cheating`, default solver limits, 256 MiB stacks and unchanged **3,600-second process caps**. Times are **55m41s host** and **55m55s i686**; the checkpoint adds **283 goals** to accepted C1. The host warning remains 48 minutes; the owner-directed approach monitor stops/reports at 58 minutes rather than changing a cap or gate.

Every complete independent MS witness proves both frozen dimensions and all pixel bytes, then makes a real ordinary `png::try_decode_still` call retaining unrestricted model/native equality and actual OOM request membership. The full set contains **453 pixels and 1,812 physical RGBA bytes**; 31 records with 251 pixels and 1,004 bytes are newly complete. Expected values come only from frozen VECTORS, never a decoder or reconstruction hint.

The 144 nonempty-pass certificates use the reviewed Adam7 `source_coordinate` inverse/forward composition and strided expected pass rows, not the noninterlaced image argument. Untrusted scanline hints are checked through unchanged filter contracts. Every accepted C1 function, shared lemma and document-model corollary remains byte-for-byte unchanged; only generated witness tails append. No model definition, native body or public contract changes. The independent auditor specifies all three formats and twelve shapes independently, rejects duplicate names before counting, requires exact set equality and rejects changed pixel/dimension and duplicate/omitted/unexpected-index controls. Raw reproduction matches both generated modules and the repository-relative index. All 1,373 historical evidence hashes remain unchanged.

| Frozen record | Current E6 assignment | Complete model / ordinary public witness |
|---|---|---|
| `interlace/ct0-d1-8x8` | complete at M6 | `model_complete_interlace_ct0_d1_8x8` / `public_complete_interlace_ct0_d1_8x8` |
| `interlace/ct6-d16-8x8` | complete at M6 | `model_complete_interlace_ct6_d16_8x8` / `public_complete_interlace_ct6_d16_8x8` |
| `interlace/ct3-d4-8x8` | complete at M6 | `model_complete_interlace_ct3_d4_8x8` / `public_complete_interlace_ct3_d4_8x8` |
| `interlace/ct6-d16-1x9` | complete at M6 | `model_complete_interlace_ct6_d16_1x9` / `public_complete_interlace_ct6_d16_1x9` |
| `interlace/ct3-d4-1x1` | complete at M6 | `model_complete_interlace_ct3_d4_1x1` / `public_complete_interlace_ct3_d4_1x1` |
| `interlace/ct0-d1-1x1` | complete at M6 | `model_complete_interlace_ct0_d1_1x1` / `public_complete_interlace_ct0_d1_1x1` |
| `interlace/ct6-d16-1x1` | complete at M6 | `model_complete_interlace_ct6_d16_1x1` / `public_complete_interlace_ct6_d16_1x1` |
| `interlace/ct0-d1-1x2` | complete at M6 | `model_complete_interlace_ct0_d1_1x2` / `public_complete_interlace_ct0_d1_1x2` |
| `interlace/ct6-d16-1x2` | complete at M6 | `model_complete_interlace_ct6_d16_1x2` / `public_complete_interlace_ct6_d16_1x2` |
| `interlace/ct3-d4-1x2` | complete at M6 | `model_complete_interlace_ct3_d4_1x2` / `public_complete_interlace_ct3_d4_1x2` |
| `interlace/ct0-d1-2x1` | complete at M6 | `model_complete_interlace_ct0_d1_2x1` / `public_complete_interlace_ct0_d1_2x1` |
| `interlace/ct6-d16-2x1` | complete at M6 | `model_complete_interlace_ct6_d16_2x1` / `public_complete_interlace_ct6_d16_2x1` |
| `interlace/ct3-d4-2x1` | complete at M6 | `model_complete_interlace_ct3_d4_2x1` / `public_complete_interlace_ct3_d4_2x1` |
| `interlace/ct0-d1-1x5` | complete at M6 | `model_complete_interlace_ct0_d1_1x5` / `public_complete_interlace_ct0_d1_1x5` |
| `interlace/ct6-d16-1x5` | complete at M6 | `model_complete_interlace_ct6_d16_1x5` / `public_complete_interlace_ct6_d16_1x5` |
| `interlace/ct3-d4-1x5` | complete at M6 | `model_complete_interlace_ct3_d4_1x5` / `public_complete_interlace_ct3_d4_1x5` |
| `interlace/ct0-d1-5x1` | complete at M6 | `model_complete_interlace_ct0_d1_5x1` / `public_complete_interlace_ct0_d1_5x1` |
| `interlace/ct6-d16-5x1` | complete at M6 | `model_complete_interlace_ct6_d16_5x1` / `public_complete_interlace_ct6_d16_5x1` |
| `interlace/ct3-d4-5x1` | complete at M6 | `model_complete_interlace_ct3_d4_5x1` / `public_complete_interlace_ct3_d4_5x1` |
| `interlace/ct0-d1-2x2` | complete at M6 | `model_complete_interlace_ct0_d1_2x2` / `public_complete_interlace_ct0_d1_2x2` |
| `interlace/ct6-d16-2x2` | complete at M6 | `model_complete_interlace_ct6_d16_2x2` / `public_complete_interlace_ct6_d16_2x2` |
| `interlace/ct3-d4-2x2` | complete at M6 | `model_complete_interlace_ct3_d4_2x2` / `public_complete_interlace_ct3_d4_2x2` |
| `interlace/ct0-d1-3x3` | complete at M6 | `model_complete_interlace_ct0_d1_3x3` / `public_complete_interlace_ct0_d1_3x3` |
| `interlace/ct6-d16-3x3` | complete at M6 | `model_complete_interlace_ct6_d16_3x3` / `public_complete_interlace_ct6_d16_3x3` |
| `interlace/ct3-d4-3x3` | complete at M6 | `model_complete_interlace_ct3_d4_3x3` / `public_complete_interlace_ct3_d4_3x3` |
| `interlace/ct0-d1-4x4` | complete at M6 | `model_complete_interlace_ct0_d1_4x4` / `public_complete_interlace_ct0_d1_4x4` |
| `interlace/ct6-d16-4x4` | complete at M6 | `model_complete_interlace_ct6_d16_4x4` / `public_complete_interlace_ct6_d16_4x4` |
| `interlace/ct3-d4-4x4` | complete at M6 | `model_complete_interlace_ct3_d4_4x4` / `public_complete_interlace_ct3_d4_4x4` |
| `interlace/ct0-d1-5x5` | complete at M6 | `model_complete_interlace_ct0_d1_5x5` / `public_complete_interlace_ct0_d1_5x5` |
| `interlace/ct6-d16-5x5` | complete at M6 | `model_complete_interlace_ct6_d16_5x5` / `public_complete_interlace_ct6_d16_5x5` |
| `interlace/ct3-d4-5x5` | complete at M6 | `model_complete_interlace_ct3_d4_5x5` / `public_complete_interlace_ct3_d4_5x5` |
| `interlace/ct0-d1-9x1` | complete at M6 | `model_complete_interlace_ct0_d1_9x1` / `public_complete_interlace_ct0_d1_9x1` |
| `interlace/ct6-d16-9x1` | complete at M6 | `model_complete_interlace_ct6_d16_9x1` / `public_complete_interlace_ct6_d16_9x1` |
| `interlace/ct3-d4-9x1` | complete at M6 | `model_complete_interlace_ct3_d4_9x1` / `public_complete_interlace_ct3_d4_9x1` |
| `interlace/ct0-d1-1x9` | complete at M6 | `model_complete_interlace_ct0_d1_1x9` / `public_complete_interlace_ct0_d1_1x9` |
| `interlace/ct3-d4-1x9` | complete at M6 | `model_complete_interlace_ct3_d4_1x9` / `public_complete_interlace_ct3_d4_1x9` |

All **117 distinct moved records and 118 assignments** now have complete M6 witnesses, and the seven prior complete errors remain unchanged. E6 clause 6's moved-witness requirement is satisfied; this does not sign off M6 or remove the remaining T10, mutation or CAPS-SYM obligations. Independent acceptance is pending. Named-policy iterator 2b remains paused; no recovered-bit work is included.

Runtime **840** passes release/fault/council tests, cap/allocation self-tests and no_std; frozen conformance remains **846/848** with exactly the two prescribed skips. Public-error control **841** passes **72/72**. Final control **843** binds source inventories, original/C1 prefix preservation, the accepted Adam7 composition, independent frozen literals/schedules, raw reproduction, cache pins and historical hashes. The timing evidence records the actual accumulated full-36 baseline and largest default-budget certificates; diagnostics earn no checkpoint credit. No protected/QUESTIONS edit, trust shortcut, cache build, solver/process-limit increase, module-scoped acceptance, mutation/CAPS-SYM methodology change, commit or push occurred. Durable drivers remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m6-e6-m4-a7/223a5ef-20261127`.

## M6 E6-M4-A7-C1 — five-record Adam7 calibration (2026-11-27)

**Five interlace records are complete at M6; hold before the remaining 31 A7 records.** Full host **832** and i686 **835** each verify **7,046, zero errors**, against identical 109-file inventories with every existing leaf, `--no-cheating`, default solver limits, 256 MiB stacks and unchanged 3,600-second process caps. Times are **52m54s host** and **53m16s i686**. The checkpoint adds **62 goals** to accepted 35-FILT. Independent acceptance remains pending.

The batch covers 8x8 grey1, indexed4 and RGBA16, a 1x9 RGBA16 strip and a degenerate 1x1 indexed image: **202 pixels and 808 physical RGBA bytes**. Each independent complete MS witness proves both dimensions and every frozen output byte, then calls ordinary `png::try_decode_still` on the actual byte array with unrestricted model/native equality and actual OOM request membership. Expected values come only from frozen VECTORS; reconstruction hints remain untrusted and are checked against unchanged filter contracts.

The new generic composition calls the accepted Adam7 `paint_model::source_coordinate` theorem, which identifies the canonical inverse pass/column/row and its forward image coordinates. Each pass row proves colour equality against a strided selection of the full frozen output. The generic proof links each physical output byte to that selected source cell; it does not reuse the noninterlaced image proof. Twenty-six nonempty-pass certificates expose the cost and budget margin of pass-level granularity. A defining-module observation identifies the actual initial PLTE range and absent tRNS; two trailing actual transitions preserve those fields. Existing C1 lemmas, document-model definitions, native decoder bodies and all original M4 certificates remain unchanged.

The independent auditor specifies the five-name schedule independently, rejects duplicate index entries before summing and requires exact set equality. It checks every output literal and native byte array and rejects changed pixel/width/height literals plus duplicate/omitted/unexpected-index controls. These literal controls are not a decoder mutation campaign. The generator reproduces both generated Rust modules and its repository-relative index as raw bytes. All 1,349 historical evidence hashes remain unchanged.

A separate diagnostic-only resource probe checks **all 144 nonempty-pass colour certificates across all 36 frozen A7 records** at default limits. Every pass fits below 30,000,000 units; RGBA16 8x8 pass 7 remains the largest at **26,076,955**, leaving **3,923,045 units (13.08%)**. The largest pass among the other 31 records uses **3,915,465 units**. No finer row splitting is required for this measured frozen schedule. Those 31 records received only temporary pass/spec probes, not complete-model/public witnesses; the driver restored byte-identical five-record canonical inputs before both acceptance runs. The resource report binds the diagnostic variant separately and supplies no checkpoint credit.

| Frozen record | Current E6 assignment | Complete model / ordinary public witness |
|---|---|---|
| `interlace/ct0-d1-8x8` | complete at M6 | `model_complete_interlace_ct0_d1_8x8` / `public_complete_interlace_ct0_d1_8x8` |
| `interlace/ct6-d16-8x8` | complete at M6 | `model_complete_interlace_ct6_d16_8x8` / `public_complete_interlace_ct6_d16_8x8` |
| `interlace/ct3-d4-8x8` | complete at M6 | `model_complete_interlace_ct3_d4_8x8` / `public_complete_interlace_ct3_d4_8x8` |
| `interlace/ct6-d16-1x9` | complete at M6 | `model_complete_interlace_ct6_d16_1x9` / `public_complete_interlace_ct6_d16_1x9` |
| `interlace/ct3-d4-1x1` | complete at M6 | `model_complete_interlace_ct3_d4_1x1` / `public_complete_interlace_ct3_d4_1x1` |

Coverage completes **86 distinct moved records and 87 assignments**, leaving **31 A7 records**; all seven prior complete errors remain unchanged. The source-bound calibration records actual full-run and shared/pass costs, projected accumulated A7 crate time and representative full-crate mutant cost. Only the unfiltered full replays earn checkpoint credit. The coordinator must decide the remaining A7 scope from these measured numbers; E6 clause 6 and M6 sign-off remain blocked, and 2b stays paused.

Runtime **833** passes release/fault/council tests, cap/allocation self-tests and no_std; frozen conformance remains **846/848** with exactly the two prescribed skips. Public-error control **834** passes **72/72**. Final control **836** binds source inventories, actual Adam7 mapping and palette observations, independent literals/schedules, raw reproduction, original prefix preservation and historical hashes. No protected/QUESTIONS edit, trust shortcut, guard/solver/process-limit change, cache build, mutation/CAPS-SYM methodology change, commit or push occurred. Durable drivers remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m6-e6-m4-a7-cal/0a07e94-20261127`.

## M6 E6-M4-FILT — all 35 filter records complete (2026-11-25)

**All 35 filter records are complete at M6: the 28 remaining records extend accepted C1 additively.** Full host **820** and i686 **823** each verify **6,984, zero errors**, against identical 106-file inventories with every existing leaf, `--no-cheating`, default solver limits, 256 MiB stacks and unchanged 3,600-second process caps. Times are **49m22s host** and **49m56s i686**. The checkpoint adds **168 goals** to accepted C1. Independent acceptance remains pending.

Each record proves every frozen dimension and all 96 RGBA bytes against independent complete MS, then makes a real ordinary `png::try_decode_still` call retaining full native/model equality and actual OOM request membership. The 35 records contain **840 pixels and 3,360 physical RGBA bytes**; 28 records with 672 pixels and 2,688 bytes are newly complete. Expected values come only from frozen VECTORS; reconstruction hints remain untrusted and checked through unchanged filter contracts. Every accepted C1 function, shared row lemma and document-model corollary remains byte-for-byte unchanged. Only generated witness tails append; no original model, public contract or native body changes.

The independent auditor checks all 35 full output literals, exact public function names and actual native byte arrays, and rejects changed pixel/width/height literals. It independently specifies the full E6 FILT batch set, rejects duplicate index entries before summing, requires exact schedule equality, and rejects duplicate/omitted/unexpected-index negative controls, resolving the low finding in the passing Astra C1 review. These literal controls are not a decoder mutation campaign. The new generator reproduces both complete Rust modules and its repository-relative index as raw bytes. All 1,329 historical evidence hashes remain unchanged.

| Frozen record | Current E6 assignment | Complete model / ordinary public witness |
|---|---|---|
| `filter/0-ct0-d1` | complete at M6 | `model_complete_filter_0_ct0_d1` / `public_complete_filter_0_ct0_d1` |
| `filter/1-ct0-d8` | complete at M6 | `model_complete_filter_1_ct0_d8` / `public_complete_filter_1_ct0_d8` |
| `filter/2-ct0-d16` | complete at M6 | `model_complete_filter_2_ct0_d16` / `public_complete_filter_2_ct0_d16` |
| `filter/3-ct2-d8` | complete at M6 | `model_complete_filter_3_ct2_d8` / `public_complete_filter_3_ct2_d8` |
| `filter/4-ct2-d16` | complete at M6 | `model_complete_filter_4_ct2_d16` / `public_complete_filter_4_ct2_d16` |
| `filter/1-ct4-d8` | complete at M6 | `model_complete_filter_1_ct4_d8` / `public_complete_filter_1_ct4_d8` |
| `filter/4-ct6-d16` | complete at M6 | `model_complete_filter_4_ct6_d16` / `public_complete_filter_4_ct6_d16` |
| `filter/0-ct0-d8` | complete at M6 | `model_complete_filter_0_ct0_d8` / `public_complete_filter_0_ct0_d8` |
| `filter/0-ct0-d16` | complete at M6 | `model_complete_filter_0_ct0_d16` / `public_complete_filter_0_ct0_d16` |
| `filter/0-ct2-d8` | complete at M6 | `model_complete_filter_0_ct2_d8` / `public_complete_filter_0_ct2_d8` |
| `filter/0-ct2-d16` | complete at M6 | `model_complete_filter_0_ct2_d16` / `public_complete_filter_0_ct2_d16` |
| `filter/0-ct4-d8` | complete at M6 | `model_complete_filter_0_ct4_d8` / `public_complete_filter_0_ct4_d8` |
| `filter/0-ct6-d16` | complete at M6 | `model_complete_filter_0_ct6_d16` / `public_complete_filter_0_ct6_d16` |
| `filter/1-ct0-d1` | complete at M6 | `model_complete_filter_1_ct0_d1` / `public_complete_filter_1_ct0_d1` |
| `filter/1-ct0-d16` | complete at M6 | `model_complete_filter_1_ct0_d16` / `public_complete_filter_1_ct0_d16` |
| `filter/1-ct2-d8` | complete at M6 | `model_complete_filter_1_ct2_d8` / `public_complete_filter_1_ct2_d8` |
| `filter/1-ct2-d16` | complete at M6 | `model_complete_filter_1_ct2_d16` / `public_complete_filter_1_ct2_d16` |
| `filter/1-ct6-d16` | complete at M6 | `model_complete_filter_1_ct6_d16` / `public_complete_filter_1_ct6_d16` |
| `filter/2-ct0-d1` | complete at M6 | `model_complete_filter_2_ct0_d1` / `public_complete_filter_2_ct0_d1` |
| `filter/2-ct0-d8` | complete at M6 | `model_complete_filter_2_ct0_d8` / `public_complete_filter_2_ct0_d8` |
| `filter/2-ct2-d8` | complete at M6 | `model_complete_filter_2_ct2_d8` / `public_complete_filter_2_ct2_d8` |
| `filter/2-ct2-d16` | complete at M6 | `model_complete_filter_2_ct2_d16` / `public_complete_filter_2_ct2_d16` |
| `filter/2-ct4-d8` | complete at M6 | `model_complete_filter_2_ct4_d8` / `public_complete_filter_2_ct4_d8` |
| `filter/2-ct6-d16` | complete at M6 | `model_complete_filter_2_ct6_d16` / `public_complete_filter_2_ct6_d16` |
| `filter/3-ct0-d1` | complete at M6 | `model_complete_filter_3_ct0_d1` / `public_complete_filter_3_ct0_d1` |
| `filter/3-ct0-d8` | complete at M6 | `model_complete_filter_3_ct0_d8` / `public_complete_filter_3_ct0_d8` |
| `filter/3-ct0-d16` | complete at M6 | `model_complete_filter_3_ct0_d16` / `public_complete_filter_3_ct0_d16` |
| `filter/3-ct2-d16` | complete at M6 | `model_complete_filter_3_ct2_d16` / `public_complete_filter_3_ct2_d16` |
| `filter/3-ct4-d8` | complete at M6 | `model_complete_filter_3_ct4_d8` / `public_complete_filter_3_ct4_d8` |
| `filter/3-ct6-d16` | complete at M6 | `model_complete_filter_3_ct6_d16` / `public_complete_filter_3_ct6_d16` |
| `filter/4-ct0-d1` | complete at M6 | `model_complete_filter_4_ct0_d1` / `public_complete_filter_4_ct0_d1` |
| `filter/4-ct0-d8` | complete at M6 | `model_complete_filter_4_ct0_d8` / `public_complete_filter_4_ct0_d8` |
| `filter/4-ct0-d16` | complete at M6 | `model_complete_filter_4_ct0_d16` / `public_complete_filter_4_ct0_d16` |
| `filter/4-ct2-d8` | complete at M6 | `model_complete_filter_4_ct2_d8` / `public_complete_filter_4_ct2_d8` |
| `filter/4-ct4-d8` | complete at M6 | `model_complete_filter_4_ct4_d8` / `public_complete_filter_4_ct4_d8` |

Coverage completes **81 distinct moved records and 82 assignments**, leaving **36 A7 records**. The seven prior complete errors remain unchanged. Before completing A7, run a small calibration spanning Adam7 coordinate/scatter composition, indexed palette observations and pass granularity, with full host+i686 assurance, then report measured/prospective accumulated times and hold. E6 clause 6 and M6 sign-off remain blocked; 2b remains paused.

Runtime **821** passes release/fault/council tests, cap/allocation self-tests and no_std; frozen conformance is **846/848** with exactly two prescribed skips. Public-error control **822** passes **72/72**. Final control **824** checks source inventories, pins, independent literals, raw reproduction, C1 prefix preservation and historical hashes. The source-bound timing summary distinguishes full acceptance from diagnostic-only timings; no selected-module run earns checkpoint credit. No protected/QUESTIONS edit, trust shortcut, guard/solver/process-limit change, cache build, mutation/CAPS-SYM methodology change, commit or push occurred. Durable drivers remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m6-e6-m4-filt/16cb22f-20261125`.

## M6 E6-M4-FILT-C1 — seven-record row-proof calibration (2026-11-25)

**Seven filter records are complete at M6; hold before the remaining M4 records.** Full host **812** and i686 **815** each verify **6,816, zero errors**, against identical 105-file inventories with all existing generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and unchanged **3,600-second process caps per target**. The checkpoint adds **55 goals** to the accepted 6,761-goal E6-M5-F baseline. Wall times are **47m24s host** and **50m09s i686**; the host warning threshold remains 48 minutes. Independent checkpoint review and overall M6 sign-off remain pending.

The seven records cover all seven filter formats and all five filters, including Paeth RGB16 and RGBA16. Each complete independent MS proof checks both frozen dimensions and all **96 RGBA bytes per record: 168 pixels and 672 physical bytes**. One four-row proof per record checks untrusted intermediate scanline hints against unchanged filter-model contracts, evaluates each mathematical colour byte, and composes finite row equality with a shared canonical MS row equation. Expected bytes come only from `spec-frozen/VECTORS.json`, never from the hints or a decoder. The generic row helper is proof-only; it does not replace an executable converter.

Three additive defining-module observations prove preservation of header, PLTE and tRNS across the existing strict IDAT/IEND ownership, ordering and framed-step definitions. A separate two-step composition observes the bare file's actual colour context; the original M4 certificate independently establishes walk success. Every original M4 certificate remains byte-for-byte unchanged, and no existing model, contract or native body changes. Each ordinary witness calls `png::try_decode_still` on the real frozen byte array and retains the accepted unrestricted model/native relation and actual OOM request membership. No proof assumes successful allocation.

The independent fixture auditor imports neither generator nor decoder, checks every literal and actual native byte array, and rejects changed pixel, width and height literals. These three literal-only controls are not a decoder mutation campaign. The generator reproduces both Rust modules and the repository-relative index as raw bytes. All 1,309 historical evidence hashes remain unchanged.

| Frozen record | Current E6 assignment | Complete model / ordinary public witness |
|---|---|---|
| `filter/0-ct0-d1` | complete at M6 | `model_complete_filter_0_ct0_d1` / `public_complete_filter_0_ct0_d1` |
| `filter/1-ct0-d8` | complete at M6 | `model_complete_filter_1_ct0_d8` / `public_complete_filter_1_ct0_d8` |
| `filter/2-ct0-d16` | complete at M6 | `model_complete_filter_2_ct0_d16` / `public_complete_filter_2_ct0_d16` |
| `filter/3-ct2-d8` | complete at M6 | `model_complete_filter_3_ct2_d8` / `public_complete_filter_3_ct2_d8` |
| `filter/4-ct2-d16` | complete at M6 | `model_complete_filter_4_ct2_d16` / `public_complete_filter_4_ct2_d16` |
| `filter/1-ct4-d8` | complete at M6 | `model_complete_filter_1_ct4_d8` / `public_complete_filter_1_ct4_d8` |
| `filter/4-ct6-d16` | complete at M6 | `model_complete_filter_4_ct6_d16` / `public_complete_filter_4_ct6_d16` |

Coverage now completes **53 distinct moved records and 54 assignments**, leaving **64 distinct records: 28 FILT and 36 A7**. The seven prior complete errors remain unchanged. E6 clause 6 and M6 sign-off remain blocked. The source-bound calibration evidence records measured full-run times, diagnostic shared/per-record costs, projections for all 35 FILT and accumulated 36 A7 records, and a representative full-crate mutant run. Diagnostic timing and selected-module runs earn no checkpoint credit. Baseline timing variation and unimplemented A7 scatter proofs remain explicit uncertainties; neither timeout nor a filtered run counts as mutant rejection.

Runtime **813** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the prescribed two skips. Public-error control **814** passes **72/72**. Final control **817** binds full inventories, independent literal auditing, raw reproduction, unchanged original certificates/definitions/contracts, historical hashes, vstd pins and whitespace. Durable drivers and development archives remain outside the repository under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m6-e6-m4-filt-cal/ff3a28f-20261125`.

No protected/QUESTIONS edit, trust shortcut, guard change, solver/process-limit change, cache build, Cargo verification, named-policy iterator work, mutation campaign, CAPS-SYM, worker commit or push occurred. The coordinator must decide the next M4 scope from the measured calibration before implementation resumes; named-policy iterator 2b remains paused.

## M6 E6-M5-F — complete frame content witnesses (2026-11-25)

**All 13 frame content records are complete at M6.** Full host **799** and i686 **802** each verify **6,761, zero errors**, against identical 102-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and unchanged **3,600-second process caps per target**. Wall times are **49m34s host** and **46m43s i686**. The host warning threshold remains 48 minutes; independent checkpoint review and overall M6 sign-off remain pending.

Each pure model witness proves the independent complete MFr result against every frozen canvas byte, rectangle, raw delay pair (including denominator zero), dispose/blend control, plays and terminal IEND/format error. The generator reads every expected field only from `spec-frozen/VECTORS.json`. The original M5 certificate prefix remains byte-for-byte unchanged. Appended bridges instantiate its accepted model/data/scan/content contracts on the canonical frame fold; they do not reopen the M2/M4/M5 algorithms.

The proof-only composition helper proves that the independent canonical draw satisfies the existing MK observation and footprint premises. Its defining-module `complete_progress_intro` bridge reveals the unchanged progress predicate and uses accepted source-coordinate bounds to show every source coordinate is visited at completion. The two defining-module constructor/call observation bridges reveal the unchanged accepted 2a relations. No existing model definition, certificate body, public contract or native decoder body changes.

Every public witness supplies the actual frozen byte array to a shared ordinary iterator driver. That driver calls `Frames::try_new` once, calls `Frames::try_next` for every expected frame and the terminal result, and retains ghost observations by appending each actual `FrameView::model_value`. The checked transcript exports exact native Info, the full native frame sequence, the actual terminal format error or IEND, and actual ordinary OOM request membership. The driver checks Strict `recovered=false` and one additional fused call with an unchanged log and idle native work. No model proof assumes successful allocation, and no executable expected canvas replaces a native call.

The independent fixture auditor imports neither a generator nor a decoder. It checks **24 complete canvases and 1,108 physical bytes**, every control, plays and terminal field. Seven in-memory literal-only negative controls reject a changed canvas byte, rectangle, raw delay denominator, dispose, blend, plays and terminal result; these are not a decoder mutation campaign. The generator reproduces both Rust modules and its repository-relative index as raw bytes in an isolated output tree. All historical evidence hashes remain unchanged, including the reviewed M3 index correction already accepted in E6-M5-S.

| Frozen record | Current E6 assignment | Complete model / ordinary iterator witness |
|---|---|---|
| `apng/default-is-frame0-dispose-bg-blend-over` | complete at M6 | `model_complete_apng_default_is_frame0_dispose_bg_blend_over` / `public_complete_apng_default_is_frame0_dispose_bg_blend_over` |
| `apng/default-not-in-animation` | complete at M6 | `model_complete_apng_default_not_in_animation` / `public_complete_apng_default_not_in_animation` |
| `apng/dispose-previous-first-frame-and-later` | complete at M6 | `model_complete_apng_dispose_previous_first_frame_and_later` / `public_complete_apng_dispose_previous_first_frame_and_later` |
| `apng/blend-over-arithmetic` | complete at M6 | `model_complete_apng_blend_over_arithmetic` / `public_complete_apng_blend_over_arithmetic` |
| `apng/blend-over-transparent-source` | complete at M6 | `model_complete_apng_blend_over_transparent_source` / `public_complete_apng_blend_over_transparent_source` |
| `apng/blend-over-transparent-destination` | complete at M6 | `model_complete_apng_blend_over_transparent_destination` / `public_complete_apng_blend_over_transparent_destination` |
| `apng/blend-over-zero-result-alpha` | complete at M6 | `model_complete_apng_blend_over_zero_result_alpha` / `public_complete_apng_blend_over_zero_result_alpha` |
| `apng/interlaced-subframe` | complete at M6 | `model_complete_apng_interlaced_subframe` / `public_complete_apng_interlaced_subframe` |
| `apng/static-file-as-frames` | complete at M6 | `model_complete_apng_static_file_as_frames` / `public_complete_apng_static_file_as_frames` |
| `apng/frame1-adler-error-ends` | complete at M6 | `model_complete_apng_frame1_adler_error_ends` / `public_complete_apng_frame1_adler_error_ends` |
| `apng/frame1-truncated-data-ends` | complete at M6 | `model_complete_apng_frame1_truncated_data_ends` / `public_complete_apng_frame1_truncated_data_ends` |
| `apng/empty-fdat-payload` | complete at M6 | `model_complete_apng_empty_fdat_payload` / `public_complete_apng_empty_fdat_payload` |
| `apng/empty-fdat-then-data` | complete at M6 | `model_complete_apng_empty_fdat_then_data` / `public_complete_apng_empty_fdat_then_data` |

Coverage now completes **46 distinct moved records and 47 assignments**, leaving **71 distinct records** in E6-M4-FILT (35) and E6-M4-A7 (36). All seven prior complete M4/M5 errors remain complete and unchanged. E6 clause 6 still blocks M6 sign-off. Before starting E6-M4-FILT, report the measured cap trajectory and structural options to the coordinator; do not change the gate or any limit.

Runtime **800** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the prescribed two skips. Public-error control **801** passes **72/72**. Final control **803** binds both full inventories, the complete model/native transcripts, independent fixture audit, raw reproduction, unchanged certificate prefix and accepted definitions/contracts, historical hashes, pins and whitespace. Diagnostic selected-module runs earn no checkpoint credit. Durable drivers and development archives remain outside the repository under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m6-e6-m5-f/1151356-20261125`.

New code files are `tools/generate_m6_m5_frames_witnesses.py`, `src/witness_m6_frame_model.rs` and `src/witness_m6_m5_frames.rs`. Existing source changes are proof-only registrations, the progress introduction and relation observations, and appended M5 bridges. No protected/QUESTIONS edit, trust shortcut, guard or solver/process-limit change, cache build, Cargo verification, named-policy iterator work, mutation campaign, CAPS-SYM, worker commit or push occurred. Named-policy iterator 2b remains paused.

## M6 E6-M5-S — complete still/still16 content witnesses (2026-11-25)

**All 22 still/still16 assignments are complete at M6: 21 fresh witness pairs and one cross-checked E6-M3 overlap.** Full host **785** and i686 **788** each verify **6,687, zero errors**, against identical 99-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **48m35s host** and **51m06s i686**; the host warning threshold remains 48 minutes. Independent checkpoint review and overall M6 sign-off remain pending.

Every fresh record has a pure independent MS/MS16-versus-frozen proof over the full width, height and physical RGBA byte array, followed by a real ordinary public-entry call retaining complete executable/model equality and actual OOM request membership. Expected values come only from `spec-frozen/VECTORS.json`. The original M5 certificate prefix remains byte-for-byte unchanged; thin appended bridges reuse its model, inflate, scan and content proofs. The proof-only composition helper instantiates accepted `source_pixel_ok`, `canonical_observe` and `still_pixels_intro`. The defining-module `image_pixels_intro` bridge reveals exactly the existing observation premises; the opaque predicate, its quantifier, algorithms and existing contracts are unchanged. No native decoder or M6 equivalence code changed.

The independent fixture control does not import a generator or its expansion/printer. It independently expands all **2,712 expected bytes** across the assignments, including **seven still16 records**, checks the physical big-endian byte order, and rejects a swapped nonidentical sixteen-bit pair in an in-memory literal-only negative control. No decoder/corpus mutation campaign runs. Both M3 and M5 generators reproduce their Rust and index files as raw bytes in an isolated output tree, without normalizing either comparison.

This checkpoint incorporates Astra's E6-M3 evidence-control findings. The M3 generator/index now emits repository-relative certificate paths; the committed M3 Rust witness remains byte-for-byte unchanged. The historical run-778 wording below is corrected: that run reproduced Rust bytes but compared its index only after resolving paths. The reviewed old/new index hashes and path-only correction are recorded in `m6-e6-m5-s-review-corrections.json`; only that historical index hash is updated. Earlier packets/maps remain snapshots of their original runs, recoverable with their original index from Git. The new complete seal checks the portable index and independent literal audit; no separate M3 proof replay is claimed.

| Frozen record | Current E6 assignment | Complete model / actual public-entry witness |
|---|---|---|
| `ok16/ct0-d1-il0-7x5` | complete at M6 | `model_complete_ok16_ct0_d1_il0_7x5` / `public_complete_ok16_ct0_d1_il0_7x5` |
| `ok/ct0-d2-il1-7x5` | complete at M6 | `model_complete_ok_ct0_d2_il1_7x5` / `public_complete_ok_ct0_d2_il1_7x5` |
| `ok/ct3-d4-il0-9x10` | complete at M6 | `model_complete_ok_ct3_d4_il0_9x10` / `public_complete_ok_ct3_d4_il0_9x10` |
| `ok16/ct3-d8-il1-7x5` | complete at M6 | `model_complete_ok16_ct3_d8_il1_7x5` / `public_complete_ok16_ct3_d8_il1_7x5` |
| `ok/ct4-d16-il1-9x10` | complete at M6 | `model_complete_ok_ct4_d16_il1_9x10` / `public_complete_ok_ct4_d16_il1_9x10` |
| `ok/ct6-d16-il0-17x2` | complete at M6 | `model_complete_ok_ct6_d16_il0_17x2` / `public_complete_ok_ct6_d16_il0_17x2` |
| `ok16/ct6-d16-il1-7x5` | complete at M6 | `model_complete_ok16_ct6_d16_il1_7x5` / `public_complete_ok16_ct6_d16_il1_7x5` |
| `trns/grey-d1-masked` | complete at M6 | `model_complete_trns_grey_d1_masked` / `public_complete_trns_grey_d1_masked` |
| `trns/grey-d16` | complete at M6 | `model_complete_trns_grey_d16` / `public_complete_trns_grey_d16` |
| `trns/rgb-d16-low-byte-differs` | complete at M6 | `model_complete_trns_rgb_d16_low_byte_differs` / `public_complete_trns_rgb_d16_low_byte_differs` |
| `trns16/palette-d8-16-3` | complete at M6 | `model_complete_trns16_palette_d8_16_3` / `public_complete_trns16_palette_d8_16_3` |
| `trns16/palette-d8-16-16` | complete at M6 | `model_complete_trns16_palette_d8_16_16` / `public_complete_trns16_palette_d8_16_16` |
| `trns16/palette-d4-16-1` | complete at M6 | `model_complete_trns16_palette_d4_16_1` / `public_complete_trns16_palette_d4_16_1` |
| `trns/palette-d1-2-entries-2-alpha` | complete at M6 | `model_complete_trns_palette_d1_2_entries_2_alpha` / `public_complete_trns_palette_d1_2_entries_2_alpha` |
| `trns16/palette-d1-2-2` | complete at M6 | `model_complete_trns16_palette_d1_2_2` / `public_complete_trns16_palette_d1_2_2` |
| `depth16/rounding-boundaries` | complete at M6 | `model_complete_depth16_rounding_boundaries` / `public_complete_depth16_rounding_boundaries` |
| `plte/suggested-palette-in-rgb` | complete at M6 (committed E6-M3 overlap) | `model_complete_plte_suggested_palette_in_rgb` / `public_complete_plte_suggested_palette_in_rgb` |
| `apng/still-is-default-image` | complete at M6 | `model_complete_apng_still_is_default_image` / `public_complete_apng_still_is_default_image` |
| `apng/default-not-in-animation-still` | complete at M6 | `model_complete_apng_default_not_in_animation_still` / `public_complete_apng_default_not_in_animation_still` |
| `apng/frame1-error-still-unaffected` | complete at M6 | `model_complete_apng_frame1_error_still_unaffected` / `public_complete_apng_frame1_error_still_unaffected` |
| `apng/empty-fdat-payload-still` | complete at M6 | `model_complete_apng_empty_fdat_payload_still` / `public_complete_apng_empty_fdat_payload_still` |
| `apng/empty-fdat-then-data-still` | complete at M6 | `model_complete_apng_empty_fdat_then_data_still` / `public_complete_apng_empty_fdat_then_data_still` |

The per-record M5 assignment listing below now reads complete at M6 for all 22 names. The M3 overlap is not redone. Coverage now completes **33 distinct moved records and 34 assignments**, leaving **84 distinct records** across E6-M5-F, E6-M4-FILT and E6-M4-A7. All seven previously complete M4/M5 errors remain complete and unchanged; E6 clause 6 still blocks M6 sign-off.

Runtime **786** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the prescribed two skips. Public-error control **787** is **72/72**. Final control **790** binds full inventories, 21 new complete model/public pairs, one committed overlap, independent literal/byte-order audit, swapped-word rejection, raw M3/M5 reproduction, the authorized path-only correction, immutable certificate prefixes, unchanged native/equivalence foundations, cache/import pins, whitespace and reversible retained logs. Selected-module development runs 782–784 earn no checkpoint credit. Drivers and archives remain outside the repository under `/home/ws/m6-e6-m5-s/a8bead9-20261125`.

New code files are `tools/generate_m6_m5_still_witnesses.py`, `src/witness_m6_still_model.rs` and `src/witness_m6_m5_still.rs`. Existing source changes are proof-only lib registrations, the defining-module introduction bridge, appended M5 proof bridges and the M3 generator's portable-path correction. No protected/QUESTIONS edit, trust shortcut, guard change, cache build, Cargo verification, named-policy iterator work, mutation campaign, CAPS-SYM, commit or push occurred. E6-M5-F is next; 2b remains paused.

## M6 E6-M3 — twelve complete moved M3 witnesses (2026-11-23)

**All twelve E6 clause-2 records are complete at M6.** Fresh full host **774** and i686 **777** each verify **6,621, zero errors**, against identical 96-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **37m18s host** and **37m30s i686**; the host warning threshold remains 48 minutes. Independent checkpoint review and overall M6 sign-off remain pending.

Each record has a pure independent MS-versus-frozen proof for the full width, height and every RGBA byte, and an executable-versus-model call to the real ordinary `try_decode_still` on the same frozen byte array. These are the entire frozen expected fields, not a restricted raster or walk projection. The executable witness explicitly retains the actual ordinary OOM exception and failed `(site,elements)` membership in Req; no allocation-success premise enters the model theorem. The new proof module composes accepted M3/M2/filter/color certificates and the accepted M6 Strict still refinement; it does not change or reprove those algorithms or equivalence contracts. A small generic composition lemma unfolds the existing independent MS definition, and finite canonical-pixel certificates check the frozen bytes. The metadata certificate uses accepted parser helpers and checked per-chunk transitions where necessary to remain within default solver limits.

The generator obtains expected dimensions/RGBA bytes only from `spec-frozen/VECTORS.json`, never from an executable, oracle or hand-written expected values. Existing authored inflate/filter hints remain untrusted until the proof checks them. Run 778 reproduced the Rust module byte for byte, but compared the index only after resolving certificate paths; it did not establish byte-for-byte index reproduction. The E6-M5-S correction replaces absolute certificate paths with repository-relative paths and requires raw-byte reproduction of both Rust and index. Generation and scratch development earn no witness credit. Development **773** checks 1401/0 with eight generated leaves omitted; only the two full runs above credit these witnesses.

| Frozen record | Current E6 assignment | Complete model / actual public-entry witness |
|---|---|---|
| `container/minimal-ok` | complete at M6 | `model_complete_container_minimal_ok` / `public_complete_container_minimal_ok` |
| `container/unknown-ancillary-everywhere` | complete at M6 | `model_complete_container_unknown_ancillary_everywhere` / `public_complete_container_unknown_ancillary_everywhere` |
| `container/reserved-bit-ancillary` | complete at M6 | `model_complete_container_reserved_bit_ancillary` / `public_complete_container_reserved_bit_ancillary` |
| `plte/ok` | complete at M6 | `model_complete_plte_ok` / `public_complete_plte_ok` |
| `plte/suggested-palette-in-rgb` | complete at M6 | `model_complete_plte_suggested_palette_in_rgb` / `public_complete_plte_suggested_palette_in_rgb` |
| `anc-ok/iCCP-303` | complete at M6 | `model_complete_anc_ok_iccp_303` / `public_complete_anc_ok_iccp_303` |
| `anc-ok/tIME-7-after-idat` | complete at M6 | `model_complete_anc_ok_time_7_after_idat` / `public_complete_anc_ok_time_7_after_idat` |
| `anc-ok/srgb-and-iccp-both` | complete at M6 | `model_complete_anc_ok_srgb_and_iccp_both` / `public_complete_anc_ok_srgb_and_iccp_both` |
| `anc-ok/many-text` | complete at M6 | `model_complete_anc_ok_many_text` / `public_complete_anc_ok_many_text` |
| `anc-ok/ztxt-with-corrupt-zlib-not-inflated` | complete at M6 | `model_complete_anc_ok_ztxt_with_corrupt_zlib_not_inflated` / `public_complete_anc_ok_ztxt_with_corrupt_zlib_not_inflated` |
| `order/splt-twice` | complete at M6 | `model_complete_order_splt_twice` / `public_complete_order_splt_twice` |
| `order/bkgd-hist-after-plte-before-idat-rgb` | complete at M6 | `model_complete_order_bkgd_hist_after_plte_before_idat_rgb` / `public_complete_order_bkgd_hist_after_plte_before_idat_rgb` |

This current table supersedes historical unproved/deferred notes for these twelve names. `plte/suggested-palette-in-rgb` also discharges its M5 assignment; the M5 per-record listing below is updated to complete at M6. The full E6 schedule has **118 assignments over 117 distinct moved records**. This checkpoint completes **12 distinct records and 13 assignments**, leaving **105 distinct records** across E6-M5-S, E6-M5-F, E6-M4-FILT and E6-M4-A7. All five previously complete M4 and both previously complete M5 error witnesses remain complete and unchanged. `m6-e6-m3-coverage.json` lists every moved record and retained complete error; E6 clause 6 still blocks M6 sign-off until the remaining groups complete.

Runtime **775** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the two prescribed skips. Public-error control **776** is **72/72**. Final control **778** binds the full source inventories, twelve independent/full-public witness pairs, all frozen expected bytes, generator reproduction, actual OOM membership, unchanged accepted foundations, cache/import pins, restored scratches, whitespace and reversible retained logs. All historical evidence hashes remain unchanged. New evidence uses `m6-e6-m3-`; drivers and development archives remain outside the repository under `/home/ws/m6-e6-m3/680230a-20261123`.

New code files are `tools/generate_m6_m3_witnesses.py` and `src/witness_m6_m3.rs`; `src/lib.rs` adds only a `cfg(verus_only)` module registration. No shipping decoder/equivalence/guard, protected/QUESTIONS file, historical witness classification or verifier cache changed. No trust shortcut, Cargo verification, mutation campaign, CAPS-SYM, commit or push occurred. Iterator 2b remains paused.

## M6 ICC-S-E — complete Strict ICC public equivalence (2026-11-23)

**Strict ICC equivalence complete at M6; named-policy ICC P1/Stage-2.** Fresh full host **761** and i686 **764** each verify **6,257, zero errors**, against identical 94-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **33m08s host** and **32m42s i686**; the host warning threshold is 48 minutes. Independent combined model/executable review and overall M6 sign-off remain pending.

The ordinary `try_icc_profile` now explicitly exports complete `icc_eq` against MI and OOM `(site,elements)` membership in `Req_icc`. It calls the logged entry exactly once and instantiates the existing sealed-log `failure_member` before discarding that actual capability. The logged entry exports named G and Prog, its actual log tie, OOM membership, at most two entries, Window before Icc, exact model requests for complete non-OOM calls and per-site caps. Public OOM consequences include a successful structural walk with a present profile. An Icc-site OOM proves MI is a successful positive-length profile of exactly the failed count; it therefore displaces no format error. OOM is not left merely true in a format relation.

The accepted ICC-S-M independent definitions and allocation-free totality certificate remain unchanged. Existing `measure_profile`, `write_profile`, reservations and core `icc_impl` retain their exact contracts and bodies. The measuring count equals the accepted Strict model output length; the writer invokes accepted M2 L-LIMIT-MONO and proves Done/Ok with identical bytes at L=m. Both passes use fresh readers over the same checked immutable compressed range. No second-pass format error escapes. Full maps to `IccProfileTooLarge` before any Icc request; only the private ICC helpers construct that error, and the writer's apparent error arms are excluded by its proved Ok postcondition. Pixel entry points do not inflate ICC payloads. The accepted D8 `try_empty` adapter logs Icc(0,true), returns an empty Vec and never calls the allocator.

The A-PNG-5 live-heap statement is explicitly an ownership fact, not a new verified allocator clause: the inner block owns the Window and drops it before `reserve_icc(m)`. The requested buffer data therefore obey the conservative `WINDOW_MAX + m` bound. This does not assert an allocator-capacity or allocator-overhead theorem. The proof map separates these ownership/source audit facts from the formal claims and checks an explicit acyclic model/certificate/native-refinement graph.

Fresh runtime **762** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the prescribed two skips. Public-error control **763** is **72/72**, zero failures/skips. Final control **765** binds both full inventories, exported ordinary membership, complete public Eq/G/Prog, unchanged accepted count/writer/core/reservation code, D8, ICC-only helper confinement, lexical Window ownership, protected foundations, cache/import pins, restored development scratches and reversible logs. Development **760** verifies 1037/0 with eight generated leaves omitted and earns no checkpoint credit.

Evidence uses the fresh `m6-icc-se-` prefix. All historical evidence hashes remain unchanged, including the committed ICC-S-M packet/map; retained logs reconstruct the original RUNLOG logs byte for byte. Drivers and development archives remain outside the repository under `/home/ws/m6-icc-se/80ac439-20261123`. No named-policy ICC model/API was defined; it is P1/Stage-2, not an M6 gate. Iterator 2b remains paused. E6 witness completion is next, followed by remaining T10 precedence, the mutation sets and CAPS-SYM. No protected/QUESTIONS edit, witness reclassification, guard change, trust shortcut, cache build, Cargo verification, commit or push occurred.

## M6 ICC-S-M — independent Strict ICC model certificate (2026-11-23)

**Strict ICC model complete at M6 ICC-S-M; executable integration remains ICC-S-E.** Named-policy ICC (`MI_p`, D14) is P1/Stage-2, out of M6 scope; no named-policy ICC model or API is defined. Fresh full host **754** and i686 **757** each verify **6,255, zero errors**, against identical 94-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **32m26s host** and **32m33s i686**; the host warning threshold is 48 minutes. Independent review and overall M6 sign-off remain pending.

The existing independent `icc_model::MI`, bounded inflater, exact request sequence and complete result/log relation are unchanged. The new allocation-free `model_totality` theorem certificate excludes `OutsideDomain` for every actual byte slice without a valid-input or allocation-success antecedent. It calls the actual Strict structural walk, then measures the checked iCCP range through one fresh concrete `SegmentSlices` reader and a fixed 32 KiB stack window. It calls no public ICC allocator entry and constructs no profile Vec. The model definitions do not call the certificate, and the shipping decoder does not execute it. The proof map records these acyclic dependencies explicitly.

Pure consequences expose complete profile-byte bounds and request caps; empty/walk-error requests; Window-only measurement error/Full; exact Window then Icc(m) after Done, including m=0; and `IccProfileTooLarge` exactly for Full after successful walk with a present profile. `exact_second_pass` instantiates accepted M2 L-LIMIT-MONO at the successful model output length, obtaining Done and identical bytes at L=m. Existing native `measure_profile` and `write_profile` contracts already prove the successful exact count and actual second-pass result; this checkpoint neither reopens nor reproves M2, M4 or M5.

Fresh runtime **755** passes release/fault/council tests, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the prescribed two skips. Public-error control **756** is **72/72**, zero failures/skips. Final control **758** binds both full inventories, unchanged existing ICC definitions/native pipeline, protected foundations, unconditional allocation-free totality, imported M2/cache pins, restored development scratches and reversible log retention. Development **753** verifies 1035/0 with eight generated leaves omitted and earns no checkpoint credit.

Evidence uses the fresh `m6-icc-sm-` prefix. All historical evidence hashes remain unchanged; retained logs reconstruct the original RUNLOG logs byte for byte. Drivers and development archives remain outside the repository under `/home/ws/m6-icc-sm/3442569-20261123`. Ordinary ICC OOM request membership, explicit public Eq/G/Prog integration and the ownership-only heap statement remain ICC-S-E. No decoder behavior, existing proof contract, frozen/protected file, QUESTIONS entry, witness classification, verifier cache, trust declaration or allocation guard changed. No 2b work, witness-completion work, mutation campaign, CAPS-SYM, Cargo verification, commit or push occurred.

## M6 2a-E correction — Strict recovered=false and terminal effects (2026-11-23)

**Strict iterator equivalence complete at M6 2a; named-policy pending 2b.** This corrects the High and Low findings in review `42665f5` of held checkpoint `ac57dd9`. Fresh full host **747** and i686 **748** each verify **6,248, zero errors**, against identical 94-file inventories, all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **33m06s host** and **33m47s i686**; the host warning threshold remains 48 minutes. Independent Astra re-check and overall M6 sign-off remain pending.

The public Strict result relation now includes the additional native `recovered` bit: `Ok(Some(view))` proves `!view.is_recovered()` on both actual return paths. `native_call_eq` combines the complete five-field MFr record with this false bit, and `Prog_ITER_native` includes the same full native result. The return expressions still compute `fev.any()` or `base.any()`; the decoder does not substitute a constant or a verifier-only success result.

The proof is Strict-local. Strengthened native walker contracts show that Strict disables the CRC-drop, order-drop, invalid-tRNS-drop and APNG-fallback event-pushing branches; the executable walker bodies are unchanged. The existing image event contract and the Reject guard show Black recovery cannot fire. A separate preserved `strict_events_wf` component retains the empty constructor/base events. The thin `decode_frame_image` wrapper calls the actual unchanged M4 decoder once and composes that contract with the Reject guard, keeping the color/canvas query within default solver limits. No named-policy per-frame event definition or event-accumulation model was introduced, and the 2b frozen-scope stop condition remains unchanged.

The D3 source control now checks allowed executable operations and helper calls, not just six observation markers and loop keywords. Seven exact erased-body allowlists cover public dispatch, the observed source selector, terminal return, the fixed-size `any` helper and transparent decoder forwarding. Two in-memory source controls reject a CRC-loop call inserted before the terminal branch or hidden inside its helper. These controls run no decoder/corpus mutation campaign. The sealed per-call counters and actual-site/forwarding checks remain in force. `frame_state.rs` is correctly described as a behavior-preserving executable forwarding refactor plus erased observation, not as proof-only; this correction leaves that reviewed file unchanged.

The complete constructor/Info equality, ordinary OOM request membership, cumulative Saved accounting, failure index and failed-log identity, arbitrary finite-call fusion, raw plays/delay, single borrowed canvas, resource bounds and untouched-pixel transparency remain proved. The public invariant now includes the Strict event component, and both constructors establish it; every reachable step preserves it. This adds no valid-input or allocation-success antecedent and does not change M2/M4/M5 algorithms, model definitions or witness classifications.

Fresh runtime **745** passes release/fault/council, cap/allocation self-tests and no_std; E7 remains **846/848, zero failures**, with exactly the two prescribed skips. Public-error control **746** is **72/72**, zero failures/skips. Final control **749** binds both inventories, the Strict false-bit exports, executable walker preservation, the six actual observations, seven operation allowlists, two negative helper controls, unchanged reviewed foundation, cache/import pins and reversible log retention. Latest scratch development **744** verifies 1028/0 with eight generated leaves omitted and earns no checkpoint credit.

Fresh run evidence uses the `m6-2ae-r1-` prefix; the current packet, proof map and activity checker are explicitly corrected. Their reviewed old hashes are retained in the correction packet and durable work archive. All other existing evidence hashes and protected files remain unchanged. Development archives and drivers stay under `/home/ws/m6-iterator-2ae-r1/42665f5-20261123`, outside evidence. No 2b work, ICC work, witness completion, mutation campaign, CAPS-SYM, trust shortcut, cache build, Cargo verification, protected-file/QUESTIONS edit, commit or push occurred.

## M6 2a-E review hold — Strict recovered bit (2026-11-23)

**The unqualified public Strict T-ITER claim at `ac57dd9` is held by review `42665f5`.** The checkpoint proves every field of the five-field unprofiled MFr record but omits the public FrameView `recovered` bit. The correction must prove Strict `Ok(Some(view))` has `recovered = false` on both return paths and include that fact in the public result relation and progress package. This is a Strict-local guard proof, not deferred named-policy event accumulation. Fresh full host/i686, runtime/E7, public-error, final-control and integrity gates remain required before restoring the completeness label. The terminal source control will also reject additional executable helper calls. No 2b work has started.

## M6 checkpoint 2a-E — complete Strict executable iterator (2026-11-23)

**Strict iterator equivalence complete at M6 2a; named-policy pending 2b.** Host **735** and i686 **736** each verify **6,245, zero errors**, against identical 94-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB worker stacks and **3,600-second process caps per target**. Wall times are **39m21s host** and **34m58s i686**. The host warning threshold is 48 minutes. Parent `45fae63` contains the accepted 2a-M foundation and its no-findings review. Independent acceptance and overall M6 sign-off remain pending.

The ordinary and logged Strict constructors establish the complete public receiver invariant after the walk, default-image decode and actual sealed-log transfer. Non-OOM constructor format errors agree with complete `MFr`; successful Info agrees at frozen P8.3 model granularity. Logged G/Prog retain the actual Raw/Output requests. The ordinary wrapper derives failed-request `(site,elements)` membership from that log before discarding it. The checked constructor proves `2 <= Raw` and all request maxima before reservation.

Every public `try_next` preserves the complete invariant over arbitrary reachable states. Actual returned canvas bytes and raw rectangle/delay/dispose/blend equal the independent 2a-M record; FrameView borrows the same single native canvas. `info()` remains model-equal in every reachable state, and `strict_plays` exports the untranslated raw acTL count. Static delay is None; animated delay retains the fcTL pair. Returned resources and all four zero channels outside every rectangle drawn so far follow from complete record equality and the unchanged canonical fold. The proof constrains returned-canvas history, not a partially painted private canvas after a format error.

Cumulative accounting is `Req_new ++ [(Saved,4*N)]` exactly once SavedAt has been reached. The failed-Saved branch identifies the actual sealed failed entry, returns no frame and fixes its zero-based failure index at SavedAt. OOM history is sticky, every later call returns None, and every later log equals the failed log. `Prog_ITER`, `finite_progress` and `finite_fusion` export the all-Ok and terminal consequences over arbitrary finite sequences, not bounded call unrollings. Ordinary correctness and the accepted model totality certificate have no allocation-success antecedent.

The explicit terminal no-work target observes actual work entry, not output/log equality. One sealed erased trace passes through the real selection/re-walk, Saved reservation, disposal/save, image decode, reused-canvas normalization and resume commit. Each terminal call proves zero in every counter. The source control checks all six site bindings, the same trace at every forwarding call, no reset and five return snapshots. Native builds retain only zero-sized Ghost/Tracked carriers, as for the existing history. No shipping constructor measures future frame data; the accepted 2a-M certificate is unchanged and never called by the shipping iterator.

Runtime **733** passes release/fault/council tests, cap/allocation self-tests and no_std. E7 remains **846 passes / 848 total, zero failures**, with exactly the two never-run ImageCrateCompat fdAT skips. Supplemental public-error control **734** is **72/72**, zero failures/skips, without verifier or frozen-E7 credit. Final control **737** binds both full inventories, import/cache pins, the reviewed M2/M4/M5/2a-M inputs, original selector contract and observed executable selector body, complete public contracts, actual activity sites, reversible EOF retention and whitespace checks. The two-complete-error/35-content-projection witness classification remains unchanged; witness completion is out of scope.

Latest development **732** verifies 1025/0 with eight generated leaves omitted and earns no checkpoint credit. All development archives and drivers remain under `/home/ws/m6-iterator-2ae/99334a2-20261123`, outside evidence. Historical packets, controls, hashes and log 675 remain unchanged. No named-policy frame-event interpretation, ICC work, witness completion, mutation campaign, CAPS-SYM, protected-file/QUESTIONS edit, trust shortcut, cache build, Cargo verification, commit or push occurred. The four-checkpoint decomposition remains 2a-M, 2a-E, 2b-M and 2b-E.

## M6 checkpoint 2a-M — complete Strict iterator models (2026-11-23)

**Strict iterator models complete at M6 2a-M; public T-ITER remains pending 2a-E.** Host **710** and i686 **713** each verify **6,211, zero errors**, against identical 92-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **41m44s host** and **34m58s i686**. Parent `412c5c2` is the accepted still-stage baseline; hashes identify these uncommitted model/proof additions. This checkpoint makes no new public T-ITER, A-PNG-2/A-PNG-4 or T-PLAYS claim and does not sign off M6.

`MFr` now defines complete Strict constructor/frame results: model Info, raw acTL play count, every returned whole-canvas byte, rectangle, raw fcTL delay/dispose/blend and the terminal Iend or operationally first frame-data error. The model starts its canonical canvas fold at transparent black, applies the preceding effective disposal, retains the preceding before-draw reference and paints independent P11/P13 source pixels using canonical SOURCE/OVER. Frame zero's PREVIOUS acts as BACKGROUND only for composition; its returned dispose field remains raw. The last frame's disposal is never applied after display. Model Info equality is exactly frozen P8.3 granularity.

The fold is **defined independently of native/M5 histories and of MK**. `mk_deterministic` proves the accepted MK relation equals the pointwise canonical draw, using full source-pixel observations inside the rectangle and the footprint outside it. Induction then identifies every accepted M5 trace's before-draw and returned canvases with the fold; combining the independent data prefix gives equality with the complete `MFr` prefix. Reused IDAT frame zero does not equate its native predecoded buffer with the logical transparent initial canvas. PREVIOUS refers to the independently derived before-draw canvas, never arbitrary Saved bytes. The proof map records these acyclic directions explicitly.

The allocation-free `model_totality` certificate has no input-validity or allocation-success precondition. An actual `callers::frames` walk supplies the checked document, and the existing selector/reader contracts identify every structurally validated source. The existing M2 measuring inflater reuses one fixed WINDOW_MAX stack window and exact frame Raw limits; its status contract excludes domain markers even when data fails or exceeds its limit. The certificate measures validated sources after earlier measured errors only to prove domain totality; it is not the public iterator and constructs no native frame/canvas. The model definitions do not invoke it. Both constructor and terminal internal OutsideDomain markers are proved unreachable; retaining the terminal marker in the internal data projection avoids introducing a future-frame prepass into the executable constructor at 2a-E.

Model properties prove exact `4*W*H <= MAX_OUTPUT` canvas lengths, zero in all four channels of every pixel outside all rectangles drawn so far, accepted Raw maxima with `2 <= Raw`, fitting-frame Raw-prefix bounds and bounded full-canvas Output/Saved sizes. Every returned source pixel succeeds, so canonical byte selectors are not unconstrained. Global SavedAt matches the complete prefix with **`k <= returned-frame count`**. In particular, a first failing qualifying frame k has SavedAt=k and exactly k returned frames; step S can reserve before that frame's error. Raw play counts and delay pairs remain untranslated.

Runtime **711** passes native release/fault/council tests, cap/allocation self-tests and no_std. E7 remains **846 passes / 848 total, zero failures**, with exactly the two never-run ImageCrateCompat fdAT skips `policy/crc-ancillary/fdat-frames/image-crate-compat` and `policy/crc-ancillary/fdat-still/image-crate-compat`. Supplemental public-error control **712** is **72/72**, zero failures/skips, without verifier or frozen-E7 credit. Final control **714** checks both inventories, import/cache pins, unchanged public APIs/algorithm bodies, the two defining-module proof bridges, independent model definitions, unconditional certificate signatures, all 37 frozen literals/public calls and the unchanged two-complete-error/35-content-projection classifications.

The new whitespace wrapper reuses the accepted still-stage checker without changing it. New retained logs have reversible EOF-only normalization and original-log suffix/hash metadata; original runs, historical log 675 and earlier packets/maps remain unchanged. Development **709** verifies 991/0 with eight generated leaves omitted and earns no checkpoint credit. Archives and drivers stay under `/home/ws/m6-iterator-2am/412c5c2-20261123`, outside evidence. No public iterator contract or decoder behavior changed; only model modules, registrations and two pure source-invariant bridges were added. No named-policy frame-event interpretation, ICC work, witness completion, mutations, CAPS-SYM, protected-file/QUESTIONS edit, trust shortcut, cache build, Cargo verification, commit or push occurred. The accepted still equivalence remains intact; executable iterator integration and independent acceptance remain pending.

## M6 checkpoint 1b — complete still equivalence (2026-11-23)

**still equivalence complete at M6 1a (Strict and named-policy).** This combined checkpoint fixes all three findings from the held 1a-E review and completes named-policy still equality, including exact `recovered`. Host **696** and i686 **699** each verify **6,177, zero errors**, against identical 90-file inventories, every generated leaf, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **36m36s host** and **39m54s i686**. Parent `4e86c27` identifies the reviewed baseline; source hashes identify this uncommitted checkpoint. Independent acceptance and the remaining M6 stages are pending.

Both Strict and both named-policy ordinary entries now export complete non-OOM equality: W, H, model Info, every physical RGBA byte and the operationally first error; named-policy success additionally has exact `recovered`. `Ok` implies model success unconditionally. Info equality is precisely the frozen `still_eq` comparison: **every P8.3-specified Info value / the model Info**. The earlier phrase “every Info field” overstated that model comparison; unused native sBIT/bKGD backing-array elements are not model fields. This wording correction does not narrow the frozen theorem.

The High review finding is closed: all four ordinary contracts explicitly export membership of an OOM's `(site, elements)` in their mathematical request list before discarding the same-call sealed log. All four logged forms prove full alloc-delta `G` and `Prog`; a failed reservation is the actual last entry of a nonempty request prefix, with earlier entries successful. Requests remain exactly Raw then Output after walk success, otherwise empty; no still call reserves Saved, IccWindow or Icc. Checked headers establish every maximum before reservation. The Low finding is closed by the frozen **`2 <= Raw`** lower bound: a nonempty first pass has a filter byte and at least one sample byte. Raw remains bounded by `2*MAX_OUTPUT + MAX_OUTPUT/2 + 2`, Output by `MAX_OUTPUT` or `2*MAX_OUTPUT`, and both by `MAX_BYTES`.

`MS_p`/`MS16_p` construct complete named-policy records from the independent walk, raster first-error model and accepted M5 source-pixel equations. Their `recovered` is mathematical walk R1/R3/R4 OR exact raster R3. The new R3 predicate observes out-of-range reconstructed indexed samples under Black, not output colours or a native event oracle. Pixel conversion proves old R3 OR that pixel event; row and pass loops preserve exact processed-prefix recovery, and successful `decode_image` exports old R3 OR full-raster recovery while preserving R1/R4. No decoder behavior changed. The complete byte bridge reuses the accepted Reject construction and M5 physical equations for Black. An allocation-free named-profile totality certificate reuses the reviewed walk/IDAT/raw-size/measuring contracts with checked inflater options and a fixed stack window; its definitions do not call the certificate or a native still decoder. No input-validity or allocation-success premise is added.

The accepted Strict T13/resource and E3/L-16-8 package remains intact; RGBA16 remains `8*W*H` physical bytes. `still_model.rs` and `still_samples.rs` remain unchanged. M2 and the M4/M5 algorithms are unchanged; image-module changes strengthen event contracts and add erased proof/invariant steps. Native release/fault/council tests, cap/allocation self-tests and no_std pass in runtime **697**. E7 is **846 passes / 848 total, zero failures**, with exactly the two never-run ImageCrateCompat skips `policy/crc-ancillary/fdat-frames/image-crate-compat` and `policy/crc-ancillary/fdat-still/image-crate-compat`. Supplemental public-error control **698** is **72/72**, zero failures/skips, without verifier or frozen-E7 credit.

Final control **700** binds fresh inventories, runtime, imported bindings/cache pins, all 37 frozen literals/public calls, unchanged foundation/protected files and unchanged two-complete-error/35-content-projection classifications. The whitespace wrapper reuses the committed 1a-E checker without modifying it, checks new/untracked source/evidence and decompressed logs, and rejects final blank lines. Retained new logs use reversible EOF-only normalization with original suffixes/hashes; original run logs and historical 1a-M log 675 remain unchanged. The integrity gate repeats the checks after sealing control/integrity evidence. Earlier M5, 1a-M and held 1a-E packets/maps remain historical and untouched.

Development **695** verifies 957/0 with eight generated leaves omitted and earns no checkpoint credit. Development runs 689 onward remain logged; the Strict corrections and R3 prefix transition were first clean in 691. Archives and drivers stay under `/home/ws/m6-still-1b/f1f85fc-20261123`, outside evidence. No iterator/ICC equivalence, witness completion, mutations or CAPS-SYM started. No protected-file/QUESTIONS edit, trust shortcut, new verifier cache, Cargo verification, commit or push occurred. M6 sign-off and release readiness are not claimed.

## M6 1a-E held after independent review (2026-11-23)

**The Strict checkpoint is held at `f1f85fc`; its earlier completeness claim is superseded.** Review `4e86c27` requires ordinary-entry OOM request membership and the frozen `2 <= Raw` bound. The corrected checkpoint will state the exact frozen `still_eq` Info comparison: every P8.3-specified value / the model Info; the earlier “every Info field” phrasing overstated that comparison. These fixes are being combined with named-policy still/recovered equivalence; no corrected checkpoint credit is claimed until the fresh full gates pass.

## M6 stage 1a-E — complete Strict still equivalence (2026-11-23)

**Strict still equivalence complete at M6 1a; named-policy recovered pending 1b.** Host **683** and i686 **686** each verify **6,151, zero errors**, against identical 87-file inventories with every generated leaf, `--no-cheating`, default solver limits, 256 MiB stacks and **3,600-second process caps per target**. Wall times are **33m12s host** and **34m34s i686**. These hashes identify the uncommitted integration on parent `144905d`; independent acceptance and the rest of M6 remain pending.

Both Strict public still entries now export complete equality to committed `MS`/`MS16`: `Ok` implies model success unconditionally; excluding actual `OutOfMemory`, W, H, every Info field, every physical RGBA byte and the first format error match exactly. The new `try_decode_still_logged` and `try_decode_still16_logged` return the sealed log from that same single decode and prove full alloc-delta `G` and `Prog`. Requests are exactly Raw then Output after walk success, otherwise empty. Actual OOM names the last failed reservation in a nonempty prefix, with all earlier entries successful. Still paths reserve no Saved, IccWindow or Icc. The actual checked header establishes every request's maximum before `reserve_image` enters either guard; Raw is bounded by `2*MAX_OUTPUT + MAX_OUTPUT/2 + 2`, Output by `MAX_OUTPUT` or `2*MAX_OUTPUT`, and both by `MAX_BYTES`.

Successful native results inherit the committed result-facing T13 dimension/resource/grey/alpha/palette package through whole-buffer physical equality. RGBA16 remains `8*W*H` bytes in adjacent big-endian pairs; the accepted model-side E3 and L-16-8 properties therefore describe those actual bytes. The proof composes accepted M4 errors/shapes and M5 pixel/Info observations; no inflation, filter, colour-conversion or compositor algorithm is reopened. Astra accepted the independently defined, acyclic 1a-M foundation in `144905d`. `still_model.rs` and `still_samples.rs` are unchanged, and the production entries do not call their executable certificate or perform a second walk/measure/decode.

Runtime **684** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 remains **846 passes / 848 total, zero failures, exactly two never-run skips**: `policy/crc-ancillary/fdat-frames/image-crate-compat` and `policy/crc-ancillary/fdat-still/image-crate-compat`. Public-error control **685** passes the same **72/72 authored calls**, with no skips or verifier/frozen-E7 credit. Final control **687** binds both source inventories, runtime, imported bindings/cache hashes and mtimes, unchanged foundation/algorithms/protected files, all 37 frozen literals/public calls and the unchanged two-complete-error/35-content-projection M5 classifications.

The corrected whitespace control inspects the tracked diff from `144905d`, new source and every new evidence file, including decompressed full logs; its self-tests reject final blank lines and trailing spaces. New retained logs normalize only EOF whitespace and record the original suffix and hashes, allowing byte-for-byte reconstruction of each original run log. The original run logs remain untouched. Historical `m6-1am-public-errors-0675.log` and its digest remain unchanged; its known final blank line is not credited as clean by this checkpoint. The integrity gate repeats the direct check after adding the final control and integrity evidence.

Development **682** verifies 931/0 with eight generated leaves omitted and earns no checkpoint credit. Failed development runs 679–681 remain logged. Development archives and gate drivers stay under `/home/ws/m6-still-1a-exec/144905d-20261123`, outside evidence. Full accepted logs are gzip-compressed with reversible EOF metadata. M5 and 1a-M packets/maps remain historical and untouched. Named-policy recovered equivalence, iterator/ICC equivalence, witness completion, mutations and CAPS-SYM have not started. No protected-file or QUESTIONS edit, trust shortcut, new verifier cache, Cargo verification, commit or push occurred.

## M6 stage 1a-M — complete Strict models only (2026-11-23)

**The model-side checkpoint passes; public T9/A-PNG-1 is not claimed.** Strict model definitions are complete at **1a-M**; Strict executable/logged equivalence remains **1a-E**, and named-policy `recovered` remains **1b**. Host **673** and i686 **676** each verify **6,142, zero errors**, against identical 86-file inventories with all generated leaves, `--no-cheating`, default solver limits, 256 MiB stacks and 3,600-second process caps. Wall times are **2096.90 seconds host** and **2025.34 seconds i686**. The parent is `6c6760e`; the coordinator has not committed this working-tree checkpoint.

`MS`/`MS16` construct deterministic complete W/H/Info/physical-byte records from the independent mathematical walk, raster first-error order and M5 source pixels. `image_complete` proves whole-buffer extensional equality from the accepted per-pixel relation. `model_theorems` has no input or allocation-success precondition: it proves no reachable internal OutsideDomain result, exact success/error coupling, equal dimensions and Info, E3's adjacent big-endian byte/sample relation, half-up L-16-8, the successful low-depth factor-257 relation, and model-side T13 dimensions/resource/colour/alpha/palette properties. RGBA16 remains 8*W*H bytes, not native u16 storage.

Totality is proved by **instantiating existing contracts**, not by assuming executable success: an allocation-free `callers::still` walk selects the actual document and IDAT reader, and the existing M2 measuring inflater uses a fixed WINDOW_MAX stack window with no fallible reservation. Its status contract excludes Inflate OutsideDomain. The model definitions never call this certificate, a native still decoder or an oracle. Existing pinned vstd array length/unsizing contracts and a checked WINDOW_MAX evaluation support the fixed stack array. The proof map records these dependencies explicitly. No M2/M4/M5 body or contract, native public entry, shared guard or protected file changed; only new proof/model modules and their lib.rs registrations were added.

Runtime **674** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 remains **846/848, zero failures, exactly the two never-run ImageCrateCompat fdAT skips**. Public-error control **675** replays the same **72/72** authored calls with no skips and no frozen-witness or verifier credit. Source control **677** binds the fresh inventories/runtime, unchanged existing implementation and dependency proofs, independent model definitions, unconditional theorem signatures, restored development sources, protected-file baseline, all 37 frozen literal observations and the unchanged two-complete/35-projection M5 accounting.

Development **672** verifies 922/0 with eight generated leaves omitted and earns no checkpoint credit. Runs 654–657 remain logged. Host attempt 666 was interrupted after 355.79 seconds to strengthen the T13 success guard and receives no credit; the final predicate uses `is_ok()` for raster readiness and binds its package directly to every successful model result. Earlier runtime/control 667/668 likewise receive no final-source credit. Development logs, drafts and archives remain outside evidence under `/home/ws/m6-still-1a-model/6c6760e-20261123` and `/home/ws/m6-still-1a/6c6760e-20261123`. Full accepted logs are retained losslessly as gzip. No iterator/ICC work, witness completion, mutation replay, CAPS-SYM, cache build, Cargo verification, commit or push occurred. M6 and public Strict equivalence remain open pending the staged executable work and independent acceptance.

## M5 R3 row-area domain correction (2026-11-23)

**Fresh full-crate replays pass; M5 remains held pending independent acceptance.** Host **648** and i686 **651** each verify **6,106, zero errors**, with identical 84-file inventories, all generated leaves enabled, `--no-cheating`, default solver limits, 256 MiB verifier stacks and a **3,600-second process cap per target**. Wall times are **32m48s host** and **32m24s i686**. The verified inventory identifies the uncommitted changes on parent `9639831`; imported bindings and vstd hashes/mtimes remain unchanged.

`row_domain` now additionally requires **width <= MAX_DIMENSION** and **4*width <= MAX_OUTPUT**, using the named caps. `MC_capped_width_outside` rejects either violation for both output modes and palette policies. `MC_matching_over_area_grey_outside` checks a grey8 scanline of exactly `MAX_OUTPUT/4+1` zero bytes: its width fits both the wire and dimension fields, but its RGBA8 output exceeds the cap, so `MC` returns internal `None`. The proof allocates no native image.

The real decoder derives `4*w <= MAX_OUTPUT` from `w <= ihdr.w`, positive header height and `Ihdr::wf`'s checked `4*ihdr.w*ihdr.h <= MAX_OUTPUT`. Both reconstruction loops preserve that bound; `pw <= w` supplies each `draw_row` domain. The native header still returns **OutputTooLarge**, not OutsideDomain. Frozen-cap runtime record `ihdr/67108865x1-output` checks that public result. The P6/P7 context domain, PaletteSize::Allow boundary, above-wire rejection and accepted T8/E6/Saved repairs remain intact. A pre-existing row-observation quotient proof now spells out the coordinate equality and excludes the final-column index explicitly, without changing its contract or solver limits.

Runtime **649** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 remains **846 pass / 848 total, zero failures, exactly the two never-run ImageCrateCompat fdAT skips**. Supplemental control **650** replays the same **72 authored public-error calls**, with zero failures or skips; it earns no frozen E7 or verifier credit. Development **647** verifies 886/0 with eight generated leaves omitted and earns no checkpoint credit. Development logs, archives and authored control inputs remain outside the repository under `/home/ws/m5-row-cap-r3/9639831-20261123`.

Final source control **652** checks both canonical inventories, runtime/control source bindings, protected files against `96398311a8fb5be7dc6a28f7cd240b9bc806a150`, unchanged cache/import pins, all 37 frozen literal/public-call observations and restored development scratch sources. The 37 M5 records remain two complete palette errors and 35 content projections. No mutation was rerun: control 632/kill 633 and mutations 25–30/32 retain their accepted historical scope; 596 remains localized-only. Full logs are retained losslessly as gzip. No protected-file or QUESTIONS edit, erratum, cache build, Cargo verification, commit or push occurred. Independent acceptance and the M6 obligations remain open.

## M5 R2 MC-domain correction (2026-11-23)

**Fresh full-crate replays pass; M5 remains held pending independent acceptance.** Host **640** and i686 **643** each verify **6,102, zero errors**, with identical 84-file inventories, every generated leaf enabled, `--no-cheating`, default solver limits, 256 MiB verifier stacks and a **3,600-second process cap per target**. The verified inventory identifies these uncommitted changes on parent `24e9e9b`. Imported bindings and vstd artifact hashes/mtimes remain unchanged. Wall times are **30m02s host** and **30m08s i686**.

`MC` now rejects unreachable colour contexts and widths above `PNG_WIRE_MAX` with internal `None` (OutsideDomain). The context predicate checks every P6/P7 palette and tRNS length rule: no palette for grey/grey-alpha; indexed palette required; other palettes have whole three-byte entries and at most 256 entries; grey tRNS has exactly two bytes, RGB exactly six, indexed tRNS one through the palette-entry count, and alpha formats forbid tRNS. The model keeps the reachable `PaletteSize::Allow` case rather than imposing Strict's `2^depth` entry limit on every policy. A checked four-entry/depth-one boundary proof distinguishes Allow success from Strict `InvalidPalette`.

Checked counterexamples cover the one-byte grey8 row with empty tRNS and an exactly sized mathematical RGBA8 row wider than `PNG_WIRE_MAX`; universal proofs cover the palette/tRNS length exclusions. The actual walk preserves those context-length facts, completed indexed documents carry palette presence, native `Colour::new` exports the full context predicate, and every native `draw_row` exports the strengthened `row_domain`. Public validation still reports actual PNG errors; no public OutsideDomain error was introduced. Supplemental native control **642** checks **72 authored public calls** across still, still16 and Frames, including the exact empty-grey-tRNS counterexample, every colour-type palette/tRNS exclusion and the above-wire-width header. All 72 return their expected PNG errors; this control earns neither frozen E7 nor verifier credit. `with_trace` uses prover isolation to avoid default-resource noise; no solver limit changed.

Native runtime **641** passes release/fault/council tests, cap/allocation self-tests and the no_std library build. E7 remains **846 pass / 848 total, zero failures, exactly two never-run skips**: `policy/crc-ancillary/fdat-frames/image-crate-compat` and `policy/crc-ancillary/fdat-still/image-crate-compat`. Development **639** verifies 882/0 with eight generated leaves omitted and earns no checkpoint credit. Earlier failed development attempts and source archives remain outside the repository under `/home/ws/m5-mc-domain-r2/24e9e9b-20261123`.

The accepted T8/E6/Saved repairs remain in place. The 37 M5 records remain two complete palette errors and 35 physical-content projections, not unrestricted M6 results. Mutation 24 control 632/kill 633 and mutations 25–30/32 retain their accepted prior-source scope; no mutation was rerun for this R2 correction, and 596 remains localized-only. Final source control **644** checks both fresh inventories, runtime binding, protected files against `24e9e9b3898cbc2c71bde7ebcc635f2d8d096c09`, unchanged cache/import pins, all 37 frozen literal/public-call projections, restored development scratch sources and absence of verifier/solver processes. Compact full logs are retained losslessly as gzip. No protected-file or QUESTIONS edit, erratum, cache build, Cargo verification, commit or push occurred.

## M5 review-fix checkpoint (2026-11-23)

**Fresh full-crate review-fix checkpoint passes; M5 remains held pending independent re-review.** Host **630** and i686 **631** each verify **6,093, zero errors**, with all generated leaves enabled, `--no-cheating`, default solver limits, 256 MiB direct-verifier stacks and the authorised 3,600-second process cap. Both runs bind the same 84-file inventory and unchanged imported artifacts/vstd hashes and mtimes. Wall times are **30m17s host** and **30m12s i686**. The parent commit is `2711b13`; the coordinator has not committed these working-tree fixes. The earlier content-free projection and public-T8 completeness claims below retain only their historical scope and do not describe this checkpoint.

The public `try_next` now exports the actual returned view's canonical per-position MK equation. Native frame-state well-formedness identifies the cached rectangle/effective disposal as frame k−1's. An independent erased canvas trace derives each before-draw canvas from earlier checked canvases, canonical disposal and the prior before-draw reference; it never selects that reference from Saved contents. The active public invariant equates the actual PREVIOUS snapshot with that independently derived reference. Successful calls append the actual returned canvas; OOM/format/fused calls retain the trace. Static/reused frame zero uses the prescribed logical transparent drawing initial state. `finish_job`, `finish_iteration`, completion, allocation dispatch and the public iterator all retain the equation.

All 37 frozen public calls now have the required observations through M5: **22 successful still/still16 physical-byte projections, 13 returned-canvas projections, and 2 complete standalone palette errors**. Every successful still output equals its frozen physical RGBA byte sequence, including big-endian RGBA16 words and `trns/grey-d16`'s third pixel `b7b7b700`. Every returned frame view equals its frozen canvas at every physical byte, including arithmetic OVER and disposal. The 35 success/frame records remain **projections at M5, complete at M6**; no unrestricted Still/Still16/Frame record, info/control-payload or Prog_ITER equality is credited. Both indexes bind every literal input and expected physical-byte digest. Hints reconstruct all colour types, and independent MF equations check every hint before independent P13/MOver equations are used. Frozen expected fields alone supply expected outcomes; no decoder or oracle supplies them.

`MC` now returns its internal OutsideDomain marker (`None`, not a format error) for invalid row domains. The explicit width-one RGBA8/empty-line proof returns `None`. Real row conversion proves the domain before obtaining `Some(Ok(...))` or a format error. Saved has exact size **4WH ≤ MAX_OUTPUT ≤ MAX_BYTES** before reservation; the source assertion and proof map both state the stronger bound.

Historical mutation **24 / run 596** receives **localized-only credit**, as Astra required. Fresh control **632** verifies **873/0**. Replacement **24 / run 633** replaces the canonical production `trns_samples_equal` body's exact comparison with a high-byte-only comparison and yields **872 verified, 1 semantic error** in its full-sample equality contract. That contract is part of both full-crate inventories; no scratch-only postcondition or comparison extraction is added. No resource failure or panic contributes to the kill. Mutations 25–30 and 32 retain their seven independently accepted historical committed-source sensitivity results; they are not claimed as newly rerun mutants of this final source. All scratch sources are restored, and archives remain outside the repository.

Final-source runtime **629** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 is **846 pass / 848 total, zero failures, exactly two never-run ImageCrateCompat skips**: `policy/crc-ancillary/fdat-frames/image-crate-compat` and `policy/crc-ancillary/fdat-still/image-crate-compat`. No compatibility pass is claimed.

Development run 628 checks all 37 content candidates with 3,351/0 but earns no checkpoint credit. Its 12m27s wall time is dominated by witness solver work: 644 CPU-seconds in still witnesses and 233 in frame witnesses, compared with 17 in the native `png` module. The slowest individual query is the split palette-walk shape proof at 10.45 seconds. Development logs/source snapshots stay under `/home/ws/m5-review-fixes/2711b13-20261122`, not in `evidence/`. The fresh full host run stays below the requested 45-minute warning threshold.

The updated proof map, per-record indexes, mutation index and sign-off review packet replace the held packet's scope claims. Protected files and QUESTIONS are unchanged against `2711b13103d969c3f0464403d7dbc7ba355cba2d`; no erratum is sought. No new vstd/verifier cache, Cargo verification, commit or push occurred. This checkpoint is ready for the coordinator's independent re-review, not M5 sign-off or release.

## M5 held after independent review (2026-11-22; review 2711b13)

**M5 remains held.** `../REVIEW-ASTRA-M5.md` finds that the MK equation does not reach the public iterator, the cross-call restore reference is not independently tied to the preceding frame, and the 35 E6 projections omit M5 pixel content. The prior packet's witness/proof-map completeness claims are superseded by this hold; its checked source runs and individual allocation components retain their recorded scope. Review fixes must carry the public canvas step and cross-call relation, observe M5 pixel/canvas content in all 35 projections, return OutsideDomain for invalid MC rows, replace localized-only mutation-24 credit with a canonical-contract kill, and state `4WH <= MAX_OUTPUT` for Saved. No new proof credit or sign-off readiness is claimed while these fixes are in development. No erratum is sought.

## M5 mutation closure and sign-off review packet (2026-11-22)

**M5 review packet complete; independent ghost-code review pending. M5 is not signed off or sign-off-ready.** The unchanged functional source is coordinator commit `764899a`: full canonical host **586** and i686 **588** each verify **4,514, zero errors**, with all generated witnesses, `--no-cheating`, default solver limits and identical 82-file inventories. This work changes no functional proof input. The new runner files live in `evidence/` as pinned replay inputs, outside the accepted Rust/tool inventory.

`evidence/m5-signoff-packet.json` and `evidence/m5-proof-map.json` map eight T4 clauses, ten T8 clauses, the M5 Saved request bound, A-PNG-4 clauses 1–2 and ten named-lemma groups to checked source functions and hashes. They distinguish the independent per-position MK compositor result from the complete public MFr/Prog_ITER result still due at M6. A-PNG-4 Prog_ITER, T9/T-ITER/T-PLAYS/T13, integrated L-16-8 and universal P1/P2 completion are not claimed. Exact frozen-statement coverage, model independence and absence of vacuity await the independent reader.

**Eight M5 implementation mutations are killed by semantic verifier failures:** 24–30 and 32, runs **596, 597, 598, 599, 600, 601, 602, 603**. `evidence/mutation-index.json` preserves the five historical M4 kills and indexes each new selector, changed function, failure diagnostic, source hash, driver context and replay recipe. Passing unmutated control **590** verifies **837/0**. The M2/M4-style scratch base omits eight independent generated witness leaves while retaining every implementation, independent model, shared proof and manual witness module; no `--verify-*` filter or solver-limit change is used. These controls and kills earn no new full-crate functional credit.

Mutation 24 uses a scratch-only native comparison extraction. Passing control **595** verifies **838/0**, including the element-wise equality helper and every original implementation contract; kill **596** changes only that helper's executable comparison to high-byte-only. The paired prepared source maps differ only in the intended implementation file. Attempts 591/592 include solver-resource failures; the first extraction control 593 does not verify. None is credited. Those exploratory logs and obsolete runner versions stay outside the repo; the final index names them explicitly. All scratch trees are restored, and exact mutant archives remain under `/home/ws/m5-proof-mutations/764899a-20261122`, not in `evidence/`.

The 37 M5 witness gates remain met under E6: **2 complete error witnesses and 35 projections**, with every named assignment in the next sections and both witness indexes. The split is 24 still/still16 and 13 frames records. All **35 unrestricted M5 pixel/frame witnesses remain due at M6, 0 of 35 credited**; the carried M3/M4 deferrals also remain. Counts from overlapping milestone lists are not summed as disjoint records.

Fresh runtime **594** passes release/fault/council tests, cap/allocation self-tests and native no_std: **846/848 pass, zero failures, exactly the two unrun E7 compatibility skips**. Audit **604** checks both accepted full-source inventories, source/import/cache pins, every restored scratch, exact archived compiled inputs, the paired localization control, protected files against `764899a`, whitespace and no active verifier/solver. The unchanged-dependency inflate differential remains run 371: 10,000 streams and 10,000 single-bit corruptions, zero unexpected differences; no fresh differential is claimed. CAPS-SYM, all-forty/alloc-delta mutation completion and unrestricted M6 results remain later gates. No protected file or question changed; no vstd/cache build, Cargo verification, commit or push occurred.

## M5 witness checkpoint (2026-11-22; host 586, i686 588)

**All 37 M5 witness gates proved under E6; M5 remains OPEN.** Canonical host **586** and i686 **588** each verify **4,514, zero errors**, with every generated leaf enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Both runs bind the same 82-file inventory and unchanged imports/vstd hashes and mtimes. Wall times are **32m23s host** and **31m44s i686**. Base `ebcb2d9`. This is a witness checkpoint, not the M5 sign-off packet.

The named list below and both witness indexes record **2 complete standalone palette-error witnesses and 35 pixel/frame projection witnesses**: 24 still/still16 records and 13 frame records. Each proof connects the frozen expected restriction to the independent model, then calls the real public entry. The frame witnesses repeatedly call the real iterator, check actual returned-frame count and the terminal error/IEND, and keep genuine OOM explicit. No complete RGBA canvas, per-frame control-payload equality, T-ITER/Prog_ITER or T-PLAYS result is credited. All 35 unrestricted outcomes remain due at M6.

Public constructor contracts now export the independent data/control constructor result and exact input/policy origin. Public next contracts export the data/control result tag, exact format error and preserved source observations. The successful call's public history phase distinguishes an active animation from the completed static-frame path. Defining-module bridge lemmas connect these observations to the actual preparation, default decode and call-history transitions. Terminal/static dispatch is isolated to stay within default solver limits; runtime branch behavior is unchanged.

Certificate generators reuse authored M2 raw/token intentions and two existing authored dynamic profiles, reverified here against public independent M2 models rather than importing private theorems. Palette row hints pass every independent MF byte equation before use; they supply no expected outcome. Symbolic per-chunk APNG composition and isolated metadata facts avoid oversized queries. Development failures, frontend/interpreter panics and solver-resource failures are not mutation kills. The earlier all-record generation failed and left seed files in place; run 572 checked only those seeds and earns no gate credit.

Final-source runtime **587** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 remains **846 pass / 848 total, zero failures, exactly the two unrun ImageCrateCompat skips**. Final control **589** checks both canonical inventories, protected files against `ebcb2d9`, imports/cache pins, restored development copies, whitespace and no active verifier/solver. No protected file or question changed; no vstd/cache build, Cargo verification, commit or push occurred. Development logs and source archives stay outside the repo under `/home/ws/m5-proof-work/ebcb2d9-20261122`.

M5 verifier mutation kills, independent ghost-code review and the M5 sign-off packet remain open. M5 is not signed off or sign-off-ready. The compact checkpoint JSON indexes accepted verification, runtime and final-control evidence; a projection is not a complete pixel/frame witness.

## M5 witness gate assignments (2026-11-22)

**Assignments verified in canonical host 586 and i686 588, under E6.** The E6 clause-7 assignments below cover exactly the 37 frozen M5 gates: 24 still/still16 records and 13 frame records. Two standalone palette-index errors require complete witnesses at M5. The other 35 records have pixel/frame results whose unrestricted equality depends on T9, T-ITER or T-PLAYS at M6.

The still/still16 projection checks independent-model data success, dimensions and physical RGBA byte length, then checks the same restriction through the real public still entry. It does not check channel equality. The frames projection checks constructor/default-data success, dimensions, actual returned-frame count and terminal format-error/IEND, through the real public constructor and repeated `try_next` calls. It does not check complete canvas or frame-control payload equality. Actual allocation failure remains explicit and subject to the public allocation contracts.

`evidence/m5-still-witness-index.json` and `evidence/m5-frames-witness-index.json` bind each record to its literal model proof, actual public call, frozen input hash and authored certificate source. Only accepted canonical full-crate runs 586/588 earn the witness credit: 2 of 2 complete-error witnesses and 35 of 35 projections. Generation and scratch development runs earn none. All 35 unrestricted witnesses remain M6 obligations; 0 of 35 are credited by this projection list. M5 remains open, not signed off or sign-off-ready.

| Frozen record | E6 clause-7 assignment |
|---|---|
| `ok16/ct0-d1-il0-7x5` | complete at M6 (E6-M5-S) |
| `ok/ct0-d2-il1-7x5` | complete at M6 (E6-M5-S) |
| `ok/ct3-d4-il0-9x10` | complete at M6 (E6-M5-S) |
| `ok16/ct3-d8-il1-7x5` | complete at M6 (E6-M5-S) |
| `ok/ct4-d16-il1-9x10` | complete at M6 (E6-M5-S) |
| `ok/ct6-d16-il0-17x2` | complete at M6 (E6-M5-S) |
| `ok16/ct6-d16-il1-7x5` | complete at M6 (E6-M5-S) |
| `trns/grey-d1-masked` | complete at M6 (E6-M5-S) |
| `trns/grey-d16` | complete at M6 (E6-M5-S) |
| `trns/rgb-d16-low-byte-differs` | complete at M6 (E6-M5-S) |
| `trns16/palette-d8-16-3` | complete at M6 (E6-M5-S) |
| `trns16/palette-d8-16-16` | complete at M6 (E6-M5-S) |
| `trns16/palette-d4-16-1` | complete at M6 (E6-M5-S) |
| `trns/palette-d1-2-entries-2-alpha` | complete at M6 (E6-M5-S) |
| `trns16/palette-d1-2-2` | complete at M6 (E6-M5-S) |
| `depth16/rounding-boundaries` | complete at M6 (E6-M5-S) |
| `image/palette-index-out-of-range` | complete at M5 |
| `image/palette-index-out-of-range-d2` | complete at M5 |
| `plte/suggested-palette-in-rgb` | complete at M6 (E6-M3) |
| `apng/still-is-default-image` | complete at M6 (E6-M5-S) |
| `apng/default-not-in-animation-still` | complete at M6 (E6-M5-S) |
| `apng/frame1-error-still-unaffected` | complete at M6 (E6-M5-S) |
| `apng/empty-fdat-payload-still` | complete at M6 (E6-M5-S) |
| `apng/empty-fdat-then-data-still` | complete at M6 (E6-M5-S) |
| `apng/default-is-frame0-dispose-bg-blend-over` | complete at M6 (E6-M5-F) |
| `apng/default-not-in-animation` | complete at M6 (E6-M5-F) |
| `apng/dispose-previous-first-frame-and-later` | complete at M6 (E6-M5-F) |
| `apng/blend-over-arithmetic` | complete at M6 (E6-M5-F) |
| `apng/blend-over-transparent-source` | complete at M6 (E6-M5-F) |
| `apng/blend-over-transparent-destination` | complete at M6 (E6-M5-F) |
| `apng/blend-over-zero-result-alpha` | complete at M6 (E6-M5-F) |
| `apng/interlaced-subframe` | complete at M6 (E6-M5-F) |
| `apng/static-file-as-frames` | complete at M6 (E6-M5-F) |
| `apng/frame1-adler-error-ends` | complete at M6 (E6-M5-F) |
| `apng/frame1-truncated-data-ends` | complete at M6 (E6-M5-F) |
| `apng/empty-fdat-payload` | complete at M6 (E6-M5-F) |
| `apng/empty-fdat-then-data` | complete at M6 (E6-M5-F) |

## M5 MFr SavedAt reachability and allocation clauses checkpoint (2026-11-22)

**Mathematical SavedAt reachability and A-PNG-4 clauses 1-2 verified; M5 OPEN.** Canonical host **555** and i686 **557** each verify **3,497, zero errors**, with every generated witness enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Their identical 75-file inventories match the final tree; existing import bindings and vstd hashes/mtimes remain unchanged. Wall times are **28m56s host** and **28m32s i686**. Base `81e22e0`; `evidence/m5-savedat-log-checkpoint-0555-0557.json` records scope and proof anchors.

`iterator_data_model` defines an independent P16 returned-frame-count/first-data-error projection. Its frame results use the mathematical frame stream, frame dimensions and raster data model; they never call the executable iterator. The summary's returned count is characterised by successful data prefixes. `SavedAt_p(b,p)` is the least declared PREVIOUS frame with index at least one whose call is reached: its index is at most that summary's returned count. The bound includes a frame whose own data fails, because its preceding frames were returned and its reservation happens before that data is inflated. A preceding format error blocks every later reached call; a default-data error prevents construction.

The real constructor supplies default-data success and the exact whole-walk document, with only the prescribed constructor Info update. Actual selected-frame decode results, including filter/palette/inflate errors, flow into the independent data model; reused IDAT uses the constructor's validated default stream and executed full-canvas geometry. The API-boundary ghost history records completed calls, actual returned-frame count and Active/Iend/Format/OOM phase. Its returned count advances exactly on `Ok(Some(_))`; every other result preserves that count. `Ok(None)` implies fusion. The working state's temporary fusion during a call is not treated as a terminal model result.

The public iterator establishes the history invariant at construction and preserves it on every call, with the completed-call count incremented by one. `allocation_clauses` proves that the actual held sealed log's request sequence equals the pure-input cumulative requests. The public next contract proves the exact mathematical per-call request delta. If no call returned OOM, every entry is successful. A Saved OOM occurs only at mathematical SavedAt, retains exactly the failed `(Saved, 4*N, false)` entry after successful Raw/Output entries, and ties that entry to the actual error. It exposes no frame, preserves the returned-frame count and fuses the receiver. Later calls return `Ok(None)`, append nothing and retain the failed log. The no-OOM/OOM phase transitions and zero-call constructor base establish these statements for every finite call sequence, including pure Info interleavings. The actual sealed resource remains decoder-owned; no copied ghost history replaces it.

This is the MFr data/control projection needed for SavedAt and A-PNG-4 clauses 1-2, not the M6 complete MFr RGBA/API equality or Prog_ITER/T-ITER pixel package. The earlier per-position MK, initial/default pixels, rectangle footprint and Saved restore-effect proofs remain enabled and reverified. Proof repairs use defining-module bridges, exact append equations and query isolation at default solver limits, not assumptions or raised limits.

Final-source runtime **556** passes release/fault/council tests, cap/allocation self-tests and native no_std. E7 remains **846/848 pass, zero failures, exactly two unrun compatibility skips**. Control **558** checks accepted source inventories, protected files against `81e22e0`, imports, vstd hashes/mtimes, restored development sources, whitespace and no verifier/solver processes. The coordinator's 45-minute host warning threshold is 2,700 seconds; the process cap remains 3,600 seconds.

All **37 M5 witnesses**, E6 classifications, M5 mutation kills, independent review and sign-off gates remain open. No witness or mutation credit is added by development failures. M5 is not signed off or sign-off-ready. No protected file or question changed, no new vstd/cache was built, and no Cargo verification, commit or push occurred. Development logs and source snapshots remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m5-proof-work/81e22e0-20261122` outside the repo; evidence retains only the accepted full-run metadata/logs, final-source runtime binding/log, final control and this compact packet.

## M5 decoder-held cumulative sealed-log checkpoint (2026-11-22)

**Real decoder-held log ownership and cumulative updates verified; M5 OPEN.** Canonical host **531** and i686 **533** each verify **3,450, zero errors**, with every generated witness enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Their identical 74-file inventories match the current tree; imports and existing vstd hashes/mtimes remain unchanged. Wall times are **30m10s host** and **28m28s i686**. Base `ca8be3d`; `evidence/m5-owned-log-checkpoint-0531-0533.json` records scope and anchors.

The successful owning constructor moves its actual sealed `Trace::into_log()` resource into the top-level `Frames::log: Tracked<AllocLog>` field. `constructor_log` observes the owner: the decoder on success, or the returned `Tracked<Option<AllocLog>>` on error. The Strict and named-profile logged constructors retain the established exact constructor allocation-prefix relation. Ordinary constructors use the same owning path. The private supplied-buffer/source facade initially creates an empty placeholder log; the owning constructor replaces that placeholder with the actual two-reservation constructor log. No copied sequence is substituted for a sealed resource, and the supplied-buffer facade gains no allocation invariant.

Saved reservation now mutably borrows the decoder's held log directly; `try_next` no longer constructs and discards a per-call `Trace`. The public iterator contract proves `new_log = old_log ++ delta`, where delta is exactly one `(Saved, canvas_bytes, success)` entry on the first reached native qualifying call without cached Saved, and empty otherwise. A successful decoder begins with exactly the two successful Raw/Output entries; the lifetime log has at most three entries. Cached Saved never causes another append. Saved OOM appends and retains the failed entry, ties the returned error to the whole held log, and fuses the receiver. Every later fused call preserves that log and returns `Ok(None)`. Non-allocating source, disposal and paint helpers preserve the held log and its shape. The proof does not incorrectly require a later `Ok(None)` to make an earlier failed entry successful.

This checkpoint establishes real ownership, exact cumulative append/freeze and the decoder-lifetime allocation-call bound. Its qualifying-call predicate still refers to the checked native iterator state. It does **not** identify that call with mathematical `SavedAt_p(b)`, prove MFr prefix-data reachability, or complete A-PNG-4's full clauses 1-2 against the mathematical per-call requests. Those obligations remain open rather than being inferred from a held-log shape invariant. Per-position MK and the earlier Saved restore-effect invariants remain reverified.

Runtime **532** is bound to the accepted source and passes release/fault tests, council tests, cap/allocation self-tests and native no_std. E7 remains **846/848 pass, zero failures, exactly two unrun compatibility skips**. Control **534** checks source/import/vstd pins, protected files against `ca8be3d`, restored scratch trees, whitespace and no verifier/solver processes. Defining-module bridge lemmas and query isolation repair proofs at default solver limits; no failed development run counts as a mutation kill.

Development logs and selected-source snapshots remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m5-proof-work/ca8be3d-20261122` outside the repo. Evidence retains only accepted full-run metadata/logs, final-source runtime binding/log, final control and this compact checkpoint packet. MFr/SavedAt reachability, full A-PNG-4 composition, all **37 M5 witnesses**, E6 classifications, mutation kills and review gates remain open. M5 is not signed off or sign-off-ready. No protected file or question changed, no new vstd/cache was built, and no Cargo verification, commit or push occurred.

## M5 per-position source pixels and MK checkpoint (2026-11-22)

**T8 per-step MK pixel values, including initial/default pixels, verified; M5 OPEN.** Canonical host **519** and i686 **520** each verify **3,442, zero errors**, with every generated witness enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Their identical 73-file inventories match the current tree; imports and existing vstd hashes/mtimes remain unchanged. Wall times are **30m45s host** and **27m41s i686**. Base `6383ddb`; `evidence/m5-t8-values-checkpoint-0519-0520.json` records scope and anchors.

| Component | Checked relation |
|---|---|
| Independent source pixels | `paint_model::source_pixel` uses the Adam7 inverse cell, independent MF row reconstruction from the mathematical inflate output, and independent MC conversion from the original document/input colour ranges |
| Physical observation | `place_observe` and `render_row_observe` prove exact destination pixel blocks for RGBA8, big-endian RGBA16 and canvas; distinct pixels have disjoint byte intervals |
| Complete raster values | Actual nested `decode_exact` loops maintain per-position paint progress; every visited source cell is successful MC and has its exact SOURCE/OVER value, while every unvisited pixel retains its original destination |
| OVER destination | Adam7 inverse/bijection and row-column injectivity prove each source pixel is placed once, so OVER reads that pixel's pre-frame destination, not a prior same-frame write |
| Initial/default pixels | The real constructor's decode proves independent default-image RGBA values; only a default image outside the animation clears the initial canvas to transparent black |
| Reused IDAT frame | The initial-state invariant comes from the constructor and is preserved by the public iterator; reused IDAT pixels equal SOURCE or integer OVER on a conceptual transparent canvas, including zero-alpha RGB normalization |
| Per-step compositor | Actual `finish_job` proves `paint_model::MK`: previous NONE/BACKGROUND/reference-based PREVIOUS disposal, independent source-frame pixels, the complete per-position paint relation and the outside-rectangle footprint |

The source pixel definition calls no executable decoder and uses no expected-vector constants. Successful progress includes source-pixel success, rather than allowing an error fallback to fabricate channels. `MK` is a relational equality stated per source position plus the canvas-byte footprint; it uses the actual prior canvas and the causally recorded pre-previous-frame reference. The earlier restore-effect invariant supplies that reference without specifying Saved's layout. Frame 0 PREVIOUS remains BACKGROUND, and exhaustion still does not apply the last disposal.

The constructor now proves the independent initial-pixel property, and the public iterator's additional initial-state invariant is established by every real constructor and preserved through completed/error states. The source-only supplied-buffer witness remains source-only: it gains initial-pixel validity only when its supplied buffer satisfies the independent initial-canvas predicate. No arbitrary buffer is granted pixel correctness. Per-step MK is not the M6 integrated whole-call-sequence `MFr` theorem or complete MS/MS16 API equality.

Runtime **518** is bound to the accepted source and passes release/fault tests, all seven council tests, cap/allocation self-tests and native no_std. E7 remains **846/848 pass, zero failures, exactly two unrun compatibility skips**. Control **521** validates source/import/vstd pins, protected files against `6383ddb`, restored scratch trees, whitespace and no verifier/solver processes. Default-limit proof repairs use checked defining-module bridges and query isolation, never raised limits.

As directed, development logs and selected-source snapshots remain under `/__modal/volumes/vo-Iyh3VLkOB7cEHrIp2RkTs7/m5-proof-work/6383ddb-20261122` outside the repo; none is copied into this checkpoint's evidence. Accepted full-run metadata/logs, final-source runtime binding/log, final control and the compact checkpoint packet are retained. The accepted source inventory and existing direct-launch tooling suffice to replay the full canonical runs.

MFr-based SavedAt reachability, cumulative A-PNG-4 log ownership, all **37 M5 witnesses** and E6 classifications, M5 verifier kills and review gates remain open. Frames still owns no cumulative sealed allocation log; the exact real call-owned Trace log is not claimed as one. No new witness or mutation credit is added. No protected file or question changed, no new vstd/cache was built, and no Cargo verification, commit or push occurred. M5 is not signed off or sign-off-ready; M4's 71 complete pixel witnesses remain due at M6.

## M5 whole-frame footprint and saved-reference checkpoint (2026-11-22)

**Whole-frame drawing footprint, IDAT normalization and saved-before-frame effect verified; full T8/M5 OPEN.** Canonical host **500** and i686 **501** each verify **3,408, zero errors**, with all generated witnesses enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Their identical 72-file inventories match the current tree; import bindings and existing vstd hashes/mtimes remain unchanged. Wall times are **28m11s host** and **27m42s i686**. The base is `12e7193`; `evidence/m5-t8-paint-checkpoint-0500-0501.json` records the scope and proof anchors. The sandbox restart preserved every required input under `/home/ws`; replay requires no `/tmp` file.

| Component | Checked relation |
|---|---|
| Whole-frame drawing footprint | Actual `draw_row`, both nested loops in `decode_exact`, and the Raw-prefix `decode_image` wrapper preserve every canvas byte outside the supplied frame rectangle, on success and partial-data errors |
| Actual destination loan | `Sink::finish` equates the ended destination loan with its current pixels, so the footprint applies to the caller's actual recovered canvas rather than an unrelated sequence |
| IDAT reuse geometry | The already-executed before-IDAT fcTL guard exports full-canvas geometry; the document/frame invariants and selector transport this fact into the reused IDAT job |
| Zero-alpha reuse | Actual `zero_alpha_rgb` equals the complete normalization sequence; every complete pixel equals integer `MOver(source, transparent_black)`, including alpha zero, alpha 255 and all intermediate alphas |
| Actual saved-before-frame reference | An erased reference captures the actual disposed canvas before the current frame's first paint write; the receiver invariant states Saved only through the canvas its matching restore produces |
| Temporal restore | Actual PREVIOUS disposal returns exactly that recorded pre-paint canvas; drawing's proved footprint and the snapshot observation establish the invariant for the next successful resume |
| Error paths and logs | Partial frame-data errors preserve the drawing footprint and remain fused; the real per-call Saved log equation remains checked, with paint/restore composition separated from its solver query |

The snapshot reference is assigned from the actual canvas after preceding disposal and before current-frame painting. It is not assigned from a desired model result. `saved_before_frame` relates concrete Saved only through `copy_rect(canvas, Saved, matching_rectangle) == reference`; no values outside the restore footprint or public Saved-layout promise are asserted. The invariant is established by actual save, actual painting and actual cached-rectangle resume. Frame 0 PREVIOUS still acts as BACKGROUND, and exhausted calls still do not apply the last disposal.

This checkpoint composes the **whole-frame footprint**, not every whole-frame MC pixel value. It does not yet establish full per-position `MK` against independent source-frame pixels, the initial/default pixel-value refinement, MFr-based SavedAt reachability or cumulative A-PNG-4 log ownership. Frames still owns only the new erased canvas reference, not a cumulative sealed allocation log; the actual call-owned Trace log remains distinct. All 37 M5 witnesses and their E6 classifications remain open, with no new witness or mutation credit.

Development source copies omitted only the six previously accepted generated witness leaves and earned no credit; canonical replays omit nothing. Default-limit failures were repaired through narrow defining-module interfaces and a separate painting continuation, not raised solver limits. The executable changes are a private continuation refactor and an erased snapshot field; fcTL acceptance checks, sample conversion, byte writes and allocation requests are unchanged. Full native runtime **499** is bound to the accepted source and passes release/fault tests, seven council tests, cap/allocation self-tests and native no_std. E7 remains **846/848 pass, zero failures, exactly the two unrun compatibility skips**. Control **502** validates source/import/vstd pins, protected files against `12e7193`, restored scratches, whitespace and no verifier/solver processes.

No protected file or question changed, no new vstd/cache was built, and no Cargo verification, commit or push occurred. This is a component checkpoint, not M5 sign-off or sign-off readiness. M4's 71 complete pixel-result witnesses remain due at M6.

## M5 rectangle-storage and Saved-call checkpoint (2026-11-22)

**T8 storage/operational Saved component verified; full T8 and M5 OPEN, not signed off.** Canonical host **490** and i686 **492** each verify **3,390, 0 errors**, with every generated witness enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Their identical 72-file inventories match the current tree; import bindings and existing vstd hashes/mtimes remain unchanged. Wall times are **27m47s host** and **28m23s i686**. The source base is `0826ec8`. `evidence/m5-t8-storage-checkpoint-0490-0492.json` records anchors, exact scope and remaining obligations.

| Component | Checked executable/model relation |
|---|---|
| Rectangle clear/copy | Actual bounded row/column loops equal pointwise `clear_rect`/`copy_rect` and preserve every other canvas byte; all native bounds, casts, arithmetic and variants check on both targets |
| Restore read footprint | The only source-byte load in actual `png::copy_rect` is preceded by `rectangle_access` and a checked assertion that its byte offset lies inside the supplied rectangle; actual restore passes the cached previous rectangle |
| Matching save/restore | Actual save copies only the current rectangle, and `dispose_and_save` states its snapshot through `snapshot_effect`, a restore observation; `matching_restore` eliminates arbitrary prior Saved contents and `restore_before` recovers the old canvas conditional on drawing's rectangle footprint |
| Pre-paint disposal | Actual `dispose_and_save` equals auxiliary `dispose_regions`: NONE leaves bytes unchanged, BACKGROUND clears the previous rectangle, PREVIOUS copies the previous rectangle from present Saved, then the current PREVIOUS snapshot occurs before drawing |
| Cached disposal metadata | `begin_next` exports the old cached previous record and `resume_state` exports the exact current rectangle/effective disposal; frame 0's declared PREVIOUS remains effective BACKGROUND |
| Saved presence/history | The receiver invariant proves a cached PREVIOUS has Saved and, in active state at index k, Saved is present exactly when a qualifying index in `[1,k)` precedes k; constructor, fusion, reservation and successful resume preserve that invariant |
| Real per-call allocation log | `next_with_trace` returns an empty real Trace log unless the reached current frame qualifies and Saved is absent; that case logs exactly one `(Saved, old_canvas_len, final_saved_present)` attempt, including failure |
| Ordering and fusion | Selection fuses before reservation; the checked drawing interface requires Saved for current effective PREVIOUS; reservation precedes disposal/save and frame-data inflate, failures remain fused, cached Saved never triggers another request, and exhausted calls preserve canvas/Saved without applying the last disposal |

This changes the executable save/restore implementation from whole-canvas `copy_from_slice` to rectangle-only copies; final runtime conformance remains unchanged. Saved's method-level value statement uses only a restore effect, not a layout promise or values outside the read footprint. The mathematical `restore_before` lemma has an explicit outside-rectangle drawing condition; this checkpoint does **not** claim the complete executable drawing footprint or the integrated saved-before-frame/MK invariant.

The exact call-owned log equation distinguishes successful reservation followed by a frame format error (the Saved entry is true) from reservation failure (false). The active-index prefix invariant rules out an earlier qualifying index when a fresh Saved request occurs. Together with cached-Saved suppression and fusion on failure, these are the operational first-reached/at-most-once facts needed for D9. They do **not** establish `MFr`-based reachability or the complete A-PNG-4 cumulative-log equation: `Frames` still owns no cumulative sealed allocation log; each call's Trace owns the real sealed log used here. Full SavedAt/log composition remains open, rather than identifying a copied ghost sequence with a held sealed log.

No solver limits changed. Disposable development omitted only the same six generated witness leaves used by the accepted M4 base precedent and earned no credit. A new prefix quantifier initially exhausted the unchanged `next_fdat_step`; defining-module opaque prefix bridges removed that ambient expansion. Narrow storage bridges keep frame-data models out of the iterator query. Front-end failures included mixed int/nat divisors, private `open`, and `Self` in reveal syntax; these are retained as failures, not verifier kills. Every scratch tree was restored, and both accepted canonical replays omit nothing. Runtime preflight 487 passed an earlier proof-contract version; final-source runtime **491** is the runtime gate credited here.

Runtime **491** passes release/fault-injection tests, all seven council tests, cap/allocation self-tests and negative controls, and native no_std. E7 remains **846/848 pass, zero failures, exactly two unrun compatibility skips**. Final control **493** checks accepted source/import/vstd pins, protected files against `0826ec8`, restored scratches, whitespace and no verifier/solver processes. No protected file or question was changed, no new cache/vstd was built, and no Cargo verification, commit or push occurred.

Remaining M5 work is full per-position MK and whole-frame paint composition, the integrated saved-value relation, SavedAt/model-reachability and held cumulative allocation-log composition, then all **37 witnesses** with their E6 classifications and M5 mutation/review gates. No new witness or mutation credit is added. M4's 71 complete pixel-result witnesses remain due at M6. This is a component checkpoint, not M5 sign-off readiness.

## M5 T4 conversion checkpoint and verification-cost diagnosis (2026-11-22)

**T4 discharged at its stated row-conversion scope; M5 OPEN, not signed off or sign-off-ready.** Full canonical host run **477** and i686 run **478** each verify **3,370, 0 errors**, with every generated witness enabled, `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. The accepted runs bind identical 72-file inventories matching the current tree; import bindings and vstd hashes/mtimes remain unchanged. The full replays take **27m31s host** and **29m06s i686**, below the estimate. The source base is `d8a3d5c`. `evidence/m5-t4-checkpoint-0477-0478.json` maps every T4 clause to its checked functions and scope.

| T4 component | Checked executable/model equation |
|---|---|
| Unpacking and padding | `sample`/`sample_channel` equal the independent packed-MSB or big-endian-word sample; conversion selects only the requested pixels' sample bits after reconstruction |
| Fifteen formats, both channel widths | Actual `Colour::pixel` equals the independent MC pixel equations for every legal `(ct,depth)` pair; the earlier scaling/rounding lemmas remain discharged |
| Palette and tRNS | `Colour::new` binds borrowed PLTE/tRNS bytes to the actual document/input, proves each cached masked key, and pixel conversion compares unscaled samples, including all three RGB16 words; palette reads retain their checked range/index guards |
| Physical output | `Sink::put` equals independent `place`, including RGBA16's two big-endian bytes per channel and preservation of every other destination byte; `physical_word` proves the byte-to-word relation |
| Complete row | `draw_row` returns the exact MC error or renders the complete MC8/MC16 row, using checked prefix composition and per-pixel destination equations; the valid-prefix invariant establishes the first palette error |

The conversion model uses immutable document/input ranges and mathematical sample/scaling/pixel equations. It never calls decoder code or uses oracle expectations. The actual decoder calls the same checked constructor, sample, pixel, row and sink helpers. Runtime conversion arithmetic and behaviour are unchanged; the constructor's return value is named to state its representation relation. These are row/sink equations, **not integrated MS/MS16, T13/L-16-8 or complete pixel-witness claims**. T8's disposal/save/restore/MK and D9 work remains open, beyond the already proved OVER primitive. No new specification ambiguity was found and no protected file or question was edited.

**The historical 19-to-28-minute comparison does not isolate the added obligations.** Timing-only, no-credit runs **470/471** replay the committed arithmetic source and an immutable pre-M5 scratch source with identical commands, diagnostic flags, default limits and pinned dependencies. The pre-M5 source itself now takes **27m20s**, versus **29m53s** for the arithmetic source. All **1,306 common witness functions have identical solver-resource counts**. New functions add **0.113 seconds of combined SMT time**. The largest measured proof-search increase is `image::decode_exact`: about **1.7 seconds**, from 21,289,789 to 28,305,270 resource units. Expensive unchanged queries include `model_anc_bad_exif_len_3` (20.7 s), `symbolic_order_bkgd_hist_after_plte_before_idat_rgb` (19.1 s), `symbolic_apng_bad_no_fctl_at_all` (17.5 s) and `symbolic_plte_suggested_palette_in_rgb` (16.1 s). These are per-function SMT times; totals across two workers can exceed wall time. `evidence/m5-timing-comparison.json` retains the phase/module/function tables and source identities. This identifies the expensive functions but does not identify an environmental cause for the historical wall-time difference.

The conservative full-replay estimate was about **38 minutes per target**, using the slower timed full run plus the full-source development time and the complete disposable-base time; no budget-driven restructuring was made. `tools/direct_verify.py --timing-json` collects diagnostic timing JSON, always earns no checkpoint credit, and leaves ordinary replay flags/acceptance unchanged. Development **472** found two mathematical-integer casts; **473** checked 95 obligations and found a borrowed-context equality and row-prefix invariant needing explicit representation facts. Disposable development bases **474/476** pass 625/0 and 628/0; **475** is a cast-syntax failure, not a proof failure. The scratch selector omits only the six independent generated witness leaves accepted for M4 mutation-base work; all implementation/model/common proof/manual witness modules remain enabled, and every scratch tree is restored. These runs earn no credit. The accepted canonical runs above omit nothing.

Runtime/source run **479** passes release tests, fault injection, all seven council tests, cap/allocation audits with self-tests and negative controls, and the native no_std build. Its visible E7 tally is **846/848 pass, zero failures, exactly the two unrun compatibility skips**. Final control **480** matches both accepted source inventories, both targets' import bindings, source/copied vstd hashes/mtimes, protected files against `d8a3d5c`, whitespace and absence of verifier/solver processes. Toolchain pins remain Verus `0.2026.11.02.8bf68ee`, vstd `0.0.0-2026-11-01-0251`, rustc `1.99.1 (58cf8f9c3 2026-10-13)`.

No M5 witness or mutation credit is added: all **37 M5 gates** remain to be completed/projected and explicitly classified in the ledger under E6 clause 7 before M5 review. M4's 71 complete pixel-result witnesses remain unproved and due at M6. T8, D9, the M5 allocation-log component, mutations, independent review and remaining assurance gates remain open; CAPS-SYM and integrated/full mutation campaigns remain later gates. No Cargo verification, dependency/cache rebuild, i686 runtime execution, commit or push occurred; no worker-started background job remains running.

## M5 arithmetic and OVER component checkpoint (2026-11-22)

**M5 OPEN; component checkpoint only, not signed off or sign-off-ready.** Starting from owner M4 sign-off record `cafce7b`, full-crate direct host run **465** and i686 run **466** each verify **3,362, 0 errors**. Both runs use `--no-cheating`, default solver limits, a 256 MiB direct-process worker stack and the authorised **3,600-second process cap**; the cap is not a solver-limit increase. Each full replay takes about 28 minutes; no budget-driven restructuring was needed. Their identical 72-file proof-input inventories match the current tree, and import bindings and source/copied vstd hashes/mtimes remain unchanged. No Cargo verification or cache rebuild occurs. Retained checkpoints: `evidence/m5-arithmetic-host-0465.json` and `evidence/m5-arithmetic-i686-0466.json`, with paired logs.

| Component | Verified scope |
|---|---|
| `colour_model::scale8_exact` | All legal depths at most eight; exact quotient, zero remainder, scale equation and byte bound |
| `colour_model::scale16_exact` | All five legal depths; exact quotient, zero remainder, scale equation and sixteen-bit bound |
| `colour_model::round16` | All integers from zero through `u16::MAX`; the two half-up rounding expressions are equal |
| `colour_model::scale16_257` | The low-depth channel identity `s16 = 257·s8`; no integrated still/T13 claim |
| Actual `image::scale` | For every legal PNG depth, its returned channel equals the independent mathematical `s8` or `s16`; the earlier safety contract for other depths 1..16 is retained |
| `composite_model::over_bounds`, `over_equations`; actual `image::over` | Exact per-channel MOver equality for all byte-valued source/destination pixels, both non-dividing alpha endpoints, the stated intermediate bounds and rounded colour/alpha bounded by `BLEND_MAX` |

The models use mathematical powers, integer division/remainders and the independent P14.4 equations, not executable tables, buffers or decoder results. `image::scale` calls the named scaling lemmas; the real OVER loop carries per-channel equality and calls the checked bound lemma before its executable arithmetic and byte casts. Existing conversion and Sink code calls these same executable helpers. Their executable arithmetic and decoder behaviour are unchanged. Toolchain pins: Verus `0.2026.11.02.8bf68ee`, vstd `0.0.0-2026-11-01-0251`, rustc `1.99.1 (58cf8f9c3 2026-10-13)`.

The initial text review covered PLAN M5, T4/T8 and the named lemmas, the M5 witness/mutation/assurance gates, E6 clause 7, E7, D9 and GIF E1's approved restore form. It found **no new ambiguity or false statement**. No question, theorem, erratum, review or frozen file was edited. Protected-file controls use `cafce7b`, which includes the owner's M4 review and sign-off. D9's start-of-call `SavedAt` reservation and T8's restore-only Saved statement remain obligations; this component changes neither.

**T4 and T8 remain partial.** Sample unpacking, complete MC8/MC16 conversion with masked/unscaled tRNS and palette semantics, row/sink integration, disposal rectangles, matching save/restore read footprints, per-position MK canvas equality and the M5 allocation/iterator-log component remain open. This checkpoint credits **zero of the 37 M5 witness gates**; their complete/projection work remains open. Before M5 review, E6 clause 7 still requires every gate record named in the ledger as “complete at M5” or “projection at M5, complete at M6”. M5 mutations 24–29, independent ghost-code review and the remaining assurance gates are not discharged here. Earlier M4 credit remains five complete error witnesses and 71 projections; all 71 complete pixel-result witnesses remain due at M6 and unproved. CAPS-SYM and M6 integration/full mutation campaigns remain later gates.

Runtime/source run **467** passes release tests, fault injection, all seven council tests, cap/allocation audits with self-tests and negative controls, and the native no_std library build with unchanged inflate dependency. Visible E7 tally: **846/848 pass, zero failures, exactly the two unrun compatibility skips**. Initial/final controls **459/468** check protected files, whitespace and both targets' import/vstd bindings; the final control also matches both full source inventories. Development runs **460/462/464** earn no credit: 460 exposed a missing explicit quantifier trigger, opaque power evaluation and unproved scaling factoring; 462 passed 97 obligations but found three nonlinear assertions missing their explicit local premises; 464 passes 18/0 after checked division/power bridges and explicit premises. No solver limit was raised. No dependency/cache rebuild, i686 runtime execution, commit or push occurred; no worker-started background job remains running.

## M4 signed off (2026-11-22)

M4 SIGNED OFF under E6, E7 and E8 at `6649262`. Proof checkpoint: full-crate host run 449 and i686 run 450, each 3,346 verified, 0 errors (`--no-cheating`, default solver limits, `RUST_MIN_STACK=268435456`, 3,600 s process cap). Witness gates as amended by E6: 5 of 5 complete M4 witnesses and 71 of 71 M4 projections proved; the 71 complete pixel-result witnesses are due at M6, 0 of 71 proved. E8 (`rect_sum_unnarrowed`, `rect_sum_wire_bound`) proved and used in `apng::fctl`. Mutations 19–23 killed by verifier failure (runs 453–457, control 452). Runtime conformance as amended by E7: 846 of 848 records pass, 0 fail, 2 skipped (run 447); the 2 ImageCrateCompat-0.25.10 records have never been run and are gates of P2. Independent review: `../REVIEW-ASTRA-M4.md`, no findings. The owner signed off on 2026-11-22. The sections below record the state before sign-off; their "not signed off" statements are superseded by this one.

## M4 proof-sensitivity evidence (2026-11-22; runs 452–458)

**M4 OPEN; not signed off or sign-off-ready.** All five M4 implementation mutations, requirements **19–23**, are killed by semantic verifier failures. The requirement-indexed `evidence/mutation-index.json` records the exact selectors, revision, archived source inventories, edits, failed functions, rendered diagnostics, commands and retained logs. This section and the updated `evidence/m4-signoff-packet-0449-0450.json` supersede the earlier mutation-gap assessment. Independent ghost-code reader review remains pending and is the coordinator's to commission.

The source base is **`b8c6629bd2e60134537e4f3339140b8ff207b8bb`**, plus the new `tools/run_m4_mutations.py` launcher. The 69 proof inputs accepted by full host/i686 runs **449/450** remain byte-identical; adding the launcher makes the mutation inventory 70 files. A mutant is an exact archived scratch snapshot, not that clean commit. No canonical Rust implementation, model, contract or witness source was edited. All six disposable copies live outside the repository under `/home/ws/m4-proof-mutations/b8c6629-20261122`.

Following the accepted M2 base-pass precedent in `inflate_verus/LEDGER.md` and its mutation index, each run retains all implementation, independent-model, common proof and manual witness modules and omits only six independent generated witness leaves in scratch `src/lib.rs`: `witness_m3_frozen`, `witness_m3_walk_frozen`, `witness_m3_projection`, `witness_m4_complete`, `witness_m4_filter_projection` and `witness_m4_interlace_projection`. No `--verify-module` or `--verify-function` filter is used. The unchanged primary host argv and driver arguments retain **`--no-cheating` and default solver limits**. Each direct process has a 256 MiB worker stack and the authorised **3,600-second process timeout**, not a solver-limit increase. No Cargo verification or new cache build occurs. These base runs earn mutation evidence only, **not new full-crate milestone proof credit**.

| Requirement | Exact selector | Run | Verified / errors | Failed function and semantic diagnostic |
|---|---|---|---|---|
| Unmutated selected base | `unmutated-base-control` | 452 | 604 / 0 | Passing control, not a mutation kill |
| 19 | `paeth-pb-strict` | 453 | 603 / 1 | `image::paeth`: postcondition not satisfied, `src/image.rs:429` |
| 20 | `average-round-up` | 454 | 603 / 1 | `image::average`: postcondition not satisfied, `src/image.rs:447` |
| 21 | `rgb8-sub-bpp-one` | 455 | 603 / 1 | `image::unfilter`: reconstructed-left assertion failed, `src/image.rs:499` |
| 22 | `adam7-empty-pass-filter-byte` | 456 | 603 / 1 | `image::raw_size`: Raw-prefix invariant not satisfied at the end of the loop body, `src/image.rs:116` |
| 23 | `adam7-swap-passes-4-5-one-based` | 457 | 603 / 1 | `image::pass`: geometry assertion failed, `src/image.rs:61` |

Mutation 21 changes the left-byte read for Sub with `bpp == 3` to a one-byte stride; it does not merely weaken a guard that existing invariants could reconstruct. Mutation 22 uses a wrapping increment in the empty-pass branch so that the Raw-prefix equality, not an incidental checked-overflow obligation, fails. Mutation 23 swaps **one-based passes 4 and 5**, as numbered in frozen P12 (zero-based implementation indices 3 and 4). The independent models, contracts and expectations remain unchanged in every mutant. All five verifier processes exit 1 with exactly one semantic proof error; no runtime, lint, type-check, timeout, resource-limit or panic result is credited.

Each exact selected/mutated 70-file source inventory and `mutation-selector.json` was archived before verification. After each run, the launcher restores scratch `src/lib.rs` and `src/image.rs`, checks the restored 70-file inventory against the canonical baseline, and confirms canonical hashes, imported inflate artifacts and vstd hashes/mtimes remain unchanged. The canonical source-tree digest is `d0a34a4c7a4aece55fd61f0c8fb6f170e490b8afbb97316b560f41f3963b6a65`. Run **458** independently checks all six archives against their metadata and deterministic edits, all six restored scratch inventories, the unchanged 69 full-checkpoint inputs, host/i686 import bindings, vstd pins, protected files against owner E8 commit `605bebd`, whitespace and absence of active verifier/solver processes. Its evidence auditor rejects nine deliberately corrupted in-memory records. `evidence/m4-mutation-audit.py` and `evidence/m4-mutation-audit-0458.{json,log}` retain these checks; this evidence audit is not an independent ghost-code review.

The functional checkpoint remains **3,346 verified, zero errors on both host and i686 in 449/450**. E6 accounting remains five complete M4 error witnesses and 71 M4 projections, with **zero of the 71 complete pixel-result witnesses due at M6 proved**. Both E8 clauses remain discharged. Unchanged implementation/dependency source retains runtime run 447: **846/848 pass, zero failures, exactly the two unrun E7 compatibility skips**, plus cap/allocation audits and the native no_std build. CAPS-SYM, the all-forty and alloc-delta mutation sets, full pixel witnesses and converted-pixel/composition equality remain later gates. The earlier proof map and checkpoint JSON retain their historical mutation-unrun assessments; the updated sign-off packet and mutation index carry current mutation status. No commit or push was made, and no worker-started background job remains running.

## M4 witness closure and review packet (2026-11-22)

**M4 OPEN; not signed off or sign-off-ready.** On the working tree based on `cf68952`, direct full-crate host run **449** and i686 run **450** each verify **3,346, 0 errors**, with `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the authorised 3,600-second process cap. Both accepted runs bind the same 69 proof inputs, which match the current tree, and retain unchanged source inventories, import bindings and source/copied vstd pins. Each run finishes in about 19 minutes; no budget-driven restructuring was needed. `evidence/m4-interlace-host-0449.json` and `evidence/m4-interlace-i686-0450.json`, with paired logs, bind the checkpoint; `evidence/m4-interlace-checkpoint-0449-0450.json` records its scope. This section supersedes earlier M4 witness counts, not the remaining assurance gates.

The 36 new `interlace/*` projections prove independent-model agreement with the frozen success, width, height and physical byte count, then call actual public `try_decode_still`, with OutOfMemory explicit. They count no filter byte for an empty pass. The 12 indexed cases have depth four and sixteen palette entries; `raster_model::{nibble_bound,palette_full4}` proves index validity without asserting reconstructed channel values. `document_model::palette_default_walk` checks the generic PLTE/IDAT/IEND composition in its defining module; the raster and witness callers use its checked contract. Authored M2 raw/token intentions supply stored, fixed-literal and fixed-match certificates, not expected call outcomes or decoder/oracle expectations.

Current E6 accounting: **5 of 5 complete M4 error witnesses and 71 of 71 M4 projection witnesses proved**. All **71 M4-related complete pixel-result witnesses remain due at M6; 0 of 71 are proved**. The record-by-record list below and `evidence/m4-witness-status-0449-0450.json` preserve the E6 clause-7 assignments. A projection is not a complete pixel witness, and this checkpoint proves no new conversion/composition equality. Both E8 clauses remain proved and their names are mapped in the review packet; the false original rectangle bound is not claimed for arbitrary fcTL fields.

`evidence/m4-signoff-packet-0449-0450.json` is a review packet, **not sign-off**. It contains the 76-record E6 list, the full-run/toolchain bindings, every T-FILT/T-A7 clause and named M4 lemma mapped to source proof functions, and the assurance-gate assessment. `evidence/m4-proof-map.json` supplies 12 T-FILT clause maps, 13 T-A7 clause maps, 12 M4 named-lemma groups, supporting arithmetic dependencies and source hashes/line anchors. These maps require an independent ghost-code reader to confirm exact theorem coverage and model independence.

| Assurance gate (THEOREMS.md:255–270, as amended) | Current evidence and limitation |
|---|---|
| Milestone theorem rows plus ghost-code reader | Full functional verification and proof maps are present; independent M4 ghost-code review is **not completed**, so the combined gate is not met |
| Witness gates | **Met under E6:** five complete M4 error witnesses and 71 M4 projections; complete pixel witnesses remain M6 gates |
| Runtime conformance | **Met under E7:** run 447 reports 846/848 pass, zero failures, exactly the two unrun compatibility skips |
| Inflate differential | **Retained met:** unchanged dependency run 371 covers 10,000 streams and 10,000 single-bit corruptions, zero unexpected differences; no fresh differential claimed |
| Proof-sensitivity mutations | **Not met:** verifier-kill evidence for M4 mutations 19–23 is absent; runtime tests and lint negative controls do not count as mutation kills; the M6 all-40 and alloc-delta sets are not claimed |
| CAPS-SYM | **Not run; due at M6:** passing the cap numeral lint is not evidence of zero-proof-edit cap-perturbation replays |
| Allocation audit, fault injection and logical/physical trace | **Met at retained M3 implemented scope:** fresh run 447 rechecks all five sites with the source audit and physical-request/log tests; no later pixel/iterator allocation equation is newly claimed |
| Native no_std and source lints | **Met at native scope:** run 447 builds PNG with the unchanged no_std inflate dependency and passes cap/allocation lints with negative controls; no new standalone/freestanding or i686 runtime build is claimed |

M4 proof-sensitivity work still needed: mutation **19** (Paeth `pb < pc`), **20** (Average rounds up), **21** (RGB8 Sub uses bpp one), **22** (filter byte for empty Adam7 passes), and **23** (swapped Adam7 passes). Each needs a disposable implementation-side copy, all theorems enabled and retained failing verifier diagnostics. No mutation was performed by this worker. Independent ghost-code review and these mutation kills remain the M4 sign-off blockers; CAPS-SYM, all forty mutations plus alloc-delta mutations, and the deferred full pixel witnesses remain later gates as scheduled.

Fresh runtime/source run **447** passes release tests, fault injection, all seven council tests, source self-tests/negative controls and native no_std build. Protected-file controls **448/451** use owner E8 commit `605bebd`; 451 also rechecks both targets' import/vstd bindings and whitespace. `ERRATA.md`, `QUESTIONS.md` and every protected file remain unchanged by this worker. Development checks **438/440** exposed default-resource-limit failures in repeated symbolic palette walks, **442** required explicit read triggers, and **444** hit the known unused-fuel AIR bug; defining-module abstraction and removing unused caller fuel headers resolve them. Development run **446** passes 440/0 but earns no credit. Only accepted full-crate runs 449/450 earn the new credit above. No dependency/cache rebuild, Cargo verification, i686 runtime execution, commit or push occurred; no worker-started background job remains running.

### E6 clause-7 per-record list at runs 449/450

| Record | Required gate | M4 status | Complete pixel status |
|---|---|---|---|
| `filter/0-ct0-d1` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/0-ct0-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/0-ct0-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/0-ct2-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/0-ct2-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/0-ct4-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/0-ct6-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/1-ct0-d1` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/1-ct0-d8` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/1-ct0-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/1-ct2-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/1-ct2-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/1-ct4-d8` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/1-ct6-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct0-d1` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct0-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct0-d16` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/2-ct2-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct2-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct4-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/2-ct6-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct0-d1` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct0-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct0-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct2-d8` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/3-ct2-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct4-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/3-ct6-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct0-d1` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct0-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct0-d16` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct2-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct2-d16` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `filter/4-ct4-d8` | complete at M6 (E6-M4-FILT) | Proved | Proved (full FILT gates) |
| `filter/4-ct6-d16` | complete at M6 (E6-M4-FILT-C1) | Proved | Proved (full C1 gates) |
| `image/filter-type-5` | complete at M4 | Proved | Not applicable |
| `image/filter-type-255` | complete at M4 | Proved | Not applicable |
| `precedence/adler-before-filter` | complete at M4 | Proved | Not applicable |
| `precedence/index-row0-before-filter-row1` | complete at M4 | Proved | Not applicable |
| `interlace/ct0-d1-1x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-1x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-1x1` | complete at M6 (E6-M4-A7-C1) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-1x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-1x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-1x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-2x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-2x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-2x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-1x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-1x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-1x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-5x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-5x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-5x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-2x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-2x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-2x2` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-3x3` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-3x3` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-3x3` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-4x4` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-4x4` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-4x4` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-5x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-5x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-5x5` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-8x8` | complete at M6 (E6-M4-A7-C1) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-8x8` | complete at M6 (E6-M4-A7-C1) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-8x8` | complete at M6 (E6-M4-A7-C1) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-9x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-9x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-9x1` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct0-d1-1x9` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct6-d16-1x9` | complete at M6 (E6-M4-A7-C1) | Proved | Proved (full A7 calibration gates) |
| `interlace/ct3-d4-1x9` | complete at M6 (E6-M4-A7) | Proved | Proved (full A7 calibration gates) |
| `interlace/1x1-filter-bytes-for-empty-passes` | complete at M4 | Proved | Not applicable |

## M4 filter projections and E8 checkpoint (2026-11-22)

**M4 OPEN; not signed off.** Direct full-crate host run **433** and i686 run **434** each verify **2,928, 0 errors**, with `--no-cheating`, default solver limits, 256 MiB direct-process stacks and the coordinator-authorised 3,600-second process cap. Both accepted runs bind the same 67 proof inputs, which match the current tree, and retain unchanged source inventories, import bindings and source/copied vstd pins. Batch 1 began at `0530155`; after the owner's E8 commit, protected-file controls use **`605bebd`** as their baseline. `evidence/m4-filter-host-0433.json` and `evidence/m4-filter-i686-0434.json`, with paired logs, bind the checkpoint. `evidence/m4-filter-checkpoint-0433-0434.json` maps the proved scope. This section supersedes earlier M4 witness counts and Q7's former unresolved status.

| Component | Verified scope at host 433 / i686 434 |
|---|---|
| All 35 `filter/*` projection witnesses | The independent model's restricted frozen result is success with the frozen width, height and physical byte count; actual public `try_decode_still` returns that restriction or explicit OutOfMemory; channel values are not asserted |
| `m4_stream_witness_model::stored_stream`, `fixed_stream`; authored M2 intentions | Exact successful inflate output through locally reverified stored/fixed composition, without importing private dependency witness proofs or reading expected M2 call outcomes |
| `raster_model::default_ready` | Defining-module bridge from the checked complete walk and successful data stage to the public still format/shape projection |
| `layout_model::rect_sum_unnarrowed` — E8(a) | For arbitrary `u32` operands, the widened sum equals the mathematical sum and is at most twice `u32::MAX`, below `2^64`; no PNG-wire operand restriction applies |
| `layout_model::rect_sum_wire_bound` — E8(b) | When both operands are at most `PNG_WIRE_MAX`, their sum is at most twice that bound |

Both E8 clauses are proved by the full-crate runs above and **discharge E8's amended `rect_sum_unnarrowed` lemma**. The actual `apng::fctl` invokes clause (a) for both `x,w` and `y,h` before its pre-validation rectangle comparisons, and clause (b) for both pairs after successful rectangle validation. The executable already widened both operands; its arithmetic and behaviour are unchanged. The false frozen bound is not claimed for arbitrary fcTL fields. The owner resolved Q7 through E8; this worker leaves `QUESTIONS.md` and `ERRATA.md` unchanged from commit `605bebd`.

Current M4 accounting: **5 of 5 complete error witnesses; 35 of 71 projection witnesses**. The **36 `interlace/*` projections remain unproved**. All 71 M4-related complete pixel-result witnesses remain due at M6 under E6; **0 of 71** are proved. `evidence/m4-witness-status-0433-0434.json` records each of the 76 assignments by name; `evidence/m4-filter-projection-index.json` maps the 35 generated projection candidates to their checked functions. These projection witnesses delete channel values, not success/error, dimensions or physical byte length; they are not complete pixel witnesses. Converted-pixel/composition equations, new proof-sensitivity mutation evidence and independent ghost-code sign-off review remain open.

The measured development check 425 passed 414/0, without credit. Adding its entire 457 seconds to the accepted 1,480-second full-run baseline gave a planning estimate of about 1,937 seconds, below the 3,600-second cap; no budget-driven restructuring was needed. Interrupted run **428** contains a 2,926/0 verifier summary but lacks a logged exit and accepted before/after launcher record, so it earns **no credit**; recovery run **429** and `evidence/m4-filter-interrupted-0428.json` preserve that distinction. E8 development run **430** passed 76/0 without credit. Only accepted full runs 433/434 earn the new credit above.

Fresh runtime/source run **431** passes release tests, fault injection, all seven council tests, cap lint and allocation audit with self-tests/negative controls, and native `no_std` build. Conformance: **846 of 848 pass, 0 fail, exactly the two E7 skips**. The unchanged inflate dependency retains differential run **371** (10,000 generated streams and 10,000 single-bit corruptions, 0 unexpected differences); no fresh differential is claimed. Controls **432/435** check protected files and resolved Q7 against owner commit `605bebd`, plus whitespace; 435 also rechecks both targets' import/vstd bindings. No dependency/cache rebuild, Cargo verification, i686 runtime execution, commit or push occurred. No worker-started background job remains running.

## M4 complete-error witness checkpoint (2026-11-21)

**M4 OPEN; not signed off.** On the working tree based on `87da5a9`, direct full-crate host run **420** and i686 run **421** each verify **2,526, 0 errors**, with `--no-cheating`, default solver limits and `RUST_MIN_STACK=268435456` only in direct verifier processes. Both accepted runs bind the same 64 proof inputs, which match the current tree, and retain unchanged source inventories, import bindings and source/copied vstd pins. Each verifier process uses the coordinator-authorised **3,600-second wall-clock cap**, recorded in RUNLOG labels and run JSON; this is not a solver-limit change. `evidence/m4-errors-host-0420.json` and `evidence/m4-errors-i686-0421.json`, with their paired logs, bind the checkpoint; `evidence/m4-errors-checkpoint-0420-0421.json` records its scope. This section supersedes the earlier M4 witness counts, not the outstanding projection or milestone sign-off obligations.

| New complete M4 witness | Verified result through the actual public still entry |
|---|---|
| `image/filter-type-5` | InvalidFilterType at row three's filter byte, after the valid filter bytes of rows zero through two; exact inflation and checksum precede the scan |
| `image/filter-type-255` | The same first-invalid-filter order for filter byte 255 |
| `precedence/adler-before-filter` | AdlerMismatch before the invalid first-row filter byte 9, because the data stage returns the checksum error before scanning rows |

All **5 of 5 complete M4 error witnesses** are now proved, including the two retained witnesses from runs 400/401. Each witness proves the independent model equals its frozen expected error and calls actual `try_decode_still`, with OutOfMemory explicit as in M3. The three new fixtures reuse M2's authored forward-encoder raw/token certificates, not M2's expected call outcomes or private witness proofs. Locally reverified fixed-distance, token/copy and balanced Adler helpers connect those certificates to the public M2 model. Short bitwise CRC segments compose into the original P3 recurrence for the longer IDAT chunks. No decoder or oracle supplies a PNG expectation.

`evidence/m4-witness-status-0420-0421.json` records the current status of all 76 assignments. The historical schedule, the two-record index and the runs-400/401 status file remain unchanged; the five-record generator index is `evidence/m4-complete-witness-index-0005.json`. **All 71 M4 projections remain unproved**, and all 71 complete pixel-result witnesses remain due at M6 under E6. No new converted-pixel/composition equality, proof-sensitivity mutation or independent ghost-code sign-off review is claimed. Q7 / `rect_sum_unnarrowed` remains untouched and coordinator-owned.

Runtime/source run **418** passes release tests, fault injection, all seven council tests, cap lint and allocation audit with self-tests/negative controls, and the native `no_std` build. Conformance: **846 of 848 pass, 0 fail, exactly the two E7 skips**. The unchanged inflate dependency retains differential run **371** (10,000 generated streams and 10,000 single-bit corruptions, 0 unexpected differences); no fresh differential is claimed. Controls **419/422** check protected files, Q7 and whitespace unchanged, and 422 rechecks both targets' import/vstd bindings. No dependency/cache rebuild, Cargo verification, i686 runtime execution, commit or push occurred. No worker-started background job remains running.

Development verifier runs **404, 408, 410, 412, 415 and 417** earn no credit. Runs 404/408 were cancelled before revising known candidate issues; 410 exposed default-resource-limit failures in filter-error composition, 412 a misplaced hide header, and 415 symbolic aliases that the evaluator could not compute. Keeping literal sequences opaque and computing named constants resolves these without raising solver limits. Run 417's 106/0 is partial verification only; only full-crate runs 420/421 earn the new credit above.

## M4 process wall-clock cap (2026-11-21)

The coordinator authorised raising the process timeout from 1,500 to **3,600 seconds**. `tools/run_logged.py` now accepts that upper bound; `tools/direct_verify.py` passes it to each logged verifier process and records `wall_timeout=3600s` in RUNLOG labels and `wall_timeout_seconds: 3600` in run JSON. This changes no solver limit, primary verifier command, `--no-cheating` requirement, import binding or cache policy. Run 403 records the change. Development run 417's 106/0 is partial verification only and earns no credit; full replay is required before changing witness counts.

## M4 whole-image MF and public-result component checkpoint (2026-11-21)

**M4 OPEN; not signed off.** On the working tree based on `b28af42`, direct full-crate host run **400** and i686 run **401** each verify **2,449, 0 errors**, with `--no-cheating`, default solver limits and `RUST_MIN_STACK=268435456` only in the direct verifier processes. Both accepted runs bind the same 60 proof inputs, which match the current tree, and retain unchanged source inventories, import bindings and source/copied vstd pins. `evidence/m4-public-host-0400.json` and `evidence/m4-public-i686-0401.json`, with their paired `.log` files, bind the checkpoint. `evidence/m4-public-checkpoint-0400-0401.json` maps the proofs and remaining obligations. This section supersedes the earlier M4 checkpoints' open whole-image/public-result obligations and witness counts; the historical 76-record table remains an assignment list, not the current proof-status table.

| Component | Verified scope at host 400 / i686 401 |
|---|---|
| `raster_model::completed`; actual `image::decode_exact` and `decode_image` | On success, every row in every non-empty pass of final Raw equals independent MF on the original inflated input; later row writes preserve all completed earlier-pass rows |
| `raster_model::row_result`, `pass_result`, `scan`; actual row/filter loops | Exact pass/row error order, checking each filter before that row's palette indices and each row's palette indices before the next filter; packed palette samples use the most-significant bits first |
| `raster_model::data`; actual image decode | Exact inflate fault mapping, short/Full result, and scanline result; M2 OutsideDomain remains explicit and is not modeled as success |
| `raster_model::still`, `fmt_eq`, `shape_matches`; four public still entries | Exact format error or success after MW_p and image data, with width, height and physical output byte count on success; RGBA16 uses eight bytes per pixel; OutOfMemory remains an explicit exception |
| `witness_m4_complete`; checked chunk/fixed-Huffman certificates | Two complete error witnesses prove the independent model's frozen expected error and call actual `try_decode_still`; copied M2 arithmetic helpers are reverified locally, without exposing private dependency proofs |

Complete M4 witnesses now proved: **2 of 5**. `precedence/index-row0-before-filter-row1` proves PaletteIndexOutOfRange from reconstructed row zero before row one's invalid filter. `interlace/1x1-filter-bytes-for-empty-passes` proves ExcessImageData at the correct two-byte Raw limit. The generator reads authored frozen fixtures and their expected errors, never invokes a decoder or oracle for expectations, and proves the inflation certificates against M2. OutOfMemory remains explicit in each actual public call, as in M3.

Still unproved: **3 complete M4 witnesses** (`image/filter-type-5`, `image/filter-type-255`, `precedence/adler-before-filter`), **all 71 M4 projections**, and all 71 complete pixel-result witnesses due at M6 under E6. `evidence/m4-witness-status-0400-0401.json` records the current status of all 76 assignments without rewriting the historical schedule. The public result projection retains success/error, dimensions and byte count but deletes channel values; it is not converted-pixel equality and is not itself a fixture projection witness. Pixel conversion/composition equations, proof-sensitivity mutations and independent ghost-code sign-off review remain open.

Runtime/source run **398** passes release tests, fault injection, all seven council tests, both source lints with self-tests/negative controls, and the native `no_std` build. Conformance: **846 of 848 pass, 0 fail, exactly the two E7 skips**. The unchanged inflate dependency retains run **371** (10,000 generated streams and 10,000 single-bit corruptions, 0 unexpected differences); no fresh differential is claimed here. Run **399** checks protected files and `QUESTIONS.md` unchanged; final control run **402** rechecks both targets' import/vstd bindings, protected files, Q7 and whitespace. Q7 / `rect_sum_unnarrowed` is untouched and remains coordinator-owned. No dependency/cache rebuild, Cargo verification, commit, push or i686 runtime execution occurred.

Development runs **385, 386, 387, 389, 391, 393, 395 and 397** earn no credit; 391 was cancelled after a known evaluator-depth failure, and 397's 60/0 result is partial verification only. Only full-crate runs 400 and 401 earn the new verification credit above. No worker-started background job remains running.

## M4 MF and Raw-row component checkpoint (2026-11-21)

**M4 OPEN; not signed off.** On the working tree based on `e0399db`, direct full-crate host run **383** and i686 run **384** each verify **2,401, 0 errors**, with `--no-cheating`, default solver limits and `RUST_MIN_STACK=268435456` only in the direct verifier processes. Both runs check identical proof inputs and retain unchanged source inventories, import bindings and source/copied vstd pins. `evidence/m4-mf-host-0383.json` and `evidence/m4-mf-i686-0384.json`, with their paired `.log` files, bind the accepted checkpoints. `evidence/m4-mf-checkpoint-0383-0384.json` maps the proofs and residual obligations. This section supersedes the older arithmetic checkpoint's list of open local unfiltering obligations, not its witness accounting.

| Component | Verified scope at host 383 / i686 384 |
|---|---|
| `filter_model::mf`; executable `image::filter_byte` and `unfilter` | Exact MF row equality for all five filters and all byte operands; the left predictor reads the reconstructed prefix, while each filtered byte comes from the untouched input suffix |
| `filter_model::paeth_ties`; executable `abs_small`, `paeth`, `average` | Paeth's i16 distances equal the independent integer model, including ties preferring a then b; Average adds in u16 before division by two |
| `filter_model::unfilter_in_place` | One byte write extends MF by one byte and preserves every other byte; `unfilter` carries the reconstructed-prefix/untouched-suffix invariant through its entire loop |
| `filter_model::pass_row`, `pass_ready`; executable `image::unfilter_raw_row` | Raw's predecessor slice `[pos-rb,pos)` equals the previous reconstructed row of this pass, precedes the current slice `[pos+1,pos+1+rb)`, and remains unchanged; a pass's first row uses zero predictors; the helper preserves its Raw prefix and unread suffix |
| `filter_model::first_invalid`; actual `decode_exact` scanline loops | The error branch proves that this filter byte is greater than four and every earlier filter byte in pass/row stream order is valid; empty passes contribute no filter byte; row conversion still occurs before the next row's filter check |
| `header::Ihdr::bpp` | Exact `max(1,B/8)` equation, retained in both scanline-loop invariants; the method's visibility now matches its crate-private receiver, with no public API change |

These are row contracts and checked scanline-loop assertions, **not new public still/image outcome equations**. Exporting the whole-image reconstruction trace and public filter/palette error results remains open. No pixel-conversion equation, complete M4 witness or M4 projection is credited by this checkpoint: **0 of 5 complete M4 witnesses, 0 of 71 M4 projections**, and 0 of the 71 deferred complete pixel witnesses are proved. The per-record E6 assignment table below remains current. `precedence/index-row0-before-filter-row1` still requires a complete M4 witness; it is not deferred to M6. No new proof-sensitivity mutation or independent ghost-code sign-off review is claimed.

Runtime/source run **381** passes release tests, fault injection, all seven council tests, both source lints and self-tests/negative controls, and the native `no_std` build. Conformance: **846 of 848 pass, 0 fail, exactly the two E7 skips**. The unchanged inflate dependency retains run **371** (10,000 generated streams and 10,000 single-bit corruptions, 0 unexpected differences); no fresh differential is claimed here. Run **382** checks protected files and `QUESTIONS.md` unchanged. Q7 / `rect_sum_unnarrowed` is untouched and remains coordinator-owned. No vstd or verifier-cache rebuild, Cargo verification, commit, push or i686 runtime execution occurred.

Development module runs **374, 376, 377, 379 and 380** earn no credit; 380's 107/0 result is partial verification only. Only full-crate runs 383 and 384 are credited above.

## M4 Adam7 arithmetic component checkpoint (2026-11-21)

**M4 OPEN; not signed off.** On the working tree based on `9a8c2b7`, direct full-crate host run **369** and i686 run **373** each verify **2,378, 0 errors**, with `--no-cheating`, default solver limits and `RUST_MIN_STACK=268435456` only in the direct verifier process. Both runs check the identical proof-input inventory and confirm unchanged proof inputs, imported inflate artifacts and all source/copied vstd pins; no Cargo verification or new vstd build occurred. `evidence/m4-host-0369.json` and `evidence/m4-i686-0373.json` bind the accepted inventories and commands; their paired `.log` files contain the verifier diagnostics. `evidence/m4-adam7-checkpoint-0369-0373.json` maps the component proofs, runtime gates and open obligations.

| Component | Verified scope at host 369 / i686 373 |
|---|---|
| `pass_size`; executable `image::pass` | Branch-free `(n + step - 1 - origin) / step` equals the case-split extent for positive dimensions and `origin < step`, including empty passes; the executable now uses that formula |
| `adam7_area` | Exact seven-pass area `sum(pw * ph) = w * h`, using the existing checked halving identities and `coverage` proof |
| `adam7_bijection` | Explicit residue/quotient inverse recovers every image coordinate and every source cell; pass coordinates stay in the image for every positive PNG wire dimension |
| `filter_overhead`, `interlaced_raw_bound`, `raw_scanline_bound`; executable `raw_size` | `S` counts rows only in non-empty passes; `8*S <= 15*h + 29`, `S <= 2*h + 2`, `R <= 8*w*h + S`; the stronger `R` bound is an executable postcondition; existing L-R-MONO and allocation-cap proofs remain checked |
| `scanline_len_u64`; executable `row_bytes` | `pw*B < 2^37`, the rounded row length including its filter byte fits `u64`, and executable row-byte arithmetic equals the layout model |
| `canvas_offset_bound`, `canvas_offset_injective` | Mathematical byte offset plus 3 stays below `4*W*H` for a fitting rectangle; equal pixel offsets imply equal coordinates; existing `pixel_offset`/`Sink::put` executable bounds remain checked |

This is a component checkpoint, not a discharge of T-FILT, the whole T-A7 row or M4's assurance gates. Still open: `paeth_ties`, the five bytewise MF equations, `unfilter_in_place`, the reconstructed predecessor-row/Raw relation, and the stream-order filter/palette error witnesses. `rect_sum_unnarrowed` is not claimed: **QUESTIONS.md Q7** records that the frozen `2*PNG_WIRE_MAX` bound lacks an operand domain at the pre-validation fcTL test. No restricted substitute is credited as the frozen lemma, and no protected theorem or specification was edited. No new proof-sensitivity mutation or independent ghost-code sign-off review is claimed.

M4 witnesses are separately scheduled below under E6: **0 of 5 complete M4 witnesses, 0 of 71 M4 projections**, and 0 of the 71 deferred complete pixel witnesses proved. Layout lemmas and runtime passes are not counted as witnesses. All 76 records are listed by name; the five error records, including `precedence/index-row0-before-filter-row1`, require complete M4 witnesses and are not deferred to M6.

Runtime/source gates on the final proof-input source: run **370** passes release tests, fault injection, all seven council tests, both source lints and their self-tests/negative controls, and the native `no_std` library build. Conformance is **846 of 848 pass, 0 fail, 2 skipped**, with the skipped set checked to be exactly E7's two ImageCrateCompat records. Run **371** passes 10,000 generated inflate streams and 10,000 single-bit corruptions, 0 unexpected differences, through the existing read-only `inflate_runner`; no inflate target or verifier cache was built or cleaned. Run **372** confirms protected files unchanged; whitespace checks pass. No i686 runtime execution is claimed.

`tools/direct_verify.py --verify-module ...` now supports development-only module checks without invoking Cargo or building dependencies. Verus requires dropping `--no-cheating` for module selection; those runs are explicitly labeled NO CREDIT, record their effective arguments and always have `accepted=false`. The full replay retains `--no-cheating`, default solver limits, command/import/toolchain bindings and before/after cache pins. No development-only run is credited above.

## M4 witness gate assignment under E6 (2026-11-21)

This is an assignment list, not proof credit. All 76 gates below are **unproved** at this component checkpoint: 0 of 5 complete M4 witnesses and 0 of 71 M4 projections. The 71 complete pixel-result witnesses are due at M6 under E6 clause 1; 0 of 71 are proved. An M4 projection must still prove the model's restricted result and call the public entry point; layout arithmetic alone is not a projection witness. `evidence/m4-witness-schedule.json` binds each assignment to its authored fixture file and hash. The 76 records pass runtime conformance, which discharges no witness gate.

| Record | Required gate (all unproved) |
|---|---|
| `filter/0-ct0-d1` | complete at M6 (E6-M4-FILT-C1) |
| `filter/0-ct0-d8` | complete at M6 (E6-M4-FILT) |
| `filter/0-ct0-d16` | complete at M6 (E6-M4-FILT) |
| `filter/0-ct2-d8` | complete at M6 (E6-M4-FILT) |
| `filter/0-ct2-d16` | complete at M6 (E6-M4-FILT) |
| `filter/0-ct4-d8` | complete at M6 (E6-M4-FILT) |
| `filter/0-ct6-d16` | complete at M6 (E6-M4-FILT) |
| `filter/1-ct0-d1` | complete at M6 (E6-M4-FILT) |
| `filter/1-ct0-d8` | complete at M6 (E6-M4-FILT-C1) |
| `filter/1-ct0-d16` | complete at M6 (E6-M4-FILT) |
| `filter/1-ct2-d8` | complete at M6 (E6-M4-FILT) |
| `filter/1-ct2-d16` | complete at M6 (E6-M4-FILT) |
| `filter/1-ct4-d8` | complete at M6 (E6-M4-FILT-C1) |
| `filter/1-ct6-d16` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct0-d1` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct0-d8` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct0-d16` | complete at M6 (E6-M4-FILT-C1) |
| `filter/2-ct2-d8` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct2-d16` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct4-d8` | complete at M6 (E6-M4-FILT) |
| `filter/2-ct6-d16` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct0-d1` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct0-d8` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct0-d16` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct2-d8` | complete at M6 (E6-M4-FILT-C1) |
| `filter/3-ct2-d16` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct4-d8` | complete at M6 (E6-M4-FILT) |
| `filter/3-ct6-d16` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct0-d1` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct0-d8` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct0-d16` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct2-d8` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct2-d16` | complete at M6 (E6-M4-FILT-C1) |
| `filter/4-ct4-d8` | complete at M6 (E6-M4-FILT) |
| `filter/4-ct6-d16` | complete at M6 (E6-M4-FILT-C1) |
| `image/filter-type-5` | complete at M4 |
| `image/filter-type-255` | complete at M4 |
| `precedence/adler-before-filter` | complete at M4 |
| `precedence/index-row0-before-filter-row1` | complete at M4 |
| `interlace/ct0-d1-1x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-1x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-1x1` | complete at M6 (E6-M4-A7-C1) |
| `interlace/ct0-d1-1x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-1x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-1x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-2x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-2x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-2x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-1x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-1x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-1x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-5x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-5x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-5x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-2x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-2x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-2x2` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-3x3` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-3x3` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-3x3` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-4x4` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-4x4` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-4x4` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-5x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-5x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-5x5` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-8x8` | complete at M6 (E6-M4-A7-C1) |
| `interlace/ct6-d16-8x8` | complete at M6 (E6-M4-A7-C1) |
| `interlace/ct3-d4-8x8` | complete at M6 (E6-M4-A7-C1) |
| `interlace/ct0-d1-9x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-9x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct3-d4-9x1` | complete at M6 (E6-M4-A7) |
| `interlace/ct0-d1-1x9` | complete at M6 (E6-M4-A7) |
| `interlace/ct6-d16-1x9` | complete at M6 (E6-M4-A7-C1) |
| `interlace/ct3-d4-1x9` | complete at M6 (E6-M4-A7) |
| `interlace/1x1-filter-bytes-for-empty-passes` | complete at M4 |

## M3 signed off (2026-11-21)

M3 SIGNED OFF under E6 and E7 at `9a8c2b7`, run 357. Witness gates as amended by E6: 119 of 119 complete M3 witnesses and 12 of 12 projections proved; 12 complete witnesses deferred to M6, 0 of 12 proved. Runtime conformance as amended by E7: 846 of 848 records pass, 0 fail, 2 skipped (808 of the original 810); the 2 ImageCrateCompat-0.25.10 records have never been run and are gates of P2. This is not 810 passes.

Proof checkpoint: source `3ec33c2`, direct full-crate host run 352 and i686 run 353, each 2,350 verified, 0 errors (`--no-cheating`, default solver limits, `RUST_MIN_STACK=268435456` recorded in RUNLOG.tsv). The owner signed off on 2026-11-21, answering the sign-off question put after `9a8c2b7`. The sections below record the state before sign-off; their "Not signed off" statements are superseded by this one.

## M3 status under ERRATA E6 (2026-11-21)

**Update after E7 (2026-11-21).** Erratum E7 (council PNG-M3-RT, owner-approved) makes the two ImageCrateCompat-0.25.10 records runtime gates of P2. `tests/conformance.rs` now fails unless the skipped records are exactly those two, each occurring once (negative control: a wrong E7 name fails the test). Enforcing run 357 (`evidence/e7-conformance-0357.log`): 846 of 848 records pass, 0 fail, 2 skipped (808 of the original 810); the 2 skipped are the ImageCrateCompat-0.25.10 records, never run. Current accepted proof checkpoint: `3ec33c2`, direct host run 352 and i686 run 353, 2,350 verified, 0 errors. Every M3 gate as amended by E6 and E7 has its evidence recorded; M3 awaits the owner's sign-off. Not signed off.

M3 OPEN, pending the sign-off review. Component proofs complete. Accepted checkpoint `65e1bb4`: direct full-crate host run 343 and i686 run 344 each verify **2,350, 0 errors** on identical source (`--no-cheating`, default solver limits, `RUST_MIN_STACK=268435456` recorded in RUNLOG.tsv, launched by `tools/direct_verify.py`; direct control 339 reproduced the Cargo result 1,452/0 on the previous source). Witness gates as amended by E6: 119 of 119 complete M3 witnesses proved (the three `ihdr/*-accepted-then-truncated-zlib` records since `f857add`, `apng-bad/pixel-budget` and `apng-bad/pixel-budget-exactly-2^30-then-zlib` since `65e1bb4`); 12 of 12 M3 projections proved; 12 complete witnesses deferred to M6 by E6 clause 2, 0 of 12 proved. Not signed off.

Cargo `verify.sh` cannot check this source: run 351 has `Fresh vstd` but overflows the default verifier worker-thread stack, and the stack size can only be raised through `RUST_MIN_STACK`, which dirties the copied vstd cache (runs 325, 345). The direct launcher is the accepted path for the budget witnesses under the verifier-resource rule below.

Superseded 2026-11-21 by ERRATA E6 (council PNG-Q8). The label 'M3 projection only; final data outcome is an M4–M6 witness obligation' is replaced for the twelve records of E6 clause 2 by 'M3 projection; complete witness due at M6 (E6)'. The three `ihdr/*-accepted-then-truncated-zlib` records and `apng-bad/pixel-budget-exactly-2^30-then-zlib` are not projection records: their complete witness is an M3 gate. A projection is never counted as a complete witness in any total.

Council PNG-Q8, 2026-11-21: the resume note of `evidence/budget-attempts-0318.json` ('do not raise stack/solver limits') is superseded for the native stack only. A witness proved under a raised native verifier stack is accepted when the run is the full crate under `--no-cheating` with default solver limits on hashed source, RUNLOG.tsv records the stack value beside the run number, and the result is reproduced on i686 or the ledger records why it cannot be. Solver limits stay at their defaults. A stack overflow, panic or timeout earns no proof credit.

## Earlier status (superseded by the section above)

M3 is not signed off. The latest host checkpoint is **run 332: 1,452 verified, 0 errors**; copied-cache **i686 run 333: 1,452 verified, 0 errors** checks the identical 54-path proof-input inventory. Both runs use `Fresh vstd`, `--no-cheating`, default solver limits, two verifier threads and a 64 MiB shell stack with `RUST_MIN_STACK` absent. `inflate_verus` and its target remain unmodified. No i686 runtime execution is claimed.

## Final M3 sign-off candidate: two fixture gates blocked (2026-11-20)

Base: `1122906`. **Run 323 freshly verifies 1,448 obligations with zero errors**, using full-crate `verify.sh`, `--no-cheating`, default limits, two threads and `Fresh vstd`. The accepted source has **no changes**: every one of its 54 proof-input paths and SHA256 hashes exactly matches the source of i686 run 318 (also 1,448/0). That target replay therefore remains applicable; no new i686 run is claimed. Native runtime/source controls pass in run 324. This is the final review candidate after the authorized bounded attempt, **not sign-off-ready and not signed off**.

`final-candidate-m3-rows-0323.json` lists each component's exact scope, proof functions and evidence. Its accounting is:

| M3 row/component | Final state at host 323 / identical-source i686 318 |
|---|---|
| T2; L-CRC-TABLE; T6 generic representation/chunk/walk equations | Discharged core proofs; the separate mandatory frozen-record assurance gate is not complete |
| T10 walk-side prefix; L-WALK-FIRST; A-PNG-7 PreAlloc | Discharged at the agreed M3 structural/allocation scope |
| A-PNG-2 constructor reservation prefix; T3 replacement/A-PNG-3 M3 request bounds; A-PNG-6 allocation audit component | Discharged at stated scope; no full Eq_new_p pixel or SavedAt equation is claimed |
| T-SEG/L-SEG-PNG; Strict and policy L-REWALK; CRC-validated fcTL boundaries; Static default-only fallback | Discharged transport/source components; aggregate T12/L-REWALK-COST work equations are not promoted to M3 credit |
| L-INFO-RANGE public metadata; separate E2 IDAT/fdAT/iCCP bindings | Discharged at recorded scope; E2 still combines checked contracts with explicit inspection/Rust-aliasing arguments, not a generic heap-effect theorem |
| T1/T11 weak M3 continuation safety/termination component | Discharged; not the full future-API T1 row or data/pixel semantics |
| Category-(a) required model/frozen/public-error witnesses | **114 of 115 discharged; `apng-bad/pixel-budget` not discharged** |
| Category-(b) required M3 structural/header/preparation projections | **15 of 16 discharged; `apng-bad/pixel-budget-exactly-2^30-then-zlib` not discharged** |
| Council sixteen M3 no-legal-R cases; final copied-cache i686 replay | Complete for the accepted source |
| M4–M6 final data, pixels, compositor/disposal/SavedAt, complete iterator/work equations and later P1/P2 rows | Not claimed by this M3 candidate |

The last attempt used the requested symbolic-index pattern. The generated candidate has one `fctl_step`, one `fdat_step`, an abstract prefix carrying only the frame-sequence length and source/control facts, and `finish` inducted on frame index `k` with variant `64-k`. The 64-frame payload remains symbolic in those proofs; no 64-state vector or 64 literal model steps are emitted. Separate short authored-chunk tables feed checked per-frame framing/CRC/control certificates. Runtime witness inputs are built through checked `append`/`build` loops from short chunks, not giant literals.

Exactly four full-crate verifier runs were used, including final recovery:

- Run 320 rejects an implementation mistake in the experimental generator: ordinary integer match patterns cannot match Verus `nat`.
- Run 321, after changing those selections to comparisons, reports a missing manual trigger on a wire-read quantifier and the pinned verifier's ill-typed-AIR/fuel-slicing panic.
- Run 322 supplies explicit read triggers and removes the redundant hide of the already opaque predicate. It reaches the unchanged 1,500-second full-run timeout with no final count. Its log reports neither a stack overflow nor a proof error, but that is not successful verification or evidence that any new lemma completed.
- Run 323 restores the exact previously verified inputs and freshly verifies the accepted source at 1,448/0. The fourth-run budget is exhausted; no further verifier run was made.

Both budget records remain uncredited. `budget-induction-attempts-0323.json` binds the attempts, source inventories and diagnostic limits. The unverified generator and generated candidate are preserved outside active `src`/`tools` under `runs`; the handwritten generator is snapshotted as reproducibility input in the evidence packet. No generated candidate tree or generated Rust candidate was added to the packet. No new source or trust from the experimental module remains active. Only PNG-owned package fingerprints were removed to force the fresh host invocation; no dependency or inflate cache was cleaned or rebuilt.

The complete source-inventory equality to `checkpoint-0318.json` retains the prior i686 compiler/target/pinned-rmeta binding and copied-cache evidence. No fresh cross-target replay is needed for unchanged proof inputs, and none is implied by the new checkpoint number. Any future accepted source change still requires fresh host and i686 replay.

Run 324: 846 native conformance passes, zero failures, two inherited unsupported-profile skips; fault injection and all seven council tests pass; both scanners and self-tests/negative controls pass. Production source, public API, all prior witness/projection source and bindings, runtime inputs/mtimes, guard hashes and protected specifications/caches remain unchanged. No solver limit or stack-size setting changed. All worker jobs exited; no commit or push was made.

Every category-(b) record retains **M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile**. All sixteen final-data outcomes remain later-milestone obligations. No new specification ambiguity was identified. The two named budget assurance gates remain the only undischarged M3 fixture gates; this final candidate does not declare sign-off.

## M3 continuation: copied-cache i686 replay and bounded budget blockers (2026-11-20)

Base: `fe41765` (run 310). **Host run 316 and i686 run 318 each verify 1,448 obligations with zero errors** against identical source hashes, using full-crate `verify.sh`, `--no-cheating`, default limits and two verifier threads. Both runs report `Fresh vstd`; no vstd build occurred. Native runtime/source controls pass in run 319. Coverage remains **114 of 115 category-(a) public-error witnesses** and **fifteen of sixteen category-(b) M3 projections**. Final i686 replay is now complete for this accepted source, but M3 is **not sign-off-ready**: the two budget fixture gates remain open.

| THEOREMS row/component | Checked functions/runs | Scope |
|---|---|---|
| Final copied-cache i686 replay | Entire registered PNG crate at host 316 and target 318; `i686-replay-0318.json` binds source inventories and actual compiler invocation | Identical source, primary PNG counts only, explicit `--target i686-unknown-linux-gnu` and pinned `libvstd-a8222d889f5a22f0.rmeta`; no dependency count is added |
| Retained category-(a) fixture gate | Twenty-five header witnesses and eighty-nine generated model/public-entry families, rechecked at 316/318 | All prior names, authored input/error bindings and actual public calls remain; no pixel-budget error credit |
| Retained category-(b) M3 projection gate | Fifteen `witness_m3_projection::{symbolic_*,model_*,projection_*}` families, rechecked at 316/318 | Whole structural/header/preparation projection and actual public calls only; exact-budget record remains uncredited |
| Earlier M3 host rows and ERRATA E2 | Earlier requirement-indexed functions and separate reader arguments in `reader-effects-0318.json`, rechecked on both targets | Production source is unchanged; checked contracts remain distinct from inspection/Rust-aliasing effect arguments; no generic heap-effect theorem |
| Two budget fixture gates | No discharged witness or prefix claim; bounded full-crate attempts 312–315 | Each candidate separately causes a native verifier stack overflow without a final count; accepted source excludes both |
| M4–M6 data boundary | No stronger equations added | All sixteen category-(b) final-data outcomes remain open; no pixel, compositor, disposal or SavedAt equality |

Run 317 copies 281 existing cache files into this crate's own `target`, excluding only host-specific `.rustc_info.json`. The driver checks every source hash, size and mtime, rejects links and differing existing destination content, uses `copy2` rather than links, and verifies the source again. All 282 source-cache files retain their contents and metadata; no file under inflate target was written, moved, cleaned or rebuilt. Run 318 uses `CARGO_BUILD_TARGET=i686-unknown-linux-gnu` with unchanged `verify.sh`; the wrapper still fixes output to PNG-owned `target`. The log confirms `Fresh vstd` and the primary PNG target/rmeta binding. Native host-vstd pins remain unchanged. `i686-cache-copy-0317.json`, the copy driver snapshot and `i686-replay-0318.json` retain the evidence. This is a cross-target verifier replay, not an i686 runtime-execution claim.

The budget extension was applied to the current generators, not copied from the older candidate tree. It emits explicit per-step states through step 130, local checked wire/control interfaces and separate drive composition; the exact-budget branch includes successful IEND and only the M3 header/acceptance result. Run 312 checks both candidates: the executable exact-budget projection exceeds resources, then the verifier aborts with native stack overflow. Run 313 separates literal-array wrappers from actual public-entry/preparation helpers, with exact-input premises discharged at the unconditional wrappers: the initial executable-projection resource diagnostic disappears, but native stack overflow still aborts the run. Neither run reports a final verification count.

The records were then checked separately. Run 314 selects only `apng-bad/pixel-budget` alongside the fifteen retained projections and aborts with native stack overflow; an unrelated retained PLTE-after-IDAT literal query also reports a resource limit. Run 315 selects only `apng-bad/pixel-budget-exactly-2^30-then-zlib` alongside the eighty-nine retained public-error witnesses and also aborts with native stack overflow. The logs do not identify the overflowing operation. These are verification blockers, not specification ambiguities or proof credit for intermediate prefixes. No stack or solver limit changed. `budget-attempts-0318.json` records the per-record attempts and diagnostic limits.

After those bounded attempts, both budget candidates were excluded. All literal model queries now use per-record spinoff isolation, and each split step receives only its own wire/payload certificates plus shared structural facts. Clean host run 316 and target run 318 verify the resulting stronger local step interfaces and all retained witnesses. The two generators keep the uncredited budget support for a later attempt, but current accepted output contains only eighty-nine category-(a) records and fifteen projections. No generated candidate tree was staged or added to the evidence packet.

Both generators reproduce accepted source and input bindings byte for byte; exact commands are in `generation-m3-walk-0318.json` and `generation-m3-projection-0318.json`. All fifteen projection Rust functions are unchanged from run 310; their Python generator now also supports the experimental budget interface. Every category-(b) record retains **M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile**.

Run 319 executes native x86_64 controls: 846 conformance passes, zero failures, two inherited unsupported-profile skips; fault injection and all seven council tests pass; both scanners and their self-tests/negative controls pass. Runtime inputs and mtimes, all production files, guard hashes, reservation-site counts and protected tracked paths remain unchanged. All worker jobs have exited. No commit or push was made.

No new specification ambiguity was identified. The only remaining M3 fixture gates are `apng-bad/pixel-budget` and `apng-bad/pixel-budget-exactly-2^30-then-zlib`. A later attempt must reduce emitted literal/state-expression size or introduce smaller checked proof boundaries before retrying; the logs do not establish which expression causes the native overflow. Do not raise limits or add trust. Preserve all eighty-nine public-error names and fifteen projections, and replay host/i686 again after any accepted source change. Say sign-off-ready only after both remaining gates and every other M3 row are discharged, without declaring sign-off.

## M3 continuation: eight APNG per-step/composition witnesses (2026-11-20)

Base: `f0934bc` (run 301, 1,306 verified). **Run 310: 1,448 verified, 0 errors** passes full-crate `verify.sh` with `--no-cheating`, default solver limits, two verifier threads, unchanged source inventory and `Fresh vstd`. All eighty-one committed generated category-(a) names remain; eight additions raise the generated selection to eighty-nine and total category-(a) coverage to **114 of 115**. The fifteen category-(b) projections remain complete and unchanged. Run 311 passes runtime/source controls. This checkpoint is **not sign-off-ready**: both budget fixture gates and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 310 | Scope |
|---|---|---|
| Category-(a) APNG exact-error/public-entry gate | Per-record `split_*_step_*`, `split_*_compose`, `model_*` and `walk_*`, indexed in `m3-walk-witness-inputs-0310.json` | Eight new fixtures prove their exact independent MW_p/MWF_p error and authored frozen error, then invoke actual `Frames::try_new` or `try_decode_still` and prove the same error |
| Literal certificate boundary | `literal_facts_apng_bad_seq_gap`, `literal_facts_apng_bad_seq_gap_still`, `literal_facts_apng_bad_fctl_no_fdat_then_fctl` and other concrete model callers | Every suggested wire/CRC/tag/control fact is independently checked; the three concrete-certificate helpers separate byte computation from the whole-walk query |
| Retained category-(a), earlier M3 host rows and E2 | Eighty-one prior generated pairs, twenty-five header witnesses and earlier requirement-indexed functions; separate reader arguments in `reader-effects-0310.json` | All prior record/input/error/public-function bindings remain; production sources and runtime API are unchanged; checked contracts remain distinct from inspection/Rust-aliasing arguments |
| Category-(b) M3 projection gate | All fifteen `witness_m3_projection::{symbolic_*,model_*,projection_*}` families | Source and generator unchanged from run 301; full structural/header/preparation acceptance rechecked, with no final-data result asserted |
| Remaining M3 frozen-record gates | No new credit | `apng-bad/pixel-budget` and `apng-bad/pixel-budget-exactly-2^30-then-zlib` remain open; an ignored per-step prototype is preparation only |
| Final target/data boundary | No replay or stronger equation | i686 cache preflight is read-only; no copy or replay occurred; all sixteen category-(b) final-data outcomes remain M4–M6 obligations |

The eight additions are `apng-bad/fewer-frames-than-declared`, `apng-bad/more-frames-than-declared`, `apng-bad/seq-gap`, `apng-bad/seq-gap-still`, `apng-bad/seq-fdat-repeats`, `apng-bad/fdat-len-3`, `apng-bad/fctl-no-fdat-then-iend` and `apng-bad/fctl-no-fdat-then-fctl`. Explicit candidate states carry header, source ranges, frames, control fields, phase, seen-set and events. Separate step lemmas check every proposed update; a separate proof composes `drive_step` equations to the exact first error. Extensional sequence equality checks the modeled frame/range updates instead of assuming them.

Run 305 reports 1,430 verified/15 errors: it exposes frame/range equality obligations and concrete-caller resource failures. Run 306 reports 1,441/4 after explicit sequence equality and narrower composition premises: all per-step lemmas close, while three concrete callers and a retained gamma-order proof exceed resources. Run 308 reports 1,447/1 after the three literal-certificate helpers: all eight new APNG witnesses close, but the retained gamma proof still exceeds resources. Its isolation selector used `gama` rather than the fixture's case-sensitive `gAMA`; run 310 corrects that selector and passes all obligations. Runs 303, 304 and 307 retain rejected generated-literal syntax attempts without proof credit. No solver limit changed. `m3-apng-split-attempts-0310.json` indexes the attempts.

Every category-(b) record retains **M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile**. No pixel, final TruncatedZlib outcome, compositor, disposal or SavedAt equality is added. All sixteen council M3 cases and separate IDAT/fdAT/iCCP host E2 discharges remain complete at their recorded scope.

Both generators reproduce the final source and input bindings byte for byte. `generation-m3-walk-0310.json` records the exact eighty-nine-name command plus the eight-name `--split-apng` list; omitting that option does not reproduce this checkpoint. `generation-m3-projection-0310.json` retains the fifteen-name command. Run 311: 846 conformance passes, zero failures, two inherited unsupported-profile skips; fault injection and all seven council tests pass; both scanners and their self-tests/negative controls pass. Runtime input hashes/mtimes, all production files, guard hashes, reservation-site counts and copied/source host-vstd hashes remain unchanged. All worker jobs have exited; no commit or push was made.

The budget prototype under ignored `runs/budget-candidate` emits explicit per-step states and separate drive composition, including a successful IEND interface for the exact-budget projection. It has not been verified or applied to accepted source. It predates the final concrete-certificate and gamma-isolation repairs: do not overwrite verified tools with its older copies. `budget-split-preparation-0310.json` records the extension script and candidate hashes for resumption. The read-only cache preflight in `i686-cache-preflight-0310.json` checks all three pinned i686 vstd hashes and snapshots 282 source-cache files. The only different existing destination file was `.rustc_info.json`; no cache copy or rebuild occurred.

No new specification ambiguity was identified. Next resume point: retain all eighty-nine generated category-(a) names and fifteen projections, apply/rebuild the budget prototype against the current verified generator, make bounded attempts for the two budget records, then copy the existing i686 cache into PNG-owned output and replay with `CARGO_BUILD_TARGET=i686-unknown-linux-gnu` through full `verify.sh`. Never use `focus`, partial selectors, a vstd rebuild or a write under inflate target. Say sign-off-ready only after every M3 row is discharged, without declaring sign-off.

## M3 continuation: fifteen projections and split first-sequence error (2026-11-20)

Base: `5e6f573` (run 288). **Run 301: 1,306 verified, 0 errors** passes full-crate `verify.sh` with `--no-cheating`, default limits, two verifier threads, unchanged source hashes and `Fresh vstd`. Category-(a) coverage is **106 of 115**; category-(b) M3 projections are **fifteen of sixteen**. Run 302 passes runtime/source controls. This is a clean host checkpoint, **not sign-off-ready**: nine category-(a) APNG records, the exact-budget projection and final copied-cache i686 replay remain open.

| THEOREMS row/component | Checked functions at run 301 | Scope |
|---|---|---|
| Category-(b) M3 projection gate | `witness_m3_projection::{symbolic_*,model_*,projection_*}`, individually bound in `m3-projection-witness-inputs-0301.json` | All fifteen still-entry fixtures prove whole MW_p acceptance with the projected header; actual `callers::still` preparation succeeds with that header and bounded Info descriptors; each witness calls the actual public still entry |
| Category-(a) first sequence number | `first_sequence_actl_step`, `first_sequence_fctl_step`, `first_control_sequence_error`, `model_apng_bad_seq_starts_at_1`, `walk_apng_bad_seq_starts_at_1` | Separate acTL and fcTL model steps compose to exact MWF_p `SequenceError`; the executable witness calls actual `Frames::try_new` and proves the same error |
| Retained category-(a) gate | Eighty prior generated model/public-entry pairs plus twenty-five `witness_m3_frozen::header_*` functions | Prior record names, authored input hashes, expected errors and public witness function names remain unchanged; the first-sequence case raises the generated selection to eighty-one |
| Earlier M3 host rows and ERRATA E2 | Earlier requirement-indexed functions, rechecked; separate reader arguments in `reader-effects-0301.json` | No production source changes; checked structural/allocation/Info/rewalk contracts remain distinct from the explicit inspection/Rust-aliasing effect arguments |
| Remaining M3 frozen-record gates | No credit; records and retained diagnostics in `m3-open-attempts-0301.json` | Nine APNG category-(a) gates and the exact-budget category-(b) projection remain open |
| Final-data and target boundary | No stronger equations added | All sixteen category-(b) final-data outcomes remain M4–M6 obligations; final i686 replay is unattempted |

Every category-(b) witness retains the label **M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile**. No final pixel result, TruncatedZlib result, compositor/disposal equation or SavedAt equality is asserted. Public width/height fields come from authored fixture expectations when available; the three data-error cap cases use their independently checked IHDR. Certificate suggestions are checked against the independent models, not trusted as decoder outputs.

Seven accepted-metadata projections join the eight retained projections: `plte/suggested-palette-in-rgb`, `anc-ok/iCCP-303`, `anc-ok/tIME-7-after-idat`, `anc-ok/srgb-and-iccp-both`, `anc-ok/many-text`, `anc-ok/ztxt-with-corrupt-zlib-not-inflated` and `order/bkgd-hist-after-plte-before-idat-rgb`. Checked parser-success helpers establish exact metadata values; `stored_structure` proves preservation of the structural fields, with selective store opacity for the two bKGD-containing cases. The large palette walk uses explicit step/drive composition. Run 293 first verified these fifteen projections at 1,292/0; run 299 verifies the sequence addition at 1,306/0. Run 301 rechecks the final source after a generated-whitespace-only cleanup; the count remains 1,306/0.

Run 294 attempted `apng-bad/pixel-budget-exactly-2^30-then-zlib` through actual frames preparation and construction. Its executable projection exhausted default resources and Verus then aborted with stack overflow. The generator retains frames-entry support, but the credited generated source excludes this record. Run 295 failed the broad first-sequence helper at 1,303 verified/one error; splitting the acTL step, fcTL step and drive composition closes it at run 299 and is rechecked at run 301. Run 298 exposed an accidental removal of three retained ICC helper definitions during the split edit; the exact definitions were restored from HEAD before the passing full run.

The coordinator reviewed run 297 and judged its ignored PNG-owned partial-cache build immaterial, not a trust or evidence breach: the protected inflate caches were untouched. The historical diagnostic-stop entry below is retained. The worker deleted `target/verus-partial`, used no partial artifacts as evidence and resumed with full-crate `verify.sh` only. No further `focus` command or partial selector is permitted. Run 296 and run 297 provide no proof credit.

Run 302: 846 conformance passes, zero failures and two inherited unsupported-profile skips; fault injection passes; all seven council tests pass. Both scanners and their self-tests/negative controls pass. Guard hashes and all six reservation sites remain unchanged. All production source files and runtime input hashes/mtimes match the previous committed checkpoint; source and copied host-vstd hashes match. The projection generator now strips trailing whitespace; no proof statement or executable token changed in that cleanup. Both generators reproduce the current source and input-binding JSON byte for byte using the explicit commands in `generation-m3-walk-0301.json` and `generation-m3-projection-0301.json`.

No new specification ambiguity was identified. No protected file, solver limit, trust annotation or runtime API was changed; no commit or push was made. All worker jobs have exited. Next resume point: retain all eighty-one category-(a) names and fifteen still projections, make bounded split attempts for the nine remaining APNG error gates and exact-budget projection, then perform the copied-cache i686 replay without rebuilding or writing under inflate target. Say sign-off-ready only after every M3 row is discharged, without declaring sign-off.

## M3 continuation: eight category-(b) structural projections (2026-11-20)

Base: `a38c0d6` (run 282, 1,138 verified). **Run 288: 1,206 verified, 0 errors** retains all eighty generated category-(a) names unchanged and proves eight full category-(b) model/preparation projections. Category-(a) coverage stays **105 of 115**; category-(b) projection coverage is **eight of sixteen**. These are **not final-data witnesses**. Run 289 passes runtime/source controls. This checkpoint is **not sign-off-ready**: ten category-(a) APNG records, eight category-(b) projections and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 288 | Scope |
|---|---|---|
| Category-(b) M3 projection gate | `witness_m3_projection::{symbolic_*,model_*,projection_*}`, with each record/function/input indexed in `m3-projection-witness-inputs-0288.json` | Whole MW_p accepts the fixture with its projected header; actual `callers::still` preparation succeeds with that header and bounded Info descriptors; every executable witness also calls the actual public `try_decode_still` |
| Final-data boundary | Every `projection_*` function and its per-record status | “M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile”; the actual public result has no asserted pixel/data error or success outcome |
| Three accepted-header cap facts | `projection_ihdr_8192x8192_accepted_then_truncated_zlib`, `projection_ihdr_67108864x1_accepted_then_truncated_zlib`, `projection_ihdr_1x67108864_accepted_then_truncated_zlib` | Upgraded from header-only facts to full M3 walk/preparation projections; no TruncatedZlib result theorem is claimed |
| Retained category-(a) and earlier host rows/E2 | Earlier requirement-indexed functions, rechecked at run 288; `reader-effects-0288.json` retains the three reader arguments | All eighty generated category-(a) names and both original source/tool files are unchanged; 105 public-error witnesses and all sixteen council cases remain complete at M3 |
| Remaining category-(b) gates | None credited for the other records | Seven accepted-metadata cases and the APNG budget case remain open; their failed broader attempts receive no credit |
| Remaining category-(a), i686 and stronger equations | None added | Ten APNG public-error gates and final copied-cache target replay remain open; no pixel/data/compositor/SavedAt equality claim |

The eight projection names are `container/minimal-ok`, `container/unknown-ancillary-everywhere`, `container/reserved-bit-ancillary`, `plte/ok`, `order/splt-twice` and the three accepted-then-truncated-zlib cap records above. `complete_m3_projection` is separate from `complete_public_entry_witness` and `complete_final_data_witness`; category-(b) final-data witness credit remains zero. `m3-witness-status-0288.json` reports eight projection gates open and all sixteen final-data obligations deferred to M4–M6.

The coordinator explicitly permitted moving to category (b) after reasonable effort on resistant category-(a) gates. The ten APNG records therefore remain recorded as open while this checkpoint advances independent work. Runs 284–285 retain the initial literal-input projection resource failures. Run 286 was stopped after repeated failures, without a final-count claim. Symbolic-input interfaces separate concrete certificates from successful-walk composition. Run 287 correctly rejects an interface missing sPLT's sample-depth premise; the final generator checks that byte at the concrete caller before instantiation. Run 288 verifies all selected projections at unchanged default limits, without trust or false-precondition interfaces.

`generation-m3-projections-0288.json` records the exact eight-name projection command. Keep those eight names when extending projections, and retain the independent eighty-name category-(a) command from `generation-m3-walk-0282.json`. The projection generator's default fifteen-name expansion includes open accepted-metadata work; the 64-frame APNG budget projection is separate. Public expected dimensions come from frozen width/height fields; the three data-error cap records project only their independently checked IHDR. Frozen pixel runs and final errors are deliberately not asserted by these proofs.

Run 289: 846 conformance passes, zero failures, two inherited unsupported-profile skips; fault injection passes; all seven council tests pass. Both scanners and their negative controls pass. Guard hashes, reservation-site counts, protected specifications/policies/dependency/test files and all production bodies remain unchanged. Every worker background task has exited or been stopped. No commit or push was made by the worker.

No new specification ambiguity was found; the coordinator-approved category-(b) interpretation remains recorded for reviewer challenge. Next resume point: retain all eighty public-error names and the eight projections, finish the other eight projections, revisit the ten APNG error gates, then replay the final source using only the existing i686 cache copied into PNG-owned target. Never rebuild or write under inflate target. Declare sign-off-ready only after every M3 gate is discharged, not sign-off itself.

## M3 continuation: twenty-four APNG public-error witnesses (2026-11-20)

Base: `52f14b0` (run 273, 796 verified). **Run 282: 1,138 verified, 0 errors** retains all 56 generated names and adds 24 APNG category-(a) records. Coverage is now **105 of 115**, with **ten APNG records open**. All sixteen council M3 cases remain complete. Run 283 passes runtime/source controls. This is a clean host checkpoint, **not sign-off-ready**: the ten APNG gates, sixteen category-(b) projections and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 282 | Scope |
|---|---|---|
| Frozen M3 category-(a) gate | `witness_m3_walk_frozen::{model_*,symbolic_*,walk_*}` and retained `witness_m3_frozen::header_*`; per-record functions/errors are indexed in `m3-walk-witness-inputs-0282.json` | 80 generated pairs plus 25 retained header witnesses give 105 complete model-versus-frozen/actual-public-entry error witnesses; every prior generated name remains |
| APNG local control certificates | Concrete `model_apng_bad_*` functions and their checked scalar/transition assertions | Pure actl/fctl/fdat/begin_idat/finish suggestions are checked against the independent model; central constants are read only to suggest certificates, never trusted as an executable oracle |
| Literal-to-symbolic whole-walk composition | `symbolic_apng_bad_*`, instantiated by unconditional `model_apng_bad_*` functions | Each symbolic-input premise is discharged by the literal caller; scoped reveals keep control definitions opaque outside individual checks; no false-precondition interface, decoder stub or new trusted item |
| Earlier M3 host components and E2 | Earlier requirement-indexed functions, rechecked at run 282; `reader-effects-0282.json` retains the separate IDAT/fdAT/iCCP host arguments | No production decoder, reader, allocation or public API change; complete milestone remains partial |
| Remaining category-(a) APNG gates | None credited for the excluded records | Nine complex multi-frame/sequence suffixes and pixel-budget remain open; broader failed attempts receive no credit |
| Category-(b), i686 and M4–M6 | None added | All sixteen full walk/preparation projections and final copied-cache i686 replay remain open; three accepted-header facts remain partial; no pixel/data/compositor/SavedAt equality claim |

The remaining category-(a) names are `apng-bad/fewer-frames-than-declared`, `apng-bad/more-frames-than-declared`, `apng-bad/seq-starts-at-1`, `apng-bad/seq-gap`, `apng-bad/seq-gap-still`, `apng-bad/seq-fdat-repeats`, `apng-bad/fdat-len-3`, `apng-bad/fctl-no-fdat-then-iend`, `apng-bad/fctl-no-fdat-then-fctl` and `apng-bad/pixel-budget`. No independent R or data fallback was assigned to resolve them.

Runs 275–276 were stopped after repeated literal-input APNG composition resource failures; their interrupted-attempt records and diagnostics remain retained without final-count claims. Symbolic-input interfaces reduce those queries; all concrete premises are checked before instantiation. Run 279 retains a verifier fuel-slicing internal error from hiding an unreachable control definition; the final generator hides only definitions actually referenced by that record's certificates. Runs 278 (1,321 verified, ten errors), 280 (1,324 verified, seven errors) and 281 (1,321 verified, ten errors) retain the unresolved suffix attempts. Run 282 verifies the selected 80-name batch with all prior names retained, under unchanged default limits. The excluded suffixes and pixel-budget receive no witness credit.

`generation-m3-walk-0282.json` records the exact 80-name regeneration command. Retain **all 80 names** when adding the ten remaining APNG records; the default two-name command does not reproduce this checkpoint, and `--all-a` still includes open work. Public expected errors come only from the authored frozen fixtures. Host arithmetic and parsing code supplies certificate suggestions only; Verus independently checks their relation to the real specification. The generator is not a trusted decoder or model evaluator.

Run 283: 846 conformance passes, zero failures, two inherited unsupported-profile skips; fault injection passes; all seven council tests pass. Both source scanners and their negative controls pass. Guard hashes, six sealed-log borrows, five zeroed sites and one empty site remain unchanged. Protected specifications, policies, dependency files, production bodies and tests remain unchanged. All worker background jobs have exited or been stopped. The worker did not commit or push.

No new specification ambiguity was found. Next resume point: retain the 80 generated names, split the ten remaining APNG model/control/suffix proofs as needed without changing solver limits, then add the sixteen category-(b) projections with the explicit M4–M6 final-data label, then replay final source using only the existing i686 cache copied into PNG-owned target. Never rebuild or write under inflate target. Declare sign-off-ready only after every M3 gate is discharged, not sign-off itself.

## M3 continuation: fourteen metadata/order public-error witnesses (2026-11-20)

Base: `20d5e43` (run 269, 721 verified). **Run 273: 796 verified, 0 errors** retains all 42 generated names and adds fourteen metadata/order records. Category-(a) coverage is now **81 of 115**, with **34 APNG records open**. All sixteen council M3 cases remain complete. Run 274 passes runtime/source controls. This checkpoint is **not sign-off-ready**: the 34 APNG witnesses, sixteen category-(b) projections and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 273 | Scope |
|---|---|---|
| Frozen M3 category-(a) gate | `witness_m3_walk_frozen::{model_*,walk_*}`; every record/function/error is indexed in `m3-walk-witness-inputs-0273.json` | 56 generated pairs plus 25 retained header witnesses give 81 complete model-versus-frozen/public-entry error witnesses; the fourteen additions cover malformed metadata and metadata ordering |
| Invalid iCCP keywords | `invalid_iccp_keyword`, `first_iccp_error`, `model_anc_bad_iccp_name_80`, `model_anc_bad_iccp_leading_space`, and their `walk_*` functions | Checked concrete first-NUL/keyword and wire facts instantiate symbolic parser/first-chunk lemmas; both actual public still calls return InvalidIccp; no profile decompression claim |
| iCCP after IDAT | `idat_then_iccp_order`, `model_order_iccp_after_idat`, `walk_order_iccp_after_idat` | A symbolic checked IDAT prefix and ordering failure prove ChunkOutOfOrder at the actual public still entry, without expanding the large profile payload in transition solving |
| Retained text/IDAT ordering | `model_container_non_consecutive_idat`, `walk_container_non_consecutive_idat` | Spinoff isolation restores the retained proof after the added helper context changed solver search; the actual call and frozen NonConsecutiveIdat expectation are unchanged |
| Earlier M3 host rows and three E2 discharges | Earlier requirement-indexed functions, rechecked at run 273; `reader-effects-0273.json` retains their separate reader arguments | No production decoder, reader, allocation or public API change; host components remain proved while the complete M3 gate stays partial |
| Remaining gates / M4–M6 | None added | 34 APNG category-(a) witnesses and all sixteen category-(b) full walk/preparation projections open; three accepted-header facts remain partial; final copied-cache i686 replay untouched; no pixel/data/compositor/SavedAt equation |

Run 271 checked 790 obligations with three large-iCCP resource failures. The new symbolic keyword/parser, first-chunk and late-order lemmas discharge all three in run 272 (795 verified, one retained text-order resource failure). Run 273 isolates that retained model proof and verifies the complete source at unchanged default solver limits. No trust, false-precondition interface or solver-limit override was added.

`generation-m3-walk-0273.json` records the exact 56-name regeneration command. Retain **all 56 names** when adding the remaining APNG records; the default two-name generator command does not reproduce this checkpoint. Public expected errors still come only from authored frozen fixture fields; all generated local word, first-NUL, keyword, sample and wire suggestions are checked against the independent specification.

Run 274: 846 conformance passes, zero failures, two inherited unsupported-profile skips; allocation fault injection passes; all seven council tests pass. Both source scanners and their negative controls pass. Guard hashes and all six real reservation sites remain unchanged. Protected specifications, policies, dependency files, production bodies and tests remain unchanged. All three worker background verifier tasks exited; none remains running. The worker did not commit or push.

No new specification ambiguity was found. The category-(b) label and reviewer-challenge interpretation remain unchanged: “M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile”. Next resume point: retain the 56 generated names, add the remaining 34 APNG category-(a) records, then the sixteen category-(b) projections and final i686 replay using only the copied existing cache. Declare sign-off-ready only after every M3 gate is discharged, not sign-off itself.

## M3 continuation: forty-two whole-walk/public-error witnesses and all council cases (2026-11-20)

Base: `c525a72` (run 248, 518 verified). **Run 269: 721 verified, 0 errors** adds 42 complete category-(a) witnesses, bringing the total to **67 of 115**, with **48 open**. All sixteen council cases now have M3 public-error witnesses. Run 270 passes runtime/source controls. This is a clean host checkpoint, **not sign-off-ready**: the remaining category-(a) records, sixteen category-(b) projections and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 269 | Scope |
|---|---|---|
| Frozen M3 category-(a) gate | `witness_m3_walk_frozen::{model_*,walk_*}`, with every record/function/error indexed in `evidence/m3-walk-witness-inputs-0269.json`; retained `witness_m3_frozen::header_*` | Each new record proves the exact independent MW_p/MWF_p error against the authored frozen expectation and calls its actual checked public entry; 42 new plus 25 retained witnesses, not runtime-only credit |
| Council duplicate IHDR | `model_container_duplicate_ihdr`, `walk_container_duplicate_ihdr` | Exact DuplicateChunk at actual `try_decode_still`; the full walk, not the valid first header alone, decides the error |
| Council zero-width fcTL | `zero_actl_step`, `zero_idat_step`, `zero_fctl_step`, `late_zero_width_control`, `model_apng_bad_fctl_width_0`, `walk_apng_bad_fctl_width_0` | Exact InvalidFrameControl at actual `Frames::try_new`; checked symbolic prefix states and an explicit two-frame/MAX_FRAMES bit-vector proof discharge the concrete call premises |
| Large palette witness | `first_palette_error`, `model_plte_257_entries`, `walk_plte_257_entries` | Checked concrete wire/CRC facts instantiate a symbolic first-palette error lemma, keeping the large payload outside transition solving |
| T2/T6/T10 prefix, A-PNG-2/A-PNG-7, L-WALK-FIRST/L-REWALK/L-INFO-RANGE and E2 | Earlier requirement-indexed functions, rechecked at run 269; `reader-effects-0269.json` retains the separate IDAT/fdAT/iCCP host arguments | Retained proved host components; no production decoder, reader or allocation body changed |
| Remaining frozen gates | None added for the other records | 48 category-(a) public-error witnesses and all sixteen category-(b) full model/preparation projections open; three accepted-header facts remain partial; final data outcomes remain M4–M6 obligations |
| Final i686 / stronger M4–M6 equations | None added | Untouched/open; replay final source using the existing cache copied into PNG-owned target, never rebuild or write under inflate target; no pixel/data/compositor/SavedAt equality claim |

The sixteen council cases receive no fabricated independent R or inflate fallback. Their historical M2 uncovered flags stay unchanged; `m3-witness-status-0269.json` records the new M3 credit separately. The category-(b) label remains “M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile”. No category-(b) final-data witness credit is assigned.

`tools/generate_m3_walk_witnesses.py` reads authored fixture bytes and their frozen public-error fields. Its framing, CRC, tag, palette/transparency and small-word suggestions are only intermediate certificates: the generated proofs check each suggestion against the independent model. No decoder or policy oracle supplies a public expected error, and a wrong intermediate suggestion fails verification. Checked literal tag-classification certificates removed the broad dispatch solver failures. Model proofs and actual executable public calls are separate functions; neither replaces a decoder body with a stub.

`evidence/generation-m3-walk-0269.json` records the exact 42-name regeneration command and source hashes. **Do not regenerate this checkpoint with the generator's default two-name selection**: use the recorded command, retaining these 42 names when adding more records. `--all-a` expands the remaining work; the broad ninety-record attempt was not a verified checkpoint. The generator's stable catalog is the run-248 witness inventory.

Runs 250, 263 and 267 were stopped after expensive monolithic computation or repeated known composition failures; their diagnostics and explicit interrupted-attempt records are retained, without a final-count claim. The other failed attempts remain recorded. Computing a quantified keyword predicate exposed verifier polymorphism errors in runs 265–266; the final proofs use checked first-NUL and keyword subproofs. Run 268 checked 719 obligations with one remaining large-palette resource failure; the symbolic palette lemma removes that failure at run 269. Solver limits remain unchanged, and no trust, false-precondition interface or new trusted item was added.

Run 270: 846 conformance passes, zero failures, two inherited unsupported-profile skips; allocation fault injection passes; all seven council tests pass. Both source scanners and their negative controls pass. The six real sealed-log reservation borrows, five zeroed sites, one empty site and guard hashes are unchanged. All protected specification, policy, dependency, test and guard files remain unchanged. All worker background tasks have exited or been stopped. No commit or push was made by the worker.

No new specification ambiguity was found; the previously recorded coordinator-approved witness-boundary interpretation remains available for reviewer challenge. Next resume point: retain the 42-name batch and add the remaining 48 category-(a) records, then the sixteen category-(b) projections with their M4–M6 label, then the copied-cache i686 replay. Declare sign-off-ready only after every M3 gate is discharged; do not declare sign-off.

## M3 continuation: checked Frames construction, stepping and E2 host bindings (2026-11-20)

Base: `06356c4` (run 238, 496 verified). **Run 248: 518 verified, 0 errors** checks both public frame constructors and `try_next` through genuine weak image/disposal continuations. Run 240 first checked the constructors (502 verified, zero errors). Run 249 passes runtime/source controls. This is a clean host checkpoint, **not M3 sign-off**.

| THEOREMS row/component | Checked functions at run 248 | Scope |
|---|---|---|
| A-PNG-2, M3 structural/allocation prefix | `Frames::{try_new,try_new_with_policy,with_record,with_trace}`, `allocation_model::{image_call,prepared_exit}` | Both public constructors use the actual checked MWF_p preparation before Raw/Output reservations and default decoding; exact walk errors have an empty real sealed log; after walk success the log has the tied Raw/Output prefix, including OOM exits; no Eq_new pixel/data equation |
| A-PNG-7 / complete frame L-WALK-FIRST composition | `Frames::{with_trace,try_new,try_new_with_policy}`, `prepare_image`, `walk::walk_for_frames`, `decode_image` | The checked early return on preparation failure precedes reservation and default decode; every successful receiver originates from this checked constructor; later `try_next` uses that receiver's checked source/document invariants |
| L-INFO-RANGE and frame Info forwarding | `allocation_model::returned_frame_info`, `Frames::{from_decoded,with_trace,try_new,try_new_with_policy,try_next}` | Successful constructor Info equals constructor_info(MWF_p document), including raw num_plays, and its descriptors stay within input length; `try_next` preserves Info on every exit |
| Weak frame safety / T1 component | `Frames::{source_context,dispose_and_save,draw_selected,next_with_trace,try_next}`, `Sink::{canvas,finish}`, `layout_model::raw_dimensions`, `rectangle_row`, `clear_rect`, `zero_all`, `zero_alpha_rgb` | Positive fitting current and stored Previous rectangles justify byte footprints; Raw monotonicity justifies subframe reuse; all actual disposal, snapshot, draw and dispatch branches check termination, bounds and buffer/source preservation; no filter, sample, compositing, disposal or SavedAt equation |
| Saved per-call log component | `Frames::{ensure_saved,next_with_trace,try_next}` | The fresh actual per-call trace has at most one Saved request at the canvas length and ties OOM to that request; no cumulative iterator trace or full terminal equation |
| E2 / IDAT L-SEG-FRAME | `DataReader::{read,frame_covers_noncursor,for_doc}`, `Frames::with_trace`, `still_impl`, `decode_image`, `decode_exact` | Host discharge now includes both actual still and frame-constructor paths to the real into call; checked source frame covers all non-cursor fields on byte and EOF reads, with the separately stated inspection/Rust-aliasing argument |
| E2 / fdAT L-SEG-FRAME | `DataReader::{read,frame_covers_noncursor,for_frame}`, `FrameJob::select`, `Frames::{begin_source,draw_selected,next_with_trace,try_next}`, `decode_image`, `decode_exact` | Host discharge now includes selected reader freshness, actual public frame dispatch, canvas and Raw premises at the real into call, plus the separately stated inspection/Rust-aliasing argument |
| E2 / iCCP L-SEG-FRAME | `SegmentSlices::read`, `measure_profile`, `write_profile`, `icc_impl`, `try_icc_profile` | Prior host discharge retained and current source locations/hashes refreshed; no additional M6 claim |
| T2/T6/T10 prefix, Strict/policy L-REWALK, still allocation/Info | Existing requirement-indexed claims in earlier sections, rechecked at run 248 | Retained components; the complete M3 gate is still partial because the remaining frozen witnesses and target replay are open |
| Frozen witness gate | `witness_m3_frozen::header_*`, rechecked at run 248 | Unchanged: 25 of 115 category-(a) records complete, 90 open; all 16 category-(b) full walk/preparation projections open; three have accepted-header facts only; 14 of the council sixteen complete |
| Final i686 / M4–M6 equations | None added | Untouched/open: copy existing i686 vstd into PNG-owned target for final replay; no rebuild or write under inflate target; no pixel/data equality claimed |

`evidence/claims-m3-frame-dispatch.json` indexes these claims; `evidence/reader-effects-0248.json` records the three distinct E2 arguments and their actual call sites. E2's shared-borrow/no-external-effect inference is inspection plus Rust aliasing, not a Verus universal heap-effect theorem. The final i686 replay remains open.

Runs 241–243 retained failed stepping attempts. Run 244 and runs 246–247 retained verifier internal errors from spinoff fuel slicing of hidden definitions; run 245 retained the original broad stepping solver-limit failure. Splitting actual disposal and drawing into independently checked weak helpers removed that solver-limit failure at unchanged default limits. The final functions use the standard prover; no trust, solver-limit change or false-precondition interface was added.

Run 249: 846 conformance passes, zero failures, two inherited unsupported-profile skips; allocation fault injection passes; all seven council tests pass. Both source scanners and their negative controls pass; the six sealed reservation sites and guard hashes are unchanged. Runtime fixture/test hashes and pinned cache hashes/mtimes match the prior audited packet. No protected specification, dependency, policy, test or guard file changed. No background job was started, and the worker did not commit or push.

No new specification ambiguity was found. The coordinator-approved category-(a)/(b) interpretation remains a reviewer question, not a frozen-spec edit. The remaining council cases are still `container/duplicate-ihdr` and `apng-bad/fctl-width-0`; neither receives a fabricated R or data-fallback outcome.

Next resume point: complete the remaining category-(a) model/public-error witnesses, starting with those two council cases, then the sixteen category-(b) model/preparation projections with their explicit M4–M6 final-data label. Replay the final source on i686 using only the copied existing cache after the witness work. Do not declare sign-off.

## M3 continuation: checked image/still dispatch and first public frozen witnesses (2026-11-20)

Base: `f6f948c` (run 213, 466 verified). Final **run 238: 496 verified, 0 errors** checks the full image continuation and all four public still variants with weak contracts, and upgrades 25 frozen header-error records to actual public-entry witnesses. Stored Previous rectangle/disposal fit is now part of the checked source-state invariant. This checkpoint is **not sign-off-ready**: public frame construction/stepping, the other frozen witnesses/projections, remaining E2 bindings and final i686 replay remain open.

| THEOREMS row/component | Checked functions at run 238 | Scope |
|---|---|---|
| Weak full image continuation / T1 component | `layout_model::span_index`, `pass_coordinate`, `row_extent`, `draw_row`, `decode_exact`, `decode_image` | Checked termination, pass coordinates, exact layout-prefix/row-stride access bounds, original Raw length, source frame/concat/cursor and Sink shape/loan preservation on success and error; no pixel equation |
| Destination ownership bridge | `Sink::{image,loan,finish}`, existing checked Sink writes and image continuation | Checked immediate/final slice relation and explicit end of nested output loan restore the actual owner's buffer length |
| Public still A-PNG-7 / L-WALK-FIRST dispatch | `allocation_model::{image_call,prepared_exit}`, `still_impl`, `still8`, `still16`, all four public still entries | Whole actual still bodies are checked; modeled walk errors return the same Format error before reservation/default decode, with the held real log empty; walk success has the exact Raw/Output prefix |
| L-INFO-RANGE / still Info forwarding | `allocation_model::returned_info`, `Info::{model_value,ranges_within,public_observations}`, checked still assemblers and public entries | Every successful still returns exactly MW_p's Info with bounded ranges on the original input; no pixel/model-data result equation is claimed |
| Stored Previous disposal rectangle | `frame_state::{previous_fits,FrameState::wf,FrameJob::wf,FrameJob::select,resume_state}` | Checked positive dimensions, canvas-fit sums and disposal <= 2 through stored/resumed source state; public disposal body remains ordinary Rust |
| Frozen category-(a) public error gates | 25 named `witness_m3_frozen::header_*` functions call actual checked `png::try_decode_still` | Complete model-versus-frozen error/public-entry witnesses for these 25 records, including 14 council-excluded M2 cases; no independent R or inflate fallback invented |
| Remaining M3 frozen gates | `evidence/m3-witness-status-0238.json` | 90 category-(a) public-error gates and all 16 category-(b) full walk/preparation projections remain open; three category-(b) records retain only partial accepted-header facts |
| A-PNG-2 / frame public dispatch | Existing checked preparation/source/receiver components only | OPEN: Frames::with_record/public constructors and try_next are still ordinary Rust |
| E2 actual-entry bindings | `evidence/reader-effects-0238.json` | Still IDAT construction-to-into binding now checked; IDAT remains OPEN overall for the frame constructor, fdAT remains OPEN for public try_next; prior iCCP host discharge retained |
| Final i686 / M4–M6 equations | No target replay or pixel-equality theorem added | Untouched/open |

The M3 `image_call` relation deliberately forgets the data/pixel outcome after successful walking. It proves the held real log is empty for walk errors, a tied one/two-request failed prefix for OOM, and the complete two-success Raw/Output log for every non-OOM continuation result after walk success. The actual still implementation invokes the same checked preparation and weak decoder, so the public error arm is no longer an inspection-only forwarding shim. The before-inflate ordering follows the checked early-return control flow and call-site binding; this is not a generic heap-effect theorem or a fabricated inflate-event log. Complete still/frame pixel equations remain M4–M6 obligations.

Nested mutable output loans needed a real frame relation, not merely length/mode equality. `Sink::loan` is a checked prophetic spec observation of the destination reference's eventual contents, using the existing final builtin; it is not an assumption or an executable prediction. Sink writes, row drawing and decoding preserve that observation while allowing current pixels to change. The checked factory links it to the owner's final slice, and finish ends the nested loan with a length fact. No new trusted item or source-buffer snapshot is introduced. Info's new public closed observations are erased spec interfaces; existing runtime public signatures, including the const Profile::policy API, remain unchanged. A checked runtime policy bridge selects the same named constants without editing any policy value.

The strengthened pass contract states both extents directly as span(image, origin, step), including the noninterlaced case. Row drawing is a separate checked helper over a shared reconstructed row; this avoids losing parent Raw-length facts across an inner mutable-slice loop. decode_image crops only the proved Raw prefix and calls the exact-length core. All changes preserve allocation sites and the public runtime API, and the source still makes no copied chunk/frame list or palette/row allocation.

The updated witness generator uses frozen expected errors, not a decoder or oracle. For the 25 rejecting headers it proves the exact model error and calls the actual public still entry; this meets the coordinator's category-(a) boundary. The other three generated records remain partial accepted-header facts and are not credited as category-(b) preparation proofs. The 131-record inventory now credits 25 complete public-entry gates; the duplicate-IHDR and zero-width-fcTL council cases remain open. The coordinator's interpretation below stays available for the sign-off reviewer to challenge.

Runs 215–221 establish the weak full decoder after checking option construction, separating row drawing and exact-prefix cropping, and making loop source/shape/stride invariants explicit. Runs 222–231 establish public still contracts, public Info observations and the checked destination-loan bridge; run 231 verifies 496. Run 232 strengthens policy contracts and upgrades the 25 public witnesses without changing the verified count. Run 233 carries Previous fit through source state. Run 234 rechecks documentation. Runs 235 and 237 pass all runtime tests but the unchanged scanner misreads ghost concat clauses following an invariant if-expression; indentation alone does not fix it. Equivalent brace-free logical implications preserve the invariant and pass the original scanner at final run 239, after fresh proof run 238. No scanner rule, negative control, solver limit or trusted primitive was changed.

Final **run 239** passes all Cargo targets, fault injection, seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Runtime input hashes/mtimes, pinned vstd source hashes/mtimes, copied cache hashes and sealed guards are unchanged. Cargo reports Fresh vstd without rebuilding it; the final source inventory matches run 238. No protected/frozen/review/test edit, worker commit/push or background job occurred, and no new specification ambiguity was found.

Evidence: `evidence/checkpoint-0238.json`, `evidence/claims-m3-still-dispatch.json`, `evidence/m3-witness-status-0238.json`, `evidence/m3-header-witness-inputs-0238.json`, `evidence/reader-effects-0238.json`, runtime/cache bindings, final audit and SHA256SUMS. Resume with checked Frames construction and try_next/disposal/Saved/canvas dispatch using the now-checked decoder and Previous-fit invariant, then finish remaining category-(a)/(b) gates, E2 entry bindings and final copied-cache i686 replay. Do not declare M3 sign-off from this checkpoint.

## M3 continuation: weak image-helper safety contracts (2026-11-20)

Base: `3593450` (run 201, 428 verified). Final **run 213: 466 verified, 0 errors** brings all ten existing image helpers below decode_image into checked code, with weak safety contracts rather than pixel equations. The central decode_image pass/row/pixel loop and public still/frame continuation remain ordinary Rust. This is a clean intermediate checkpoint, **not M3 sign-off-ready**.

| THEOREMS row/component | Checked functions at run 213 | Scope |
|---|---|---|
| Weak image continuation prerequisites / T1 component | `image_status`, `abs_small`, `paeth`, `unfilter` | Checked arithmetic, array/slice accesses, loop termination and row-length preservation; successful status handling implies produced >= requested |
| Weak sample/channel prerequisites | `packed_access`, `sample`, `sample_channel`, `scale` | Checked packed-byte and 16-bit access domains, channel-index products, nonzero divisors/shifts, lossless narrowing and bounded 8/16-bit results |
| Weak colour-context prerequisite | `Colour::{wf,channels,new,pixel}` | Checked actual palette/tRNS slicing, bounded key construction, sample/palette accesses, output channel bounds and preservation of R1/R4 events |
| Weak destination/compositor prerequisite | `over`, `pixel_offset`, `Sink::{wf,shape,wide_view,wide,put}` | Checked arithmetic, termination and writes inside RGBA8/RGBA16/canvas footprints; put preserves destination shape and well-formedness |
| A-PNG-2 / public L-WALK-FIRST / category-(a) dispatch | No complete public dispatch theorem added | OPEN: decode_image and public/default/frame continuation still need checked weak contracts |
| Frozen M3 category-(a)/(b) gates | Existing 28 partial header facts remain enabled | Unchanged: all 131 required records remain inventoried, zero complete public-entry witnesses credited |
| E2 IDAT/fdAT actual-entry bindings | Refreshed locations/hashes in `evidence/reader-effects-0213.json` | OPEN: actual into call remains in ordinary decode_image; iCCP host argument from the previous checkpoint is retained |
| Final i686 / M4–M6 equality | No target replay or pixel-equality theorem added | Untouched/open; final copied-cache target replay remains required |

The contracts permit strengthening later without replacing the algorithms. Colour::pixel returns either an Error or four channels within the selected byte/sample range; it does not establish colour correctness. Sink::put preserves mode, length and geometry and confines writes to the destination; it does not establish pixel identity or blending equality. OVER now has checked finite-width arithmetic and a terminating channel loop, not a theorem of the P14.4 formula. Unfilter has checked memory access and length preservation, not filter reconstruction equality.

Three small runtime refactorings support the weak contracts without changing public API or allocation sites. abs_small implements absolute value only in Paeth's proved bounded arithmetic domain. sample_channel factors the original channels*x+channel index and calls the same sample helper. RGBA16's low-byte write now masks before narrowing, explicitly expressing the original cast's low-byte operation. Colour construction replaces Option::map with a direct match and checks the same borrowed ranges; scale names its denominator. No pixel-model result, trusted item, false-precondition interface or verifier-only success stub was introduced.

Runs 203–206 establish the leaf contracts: explicit packed-access cases, scalar mask facts and ordered-division bounds yield 443 verified. Runs 207–210 add colour slicing and channel-index transfer; run 210 verifies 451. Runs 211–213 add Sink footprints, explicit bounded offset products and loop length invariants; run 213 verifies 466. Solver limits stay unchanged. The concrete read implementations and allocation guards were not edited.

Final **run 214** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Runtime inputs match before/after hashes/mtimes. Cargo reports Fresh vstd without rebuilding it, pinned cache source hashes/mtimes and copied hashes are unchanged, and the final source inventory matches run 213. All six physical guard borrows still use the real owned log; sealed guard hashes and allocation-site counts are unchanged. No protected/frozen/review/test edit, worker commit/push or background job occurred; no new specification ambiguity was found.

The remaining continuation is now the central decode_image function (about fifty existing lines with nested pass, row and pixel loops), followed by the still/default/public and frame/view/disposal bodies (about two hundred existing lines). Roughly seventeen existing functions remain before added contracts/invariants. decode_image needs a real contract from Doc/source/Raw/Sink well-formedness to source-frame/cursor preservation, buffer-length/shape preservation, bounded writes and either Error or success. Its loops must relate pos and row stride to the exact layout prefix and prove pass coordinates land inside the selected rectangle; no pixel-equality claim is needed. The checked helpers now supply every image leaf call used there.

Evidence: `evidence/checkpoint-0213.json`, `evidence/claims-m3-weak-image.json`, `evidence/runtime-inputs-0214.json`, `evidence/reader-effects-0213.json`, cache comparison, final audit and SHA256SUMS. Resume with the weak decode_image loop contract, then checked default/public/frame dispatch, category-(a) public-error witnesses, category-(b) full walk/preparation projections, IDAT/fdAT E2 bindings and final copied-cache i686 replay. The coordinator's witness-boundary interpretation below remains unchanged.

## M3 continuation: subframe fit, range forwarding and honest frozen-gate accounting (2026-11-20)

Base: `c648b7a` (run 191, 382 verified). Final **run 201: 428 verified, 0 errors** adds independent M3 components, not M4–M6 pixel equality. This checkpoint is **not sign-off-ready**. Category-(a) public-entry witness dispatch, remaining frozen walk projections, IDAT/fdAT actual-entry E2 bindings and final i686 replay remain open. The coordinator explicitly allowed a clean component checkpoint if the weak continuation was too large for this dispatch.

| THEOREMS row/component | Proof functions and evidence | State at run 201 |
|---|---|---|
| fcTL rectangle transfer | `apng::fctl`, `walk_state::{frame_fits,frames_fit,fit_push,fit_update}`, `Doc::selected_frame_fits`, `FrameJob::{select,wf}` | Proved: every retained frame has positive dimensions, fits the canvas without wrapping, has valid disposal/blend, and transfers those dimensions/offsets to the selected executable control |
| L-R-MONO / subframe Raw fit | `layout_model::{span_monotone,contribution_monotone,prefix_dimensions,raw_dimensions}` and `image::raw_size` | Proved: increasing either image dimension cannot decrease Raw; actual subframe Raw count is no greater than full-image Raw count, so it fits the existing reservation |
| A-PNG-7 preparation PreAlloc | `allocation_model::image_prealloc`, existing checked `prepare_image` and logged preparations | Proved exact Format/events and literally empty log for modeled MW_p/MWF_p errors; this is not credited as checked dispatch through the remaining ordinary public continuations |
| L-INFO-RANGE stored values and forwarding | `Info::present_ranges`, `assemble_still`, `assemble_still16`, existing checked storage/walk/receiver contracts | Proved subtraction-form range bounds and exact modeled slot/range identity for iCCP name and eXIf; checked still assemblers preserve Info exactly |
| L-INFO-RANGE whole public paths | Image continuation borrows Doc immutably and forwards it into checked assembly; frame construction uses the existing checked num_plays projection and receiver assembler | Inspection supports the forwarding argument; complete checked public continuation remains open. The caller must still supply the original input for a descriptor; no arbitrary-slice accessor was added |
| L-SEG-FRAME iCCP | `evidence/reader-effects-0201.json`, unchanged concrete SegmentSlices read contract and checked actual ICC measure/into helpers/public entry | Host discharge recorded in E2's prescribed form: Verus checks frame/cursor/call-site facts; type/closure/every-read inspection plus trusted Rust aliasing supplies the no-extra-effect inference, not a Verus heap-effect theorem |
| L-SEG-FRAME IDAT / fdAT | `DataReader::frame_covers_noncursor`, inherited checked read frame contract and the separate arguments in `evidence/reader-effects-0201.json` | Concrete representation/helper/every-read arguments recorded; mandatory gates remain OPEN because actual image/public continuation binding is not yet checked end to end |
| Frozen header facts | `src/witness_m3_frozen.rs`, generated by `tools/generate_m3_header_witnesses.py`, with named functions in `evidence/m3-witness-status-0201.json` | 28 partial model/header facts: 25 header rejections also call the checked full still/frame walk gates, and three accepted-then-truncated-zlib records prove only their header projection |
| Frozen M3 witness gates / council sixteen | `evidence/m3-witness-status-0201.json` inventories all 131 required records, including all sixteen council-excluded M2 cases | OPEN: 115 category (a), 16 category (b), zero complete public-entry witnesses credited here. Fourteen of the council sixteen have partial header/model facts, never complete gate credit |
| A-PNG-2 / public L-WALK-FIRST / T10 prefix | Existing exact walk/reservation preparations remain on actual still/frame paths; new PreAlloc consequence is checked | Partial: actual public still/frame error dispatch must become checked code before category-(a) witnesses can invoke it |
| Final target and later semantics | No i686 run or filter/sample/compositor equality proof added | Untouched/open; the final M3 checkpoint must replay with copied i686 vstd cache, never rebuilding or writing under inflate_verus/target |

**Coordinator interpretation of THEOREMS.md:190, recorded for the sign-off reviewer to challenge.** Category (a): when frozen expectations are decided by walk/header/cap checks before inflate, each witness must call the actual public still/Frames/ICC entry or logged form, and checked public dispatch must prove the exact expected error. The shared preparation alone is insufficient. Category (b): when the frozen outcome arises after structural success, the M3 witness proves the model's walk/header projection and calls the public entry's checked preparation to establish walk success and projected document fields. Each such record is labelled **"M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile"** and receives no complete public-entry witness credit. This interpretation does not edit the frozen theorem manifest.

The current 28 generated witnesses do not satisfy that complete boundary: category-(a) witnesses call checked header/full walk gates, not the actual still/Frames public entry; the three category-(b) header witnesses do not yet prove the whole walk/preparation success. The inventory states both limits. Expectations come directly from the authored frozen/cap records, never from a decoder or oracle; generated source binds the exact bytes and source hashes. No third-party corpus bytes were added. The council sixteen remain M3 gates with their original frozen expectations and no invented R or inflate fallback limit.

For the per-reader E2 argument, DataReader's complete non-cursor runtime frame is `(b, start, fdat)`; its cursor fields are `pos`, `end`, `next`, `done`. SegmentSlices' non-cursor runtime frame is `parts`; its cursor fields are `index`, `offset`, `position`, `end_reported`. All other reader observations are erased. The new packet names type definitions, concrete reads, helper closures, checked obligations and actual into/measure calls separately for IDAT, fdAT and iCCP. It examines byte returns, segment advance, first EOF and repeated EOF. No claim extends the no-extra-effect restriction to arbitrary Segments implementations. The packet keeps IDAT/fdAT call-site gates open rather than describing their ordinary image caller as checked.

The remaining continuation is about **480 existing source lines across 27 functions**, before added contracts and loop invariants: eleven image functions (Sink/OVER, status handling, Paeth/unfilter, sample/scale, Colour construction/pixel and decode_image), nine still/default/public wrappers and seven frame/view/disposal functions. Existing pass/layout, source-job/resume, receiver assembly and reservation helpers are already checked. The continuation needs genuine weak safety contracts for termination, row/sample/palette/coordinate bounds, arithmetic, buffer preservation and allocation/log consistency, without pixel equality. In particular it must not replace ordinary calls with external_body, assume_specification, false-precondition interfaces or verus-only success-path stubs. Only then can the public error arms and category-(a) executable witnesses be checked; M4–M6 can later strengthen the same contracts.

Run 193 corrected visibility of the concrete reader observation. Runs 194–195 isolated the ordered-division lemma, frame-fit selection and field-equality transfer; run 196 passed at 395. Run 197 passed at 400 with actual Raw fit and range-preserving assembly. Run 198 stopped at generated assertion type inference; after the sandbox suspension the working tree matched run 197 except the witness registration, generated module and generator. Run 199 passed at 428. Run 200 passed all runtime tests but the unchanged symbolic-cap scanner rejected copied cap numerals in generated comments/expected-header literals. The generator now reads projected dimensions from the literal fixture bytes through model::be32 and uses cap-safe comment identifiers; run 201 reverified 428. No scanner rule or negative control was weakened.

Final **run 202** passes all Cargo targets, fault injection, seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Runtime inputs match before/after hashes/mtimes. The final source inventory matches run 201; Cargo reports Fresh vstd without rebuilding it; pinned source-cache hashes/mtimes, copied hashes and sealed guards are unchanged. No protected/frozen/review/test file changed; no trust or solver-limit change, worker commit/push or background job occurred. No new specification ambiguity remains beyond the explicitly recorded coordinator witness-boundary interpretation.

Evidence: `evidence/checkpoint-0201.json`, `evidence/claims-m3-readiness.json`, `evidence/m3-witness-status-0201.json`, `evidence/reader-effects-0201.json`, `evidence/runtime-inputs-0202.json`, cache comparison, final audit and SHA256SUMS. Resume with the weak continuation contracts just described, then finish the actual public-entry/projection witnesses, remaining E2 bindings and final copied-cache i686 replay. Do not declare M3 sign-off from this component checkpoint.

## M3 continuation: full Strict ICC result and returned-log composition (2026-11-20)

Base: `723ea4e` (run 180, 370 verified). Final **run 191: 382 verified, 0 errors** checks the actual Strict ICC continuation through measurement, profile reservation and the second pass, and adds the public `try_icc_profile_logged` entry. All earlier proofs remain enabled. This increment does not change default-image decoding or complete the still/frame logged equations. M3 and the complete ICC assurance row remain unsigned: the three E2 effect arguments, required witnesses, target replay and other gates below remain open.

| THEOREMS row/component | Proof functions and actual binding | State at run 191 |
|---|---|---|
| T9 ICC measuring count / P17 | `measure_profile` uses the actual `inflate_zlib_measure` contract on one fresh `SegmentSlices` whose concatenation equals the selected walked iCCP range | Proved exact modeled status/error and successful count `m = |Inflate(Z, MAX_ICC, Strict).out| <= MAX_ICC`, with lossless usize conversion |
| L-LIMIT-MONO / T9 ICC second pass | `write_profile` invokes `inflate_verus::limit_mono::lemma_limit_mono` before the actual `inflate_zlib_into` | Proved Done and every returned byte equals the measuring model's bytes at output length m, including m = 0 |
| A-PNG-5 Eq_icc / G / Prog value-and-allocation equations | `icc_model::{MI,requests,complete}` and checked `icc_impl`, `try_icc_profile`, `try_icc_profile_logged` compose the Strict walk, both passes and the actual owned log | Proved on host: exact non-OOM result, exact complete non-OOM request sequence, tied failed OOM prefix and per-site caps; no zero-element OOM |
| A-PNG-7 / L-WALK-FIRST ICC public entry | `icc_model::walk_error_first` derives the complete entry's PreAlloc consequence from `complete`; `oom_requires_profile` and `absent_profile` give the other prefix consequences | Proved exact walk Format error with empty log, OOM only after successful walking with iCCP, and absent-profile None with empty log |
| T10 ICC allocation/error order / D8 | `icc_impl`, `reserve_icc`, `write_profile` and `icc_model::{requests,complete}` bind requests to the measured status/count | Proved Window before measurement, Icc only after Done, zero-length Icc logged without failure, and no second-pass format error |
| Complete ICC assurance / A-PNG-5 row sign-off | Value, request and buffer/count composition is checked; E2 iCCP no-extra-effect argument and required assurance evidence are separate | Partial; do not equate the checked result/log equation with complete row sign-off |
| A-PNG-2 / A-PNG-7 still and frames / returned Info | Existing checked preparations remain on the actual paths; default-image decoding and receiver continuation have not changed | Partial; complete public still/frame logged equations, returned Info and iterator SavedAt_p/terminal composition remain open |
| L-SEG-FRAME IDAT / fdAT / iCCP | `evidence/reader-effects-open-0191.json` updates source locations and identifies the now-checked ICC call-site premises | OPEN separately; no complete reachable-type/helper-closure/every-read/effect inspection argument was added |
| Subframe / image / work / target assurance | No new proof for these components | Untouched/open: subframe Raw monotonicity, fcTL rectangle transfer, pixel/filter/sample/disposal semantics, aggregate work, remaining required witnesses and i686 replay |

The new independent `icc_model` composes the mathematical Strict walk with the unchanged inflate sequence model. `MI` distinguishes structural errors, absent profiles and bounded-inflate results. `requests` has the frozen three cases: no request after a walk error or without iCCP; Window alone after a measuring error/Full; Window then Icc(m) after Done, including m = 0. `complete` binds these equations to the actual returned result and sealed log, not a synthetic request record. Its OOM clause requires a positive failed request, so the zero-element Icc request cannot fail.

The public ordinary and logged ICC entries use the same checked `icc_impl`. The logged entry creates one Trace and returns its existing owned AllocLog through `Trace::into_log`; it does not create a replacement log. `prepare_icc` now exposes the already-proved MAX_INPUT bound on success. Together with the validated document range, that bound satisfies the concrete single-segment reader's domain ceiling. Both actual inflate calls start from a fresh well-formed cursor over exactly those bytes. This closes the ICC call-site value/cursor/output premises, not the complete approved-E2 no-extra-effect argument.

The measuring Window leaves lexical scope before Icc reservation. This replaces the former explicit `drop(ring)` without adding a trusted standard-library specification; live-heap/deallocation accounting remains an ownership argument, not a new verified heap theorem. No allocation site moved out of png.rs, no guard changed, and the runtime request order is unchanged.

Run 182 exposed the need to unfold the one-segment concatenation explicitly; run 183 passed at 373. Run 184 rejected unsupported core::mem::drop; lexical scope replaced it. Runs 185-186 split preparation exits and request projection from full continuation composition. Run 187 passed at 378 after explicit MI/request equality facts. Run 188 passed at 380 with cap and PreAlloc consequences. Run 190 needed explicit positivity of the fixed Window constant in the strengthened OOM relation; run 191 passes at 382. No solver limit or trusted item changed.

Final **run 192** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Runtime inputs match their before-run hashes/mtimes. The final source inventory matches run 191, Cargo reports Fresh vstd without rebuilding it, pinned source-cache hashes/mtimes and copied hashes are unchanged, sealed guard hashes match the base, and every site still borrows the real call log. No protected/frozen/review/test file changed; no new ambiguity was found or resolved; this worker made no commit, push or background job.

Final E2 locations are IDAT constructors/calls `src/png.rs:541,790 / 543,791`, fdAT decode `:864`, shared into `src/image.rs:435`, and iCCP constructors/measure/into `src/png.rs:913,948 / 916 / 951`. The representation and effect obligations remain OPEN for all three readers.

Evidence: `evidence/checkpoint-0191.json`, `evidence/claims-m3-icc.json`, `evidence/runtime-inputs-0192.json`, `evidence/reader-effects-open-0191.json`, `evidence/vstd-cache-after-0191.json`, `evidence/final-audit-0191.json`, retained diagnostics/transcripts and SHA256SUMS. Resume with default-image inflate/validation and receiver continuation around prepare_image, then complete still/frame logged equations, A-PNG-2/A-PNG-7 and returned Info. Keep subframe fit, iterator terminal/SavedAt_p, all three E2 obligations and remaining assurance evidence explicit.

## M3 continuation: checked walk-first preparations and returned logs (2026-11-20)

Base: `4706663` (run 173, 362 verified). Final **run 180: 370 verified, 0 errors** composes the actual image/ICC preparation prefixes with the independent walks and owned sealed logs. Run 178 also verified 370; run 180 includes the final precise zlib-validation boundary comment. All earlier proofs remain enabled. The checked prefixes and private logged preparation entries stop before default-image decode or ICC measurement; complete public decoder/constructor/profile equations remain open.

| THEOREMS row/component | Checked statement and actual binding | State at run 180 |
|---|---|---|
| L-WALK-FIRST / A-PNG-7 image preparation | `allocation_model::{image_prepared,image_error_first}` and `prepare_image` bind MW_p/MWF_p outcomes to the actual real-log prefix | Proved: every modeled walk error returns the same Format error and events with an empty log, before Raw or Output reservation |
| A-PNG-2 initialized reservation prefix | `allocation_model::image_requests` and `prepare_image` compose the successful modeled document with Raw then Output requests | Proved exact successful two-request log, tied allocation-failure prefix, zeroed vectors at modeled lengths and retained document/reader facts |
| ICC walk-first prefix / absent profile | `allocation_model::{icc_prepared,icc_error_first,icc_absent}` and `prepare_icc` bind the Strict walk to no request or the Window stage | Proved: walk errors preserve exact Format/events with an empty log; no iCCP returns None with empty log; Window occurs after walk success and before zlib validation/measurement |
| Returned sealed preparation logs | `Trace::into_log`, `image_preparation_logged` and `icc_preparation_logged` return the owned capability used by the shared production preparation | Proved returned view equals the actual log, exact prefix-model relation, log_tied and initialized storage/document facts |
| T2/T6-to-allocation header premise | `callers::{still,frames}` now expose header well-formedness directly alongside checked document/source postconditions | Proved stronger contract; no runtime parser change |
| Complete A-PNG-2 / A-PNG-7 / public L-WALK-FIRST | The actual still_impl, Frames::with_record and icc_impl now invoke checked preparations, but their remaining continuations are ordinary Rust | Partial; private preparation entries are not complete public pixel/profile *_logged APIs or full G/Prog/Eq_new_p |
| Full returned Info / complete ICC result | No default-data, measuring-count or second-pass outcome theorem was added | Complete returned-object/profile equations remain open |
| L-SEG-FRAME IDAT / fdAT / iCCP | Approved E2 still needs each reader's prescribed representation/read/effect/call-site argument | OPEN separately; updated inventory is evidence/reader-effects-open-0180.json |
| Subframe / image / work / target assurance | No subframe Raw monotonicity, rectangle transfer or complete pixel/disposal/work proof was added | Open, with required record-witness completion and i686 replay |

All new claims name their functions and **run 180**. The independent allocation-prefix model imports the mathematical walks, layout arithmetic and shared allocation/error vocabulary. An image preparation has only two legal branches: a modeled walk error with the same Format result/events and no log entry, or modeled walk success followed by the Raw/Output prefix. Allocation failure can displace the later default-data result but cannot displace a walk error. The successful preparation retains the modeled document and returns initialized vectors, not merely an opaque success marker.

The actual still and frame-constructor paths call prepare_image before constructing the selected IDAT reader or invoking decode_image. The constructor uses the MWF_p branch, including any full APNG-off fallback walk, and the still path uses MW_p. ICC now calls prepare_icc first: absent iCCP returns without a request, while present iCCP reserves the measuring Window after the complete structural walk. Chunk/metadata validation, including CRC over profile bytes, remains part of that earlier walk; zlib validation and profile measurement begin only after Window succeeds. No payload-range or error-priority policy changed.

Trace::into_log moves the existing owned AllocLog out of its runtime Trace without creating or cloning one. The private image_preparation_logged and icc_preparation_logged entries create a fresh call context, invoke the same checked preparation used by production callers, and return its actual tracked capability on every outcome. Their contracts bind that returned log to the modeled prefix and preserve initialized buffer/document facts. They are preparation interfaces, not new claims that the full public decode/constructor/profile entry bodies have been verified.

The remaining public composition must bind default-image validation, metadata/receiver assembly, measuring/second-pass results and terminal iterator behaviour to the complete logged equations. The existing image and ICC continuations still execute in ordinary Rust. This checkpoint therefore proves the walk-first/error-precedence prefix on the actual path but does not label the complete public L-WALK-FIRST, A-PNG-2/A-PNG-7, Eq_new_p or returned-Info/profile gate closed. SavedAt_p, subframe buffer fit and E2 remain explicit dependencies.

Run 175 corrected private spec-view visibility. Run 176 exceeded the default solver limit in the general image preparation. Exposing the header fact directly at the verified walk gates and using abstract component contracts instead of re-expanding unrelated walk/layout bodies restored green at run 177 (367). Run 178 added explicit error-first/absent-profile consequences and initialized-result facts (370). Run 180 rechecks the final source at 370. No solver limit, resource cap or trusted item changed.

Final **run 181** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. All guard call counts remain unchanged and every site still borrows the real call log. Final source inventory matches run 180, pinned vstd source hashes/mtimes and copied hashes are unchanged, Fresh vstd is present, and sealed guard hashes match the base. Verification retains two threads, one Cargo job, --no-cheating, default limits and the pinned toolchain. No protected/frozen artifact or test changed; no new spec ambiguity was found or resolved; this worker made no commit, push or background job.

The current open E2 paths are IDAT constructors/calls `src/png.rs:538,787 / 540,788`, fdAT decode `:861`, shared into `src/image.rs:435`, and ICC source constructors/measure/into `src/png.rs:899,913 / 903 / 917`. The refreshed manifest records those locations without claiming the remaining inspection/Rust-aliasing/every-read argument is a Verus theorem or a completed reader discharge.

Evidence: `evidence/checkpoint-0180.json`, `evidence/claims-m3-preparation.json`, `evidence/runtime-inputs-0181.json`, `evidence/reader-effects-open-0180.json`, cache comparison, retained earlier proof/runtime diagnostics and SHA256SUMS. Resume with default-image and ICC measuring/second-pass continuation composition around these preparations and their returned/bound logs, then complete public logged equations, A-PNG-2/A-PNG-7, full L-WALK-FIRST and returned Info. Keep subframe fit and all three approved-E2 reader obligations open until discharged in their prescribed form.

## M3 continuation: real per-call sealed logs and allocated buffers (2026-11-20)

Base: `32204d7` (run 167, 347 verified). Final **run 173: 362 verified, 0 errors** replaces every production placeholder guard log with a real borrowed sealed log and adds allocated-buffer predicates and checked Saved allocation. All earlier proof bodies remain enabled. The complete public logged entry equations and walk/image/ICC composition remain open; local reservation proofs are not A-PNG-2/A-PNG-7 or M3 sign-off.

| THEOREMS row/component | Checked statement and production binding | State at run 173 |
|---|---|---|
| P20 sealed per-call ownership | `Trace::{new,wf,prefix_recorded,record}` tie the private runtime request prefix to one owned AllocLog created by new_log | Proved; every public-call Trace owns a fresh sealed log, and runtime recording cannot mutate that log |
| A-PNG-2 Raw/Output reservation prefix | `reserve_image` borrows that call's actual log, reserves Raw then Output, and returns only success or tied allocation failure | Proved exact request prefix, zeroed success-vector lengths and log_tied for every outcome under the header/count/fresh-Trace premises |
| Saved reservation component | `reserve_saved` and `Frames::ensure_saved` append one Saved request only when requested and absent, using canvas length | Proved tied success/failure, valid installed length, no new request when Saved already exists, and preserved source/buffer predicates and source state |
| ICC P20/D7/D8 reservation components | `reserve_icc_window` and `reserve_icc` use the same owned call log; profile size zero calls try_empty | Proved exact appended site/size/status, zeroed lengths, tied failures, and no failure for the zero-byte Icc request |
| Allocated receiver buffer layout | `layout_model::{output_count,image_buffers}`, `Frames::{buffers_wf,from_decoded,begin_source,commit_source,ensure_saved}` record and preserve lengths | Proved: full-image Raw length is modeled R, canvas length is 4*W*H, and any Saved buffer has canvas length; this says nothing about pixel values or cropped-frame fit |
| Checked source/buffer composition witness | `png::receiver_source_witness` validates supplied lengths through the actual verified size helpers before assembly/accessor/source transitions | Proved generic component; no image is inflated in the witness |
| Complete A-PNG-2 / A-PNG-7 | Actual reservation sites now use real sealed logs, but whole public logged equations and SavedAt_p call-index composition are not proved | Partial; all sites are migrated, not the complete G/Prog/public equations |
| L-WALK-FIRST / full returned Info / complete ICC | The public walk/reservation/default-decode or measure/second-pass bodies remain ordinary Rust | Complete composition gates remain open |
| L-SEG-FRAME IDAT / fdAT / iCCP | Approved E2 still requires each reader's representation, concrete read, every-read effect and actual-call-site argument | OPEN separately; refreshed line-indexed inventory is evidence/reader-effects-open-0173.json |
| Subframe / pixel / work / target assurance | No R(subframe) monotonicity, fcTL rectangle-to-image premise transfer or complete pixel/disposal/work theorem was added | Open, together with remaining required frozen-record witnesses and i686 replay |

Every new checked claim names its functions and **run 173**. Trace stores a linear Tracked<AllocLog> alongside its existing fixed-size runtime request array. Only new_log creates the owned log; the five try_zeroed sites and the empty-Icc try_empty site borrow it through Tracked(trace.log.borrow_mut()). No assume_new remains anywhere in production source. All six physical call sites remain in png.rs, as the source audit requires.

The runtime request record now updates after the guard returns and appends its real status to the sealed log. The fixed-size record includes failed requests before the error propagates, so public return traces remain the same. Recording writes only the runtime array/count and proves equality with the existing sealed prefix; it never manufactures, replaces or appends a log entry itself. Reservation failures run no helper loop and return directly after this constant-size recording.

Stills and ICC use their existing per-call Trace objects; the constructor now creates its Trace before walking, and every try_next call creates a fresh Trace. Saved storage persists in Frames, but each next-call log is fresh. The checked ensure_saved method returns without a request when Saved already exists or is not needed; otherwise it uses the canvas size, installs the successful zeroed vector and preserves both receiver predicates. The ordinary public body supplies the needed flag from k > 0 and dispose == 2. Its complete SavedAt_p and fused-error/result equation remains a later composition obligation.

Frames::buffers_wf is a storage-length predicate, separate from source_wf and from decoded pixel correctness. Checked assembly now requires correctly sized supplied Raw/canvas buffers, initializes Saved to None and establishes the predicate. Checked source begin/commit preserve it, and checked Saved allocation maintains it. The actual pixel/filter/disposal routines still run outside this proof boundary; subframe geometry, R(subframe) <= R(canvas) and complete public preservation must still be bound formally. Raw/Output helper success already provides exact zeroed vectors, not merely capacity promises.

The reservation helpers expose the real log view and log_tied to the next proof stage, but the complete public *_logged entry bodies and returned-log equations have not been introduced here. Per-call capability ownership and verified helper borrows therefore do not by themselves close the complete public G/Prog or L-WALK-FIRST statement. ICC measurement, returned produced-count binding and second-pass composition also remain ordinary Rust, although both physical reservation stages now use the real log.

Run 169 was a refused cached zero-obligation replay after the mechanical migration script stopped before writing source; the wrapper did not accept it. Run 170 needed the positive bound on the fixed DEFLATE WINDOW_MAX; run 171 then verified all real guard borrows at 355. Run 172 required an explicit source-header fact for buffer-aware assembly and hit the default limit in an existing large area polynomial. Splitting that equality into six checked distributive steps restored green at 362. No solver limit, trusted item or resource-cap value changed; existing vstd lemmas/cache were reused without rebuilding vstd.

Final **run 174** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Guard call counts remain Raw/Output/Saved/IccWindow/Icc/empty-Icc exactly once each. Final source inventory matches run 173, pinned vstd source hashes/mtimes and copied hashes are unchanged, Fresh vstd is present, and sealed guard hashes match the base. Verification uses two threads, one Cargo job, --no-cheating, default limits and the pinned toolchain. No protected/frozen artifact or test changed, no new ambiguity was found or resolved, and this worker made no commit or push or background job.

E2 remains open: the shared IDAT/fdAT into call is still `src/image.rs:435`; updated IDAT constructors/calls are `src/png.rs:467,718 / 469,719`, fdAT decode is `:792`, and ICC constructors/measure/into are `:835,849 / 839 / 853`. Existing frame/cursor checks are recorded separately from the remaining inspection and trusted Rust-aliasing inference. No integrated no-extra-effect guarantee is claimed.

Evidence: `evidence/checkpoint-0173.json`, `evidence/claims-m3-sealed-logs.json`, `evidence/runtime-inputs-0174.json`, `evidence/reader-effects-open-0173.json`, cache comparison, complete transcripts and SHA256SUMS. Resume by composing actual public logged bodies around the owned Trace and binding their returned logs, walk-before-reservation, allocated lengths and default-decode/ICC outcomes. Then close complete A-PNG-2/A-PNG-7, L-WALK-FIRST and returned-Info, retaining the explicit subframe-fit and per-reader E2 obligations.

## M3 continuation: production Raw and Output layout bounds (2026-11-20)

Base: `d5fe80a` (run 151, 312 verified). Final **run 167: 347 verified, 0 errors** proves production pass/row/Raw-size arithmetic against an independent P11/P12 model and proves the actual RGBA8/16 Output byte counts fit the sealed guard's domain. All earlier proof bodies remain enabled. Real per-public-call sealed logs and the complete allocation/receiver/image gates remain open; this checkpoint supplies their size premises, not their sign-off.

| THEOREMS row/component | Checked statement and production binding | State at run 167 |
|---|---|---|
| P11/P12 independent layout arithmetic | `layout_model::{span_bounds,axis_splits,coverage,scan_bound,interlaced_prefix_bound,monotone,raw_bounds}` prove the natural pass counts and filter-byte bound | Proved: seven pass areas sum to W*H, pass row counts are at most 2*H+2, and positive Raw size is at most 10*W*H+2 |
| T2-to-layout bit-width bridge | `Ihdr::{channels,bits_pp}` match the independent bit-width model and bound valid header sample width by 64 bits | Proved exact runtime arithmetic; no new validation or policy decision |
| P11/P12 production pass/row layout | `image::{pass,pass_count,row_bytes}` match modeled geometry, dimensions, nonempty passes and ceil(pw*B/8) row bytes | Proved for legal dimensions/interlace; this is not a coordinate-bijection or pixel-semantics theorem |
| A-PNG-2 / still Raw reservation-domain component | `image::{raw_size,raw_budget}` refine the actual terminating loop to the independent Raw sum and transfer the named caps_ok premises | Proved exact Raw byte count, positivity, no arithmetic overflow and Raw <= MAX_BYTES for valid header/subimage dimension premises |
| RGBA8/16 Output reservation-domain component | `image::output_size` proves exact 4*W*H or 8*W*H byte count, positivity and lossless usize conversion within MAX_BYTES | Proved; actual still_impl and Frames::with_record now use this helper instead of unchecked usize products |
| Buffer / receiver layout composition | No allocation-result lengths/contents or Saved layout predicate was added to the complete receiver invariant | Partial; subframe Raw monotonicity and transfer of validated fcTL geometry to image-call premises remain open |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / full returned Info | No real per-public-call sealed-log migration or complete sequencing/returned-object equation was added | Complete gates remain open |
| L-SEG-FRAME: IDAT / fdAT / iCCP | Approved E2 still requires each reader's complete representation/read/effect/call-site argument | OPEN separately for all three readers; refreshed line-indexed inventory is evidence/reader-effects-open-0167.json |
| Full P12/image semantics / L-REWALK-COST / M3 assurance | Count arithmetic does not prove coordinate mapping, filtering, samples, compositing or aggregate work | Partial/untouched complete gates; required record witnesses and i686 replay remain open |

All new claims name their proof functions and **run 167**. The Raw bound includes the filter-byte overhead rather than treating MAX_OUTPUT as a Raw cap. Every scanline has at most eight sample bytes per pixel. The seven pass areas sum to W*H, while their total row count is bounded by 2*H+2, even when counting rows from passes empty in width. Thus Raw is at most 8*W*H+2*H+2, which is at most 10*W*H+2 for positive width. The header's 4*W*H <= MAX_OUTPUT check then gives Raw <= 5*MAX_OUTPUT/2+2; caps_ok already places that quantity inside MAX_BYTES. RGBA16 Output uses the separate existing premise 2*MAX_OUTPUT <= MAX_BYTES.

The mathematical layout module imports only shared header vocabulary. It uses natural-number spans, pass dimensions and prefix sums, not the executable ADAM7 table or runtime parsing helpers. Production pass exposes the actual origin/step/dimension relation to that model. Production raw_size maintains exact prefix equality, proves every intermediate addition/product stays in range, and terminates after the modeled one or seven passes. Output sizing uses bounded u64 products followed by a proved lossless usize conversion. The actual allocation call sites remain unchanged; the still and constructor paths now obtain Output size from the checked helper.

The Raw contract applies to positive subimage dimensions bounded by the valid header dimensions. This does not yet prove that R(subframe) is at most the already allocated R(canvas), nor does it carry every fcTL rectangle bound through the complete public image caller. Allocated buffer lengths/initial contents, Saved allocation and complete public per-call log histories still need composition. No pixel bytes or format-policy results are claimed from the layout arithmetic alone.

Run 159 first verified the independent model at 330. Runs 155–158 needed explicit recursive unfolding, pass-geometry facts and polynomial composition. Production pass bounds use existing vstd quotient lemmas rather than new assumptions. One axis-split proof uses an isolated solver context after a default-limit diagnostic; no solver limit changed. Run 164 verified the production Raw refinement at 341; runs 165–167 supplied explicit Output product bounds, associativity and conversion facts, ending at 347. The only concrete compute step evaluates fixed Adam7 geometry, not a resource-cap decision.

Final **run 168** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Actual guard call counts and request/failure tests remain unchanged. Final source inventory matches run 167, pinned vstd source hashes/mtimes and copied hashes remain unchanged, Fresh vstd is present, and sealed guard hashes still match the base. Verification uses two threads, one Cargo job, --no-cheating, default limits and the pinned toolchain. No protected/frozen artifact, test, cap value or trusted item changed. No new spec ambiguity was found or resolved. This worker made no commit or push and started no background job.

The E2 inventory remains open, not a no-extra-effect discharge. IDAT/fdAT now reach inflate_zlib_into at `src/image.rs:435` after the checked layout code; their concrete readers/cursor fields and caller paths are unchanged. iCCP still uses measure/into at `src/png.rs:733,752`. The refreshed manifest preserves the distinction between checked frame/cursor facts and the remaining inspection/Rust-aliasing/every-read/call-site argument.

Evidence: `evidence/checkpoint-0167.json`, `evidence/claims-m3-layout.json`, `evidence/runtime-inputs-0168.json`, `evidence/reader-effects-open-0167.json`, cache comparison, complete continuation transcripts and SHA256SUMS. Resume with real sealed logs and allocated buffer predicates in the public still/frame/ICC paths, using the new Raw/Output contracts; then A-PNG-2/A-PNG-7, L-WALK-FIRST and complete returned-Info. Keep subframe geometry/Raw monotonicity and each approved-E2 reader obligation explicit before sign-off.

## M3 continuation: source receiver composition and Info representation (2026-11-20)

Base: `b07454b` (run 142, 301 verified). Final **run 151: 312 verified, 0 errors** composes the constructor's num_plays update with the checked source receiver, verifies its Info accessor, and fixes the stored sBIT prefix-domain gap identified by independent review. All earlier proof bodies remain enabled. This is a source/metadata receiver checkpoint, not buffer/pixel correctness, complete public allocation composition or M3 sign-off.

| THEOREMS row/component | Checked statement and production binding | State at run 151 |
|---|---|---|
| T6 / returned-Info num_plays | `Info::{set_num_plays,plays_view}`, `frame_state::{plays_preserve_source,constructor_info}` and `frame_transport_model::result_same_frames` separate the concrete field write from its model/source consequences | Proved: only num_plays changes, all other fields/ranges/representation bounds survive, and source_document remains true |
| T6 / Frames source receiver initialization | `Frames::from_decoded` applies the checked Info projection and initializes FrameState; `Frames::source_wf` relates stored num_plays, input, document and source cursor | Proved under source_document; the actual constructor calls this assembler and no longer writes num_plays in ordinary Rust |
| L-REWALK / source receiver transitions | `Frames::{begin_source,commit_source}` preserve source_wf, document, input, owned buffers and base events while updating only source state | Proved with the same-input/document resume premise for commit; the actual public iterator calls these methods |
| Returned-Info projection/accessor | `document_model::constructor_info`, `Frames::{from_decoded,info,info_value}` and `png::receiver_source_witness` connect successful fresh walk, checked assembly, the stored Info value and one source begin/commit cycle | Proved component for supplied buffers; the witness never decodes those buffers and does not prove Eq_new_p |
| T6 stored metadata representation, review finding | `Info::{repr_wf,prefix_domains,new,plays_view}`, `info::{store,parse_and_store,discard}` and `Doc::wf` carry the prefix domains through initialization, mutation, discard and the complete walk | Fixed and proved: stored Present sBIT count is at most four; derived bKGD count is one or three, within its array |
| L-REWALK complete / full Frames receiver | source_wf deliberately covers sources/metadata, not Raw/canvas/Saved layout, pixel correctness or disposal | Partial; public image/allocation/disposal composition and aggregate work accounting remain open |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST | No complete per-public-call sealed-log or allocation/inflate-sequencing theorem was added | Complete gates remain open |
| Complete public returned-Info | Constructor projection, concrete mutation and stored accessor are now checked components | Partial; full public constructor/default-decode/returned-object equation remains open |
| L-SEG-FRAME: IDAT / fdAT / iCCP, approved E2 | Each reader still needs E2's representation, concrete-read, reachable-effect and actual-call-site argument, with Verus facts distinguished from inspection and Rust aliasing inference | OPEN separately for all three readers; frame/concat preservation alone does not close this row |
| M3 record/target assurance | Earlier complete host walk/transport results remain enabled | Remaining required record witnesses, i686 replay and milestone assurance remain open |

All new checked claims above name their functions and **run 151**. The narrow setter returns a concrete Info struct-update equality without expanding its metadata map. A separate view lemma proves the exact model projection and unchanged range/representation predicates. A frame-transport lemma states that transport depends on the frame trace, not Info.num_plays. This separation lets the document/source preservation proof use component contracts instead of re-expanding the whole parser at the mutation site.

Frames now has a checked source/metadata assembler, begin method, commit method and public Info accessor. The assembler preserves supplied Raw/canvas bytes and base events and initializes Saved to None. It does not assert that the supplied buffers have the correct pixel layout or contain decoded image data. The generic composition witness supplies buffers as arguments and never inflates them. The ordinary public constructor still performs reservation/default decoding before assembly, and the ordinary next-frame body still performs Saved reservation, disposal and image work between checked begin and commit. These bodies remain outside the complete receiver/logged theorem.

### Independent-review corrections

The medium finding was a proof-domain gap, not a changed parser rule: metadata::Value::wf already bounds the parsed sBIT count, but the prior Info storage contract dropped that fact. Info::repr_wf now records it; init/store/parse/discard preserve it, Doc::wf includes it, and the existing walk/step/wrapper invariants carry it to successful documents. bKGD is the only other counted stored-array prefix: its count comes from color_type and is always one or three. The other stored arrays use their full fixed lengths; palette count already has its separate Doc::wf bound, and frame_count has the ghost frame-trace relation.

The historical run-79 ledger row and `evidence/claims-m3-document.json` now explicitly exclude the previously uncarried sBIT domain from that checkpoint's complete-representation claim. The old claim bytes are retained in `evidence/claims-m3-document-pre-repr-correction.json`; `evidence/claim-correction-0151.json` records old/new hashes. The new proof does not retroactively strengthen run 79. The review file itself was not edited.

The low finding is recorded as the open L-SEG-FRAME row above. Approved ERRATA E2 requires discharge for each production reader before M3 sign-off, not merely T-SEG or a declared source_frame. The current open inventory is `evidence/reader-effects-open-0151.json`:

| Reader | Type/read/frame and named runtime cursor fields | Actual production inflate path still to bind |
|---|---|---|
| IDAT / DataReader | `src/reader.rs:53,173,154`; cursor fields pos, end, next, done; all non-cursor runtime fields are b, start, fdat; remaining observations are erased | Constructors `src/png.rs:394,606`, decode calls `:396,607`, shared into call `src/image.rs:337` |
| fdAT / DataReader | Same concrete representation and cursor list, instantiated with fdat true | Constructor `src/frame_state.rs:134`, decode call `src/png.rs:685`, shared into call `src/image.rs:337` |
| iCCP / SegmentSlices | `../inflate_verus/src/segments.rs:96,173,155`; cursor fields index, offset, position, end_reported; non-cursor runtime field parts; counters are erased | Constructors `src/png.rs:729,748`, measure call `:733`, into call `:752` |

The manifest records the existing checked frame/concat/cursor contracts as components, not a no-extra-effect theorem. E2 still requires the complete reachable-type/helper inspection, condition (iv) for every read including None, and the actual instantiated call bindings under verified entry preconditions. The inference from structural inspection to absence of other observable effects rests on trusted Rust aliasing rules, not on a generic Verus heap-effect theorem. No integrated no-extra-effect claim is made here.

Run 144 verified the narrow setter/source preservation at 306; run 146 added receiver contracts at 310; run 147 added the generic composition at 311. Run 148 exceeded the default solver limit in source initialization after representation strengthening; hiding unrelated component definitions restored green at 312. Run 150 passed runtime tests but the allocation scanner rejected Vec::new in a cfg-only composition witness. The final witness accepts supplied buffers instead; neither scanner nor negative controls were weakened.

Final **run 152** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Final sources match run 151. Pinned vstd source hashes/mtimes and copied hashes remain unchanged, the build reports Fresh vstd, sealed guard hashes match the base, and solver limits/cap values/trust are unchanged. Verification uses two threads, one Cargo job, --no-cheating and the pinned toolchain. This worker changed no protected/frozen artifact or test, resolved no new ambiguity, and made no commit or push. The coordinator saved the read-only review in shared commit `bd8a85d` during this continuation; this worker did not edit that review. The automatically backgrounded run 147 completed; no job remains running.

Evidence: `evidence/checkpoint-0151.json`, `evidence/claims-m3-receiver-info.json`, `evidence/runtime-inputs-0152.json`, `evidence/reader-effects-open-0151.json`, cache comparison, claim-correction record, complete transcripts and SHA256SUMS. Resume with buffer/layout premises and real per-call sealed allocation logs for public still/frame/ICC flows; then A-PNG-2/A-PNG-7, L-WALK-FIRST and full returned-Info composition. Discharge each E2 reader row in its prescribed form before sign-off.

## M3 continuation: fresh public walk gates and checked source lifecycle (2026-11-20)

Base: `ce23c4f` (run 124, 290 verified). Final **run 142: 301 verified, 0 errors** adds checked fresh-event walk gates and the source-state transitions used by the public frame iterator. Run 134 first verified the transition subsystem at 300; runs 138, 140 and 142 verify 301 with the whole-input lifecycle witness. All earlier proof bodies remain enabled. This proves the extracted source subsystem, not the complete public receiver, allocation logs or M3.

| THEOREMS row/component | Checked statement and production binding | State at run 142 |
|---|---|---|
| T6 / MW_p / MWF_p public walk prefix | `callers::{still,frames}` initialize R1/R3/R4 to false inside checked code, call the existing checked walk, return its exact modeled outcome and cannot return OutOfMemory | Proved without an incoming fresh-event premise; still and ICC share the still gate, and the frame constructor uses the frames gate |
| L-REWALK source-state initialization | `FrameState::new` establishes Single when acTL is absent or index zero at the canonical IHDR-end cursor otherwise | Proved under source_document; the public constructor uses it instead of assembling an unchecked cursor |
| L-REWALK cursor/index transitions | `FrameState::begin_next`, `FrameJob::select`, `frame_state::{select_control,read_control,resume_state}` discharge selected scanner and reader premises and return a well-formed index-plus-one resume state | Proved under FrameState::wf on the same input/document, including a non-wrapping increment and the next canonical cursor |
| T-SEG / L-REWALK selected source | `FrameJob::select` returns a fresh fdAT reader whose concat equals the modeled frame_stream, or no reader exactly for default frame zero | Proved; the actual public iterator consumes this job rather than calling an unchecked reader constructor |
| A-PNG-7 terminal / fusion source component | `FrameState::begin_next` sets the receiver to Done before handing out a frame job, consumes Single once, and returns Done from Done or exhausted animation state | Proved source-state transition; public errors retain Done unless image work succeeds and the caller commits the supplied resume state |
| T6 / L-REWALK / terminal source witness | `witness_frame::source_lifecycle` calls the production gate and transitions on the prior locally synthesized APNG | Proved: dirty incoming events are cleared, frame zero has a reader, resume index is one, abort remains fused and exhaustion/repeated end return Done |
| L-REWALK complete Strict / policy | Whole public Frames receiver composition still includes ordinary Rust image, allocation and disposal bodies | Partial; the checked source subsystem does not discharge every public receiver precondition |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST | No sealed allocation-log or complete public allocation/inflate-sequencing theorem was added | Complete gates remain open; fresh walk-prefix and source fusion components alone do not close them |
| Complete public returned Info / L-REWALK-COST / target assurance | The constructor's num_plays update and public returned-object bodies remain ordinary Rust; complete work accounting and i686 replay remain open | Untouched complete gates; existing internal raw Info/walk/transport proofs remain enabled |

Every new claim names its proof functions and **run 142**. The source subsystem keeps only a fixed-size state and one transient frame job, not a runtime frame list. Initialization proves the first cursor from the successful mathematical header. Active selection obtains the exact validated fcTL, parses its control fields, selects default reuse or fdAT, and computes a valid resume cursor/index. begin_next fuses the receiver before any Saved reservation or image work; the ordinary public body assigns the supplied resume state only after successful image work.

The public receiver invariant remains a separate obligation. In particular, the constructor still writes Info.num_plays in ordinary Rust before calling FrameState::new; this checkpoint does not formally compose source_document preservation across that write. An attempted constructor-Info helper exceeded the default solver limit and was removed rather than weakened. The complete returned-Info gate remains open. The source witness uses structural input with empty compressed fields; it proves transitions, not successful pixel inflation.

Reader construction now occurs during source selection, before Saved reservation/disposal. The reader constructor performs no allocation, scan or decode, so this refactor adds no reservation or format-error source before Saved. Source selection still scans lengths/types and inherits CRC validation from the completed walk. The public pixel/disposal paths and guard request order remain covered by runtime tests, not claimed as a new formal allocation theorem.

Runs 126–133 required smaller control/job/resume boundaries and opaque document/job predicates to keep component contracts from expanding their complete model bodies at every use. Selected VCs use isolated prover contexts; default solver limits and all obligations stay unchanged. Run 139 caught a cfg-only model type in an executable Ghost parameter under normal Cargo; the final parser exposes a wire-framing contract instead. Run 141 passed runtime tests but the conservative allocation scanner rejected the custom method name take. The method is now begin_next; the scanner and its negative controls were not changed.

Final runtime/source-control **run 143** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. Pinned vstd source hashes/mtimes and copied hashes are unchanged, the build reports Fresh vstd, and sealed guard hashes still match the base. Verification uses two threads, one Cargo job, --no-cheating and the pinned toolchain. No protected/frozen artifact, test, cap value or trusted item changed. No new spec ambiguity was found or resolved. This worker made no commit or push and started no background job.

Evidence: `evidence/checkpoint-0142.json`, `evidence/claims-m3-source-lifecycle.json`, `evidence/runtime-inputs-0143.json`, `evidence/vstd-cache-after-0142.json`, complete continuation transcripts and SHA256SUMS. Resume by composing the public Frames receiver invariant, including the ordinary num_plays update, then migrating sealed allocation logs and discharging A-PNG-2/A-PNG-7, L-WALK-FIRST and complete public returned-Info. No M3 sign-off is claimed.

## M3 continuation: fdAT transport and validated frame selection (2026-11-20)

Base: `ff3a2d7` (run 106, 252 verified). Final **run 124: 290 verified, 0 errors** proves fdAT transport, canonical fcTL selection and Static's default-only result on the host. Run 122 also verified 290 obligations; run 124 includes the final source-status comments. All earlier proof bodies remain enabled. This is a component checkpoint, not complete L-REWALK or M3 sign-off.

| THEOREMS row/component | Checked statement and production binding | State at run 124 |
|---|---|---|
| L-REWALK Strict / policy, fdAT model | `frame_transport_model::{read_frame,own_frame_effect,ordered_frame_effect,active_step_shape,close_frame,append_frame,advance_frame,update_frame,finish_frames,step_frames,drive_frames,start_frames}` prove canonical control links and fdAT range concatenation for every successful active Frames walk | Proved on host for every modeled policy and initial event record |
| L-REWALK Strict / policy, selected boundaries | `frame_transport_model::select_frame` and `reader::{next_fctl,next_selected_fctl}` prove the selected fcTL offset, framing, length 26, bitwise-modeled CRC and raw control-field correspondence | Proved under the active-document, index and canonical-cursor premises; accepted active walks cannot skip bad-CRC or invalid-length fcTL boundaries |
| L-REWALK Strict / policy, production fdAT | `DataReader::for_frame` returns a fresh reader whose concat equals `document_model::frame_stream`; it exposes exact wire reader_count and `12 * seg_count <= input.len()` | Proved under Doc well-formedness, source partition, active transport, bounded input, eligible index and exact frame-start premises; the production iterator calls this constructor |
| L-REWALK Strict / policy, Static source | `frame_transport_model::{own_off,ordered_off,step_off,drive_off,start_off,constructor_frames}` and `walk::{walk,frames}` prove APNG-off success has no acTL, no animation frames and default_is_frame false | Proved; the fresh-event frames wrapper propagates default-only when R4 is set, while the earlier IDAT transport theorem still supplies default bytes |
| T6-to-reader source/count premises | `State::source_roles`, `Doc::source_partition`, `walk_own::run`, `walk_step::run` and `walk::{walk,still,frames}` tie the exposed frame count and default-image flag to the ghost sources | Proved; only frame zero can use IDAT, exactly when default_is_frame, and terminal frame_count equals ghost frame count |
| T-SEG / L-SEG-PNG, fdAT segment component | `frame_transport_model::read_frame` and `DataReader::for_frame` count every non-boundary wire chunk, with skipped non-fdAT chunks contributing empty segments | Proved exact reader_count; fdAT payload-range count is a lower bound, not an equality |
| T-SEG / L-REWALK, whole-input fdAT witness | `witness_frame::{accepted,empty_fdat_with_metadata}` calls the actual frames walk, selected scanner and fdAT reader on locally synthesized bytes | Proved: one empty fdAT plus one metadata chunk gives two segments and three advances through EOF, with zero core steps |
| L-REWALK complete Strict / policy | Public `Frames` cursor/index evolution and receiver-state invariants remain ordinary Rust | Partial; actual call sites use checked selection APIs, but their public caller premises are not yet formally discharged |
| L-REWALK-COST | No complete scanner core-step or aggregate public re-walk work accounting was added | Untouched complete work-accounting gate |
| T6 / T10 prefix / complete returned Info | Existing internal walk equality, exact first errors, raw Info representation and bounds remain enabled; source/count postconditions are stronger | Partial milestone rows; public returned-Info, complete required witnesses and i686 replay remain open |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / public returned Info | No public-entry sealed-log or allocation/inflate-sequencing theorem was added | Untouched complete public-entry/logged gates |

Every new checked claim above names its proof functions and **run 124**. The frame transport invariant keeps prior frames closed and the current frame open: its complete reader stream equals its accepted payload prefix plus its remaining wire-reader suffix. The count lower bound runs beside byte equality because metadata consumes reader segments without adding fdAT payload ranges. fdAT contributes only bytes after its four-byte sequence word; fcTL and IEND terminate the span.

The independent model's `Frame.control_offset` is erased provenance for the original fcTL header. Both mathematical and executable ghost constructors derive it from the chunk payload offset. It adds no runtime frame list, public-layout field or CRC pass. `valid_site` relates every recorded frame's raw width, height, offsets, delay fields, disposal and blend to the original control payload. Canonical links connect the IHDR end to the first control and each control's end to the next control; `cursor_for` states the exact index/cursor premise for public migration.

Successful handlers now preserve the full state invariant even on terminal IEND. Cursor progress remains required only on continuation, not on terminal synthetic EOF. Generic steps and walks preserve R3/R4; the frames wrapper still requires fresh initial events and sets R4 only at fallback. These are internal contracts, not a proof of every public caller's fresh-event initialization.

Diagnostic runs 108, 112 and 114 required smaller shape/induction lemmas under the default solver limit; run 117 exposed an overstrong terminal-progress contract, corrected without changing execution. Run 121 exceeded that same limit in the inherited segmented reader after the model grew. `#[verifier::spinoff_prover]` isolates that reader's solver context, following existing inflate conventions; all its obligations remain checked, with no changed solver limit or trust. Runs 122 and 124 are green at 290.

Run **125** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**. The whole-input fdAT witness establishes structural transport, not successful image inflation: its compressed fields are empty. Its acceptance is guarded by named resource-cap conditions; concrete compute proofs cover only bytes, CRCs and wire/control facts.

The pinned vstd source hashes/mtimes and copied artifact hashes remain unchanged, as do the sealed guard hashes. Verification uses two threads, one Cargo job, the pinned toolchain, --no-cheating, default solver limits and Fresh vstd. No protected/frozen artifact, test, resource-cap value or trusted item changed. No new spec ambiguity was found or resolved. This worker made no commit or push and started no background job.

Evidence: `evidence/checkpoint-0124.json`, `evidence/claims-m3-frame-transport.json`, `evidence/runtime-inputs-0125.json`, `evidence/vstd-cache-after-0124.json`, complete continuation transcripts and SHA256SUMS. Resume with public still/frame/ICC caller migration: prove the frame iterator's cursor/index lifecycle and fresh-event premises, then sealed allocation logs, A-PNG-2/A-PNG-7, L-WALK-FIRST and complete public returned-Info. No image/pixel semantic or target-assurance gate is signed off here.

## M3 continuation: selected-IDAT reader transport (2026-11-20)

Base: `01f50e5` (run 98, 240 verified). Run **102** proves the independent IDAT byte/count transport induction (250); run **104** binds the production reader constructor (252). Final **run 106: 252 verified, 0 errors** includes the strengthened fresh-reader ranks and the whole-file empty-segment witness. All earlier proof bodies remain enabled. This closes the IDAT transport component, not fdAT/frame selection or complete L-REWALK.

| THEOREMS row/component | Checked statement and actual production binding | State at run 106 |
|---|---|---|
| L-REWALK Strict / policy, IDAT model | `transport_model::{concat_append,read_idat,own_idat_effect,ordered_idat_effect,stopped,appended,step_idat,drive_idat,start_idat}` prove that successful start results have an IDAT trace whose concatenation equals reader_bytes at its first chunk, and whose range count equals reader_count | Proved on host for every modeled policy, either entry and either APNG-off flag |
| L-REWALK Strict / policy, production IDAT | `DataReader::for_doc` returns a fresh reader whose concat is exactly `document_model::default_stream(b,doc.view())`, whose segment count is the ghost IDAT range count, and whose charged segment bound remains `12 * seg_count <= input.len()` | Proved under successful-walk postconditions; both production IdatReader call sites now use for_doc |
| T6-to-reader premise discharge | `walk::{walk,still,frames}` now guarantee selected-IDAT transport and the input-length bound on success; `limits::caps_ok` proves the named `MAX_INPUT <= SEGMENT_BYTES_MAX` bridge | Proved without a new assumption or cap-value use outside limits.rs |
| T-SEG fresh adapter observations | `DataReader::{at,new,new_fdat,for_doc}` expose exact reader_count and fresh zero segment index/advance rank in addition to their prior contracts | Proved constructor refinements; no runtime state change |
| T-SEG / L-REWALK empty IDAT witness | `witness_walk::empty_idat_document` calls the actual walk and selected reader, then reads EOF from one zero-byte IDAT segment; seg_count remains 1, seg_steps becomes 2 and core_steps remains 0 | Proved whole-input production-call binding |
| L-REWALK complete Strict / policy | No fdAT-frame-to-reader equality or complete validated-fcTL cursor theorem was added | Partial rows; IDAT component now proved |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / public returned Info | No public-entry sealed-log, allocation/inflate-sequencing or complete returned-object theorem was added | Untouched complete gates |

All new proof claims refer to **run 106**. The independent transport invariant distinguishes before-IDAT, during-IDAT and after-IDAT. During the run, the full reader stream equals the accepted payload prefix followed by the reader's remaining suffix; after a non-IDAT chunk, the suffix is empty. The count equation runs alongside byte equality, so an empty payload still adds one segment. The proof uses phase advancement before CRC-policy discard, mandatory IDAT CRC handling, the prohibition on accepted nonconsecutive IDAT, and the exact cursor-preservation facts of the own/ordered stages. It includes synthetic EOF without treating it as an on-wire chunk.

The induction is over the complete mathematical drive; it does not add a second executable parsing algorithm. start_idat applies to active frames walks and APNG-off walks, so the checked frames wrapper propagates the IDAT theorem through Static fallback as well as first-walk success. The production for_doc constructor uses the actual first-IDAT offset relation from Doc::wf, instantiates the inherited Segments adapter and recomputes no CRC. Public callers remain ordinary Rust, but their actual reader construction now calls this proved constructor. The full public caller/log theorem is still open.

No resource-cap value changed. caps_ok now exposes the existing input-domain compatibility directly by name; the equality between the fixed M2 segment-domain constant and the manifest's shared input-domain bound is proved inside limits.rs. The reader proof consumes that named fact, rather than assuming the copied dependency's input precondition.

Run **107** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative controls: **848 records, 846 passed, zero failed, two inherited P2 skips**. The pinned vstd source hashes/mtimes and copied artifact hashes remain unchanged, as do the sealed guard hashes. Verification uses two threads, one Cargo job, the pinned toolchain, --no-cheating, default solver limits and Fresh vstd. No protected file, test, new trust item or background job was introduced. No new spec ambiguity was found or resolved.

Evidence is retained in `evidence/checkpoint-0106.json`, `evidence/claims-m3-idat-transport.json`, `evidence/runtime-inputs-0107.json`, selected complete transcripts, cache comparison and SHA256SUMS. This remains a host checkpoint, not T6/M3 sign-off or a 32-bit replay.

Resume with fdAT transport and validated frame-boundary selection. Unlike IDAT, fdAT reader_count includes skipped non-fdAT chunks as charged empty segments, so it must not be equated to the count of fdAT payload ranges alone. Connect each selected fcTL/start cursor to its frame's modeled payloads, prove that successful enabled frames walks cannot skip invalid fcTL boundaries, and account separately for Static fallback's default-only source. Then migrate the public still/frame/ICC callers with fresh events and sealed allocation logs, followed by walk-first and complete returned-Info gates.

## Earlier M3 continuation: executable whole-walk refinement (2026-11-20)

Continuation from run 79 (207 verified), still based on `3fb56cd`; concurrent commits `2c9aa33` and `e0cac73` apply the council's RB record and Stage-2 freeze. This dispatch did not edit their policy/test/frozen artifacts. The final checkpoint is **run 98: 240 verified, 0 errors**. Intermediate green runs establish state initialization (81, 215), own-value branches (84, 228), complete chunk steps (86, 231), the actual loop (88, 233), named still/constructor walks (89, 235) and the positive whole-file witness (93, 240).

| THEOREMS row/component | Checked statement and actual production binding | State at run 98 |
|---|---|---|
| T6 executable document/state representation | `Doc::{view,wf,new}`, `State::{view,wf,new}` and `Doc::palette_entries` relate actual runtime fields and erased IDAT/frame traces to document_model::State | Proved initialization, representation and explicit invariant on host |
| T6 own-value composition | `walk_own::run` and its named per-kind run helpers refine `document_model::own`, preserve the invariant on continuation and bound the terminal document; each helper discharges its metadata/APNG/range premises | Proved on host; the real step dispatches through these helpers |
| T6 full chunk step | `walk_step::{run,ordered}` refine `document_model::{step,ordered}` across framing, phase, CRC, P5, singleton insertion and own values, with exact error/fallback events | Proved on host; successful continuation advances at least 12 bytes |
| T6 full generic structural walk | `walk::walk` equals `document_model::start` on every host input slice, every represented policy, either entry and either APNG-off flag, with exact document/error/fallback and event equality | Proved host walk equation; no allocation-failure antecedent needed inside this allocation-free walk |
| T6 MW_p / Strict specialization | `walk::still` equals `model::MW_p`; `walk_policy::profiles_project_exactly` supplies the Strict-to-MW specialization | Proved for fresh recovery events; the production still/ICC path calls this wrapper |
| T6 constructor walk MWF_p | `walk::frames` equals `model::MWF_p`, including events from the failed first walk, R4 and fresh APNG-off document construction | Proved for fresh recovery events; Frames::with_record calls this wrapper |
| T6 termination / reachable domain | The actual loop decreases remaining input bytes, using `walk_step::run` progress; `walk::{walk,still,frames}` explicitly exclude OutsideDomain from initialized model runs | Proved on host, including synthetic EOF, which cannot take a zero-progress continuation |
| T6 raw Info / L-INFO-RANGE internal object | `walk_state::{discard,ancillary_values}`, `walk_own::run` and `walk::walk` compose the earlier Info parsers/storage with actual document assembly; every successful internal Doc is well formed and equals the modeled document | Proved internal walk result; complete public returned-Info theorem remains partial |
| T6 whole-input call witness | `witness_walk::{prefix,idat_step,iend_step,accepted,empty_idat_document}` prove a locally synthesized 57-byte RGB container's structural acceptance and exact first-IDAT pointer/empty payload trace, under the named MAX_INPUT guard | Proved production-call binding, not the complete frozen-record witness set or pixel success |
| T10 prefix | The walk's complete first-error equation is proved; public reservation/inflate ordering is not | Partial complete row |
| T-SEG / L-REWALK Strict and policy | The inherited adapter remains verified, but equality between reader_bytes and MW's selected streams is not proved | Partial rows; next resume point |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / public returned Info | No public-entry sealed-log, allocation/inflate-sequencing or complete returned-object theorem was added | Untouched complete gates |

All new proof claims above refer to **run 98**. The loop invariant ties its current drive result to the initial model start, while preserving header/Info equality, palette/range consistency, phase and APNG well-formedness, frame-count/source agreement, ghost trace bounds and the first-IDAT offset relation. All chunk-stage preconditions now follow from that invariant. The first-IDAT, PLTE/tRNS/acTL and frame-count stores are included in the refinement, rather than justified only by inspection. The IEND narrowing to u32 follows from the declared count, or from zero frames without acTL; no cap numeral justifies narrowing.

Doc's new lists are cfg(verus_only) Ghost fields. Production still has fixed-size state and re-walks bytes; it allocates no chunk/frame list. IDAT appends every payload range, fdAT appends after its sequence word (including zero-length fields), and fcTL appends the modeled frame/source. The walk no longer uses the plain From<Error>/`?` conversions: checked Format/route constructors replace them, and the obsolete From implementation was removed. The checked still wrapper cannot return Fallback; the checked constructor wrapper implements the exact two-walk fallback composition. Their fresh-event precondition is explicit; verifying public callers' Default initialization and sealed logs remains part of the public-entry gates.

The whole-walk equality now excludes internal OutsideDomain for initialized walks on Rust slices. It does not assert that arbitrary fabricated mathematical states avoid OutsideDomain. The new whole-file witness is a structurally valid container with empty compressed data, not an image whose pixels decode successfully. Its compute proofs evaluate wire framing/CRC/byte facts only; cap decisions remain under the named input guard and caps_ok rather than computing resource-cap values.

L-CRC-TABLE remains discharged as corrected by approved E5. The earlier run-63 wording that the complete ordering walk/equality was unproved describes that historical checkpoint; the host walk equation is now proved. T6/M3 are not signed off: the complete required frozen-record witnesses, target replay and the other M3 gates remain open. No new spec ambiguity was found or decided.

The monolithic own-value and complete-step proofs exceeded the unchanged default solver limit. Named per-kind functions and the independently specified ordered P5/own stage split those obligations without changing statement order or solver limits. An extensional tRNS metadata-map equality supplied the remaining store representation fact. Normal-Cargo run 94 caught a runtime walk_state import mistakenly gated to Verus; making that runtime import unconditional fixed the build. The positive whole-file witness likewise uses separate prefix/step/driver lemmas rather than a higher limit. No trust item or proof bypass was added.

Run **99** passes all Cargo targets and both source-lint negative-control suites: **848 records, 846 passed, zero failed, two inherited P2 skips**, plus fault injection and all seven council tests. The sealed guard hashes and pinned vstd source hashes/mtimes are unchanged. All builds target png_verus's own target directory. Verification uses the pinned toolchain, two threads, one Cargo job, --no-cheating, default solver limits and Fresh vstd. No background work was started during this continuation.

Evidence is retained in `evidence/checkpoint-0098.json`, `evidence/claims-m3-walk.json`, `evidence/runtime-inputs-0099.json`, selected full transcripts, cache comparison and the updated SHA256SUMS. Historical packets, including run 79, are preserved.

Resume by proving that the lengths-and-types reader's bytes equal MW-selected IDAT/fdAT concatenations, separately for Strict and policy/Static selection. The current invariant records the first-IDAT pointer and ghost frame ranges, but does not yet relate them to reader_bytes at each re-walk cursor. Then migrate the public still/frame/ICC callers with fresh events and sealed allocation logs, followed by walk-first and complete returned-Info gates. Do not fold the frames constructor's later num_plays assignment into the walk model.

## Earlier M3 continuation: independent document walk and checked Info storage (2026-11-20)

Base: `3fb56cd` (run 63, 148 verified). Run **66** verifies the complete mathematical walk definitions and model-level progress (152); run **70** verifies Info initialization/storage/discard (161); run **73** composes P8 parsing with storage (164); run **74** adds checked policy projections (201). Final **run 79: 207 verified, 0 errors** includes bounded-range preservation, stream concatenation, four witnesses and the current council-adjusted RB record. Counts include checked derived implementations; theorem credit follows the named claims below, not the count alone.

| THEOREMS row/component | Checked statement and production binding | State at run 79 |
|---|---|---|
| T6 independent MW/MW_p/MWF_p | `document_model::{initial,own,step,drive,start,MW,MW_p,MWF_p}` define the entire ordered structural transition and Static fallback, with singleton sets, natural counters, metadata slots, events, IDAT ranges and frame records containing Idat/Fdat sources; `model` re-exports the three named walk models | Complete definitions, not executable equivalence |
| T6 mathematical progress / synthetic EOF | `document_model::{own_position,eof_terminal,step_progress,drive_step}` prove that own-value processing preserves the cursor, exact EOF cannot produce Next, every Next advances at least 12 bytes within the input, and the recursive driver obeys its unguarded step equation | Proved for the mathematical model; executable loop termination still requires refinement |
| T6 policy-record projection | `Policy::walk_rules` equals `Policy::walk_view` for every supported record; `walk_policy::profiles_project_exactly` binds Strict and the current RB constant to independent model records; the actual walk uses the checked rule record | Proved component; entry/off-mode wiring and full loop composition remain open |
| T6 raw Info initialization / representation | `Info::new` equals `document_model::initial_info`; the view defines scalar/fixed-size fields and thirteen metadata slots, but this checkpoint did not carry the stored sBIT prefix-count domain through Info/Doc well-formedness | Initialization proved; complete exposed-field representation was not established at run 79; corrected after independent review |
| T6 P8 parser/storage composition | `info::{parsed_compatible,store,parse_and_store}` prove exact modeled raw-value updates, byte-range rebasing and returned iCCP profile descriptor; parse errors preserve the entire Info value | Proved under valid colour/depth, palette count at most 256 and bounded input-span premises; actual ancillary_values calls parse_and_store |
| T6 metadata discard and R1 event | `Meta::discard` changes only Absent to Discarded; `info::discard` updates exactly the named metadata slot and preserves Present values; `Events::discard_trns` updates R1 for tRNS in colour types 0/2/3 and preserves R3/R4 | Proved components; real discard wrapper calls both |
| L-INFO-RANGE local storage preservation | `Info::new` starts with valid ranges; `info::{store,parse_and_store,discard}` preserve validity of Info's iCCP-name/eXIf ranges for the supplied input bound, and successful profile descriptors are bounded | Proved component, not the complete public returned-Info/MW_p theorem |
| T6 streams / L-REWALK foundations | `document_model::{concat_ranges,default_stream,frame_stream}` define borrowed-byte concatenations, including empty fdAT payloads and explicit OutsideDomain for bad descriptors | Definitions only; no document-to-reader equality |
| T6 local witnesses | `witness_document::{stored_metadata_and_discard,borrowed_metadata_ranges,policy_projection_calls}` bind production calls; `empty_fdat_trace` checks the mathematical empty-payload append and concatenation | Proved local witnesses, not whole-input frozen-record gates |
| T6 complete executable MW equality / T10 prefix | The executable loop, Doc/range/frame representation and helper-premise induction are not verified | Partial rows |
| T-SEG / L-REWALK Strict and policy | Earlier reader adapter remains verified; selection equality with the new complete model remains open | Partial rows |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / complete returned Info | No public-entry/logged allocation, inflate-sequencing or complete returned-object theorem was added | Untouched complete gates |

Every new proof claim above refers to **run 79**. The model imports independent leaf models and the shared Error/cap vocabulary, never executable parsing code or Python. Its step advances the IDAT phase before CRC-policy discard and inserts singletons after P5 but before own values. Every accepted IDAT appends its borrowed payload range; fdAT appends the range after its sequence word, including zero-length data. fcTL appends a mathematical frame with Idat or Fdat source. MWF_p retains events from the failed first walk, sets R4, and starts a fresh document with APNG off. The walk model leaves Info.num_plays as None; the frame constructor's later assignment is not part of this walk result.

The model is well-founded on remaining input bytes. Internal malformed-state guards return OutsideDomain; the whole-state invariant excluding those markers from initialized reachable walks is not proved. Model-level EOF termination is now proved, but no claim transfers it to the ordinary Rust loop without the missing refinement. The executable still stores no chunk/frame list. Doc assembly, PLTE/tRNS/control-field storage, the first-IDAT pointer, helper-premise discharges and From<Error>/plain `?` conversions remain outside the proof. The P8 storage helper now parses the actual original-input span itself, rather than accepting an unrelated payload slice. Its checked sample-count lemma connects bKGD's parser count to Info's colour-type-derived logical view.

The parallel policy agent changed RB to inherit Reject for missing_iend and trns_invalid. This dispatch did not edit either production record value or the test/policy/vector changes. Run 78's exact-profile theorem detected the stale independent RB model; its two matching model flags were corrected after re-reading policy.rs, and run 79 proves the new binding. This dispatch only added the verus! wrapper/import around the existing policy data declarations. The generic walk model and projection still support all combinations of the currently represented field values.

Run **80** passes all Cargo targets, fault injection, all seven council tests and both source-lint negative-control suites. Its regenerated bundle contains 599 Strict + 13 cap + 236 policy = **848 records**: **846 passed, zero failed, two inherited P2 skips**. Both sealed guard hashes remain unchanged. Pinned cache source hashes/mtimes and copied artifact hashes are retained in the checkpoint evidence. Verification uses two threads, one Cargo job, the pinned toolchain, `--no-cheating`, default solver limits and explicit Fresh vstd.

Diagnostic run 75 hit a pinned-Verus interpreter panic when by(compute) received an executable array variable. The witness now binds the array view to a literal sequence and computes only on the literal; no solver limit or trust item changed. Extensional map equalities and explicit sequence/sample-count facts resolved the other local proof failures. No new spec ambiguity was found. Approved E5 still discharges L-CRC-TABLE through the existing proofs; T6 and M3 remain partial.

The evidence index is `evidence/claims-m3-document.json`, with `evidence/checkpoint-0079.json`, retained transcripts, cache comparison and `evidence/SHA256SUMS`. No protected file, test file or trust item was changed by this dispatch. No background work remains; the harness temporarily detached run 76, which exited before subsequent runs.

Resume with the executable walk invariant against document_model::State: header/Info equality, singleton representation, phase/control well-formedness, palette consistency, ghost IDAT/frame/fdAT traces and cursor/source-span relations. Prove all helper premises and exclusion of internal OutsideDomain, replace plain error conversions with checked constructors, and connect actual branches to step/drive, including synthetic EOF. Then prove Strict/policy reader-selection equality and only afterwards the logged allocation, walk-first and returned-Info gates.

## Earlier M3 continuation: critical checks, CRC routing and EOF/IEND (2026-11-20)

Base: `c8477d0` (run 59, 136 verified). Run **62** verifies the new control bodies (144); final **run 63: 148 verified, 0 errors** also includes four concrete call witnesses. All earlier proof bodies remain enabled. The full independent MW/MW_p/MWF_p loop is still not defined or proved; this checkpoint closes the remaining local control checks before that composition.

| THEOREMS row/component | Checked statement and actual production binding | State at run 63 |
|---|---|---|
| T6 framed candidate and EOF | `critical::read` equals independent `critical_model::read`, including P3 framing/CRC status, MissingIend, strict EOF and AtEof synthetic IEND; `Candidate::wf` bounds every data span and distinguishes real chunks advancing at least 12 bytes from an empty terminal EOF candidate | Proved component; the real loop reads through this helper |
| T6 APNG interpretation | `critical::effective` equals the independent APNG-on/off interpretation, treating acTL/fcTL/fdAT as unknown ancillary chunks when off | Proved component |
| T6 CRC policy | `critical::crc_rule` equals independent keep/drop/failure selection for all Boolean rule combinations; lenient IEND precedes ancillary handling, bad fcTL has the council's site-indexed structural failure, and fdAT CRC stays mandatory even after APNG-off interpretation | Proved component; actual CRC branches now call it |
| L-REWALK policy / L-WALK-FIRST local prerequisite | `critical::crc_rule` additionally guarantees that bad CRC on an enabled fcTL at the frames site cannot Keep/Drop, and a bad fdAT with a non-IEND effective type is a mandatory failure | Proved local boundary prerequisite only; no complete successful-animation or inflate/allocation theorem |
| T6 IDAT | `critical::idat` equals the independent phase/palette check, returns NonConsecutiveIdat before MissingPalette, preserves phase on error and sets phase to in-IDAT on success while reporting whether it was first | Proved under the explicit three-state phase premise; the loop uses its first-IDAT result |
| T6 IEND and unknown critical | `critical::iend` composes MissingImageData, missing frame data, declared-frame mismatch and trailing-byte checks in exact order, preserving structural flags; `critical::unknown` implements unknown-critical rejection | Proved components; the loop calls both |
| T6 failure routing | `critical::route` equals `critical_model::route`: Static fallback is selected by the structural-site flag, never by matching the error spelling; `WalkFail::view` supplies the checked representation | Proved component; APNG/preamble/CRC error sites all use it |
| T6 / M3 witness gates | `witness_critical::{idat_first_error,iend_error_precedence,crc_structural_sites,eof_candidate_boundaries}` bind actual helper calls to exact errors, CRC recovery sites and synthetic-EOF bounds | Proved local witnesses, not whole-input frozen-record gates |
| T6 complete MW / T10 prefix | Local validation and control components are checked, but no full-loop invariant, document/range/frame trace or end-to-end first-error theorem was added | Partial rows |
| T-SEG / L-REWALK Strict and policy | Earlier reader adapter remains verified; no complete document-to-reader selection equality was added | Partial rows |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST complete | No public-entry/logged allocation/inflate-sequencing theorem was added | Untouched complete gates |
| L-INFO-RANGE | Prior local descriptor/rebase foundation remains verified; returned Info storage/discard and MW_p equality remain open | Partial local foundation |

All new proof claims above refer to **run 63**. The synthetic IEND deliberately does not satisfy ordinary on-wire `Chunk::wf`: it has no header or CRC bytes, but does have a bounded empty data span, an IEND tag and terminal cursor equal to input length. A full termination proof must show that this candidate exits rather than taking a continue branch. Real candidates retain the at-least-12-byte progress bound. The IDAT phase still advances before CRC-policy discard; singleton insertion still follows the P5 preamble and precedes value validation.

The policy-record-to-Boolean projection, the loop's caller-precondition discharges, Info mutation/discard and document assembly remain ordinary Rust. `WalkFail` now lives under `verus!`, but the existing `From<Error>` implementation and plain callers' `?` conversions are not newly proved. When migrating the loop, replace unsupported conversions with explicit checked constructors/matches rather than adding assumed specifications. `Info.num_plays` is filled by the frames constructor after the walk, not by the acTL branch; preserve that distinction when defining the document/returned-Info relation.

The owner approved ERRATA E5 in `8d36419`, resolving PNG-Q6. L-CRC-TABLE is discharged as corrected by E5 using the existing run-24 proofs, reverified in run 63; no additional lemma is required. The L-CRC-TABLE row below records the requested equation/status verbatim. The literal frozen `TABLE[i] = Crc([i])` is false and is not claimed. E5 corrects that statement, not merely its notation; T6/M3 remain partial.

Run **64** passes all Cargo targets and both source-lint negative-control suites. It consumes the parallel agent's phase-2 bundle (`d04a9a6`): 599 Strict + 13 cap + 234 policy = **846 records**, with **844 passed, zero failed and two inherited P2 skips**. All seven council tests pass, including the now-unignored presence test. This dispatch did not edit that test or the policy-oracle/vector files. Guard hashes and pinned source-cache hashes/mtimes remain unchanged; all verification uses the pinned toolchain, two threads, one Cargo job, `--no-cheating`, default solver limits and explicit `Fresh vstd`. No background job was started.

The checkpoint and requirement index are retained in `evidence/checkpoint-0063.json` and `evidence/claims-m3-critical.json`, with complete selected transcripts in the updated hash manifest. No protected file, test file or trust item was changed by this dispatch.

Resume by defining the complete independent MW/MW_p/MWF_p document and transition loop with ghost IDAT/fdAT/frame traces, then prove the real loop invariant and Info storage/discard representation against it. The remaining inline second-IHDR arm is a constant duplicate error; other local predicates now have checked helpers. Preserve the actual statement order and prove all projections/call premises, including colour/depth, palette count/range consistency, APNG control state, metadata spans and synthetic-EOF termination. Then establish Strict and policy reader-selection equality, followed by logged allocation, walk-first and returned-Info gates.

## Earlier M3 continuation: P6–P8 values and local metadata ranges (2026-11-20)

Base: `b82549a` (run 48, 120 verified). Intermediate green checkpoints: 53 (129), 54 (131), 55 (132), 58 (136). Final **run 59: 136 verified, 0 errors**, including all earlier proof bodies. This checkpoint completes the local P6–P8 value validators, not their whole-walk composition.

| THEOREMS row/component | Checked statement and production binding | State at run 59 |
|---|---|---|
| T6 P6 PLTE | `metadata::palette` equals independent `metadata_model::palette` on ordering, unexpected grey palettes, positive/multiple-of-three/maximum length, indexed-depth entry count and policy keep/drop/error; kept entry counts are in `1..=256` and equal `length/3` | Proved component under valid IHDR colour/depth |
| T6 P7 tRNS | `metadata::transparency` equals independent keep/drop/error decisions for grey/RGB/indexed lengths and alpha-bearing colour types | Proved component under valid colour type and palette count at most 256 |
| T6 P8 ancillary values | `metadata::parse`, with `sbit`, `bkgd` and `keyword_method`, equals independent `metadata_model::parse` for every payload in the valid colour/depth and palette-count domain; all 17 P8 types are covered, including exact errors and raw values | Proved component; the real `ancillary_values` calls this parser before storing Info |
| T6 metadata representation | `metadata::Value::view` relates fixed-size arrays to logical raw-value sequences and relative descriptors; `Value::wf` bounds the iCCP name/profile ranges and eXIf extent | Proved parser postcondition; unused sBIT/bKGD array padding is not part of the logical value view |
| L-INFO-RANGE local arithmetic/content component | `metadata::rebase` produces a bounded absolute input range and proves byte equality with the corresponding subrange of the actual borrowed chunk span, without reading or copying variable payload data; actual iCCP and eXIf storage uses it | Proved under explicit input-span/relative-range premises; the complete returned-Info gate is still partial |
| T6 / M3 concrete call bindings | `witness_metadata::{palette_transparency_decisions,metadata_sample_ranges,metadata_text_methods,metadata_relative_ranges}` bind production calls to palette/transparency decisions, sBIT/bKGD errors, iTXt flag/method semantics, zTXt non-inflation and rebased iCCP bytes | Proved local witnesses, not the complete whole-input M3 witness gates |
| T6 complete MW / T10 prefix | All local value components now have refinements, but no theorem composes the entire walk and exact error/range/frame trace | Partial rows |
| T-SEG / L-REWALK Strict and policy | Earlier adapter theorem remains verified; no document-to-reader range-selection theorem was added | Unchanged partial rows |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST | No public-entry/logged allocation theorem was added | Untouched |
| L-INFO-RANGE complete returned object | The plain Info store, policy discard state and equality of every returned range with MW_p remain unproved; the caller must still supply the original input when interpreting ranges | Partial local foundation only, not gate completion |

Every new proof claim above refers to **run 59**. P8 covers gAMA, cHRM, sRGB, iCCP, sBIT, cICP, mDCV, cLLI, bKGD, hIST, pHYs, sPLT, eXIf, tIME, tEXt, zTXt and iTXt. Compressed profile/text data is not inflated by any value parser. Uncompressed iTXt ignores its method byte, compressed iTXt requires method zero, and both language/translated-keyword terminators remain mandatory. bKGD values are range-checked rather than masked; tRNS's later sample comparison/masking remains outside this structural validator.

The walk now separates value validation from plain `Info` storage. The parser returns constant-size raw values or payload-relative descriptors; iCCP/eXIf descriptor rebasing uses the original borrowed input. The local contracts require a valid IHDR colour/depth pair, a palette count at most 256, and correctly bounded chunk spans when rebasing. Header/PLTE guards and framing provide those facts by inspection, but the whole-walk induction and all caller-precondition discharges are not proved yet. The model returns internal `OutsideDomain` on invalid component domains; that is not a new public format error. Singleton insertion still happens after the P5 preamble and before these value rules, even when a rule later drops the chunk.

The first monolithic parser proof hit the unchanged default solver limit. Splitting the sBIT and bKGD loop refinements into named functions, retaining exact shape/domain facts as loop invariants and instantiating the failing sample's index resolved it; no solver-limit or trust change was made. The iCCP/text length checks use subtraction after the keyword bound so offset additions cannot overflow. No acceptance policy was changed and no new spec ambiguity was resolved; Q6 remains open and unused.

Run **60** passes all Cargo targets and both source-lint negative-control suites. At that run the vector files still contain 599 Strict + 13 cap + 198 policy records: **808 pass, zero fail, two inherited P2 skips**; fault injection passes; council tests give six passes and the inherited phase-2 presence check ignored. The parallel policy-oracle/vector/presence-test work is not edited or claimed by this dispatch. Both guard hashes and the copied vstd source hashes/mtimes remain unchanged; verification uses two threads, one Cargo job, the pinned toolchain, `--no-cheating` and default solver limits with explicit `Fresh vstd`. No background job was started.

Evidence: `evidence/checkpoint-0059.json`, `evidence/claims-m3-values.json`, retained complete transcripts and the updated `evidence/SHA256SUMS`. No test or protected file was edited, and no new trusted item or proof bypass was added.

Next resume point: assemble the full independent MW/MW_p/MWF_p loop and document/range/frame trace from the checked header, framing/CRC, P5 preamble, P6–P8 values and APNG transitions. Prove the actual loop invariant, including colour/depth validity, palette count/range consistency, APNG control invariants, and chunk-span bounds used by `metadata::rebase`; verify Info storage/discard representation rather than treating the parsed Value as the returned object. Then connect selected ranges to the reader adapter separately for Strict and policy, followed by logged allocation/walk-first/returned-Info gates. The remaining inline critical checks include IDAT MissingPalette/NonConsecutiveIdat, IEND MissingImageData/trailing bytes, unknown-critical rejection and EOF/IEND policy composition.

## Earlier M3 continuation: APNG control transitions (2026-11-20)

Base: `7fca35d` (run 33, 104 verified). Run **37** first verifies the local APNG transition bodies (116 verified); run **48** includes their concrete call witnesses (**120 verified, 0 errors**). Earlier proof bodies remain enabled in run 48. This is another local chunk-stage checkpoint, not the complete MW walk.

| THEOREMS row/component | Checked statement and production binding | State at run 48 |
|---|---|---|
| T6 APNG control initialization | `apng::Control::new` refines `apng_model::initial`; `Control::wf` states the sequence bound and `frames <= pixels <= MAX_TOTAL_PIXELS` | Proved component |
| T6 acTL values | `apng::actl` equals the independent model on length, zero frame count, frame cap and raw play count, including structural versus mandatory failure sites | Proved component; the actual walk calls it |
| T6 fcTL parsing and transition | `apng::Fctl::parse` equals `apng_model::parse_fctl`; `apng::fctl` equals the independent transition on acTL presence, pre-IDAT ordering, length, sequence, previous-frame data presence, rectangle/operations, default-frame shape and pixel budget, in exact order | Proved component under explicit control/header premises; the actual walk calls it |
| T6 fdAT transition | `apng::fdat` equals the independent transition on acTL presence, pre-IDAT ordering, length, sequence and current-frame kind, including data presence for a four-byte chunk with no payload | Proved component under `Control::wf`; the actual walk calls it |
| T6 first IDAT and IEND checks | `Control::begin_idat` equals the default-frame transition; `apng::finish` equals previous-frame-data and declared-frame-count checks in order | Proved components; first-IDAT/IEND branches call them, while MissingImageData and trailing-byte checks remain outside these helpers |
| T6 arithmetic | `apng::pixel_add_safe` proves positive frame area and non-overflowing area/total using named wire bounds and `caps_ok`; accepted fcTL/fdAT transitions preserve `Control::wf` | Proved component; no draft cap numeral justifies sequence arithmetic |
| T6 / M3 concrete call witnesses | `witness_m3::{apng_error_precedence,apng_empty_payload_presence,apng_sequence_does_not_wrap}` bind production transition calls to exact errors, empty-payload presence and the maximum wire sequence boundary | Proved local witnesses, not the full frozen-record M3 gates or whole-input witnesses |
| T6 complete MW / T10 prefix | APNG checks now have local refinements, but the plain caller's invariant and complete error/range composition are not proved | Partial rows |
| T-SEG / L-REWALK Strict and policy | Prior adapter theorem still verifies; no document/range-selection connection was added | Unchanged partial rows |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / L-INFO-RANGE | No public-entry/allocation/returned-Info theorem was added | Untouched |

All new claims above refer to **run 48**. The sequence counter is now `u64` rather than the previous wrapping `u32`. Each transition first compares the wire `u32`, widened to `u64`, with the expected counter; only equality permits `+ 1`. Consequently accepting `u32::MAX` advances to `u32::MAX + 1`, and the next wire sequence must fail rather than wrap to zero. `Control::wf` records that bound and the transition proofs preserve it. This does not depend on MAX_INPUT or a resource-cap numeral. The concrete boundary witness constructs a control state directly; it does not claim that a current-cap PNG reaches that boundary. The one-pixel/presence and boundary witnesses run under the explicit `MAX_TOTAL_PIXELS > 0` branch, rather than assuming a fixed draft cap value.

The fcTL proof requires `Control::wf` and canvas dimensions at most `PNG_WIRE_MAX`; fdAT requires `Control::wf`. The verified constructor establishes the control invariant, every successful control transition preserves it, and the first-IDAT transition preserves it. The walk now stores this fixed-size control record, but a verified whole-walk induction discharging those call preconditions from the header and prior transitions remains open. Failure helpers return an error without committing a partially advanced counter; the former code advanced a soon-to-be-discarded local state on some errors. No caller observes that local state: it returns the error, or re-walks from a fresh state for Static fallback. The required error and fallback-site results are unchanged.

`framing::be16` now has a checked equality with `model::be16`, which supplies the raw fcTL delay fields. No metadata transform or allocation was added. The bad-CRC fcTL rule still runs before these transitions; this checkpoint does not turn its existing runtime evidence into L-WALK-FIRST or policy L-REWALK proof credit. Q6 remains open and unchanged; no new claim depends on it, and no new spec ambiguity was resolved.

Run **49** passes all Cargo targets: 808 conformance records passed, zero failed, the same two P2 skips; fault injection passes; council tests have six passes and the same inherited phase-2 presence test ignored. The same run passes both source lints and their negative controls, with both guard hashes unchanged. Earlier verification runs used one thread; run **48** uses two after the corpus script ended. All use the pinned toolchain, one Cargo job, `--no-cheating` and default solver limits; verbose logs show `Fresh vstd`. The resource gate now inspects exact `/proc` argv elements rather than a `pgrep -f` substring: an existing shell waiter merely mentions `corpus_pass.py` in its command string and can match itself. Run **47** checks four positive/negative argv controls and reports no live corpus script. Unknown process-inspection errors conservatively select one thread. The pre-existing waiter was not started or stopped by this dispatch. Evidence is in `evidence/checkpoint-0048.json`, `evidence/claims-m3-apng.json` and the updated hash manifest. No tests, protected files or inflate outputs were changed, and no background job was started.

Next resume point: finish per-chunk values/metadata refinements (PLTE/tRNS and P8 ancillary chunks), then compose CRC/policy selection, the P5 preamble, value/APNG transitions and a complete independent MW range/frame trace. The APNG counter is no longer a wrapping-proof blocker. Retain singleton insertion before value validation and phase advancement before CRC-policy discard. After whole-walk selection equality, connect MW's ranges to the verified readers separately for Strict and policy selection, then migrate the logged public allocation/walk-first/Info callers.

## Earlier M3 continuation: singleton representation and P5 preamble (2026-11-20)

Base: committed checkpoint `8e05689` (run 24, 78 verified). This continuation reaches run **33, 104 verified, 0 errors**; the prior proof bodies also run in that checkpoint. Runs 28 (97), 30 (100) and 31 (102) were intermediate green checkpoints. This is a local chunk-stage checkpoint, not whole-walk or policy sign-off.

| THEOREMS row/component | Checked statement and concrete binding | State at run 33 |
|---|---|---|
| T6 type classification | `kind::kind_of` equals independent `walk_model::classify` on every four-byte type; `Kind::ancillary` has a checked ancillary-bit contract; the real walk uses both | Proved component |
| T6 singleton representation | `kind::{index_facts,index_unique,lemma_insert}` relate the executable bit assignments to a finite set of independent model names; `initial_seen`, `mark_seen`, `seen_contains` prove initialization, insertion and duplicate lookup; `after_plte_seen` proves PLTE's three-bit test equals membership of tRNS/bKGD/hIST | Proved component; all actual walk mask initialization/update/read sites now use these helpers |
| T6 IDAT phase | `ordering::advance_phase` equals `walk_model::advance_phase` and preserves the three-state domain; the real walk invokes it before CRC-policy discard | Proved component; even a subsequently dropped ancillary chunk ends the IDAT run |
| T6 P5 preamble | `ordering::preamble` equals independent `walk_model::order` on duplicate, ancillary-order and fixed-length checks, in that exact first-error order, for every combination of its five rule flags; the result also preserves the APNG structural/non-structural recovery-site flag and never increases the payload length | Proved component; the real walk invokes it in place of the former P5.1–P5.3 code |
| T6 complete walk / T10 prefix | `witness_m3::{ordering_precedence,ordering_recovery_sites}` bind actual helper calls to duplicate-before-order-before-length errors, duplicate discard, acTL's structural error despite drop settings, lenient IEND length, and phase advancement before discard | Partial rows; CRC-policy selection, per-chunk value branches, APNG transitions and the complete MW loop are still outside the proof |
| MW control-state vocabulary | `walk_model::State` uses a singleton set, the independent phase enum, a natural sequence/pixel count, APNG current/frame state and ghost IDAT/fdAT payload-range/frame sequences; `walk_model::initial` defines their initial values | Defined only; this is not a complete MW function or an APNG transition theorem |
| T-SEG / L-REWALK, Strict and policy | The prior adapter theorem remains verified, but no document-to-reader range theorem was added | Unchanged partial rows |
| A-PNG-2 / A-PNG-7 / L-WALK-FIRST / L-INFO-RANGE | No public-entry or allocation theorem was added | Untouched |

Every new proof claim above names its function and **run 33**. `evidence/checkpoint-0033.json` and `evidence/claims-m3-order.json` retain the source binding and requirement index; selected complete run transcripts and the cache preservation comparison are hash-listed in `evidence/SHA256SUMS`. Q6 remains open and no new claim depends on its answer. No new trusted item or proof bypass was added.

The policy-record-to-five-flags projection still executes in the plain walk; inspection and runtime tests cover that wiring, not a universal public-policy theorem. PLTE's own ordering/value branch follows the verified preamble and remains unproved, although its mask-membership test is now checked. CRC selection still precedes the preamble and retains the M1b-Q2 bad-fcTL handling. Discarding an ignored duplicate PLTE now passes through `discard`; that function does nothing for PLTE and does not set an event, so the result is unchanged.

Proof convention found during this migration: a derived enum `PartialEq` call does not automatically supply the structural-equality contract needed here. The verified code uses enum constructor tests (`matches!`) instead; it does not add an assumed equality specification or a trust annotation.

Validation: run **34**, all Cargo test targets, gives 808 conformance records passed, zero failed and the two inherited P2 skips; fault injection passes; council tests give six passed and one inherited phase-2 presence test ignored. Run **35** passes both source lints and their negative controls; guard hashes remain unchanged. Verus still uses one thread and Cargo one build job while corpus-pass process references exist; every verbose verification reports `Fresh vstd`. No tests, protected files, policy vectors or inflate files were edited, and no background job was started.

Next resume point: implement the model and executable refinements for the per-chunk value and APNG transition stages, then assemble the complete `MW`/`MW_p`/`MWF_p` loop with ghost ranges. Preserve the existing singleton insertion point: after the preamble succeeds but before per-chunk values, including a chunk whose later value rule discards it. The APNG sequence field is still the original executable `u32` with wrapping increments: its refinement to the model's natural counter must not assume that the current draft MAX_INPUT numeral prevents wrap; either derive a symbolic reachable bound or widen/check the executable counter. After complete selection equality, connect MW's ranges to the existing reader adapter separately for Strict and policy selection, then migrate logged entry points for the allocation and walk-first gates.

## Earlier M3 checkpoint (2026-11-20)

The root crate now completes a nonzero, zero-error Verus run. This is not a claim that all existing code is under `verus!`: the CRC, wire framing, complete header prefix, keyword helpers, error-name helpers, allocation guard and re-walk adapter are verified; `walk.rs`'s ordering/policy loop, `image.rs`, the public entry-point bodies and allocation sequencing remain ordinary Rust. `model.rs` defines the independent bitwise CRC, P3 framing, `mh` header prefix, keywords and a lengths-and-types reader stream. It does **not** yet define the complete `MW`/`MW_p`/`MWF_p` document model.

| THEOREMS row or M3 gate | Checked statement and named proof/call binding | State at run 24 |
|---|---|---|
| T2 | `header::prefix` equals `model::mh` for every input, including exact first error and complete IHDR fields; `header::parse_ihdr`, `header::area_cap_u64` prove field checks and unnarrowed area arithmetic; the real `walk` calls this prefix | Header theorem proved on host; required frozen-record witness coverage and 32-bit replay still open |
| L-CRC-TABLE, T6 checksum sub-obligation | `crc::make_table` proves all 256 entries equal `model::crc_bits(i, 8)`; the verified static `TABLE` initializer preserves that fact; `crc::lemma_crc_update` proves the symbolic table-update equation; `crc::crc32` equals preset-and-complemented `model::crc` on every slice | L-CRC-TABLE discharged as corrected by approved ERRATA E5: all 256 production-table entries equal `crc_bits(i, 8)` (no preset, no complement), and `crc32` equals preset-and-complemented `model::crc` on every slice. The frozen wording `TABLE[i] = Crc([i])` is false and is not claimed. T6 remains partial: the ordering walk and complete `MW` equality are not proved. |
| T6 framing and keywords | `framing::frame_at` equals `model::frame` on lengths, letters and exact first framing error; `framing::chunk_at`/`crc_matches` bind the CRC comparison to the bitwise model; `keywords::{valid_keyword,find_nul,split_keyword}` equal P8.2/first-NUL models | Partial; duplicate/order automaton, per-chunk values, APNG counters and complete MW equality untouched |
| T-SEG | `reader::DataReader::read` satisfies every inherited M2 trait clause, including source-frame preservation, fresh-cursor construction, exact byte/EOF behaviour, segment/core counters and termination; `model::reader_shape` and `DataReader::at` prove `12 * seg_count <= input.len()` | Adapter proved against a lengths-and-types stream; partial row because the caller's input bound and equality with MW's selected ranges remain open |
| L-REWALK, Strict | `reader::{segment_at,DataReader::read}` implement the specified lengths-and-types scan; fdAT mode stops at the next fcTL/IEND, and skipped non-fdAT chunks are empty segments | Partial transport foundation; no theorem yet starts from `MW(b) = Ok(doc)` |
| L-REWALK, policy form | No proof yet connects successful animation selection under every Strict/RecommendedBeta-valued record to CRC-validated fcTL boundaries; Static's no-fdAT claim still rests on the M1b inspection/tests below | Untouched as a policy theorem |
| T10 walk prefix | T2 and local P3/keyword first-error equivalences above | Partial; whole-walk-before-reservation/inflate precedence unproved |
| A-PNG-2, A-PNG-7 | No new entry-point/log theorem; inherited plain callers still pass `Tracked::assume_new()` outside verified bodies | Untouched |
| L-WALK-FIRST | No new Verus theorem beyond the existing M1b inspection/runtime evidence below | Untouched |
| L-INFO-RANGE | Framing bounds are proved, but no proof covers a returned `Info` range or equality with `MW_p` metadata; callers must still supply the original input | Untouched |
| M3 witness gates (THEOREMS.md:194) | `witness_m3::{crc_known_answers,header_error_precedence}` bind actual executable calls to concrete CRC constants and two header-error results | Incomplete; not the required M3 frozen-record witness set |

All proof claims in the table refer to **run 24**. `evidence/claims-m3-start.json` indexes these claims by requirement; `evidence/checkpoint-0024.json` binds the count to the source hashes and pinned versions. `evidence/SHA256SUMS` retains hashes of the selected full run transcripts, checkpoint/control records and cache evidence. No new `assume`, `admit`, `external_body`, `assume_specification` or trusted item was added; the sealed guard files retain their original hashes.

The reader migration was required for a green baseline: a plain `Segments` implementation cannot compile under Verus against M2's trait because its ghost members are missing. The two old readers are now aliases of one verified `DataReader`, with IDAT/fdAT constructors selecting the mode. This adds no runtime allocation and recomputes no CRC. The constructor requires `input.len() <= inflate_verus::limits::SEGMENT_BYTES_MAX`; the future verified entry-point callers must derive that precondition from the walk's input guard and `caps_ok`, not assume it. This dispatch does not claim that connection. The fdAT reader charges each intervening non-fdAT chunk as an empty segment, which preserves its concatenated byte stream and accounts for the actual scan work.

Tooling: `verify.sh` takes the shared verifier lock and runs serially in the foreground with a 25-minute bound, `CARGO_BUILD_JOBS=1`, `--no-cheating` and no solver-limit overrides. It selects one verifier thread while `pgrep` finds `corpus_pass.py`, otherwise two, and forces output into this crate's `target`. `tools/verify_m3.py` accepts only this root crate's fresh positive count, unchanged source hashes and `Fresh vstd`; a dependency's count cannot satisfy the gate. Run 20 deliberately repeats an unchanged cargo invocation: cargo exits zero, but the checkpoint rejects it for no fresh root count (`accepted=false`). `RUNLOG.tsv` records cargo's exit status; the per-run JSON records checkpoint acceptance separately. A rerun of unchanged sources can therefore be refused without invalidating run 24.

Pinned environment: Verus **0.2026.11.02.8bf68ee**, rustc **1.99.1 (58cf8f9c3)**, vstd **0.0.0-2026-11-01-0251**, `default-features=false, features=[alloc]`. The cache copy is hash- and mtime-recorded in `evidence/vstd-cache-copy.json`; the final comparison is in `evidence/vstd-cache-after.json`. Cargo reports `Fresh vstd` in every verbose verification run; no vstd verification rebuild occurred. The dependency enables inflate's existing `split` base feature: it includes all production code and public-entry proofs, while omitting only the optional M2 witness leaves. Run 1 verified that dependency base locally (374 verified, 0 errors) before the PNG compilation failed; those obligations are not added to the PNG count. All outputs went into PNG's own target directory.

Validation on the final source tree: run **25**, `cargo test --all-targets -- --nocapture --test-threads=1`, passes. Its conformance output is **808 passed, 0 failed, 2 skipped** of the 810 records: the inherited ImageCrateCompat/P2 exception is still real, not 810 passes. Fault injection passes; the council tests report 6 passed and the inherited phase-2 vector-presence test ignored. Run **23** passes both source lints and their negative controls with both sealed guard hashes unchanged. No test file, policy vector, frozen specification or protected document was edited. This dispatch did not repeat the M1b differential corpus/probes, add a supported-policy claim, or replay proofs on i686.

Resume at the fixed-size ordering automaton and independent `MW` document model: model singleton sets independently of the executable bit mask, connect their representation, then add per-chunk values and APNG state with exact first errors and ghost payload ranges. Connect the existing verified reader stream to those ranges separately for Strict and the policy form. Only then migrate the logged public callers for A-PNG-2/A-PNG-7, L-WALK-FIRST and L-INFO-RANGE. Q6 is a question, not an authorised manifest correction.

## Historical M1b state (2026-11-19)

At the M1b checkpoint no Verus run had been made; the following records retain their original runtime/inspection scope.

M1b done, with one scoped exception (the two `ImageCrateCompat-0.25.10` records, P2, `QUESTIONS.md` Q3).

Correction, 2026-11-21 (E7): M1b was recorded as done with 808 of 810 records passing and 2 skipped. `PLAN.md:25` and `THEOREMS.md:264` required all 810 to pass, and no erratum or ruling authorised the exception when this section was written; Q3 was open. E7, approved by the owner on 2026-11-21, supplies that authority: the two ImageCrateCompat-0.25.10 records are gates of P2. M1b's status then stands as: done, every record but those two passing, those two never run.

| Gate (PLAN.md M1b) | Result |
|---|---|
| `spec-frozen/VECTORS.json` (599 Strict) | 599 pass |
| `limits-draft/VECTORS-CAPS.json` (13, both `pad_to` records included) | 13 pass |
| `policy-draft/VECTORS-POLICY.json` (198; 234 since the M1b-Q rulings' phase 2) | 196 pass, 2 skipped (ImageCrateCompat, P2), 0 fail; with 234 records: 232 pass, 2 skipped, 0 fail |
| Probe inputs vs `png_oracle.py` (Strict) and `policy_oracle.py` (RecommendedBeta) | 1,607 distinct inputs, 0 differences on each of six entries; run 3 after the M1b-Q rulings (`runs/probe-diff-3.log`): 1,621 distinct inputs, 0 differences on each |
| Source lint: cap numerals (`tools/lint_caps.sh --self-test`) | clean; controls pass |
| Source lint: allocation outside the guard (`tools/audit_alloc.sh --self-test`) | clean; call sites 1/1/1/1/1 + 1 empty; guard hashes OK |
| Leniency runner `verified` (`~/projects/leniency/png`) vs `png_oracle.py` | 10,000 harness inputs, 0 differences, both selectors |
| Allocation shape (`tests/fault_injection.rs`) | `Req` exact, each reservation failed in turn gives its `OutOfMemory` |
| `no_std` builds | x86_64, i686, `thumbv7m-none-eabi` library builds pass |

Council rulings, phase 1 (2026-11-20; section below). After the code changes: `cargo test --release` 808 pass and 2 skipped of the 810 records (unchanged: no recorded expectation depends on the rulings), `fault_injection` passes, `tests/m1bq_rulings.rs` 6 pass and 1 ignored (`m1bq_policy_vectors_present`, pending phase 2); `tools/lint_caps.sh --self-test` and `tools/audit_alloc.sh --self-test` clean, guard hashes OK; `thumbv7m-none-eabi` library build passes. Negative controls: with the old `image_status` arm the two Q1 tests fail, with the old fcTL handling the two Q2 tests fail. The probe row of the table predates the rulings and was not re-run: `policy_oracle.py` still reports `TruncatedImageData` for the Q1 class and splices the Q2 examples, so `png_verus` now differs from it on those inputs until phase 2 changes the oracle.

Council rulings, phase 2 (2026-11-20; no change to `src/`): `policy_oracle.py` applies both rulings and `VECTORS-POLICY.json` gained 36 records (198 → 234; `../policy-draft/DECISIONS.md` "Council M1b-Q rulings", phase 2). `cargo test --release`: 844 pass, 2 skipped of 846 records; `tests/m1bq_rulings.rs` 7 of 7, `m1bq_policy_vectors_present` no longer ignored. `probe_diff.py` run 3: 1,621 distinct inputs (1,607 + the 14 new vector inputs), 0 differences on each of the six entries; oracle accepts 451 Strict stills and 927 RecommendedBeta stills.

## Layout

- `src/limits.rs`: the six P1 caps, the only Rust that writes them (draft values from `../limits-draft/limits.py`, held out of Stage 1), and `caps_ok`.
- `src/policy.rs`: the 30-field record, `Profile` (`#[non_exhaustive]`: Strict, RecommendedBeta). The fifteen held-out RecommendedBeta rows are written once, in `RECOMMENDED_BETA`.
- `src/walk.rs`: P2–P8, P14.1 under a policy record; a fixed-size `State`, no chunk or frame list; returns `Doc` (IHDR, byte ranges of PLTE/tRNS/iCCP, offset of the first IDAT, acTL, `Info`) or `WalkFail::{Format, Fallback}` (R4).
- `src/reader.rs`: `IdatReader`, `FdatReader` (`inflate_verus::Segments` over re-walked chunks, framing only, no CRC re-check: since the council's M1b-Q2 ruling every fcTL a successful frames walk passed has a verified CRC), `next_fctl`.
- `src/image.rs`: `R(w,h)`, Adam7 passes, inflate into `Raw`, in-place unfiltering, P13 conversion, `Sink` (RGBA8, RGBA16 BE, APNG canvas with P14.4 OVER).
- `src/png.rs`: `Error` (62 names, inside `verus!`), `Info`/`Meta`, entry points, `Frames` (`try_new(b)` Strict, `try_new_with_policy(b, p)`, and the test-only `try_new_with_record` behind the `test-records` feature), ICC, the runtime request `Trace`.
- `src/alloc_guard/mod.rs`: byte-identical to every core (`add634bc…`); `sites.rs`: PNG's sites `Raw`, `Output`, `Saved`, `IccWindow`, `Icc`, `TryError`, `log_tied`, `try_empty` (D8's zero-element request). The plain code passes `Tracked::assume_new()` logs, as GIF's M1 did; M3–M6 replace them with the sealed log.
- `tests/conformance.rs` (810 records), `tests/fault_injection.rs`, `tests/m1bq_rulings.rs` (the council's M1b-Q rulings on inputs built in the test, expectations from the ruling text), `examples/png_probe.rs` (differential adapter), `tools/probe_diff.py`, `tools/lint_caps.sh`, `tools/audit_alloc.sh` (reuses `../../gif/tools/alloc_scan.py` in place).

## Walk first (L-WALK-FIRST, council obligation for M3; where M1b enforces it)

Every entry point completes the walk before its first reservation or inflate call, and no inflate call exists in `walk.rs`:

- Stills: `png.rs` `still_impl` calls `still_walk` (line 376) before `reserve_image` (378) and `IdatReader::new` (379); `decode_image` (`image.rs:337`) is the only `inflate_zlib_into` call for image data.
- Frames: `Frames::with_record` (behind `try_new` and `try_new_with_policy`) walks (521; on `Fallback` re-walks with APNG off and sets R4, 526) before `reserve_image` (536) and the default image's decode (537). fdAT data is inflated only in `try_next` (`FdatReader::new`, 644), only for a fcTL found by `next_fctl` (585), only after the constructor succeeded, and never in the R4 fallback (`FState::Single`, no fcTL is visited).
- A fcTL whose CRC does not verify is a fcTL that failed its checks (council ruling M1b-Q2, the clarification of L-WALK-FIRST in `../PLAN.md` M3). Under Strict the walk returns `CrcMismatch` at it. Under RecommendedBeta the frames walk raises the structural `CrcMismatch` at it (`walk.rs:434`), which `Static` turns into the R4 fallback, before any fdAT inflate call or frame `Raw` reservation; the fallback re-walk validates the rest of the file and decodes only the default image. So no entry inflates fdAT data of a file containing such a fcTL, and every fcTL at which `FdatReader` or `next_fctl` starts or stops a frame passed its CRC check in the walk; the readers no longer recompute it (policy form of L-REWALK, below).
- ICC: `icc_impl` calls `still_walk` (679) before `IccWindow` (688).

## Council rulings on the M1b questions (2026-11-20)

Unanimous, report M1BQ; full text in `../policy-draft/DECISIONS.md` "Council M1b-Q rulings"; resolutions in `QUESTIONS.md`.

- **Q1 (b).** `image_status` no longer renames `TrailingZlibData` (`src/image.rs`): a short image or frame stream followed by bytes after a matching Adler-32 is `TrailingZlibData` under every record with `IgnoreTail`, as under Strict. `inflate_verus` unchanged.
- **Q2 (c).** A bad-CRC fcTL in the frames constructor's walk is the APNG structural error `CrcMismatch` (R4 under RecommendedBeta); still decoding and the fallback's re-walk drop it (`src/walk.rs`, `src/reader.rs`).
- **Q5b (b).** `Frames::try_new(b)` (Strict) and `Frames::try_new_with_policy(b, p)`; `try_new(b)` is `try_new_with_policy(b, Profile::Strict)`, so errors and guard requests are identical. Callers updated: `tests/conformance.rs`, `tests/fault_injection.rs`, `examples/png_probe.rs`, `~/projects/leniency/png/verified-runner/src/main.rs`.
- **Policy L-REWALK obligation (M3).** Establish separately, for successful fdAT animation selection under every Strict/RecommendedBeta-valued record, that every fcTL in each frame's re-walk span passed CRC validation. The re-walk stops at the next fcTL or IEND and visits exactly the selected frame's fdAT payloads in order, without CRC recomputation to identify boundaries. The `Static` fallback selects no fdAT animation stream. The Strict lemma alone does not discharge this policy obligation.
- **`Still16::rgba16` (Q5a).** Big-endian bytes so that the shared, hash-pinned `alloc_guard` stays byte-identical across cores; no `u16` allocation site exists. Obligation: prove that the output byte length is `8·W·H` and that decoding adjacent byte pairs as big-endian yields exactly P13.3's sample sequence (T13 through `sample i = 256·bytes[2i] + bytes[2i+1]`, ERRATA E3). The `Output` allocation stays byte-counted and the shared guard unchanged.
- **L-INFO-RANGE (Q5c), an M3 sign-off gate.** For every input `b`, claimed profile and returned `Meta::Present((o, n))` in an `Info`: `o ≤ |b|` and `n ≤ |b| − o` (so `o + n ≤ |b|` without overflow), and `b[o .. o+n]` equals, without copying, the byte range that `MW_p(b)` assigns to that item. This ledger will say which part Verus checks and which rests on inspection or runtime evidence, and keeps both apart from the caller's precondition that it supplies the original input. Checked accessors are not required by this ruling; any accessor added later must be memory-safe for any supplied slice, and its metadata correctness additionally requires the original input.
- **RGBA16 policy evidence (Q5d).** `try_decode_still16_with_policy` is a provisional implementation of D16, not an oracle-validated or proved policy result: it is covered by no conformance record, no differential probe (the six-entry probe supplies no RecommendedBeta RGBA16 evidence) and no M1b claim. P1 credit or a supported-policy claim requires an independent `MS16_p` model and a `decode_still16` policy oracle in `policy_oracle.py` written from the D16 text, not transcribed from `image.rs`; the entry added as a seventh probe entry, comparing returned byte pairs as big-endian samples; R-still for the 16-bit pair; and RecommendedBeta 16-bit records covering R3 opaque-black substitution, palette and tRNS expansion, a 16-bit source whose low bytes are non-zero, and equality with Strict on Strict-accepted inputs.

## Commands and results

Environment: `PATH=/opt/cargo/bin:$PATH` (rustc 1.99.1, 58cf8f9c3), crate target dir `png_verus/target`, `-j2`, `--offline`.

```sh
cd /home/ws/projects/verified-decoders/png/png_verus
timeout 900 nice -n 10 cargo test --offline -j2 -- --nocapture        # conformance (808 pass, 2 skipped) + fault_injection
timeout 600 nice -n 10 cargo build --offline -j2 --release --example png_probe
timeout 3000 python3 -I tools/probe_diff.py --runner target/release/examples/png_probe --out runs/probe-diff-2.json
timeout 120 tools/lint_caps.sh --self-test
timeout 300 tools/audit_alloc.sh --self-test
timeout 600 cargo build --offline -j2 --lib --release --target thumbv7m-none-eabi    # also i686-unknown-linux-gnu
cd /home/ws/projects/leniency/png && ./build-verified.sh && timeout 7200 python3 -I check_verified.py --inputs 10000
PYTHONDONTWRITEBYTECODE=1 python3 -I tests/test_png.py PngTests.test_verified_agrees_with_strict
```

Run log (2026-11-19):

1. First build: compiles; `Segments` is implementable from plain Rust with `read` alone (the trait's spec items are erased outside Verus).
2. `cargo test --test conformance`: 599/599, 13/13, 196/198 + 2 skipped. Negative control (16 records with six expectations altered: an error name, an ICC length, one pixel, a frame's blend, an events list, a cap-record error): exactly those six fail.
3. `probe_diff.py` run 1 (`runs/probe-diff-1.log`): 1,607 inputs (vectors, `results.json` 748 records with the 14 large ones regenerated, held-out A and B, ICC probes), 0 differences on Strict still, still16, frames, icc and RecommendedBeta still, frames; oracle accepts 446 Strict stills, 919 RecommendedBeta stills.
4. Cap lint: first run flagged three comments spelling 2^31; reworded to `i32::MAX`; clean, 18 negative controls caught.
5. Allocation lint: test-only helpers returning `Vec` and a method named `push` flagged by design; replaced with fixed arrays and `record`; clean in both scanner modes.
6. `check_verified.py`: 300 inputs, then 10,000 (`runs/leniency-check-10000.log`): 0 differences for `png:verified` (frames) and `png:verified-still`; Strict accepts 939.
7. `tests/fault_injection.rs`: passes (still RGBA8/RGBA16 `[(Raw, R), (Output, 4N|8N)]`; walk error reserves nothing; frames `Saved` once at the first PREVIOUS frame `k > 0`, its failure returns `OutOfMemory` once and then `Ok(None)`; ICC `[(IccWindow, 32768), (Icc, m)]`, `m = 0` without an allocator call).
8. `probe_diff.py` run 2 after the refactor (`runs/probe-diff-2.log`): identical to run 1.

## Not done in M1b (by scope)

- ImageCrateCompat and GdkCompat (P2).
- `chunks(b, p)` with `ChunkStatus`, and `try_icc_profile_with_policy`, are not M1b gates and are absent from the crate (no stub, no `unimplemented!`); neither is cancelled (council ruling M1b-Q4). Each is implemented at P1 only after its model exists in `policy_oracle.py`: `chunks` after `MChunks_p` and T-CHUNKS under D15 (reportable fatal walk errors, in-bounds borrowed ranges, no guard allocation, no `Accepted` status for an unverified CRC), `try_icc_profile_with_policy` after `MI_p` under D14 (RecommendedBeta's `icc_errors`, ICC tail handling, `Absent | Discarded | Failed | Present`, structural and allocation errors, projection to the Strict ICC call). Both remain P1 deliverables whose policy contracts freeze at Stage 2. M1b is complete without them. Until then the recorded PNG-Q4 and PNG-Q13 capabilities are delivered only in part: `Info`'s three-valued `Meta` and the Strict `try_icc_profile` exist; text chunks, per-chunk status and `Icc::Discarded | Failed` do not, and integration must claim none of them.
- The leniency harness's other runners were not rebuilt (`../gif/build.sh` clones and builds glycin/image under `/tmp/claude-0`, which a restart cleared); the `verified` runner was checked against the Strict model, not re-voted against the incumbents. `~/projects/leniency` is not a git repository; the public copy `verified-decoders/leniency/` has no PNG adapter and was not edited (syncing is the coordinator's call, `SYNC-TO-REPO.md`).

## Resume point

M1b is complete; the next milestone is M3 (chunk walk proofs, `../PLAN.md`). To resume or re-check: run the command block above from a fresh shell (all scratch inputs regenerate under `/tmp/claude-0`). Q1, Q2, Q4 and Q5 are decided (council, 2026-11-20); phase 1 of applying them is done (see "State"). Phase 2 is done as well: the oracle, 234 policy records, `validate.py`, and `probe_diff.py` run 3 with 0 differences (see "Historical M1b state"). Open for the coordinator: Q3 (two compatibility records). Nothing is committed.


## M3 diagnostic stop after run 297 (2026-11-20; not a verified checkpoint)

Run 293 reported 1,292 verified and zero errors for the retained eighty generated category-(a) witnesses and fifteen category-(b) still projections. Its evidence packet and runtime/source controls have not been finalized. Run 294 attempted the sixteenth projection, `apng-bad/pixel-budget-exactly-2^30-then-zlib`, through the actual frames preparation and constructor; its projection proof exhausted resources and Verus aborted with stack overflow. The record remains incomplete. All category-(b) claims remain M3 projection only; final data outcome is an M4–M6 witness obligation, runtime-conformance-tested meanwhile.

Run 295 reported 1,303 verified and one error in the broad `first_control_sequence_error` helper for `apng-bad/seq-starts-at-1`. The current generator splits that helper into `first_sequence_actl_step`, `first_sequence_fctl_step`, and composition; these new bodies have not passed verification. Run 296 refused partial selectors under `cargo verus verify` before proof execution.

Run 297 used `cargo verus focus` with the same partial selectors and `--no-cheating`. Cargo unexpectedly redirected outputs into the PNG-owned `target/verus-partial` directory and compiled vstd there instead of reusing the copied cache. This violated the no-vstd-rebuild instruction; the worker did not anticipate focus's target-directory change. The final PNG invocation then refused `--verify-only-module` with `--no-cheating`. The worker stopped further verification after inspecting the log. No count or proof credit belongs to run 297; do not use its partial-cache artifacts for checkpoint evidence. No files under `inflate_verus/target` were changed by this command. No solver limits or trust annotations were changed, and no jobs remained running at the stop.

The audited status remains run 288: 105 of 115 category-(a) records and eight of sixteen category-(b) M3 projections. Run 293 supplies provisional verification evidence for seven more projections, not an audited checkpoint for current source. Ten category-(a) records and the exact-budget category-(b) record remain uncredited. The final copied-cache i686 replay is unattempted. No specification ambiguity was resolved, and M3 is not sign-off-ready. Resume requires coordinator review of run 297's cache-policy violation before further verifier work; the current 81-record category-(a) source includes the unverified split sequence helper.


## Host-vstd restoration and cached diagnostic replay (2026-11-21)

The authorized copy-only restoration copied twenty host-vstd files into the PNG-owned target. All twenty source hashes, sizes and mtimes matched before and after copying; the three original library-artifact pins also matched. No link, source-cache write, source-cache rebuild or solver-limit change was made. `runs/host-vstd-restoration-after-0325.json` records the checked files. Subsequent full-crate invocations report `Fresh vstd` with `RUST_MIN_STACK` absent; shell stack settings are recorded separately.

Cargo also replays run 325's cached diagnostic that rejects combining `--is-vstd` with `--no-cheating`. The cached output file is `/home/ws/projects/verified-decoders/png/png_verus/target/debug/.fingerprint/vstd-01822e92e4f44378/output-lib-vstd`, mtime **2026-11-21 00:59:04.791651637 UTC** (`mtime_ns = 1795222744791651637`), SHA256 `b81036bd89ab0bb6bb3a45bec1a803c0b77c1be49c792fa66dff2bdf95c5dd78`. The protected source cache has no corresponding output file. This unchanged 55-byte PNG-owned file explains the repeated diagnostic after `Fresh vstd`; the subsequent logs have no vstd `Checking`/`Compiling` invocation. The coordinator directed that the file remain in place. `evidence/vstd-cached-diagnostic-after-0325.json` binds its path, mtime, hash and bytes. This is cache-incident bookkeeping, not new proof credit or M3 sign-off.


## Checked three-cap public-error checkpoint (2026-11-21; host 332)

Host run 332 checks the exact public `TruncatedZlib` result for `ihdr/8192x8192-accepted-then-truncated-zlib`, `ihdr/67108864x1-accepted-then-truncated-zlib`, and `ihdr/1x67108864-accepted-then-truncated-zlib`. An actual Raw/Output reservation failure may instead return `OutOfMemory`; the existing sealed allocation-prefix contracts bind that exception. Each retained `witness_m3_projection::projection_ihdr_*_accepted_then_truncated_zlib` calls `png::try_decode_still` and checks that result. `evidence/public-error-verification-0332.json` lists each exact function, literal/symbolic model proof, input hash and run.

The checked chain now ties `Policy::inflate_options` to policy fields, maps inflate-model faults through `image_status`, `decode_exact`, `decode_image`, preparation and the actual still/public-entry path, and also checks default-image fault propagation through frame construction. This is an error-only result; it adds no success-pixel, filter/sample, compositor, disposal or SavedAt equation. Both budget records remain unproved and are absent from active generated witness modules. The prior 89 generated walk names, eight split-APNG cases and fifteen structural projections remain. No historical category label or canonical claim text was changed; the other twelve records await the coordinator's E6 application. This is not M3 sign-off or sign-off-ready.

Run 325 invalidated the PNG-owned vstd fingerprint by setting the tracked `RUST_MIN_STACK`; the authorized restoration and unchanged cached diagnostic are recorded above. Runs 326–328 stopped at visibility checks without proof queries. Run 329 tried both budget records with a 64 MiB main-thread stack, encountered symbolic-computation recursion and an unnamed-thread stack overflow, and produced no final primary count. Run 330 was terminated during front-end work after the coordinator pointed out that increasing only the main-thread limit cannot increase Rust worker stacks. Run 331 excluded both budgets and reported 1,451 verified with one failing function; run 332 supplied the missing imported window-cap fact and passed at 1,452/0. These are the three actual host proof attempts: 329, 331 and 332.

The installed Verus help exposes a worker count, not a worker-stack-size option; rustc's normal, codegen and unstable help exposes no compiler-worker-stack-size option. The stack-related rustc options describe generated code, not the compiler's own workers. No further shell-only budget retry was made. `evidence/error-propagation-attempts-0332.json` and `evidence/budget-thread-stack-stop-0331.json` bind the attempts and help outputs. A budget retry needs a checked proof decomposition that fits the existing worker stack or a separately authorized verifier-launch solution; the current work grants neither budget witness credit.

Required i686 run 333 also passes at **1,452 verified, zero errors**. Its primary invocation names `--target i686-unknown-linux-gnu` and the pinned `libvstd-a8222d889f5a22f0.rmeta` in the PNG-owned target. Its full 54-path source/hash inventory equals host run 332 exactly. All 281 original i686 cache source hashes, sizes and mtimes and all twenty restoration-source host-vstd files remained unchanged after replay; the three existing PNG-owned i686 artifacts still match the source pins and are not links. `evidence/i686-replay-0333.json` and `evidence/i686-cache-after-0333.json` bind those checks. This replay is verification evidence, not an i686 runtime-execution claim.

Native runtime/source-control run 334 passes on the same accepted proof source: 846 vector cases pass, none fail, and two policy-profile cases are skipped because those profiles are unimplemented. The fault-injection test and seven M1bQ ruling tests pass. Symbolic-cap, allocation-site, scanner and positive/negative mutation controls pass. No vstd compilation occurs. The ten original runtime input hashes and mtimes match run 324, and all 54 accepted proof-input hashes remain unchanged after the controls. `evidence/runtime-inputs-0334.json` binds the inputs; `evidence/error-propagation-checkpoint-0334.json` indexes the current component functions and both verification runs.

| Current requirement/component | State at host 332 / i686 333 |
|---|---|
| T2, L-CRC-TABLE, T6; walk/PreAlloc, transport/re-walk, Info, allocation-prefix/bounds/audit and weak T1/T11 components | Rechecked at their prior recorded component scope; the JSON index names each function and run |
| M3 frozen-record gate: the three named truncated-zlib cap records | Exact actual public error checked, modulo the actual reservation-failure exception; per-record functions appear in `public-error-verification-0332.json` |
| M3 frozen-record gate: the overflow and exact-budget records | Partial: both mandatory public-result witnesses remain unproved |
| Other twelve historically category-(b) records | Structural projections retained; this worker has not applied the proposed E6 deferral or changed category labels |
| Full success-data/pixels, compositor/disposal/SavedAt, complete iterator/work and later P1/P2 rows | Untouched; no new claims |

The separate E2 IDAT/fdAT/iCCP arguments retain their original split between checked contracts and explicit inspection/Rust-aliasing reasoning; no generic heap-effect theorem is added. Resume from the accepted 54-file source inventory, not the inactive budget candidates. M3 remains neither signed off nor sign-off-ready.

Final validation checks all **707 evidence hashes**, all 54 current/host/i686 proof-input hashes, and all 301 pinned host/i686 cache source-file hashes, sizes and mtimes after native controls. The unchanged run-325 cached diagnostic is included in that check. `evidence/cache-pins-after-0334.json` records the final cache comparison. No verifier, monitor or other job started by this worker remains running. No commit or push was made.


## Direct-launch control stop (2026-11-21; run 335)

The coordinator authorized a direct replay of Cargo's recorded primary PNG command, with `RUST_MIN_STACK` raised without invoking Cargo. `tools/direct_verify.py` replays the complete run-332/run-333 primary argv and recorded Cargo-driver argument environment, takes the shared verifier lock, retains `--no-cheating`, two threads and default solver/time limits, records the stack in RUNLOG, and checks source and vstd artifact hashes/mtimes before and after. It requires the host control to reproduce exactly 1,452 verified and zero errors.

**Control run 335 fails before producing a verification count.** Verus reports unsupported `vstd::seq::Seq`, `vstd::map::Map`, `vstd::set::Set`, `Option`, `Vec` and `Global` types. The direct launch did not load the required dependency specifications; it is not demonstrated equivalent to the Cargo path. Its `RUST_MIN_STACK` is 268,435,456 bytes (256 MiB). The exact primary argv, recorded driver environment, stack values and 55-path source inventory are in `evidence/direct-control-0335.json`; `evidence/direct-control-0335.log` preserves diagnostics. The launcher is experimental, not an accepted verifier entry point.

The required stop condition was obeyed: no further direct control or launcher repair was tried, neither budget candidate was activated, and zero budget attempts were made under this new authorization. All twelve checked source/copy vstd artifact hashes and mtimes remained unchanged, no Cargo/build script ran, and all original 54 proof-input hashes still match accepted host 332/i686 333. The added launcher is the only extra proof-inventory file. `evidence/direct-launch-stop-0335.json` records the stop. Both budget witnesses remain full M3 requirements and unproved; claim wording and category labels remain unchanged. Resume requires coordinator review of the missing direct-launch dependency context, not a budget attempt using this failed launcher.


## Direct-launch repair control (2026-11-21; run 339)

The coordinator authorized up to two more accepted-source controls and no worker commits. Cargo environment inspections 337/338 stopped the primary process immediately after exec, before proof work; inspection 336 found Cargo-Fresh PNG and invoked no verifier. The inspection captured six driver environment variable names with a literal leading ASCII space, including ` __VERUS_DRIVER_ARGS_FOR_png_verus-0.1.0-d81f5b1329ad` and the builtin-crate markers. The initial shell-style reconstruction dropped those spaces. Preserving the exact names restores dependency imports and builtin recognition. The parser did not stop on an absolute assignment value; its startswith check applied to the whole NAME=value token. The primary has no OUT_DIR. Both extern-adjacent .vir files exist. Recorded -C metadata and __CARGO_DEFAULT_LIB_METADATA values remain unchanged.

**Repaired direct control 339 reproduces 1,452 verified and zero errors**, on unchanged accepted Rust source, with RUST_MIN_STACK=268435456 bytes, full-crate scope, --no-cheating, default solver limits and two threads. Source and all twelve source/copy vstd artifact pins are unchanged. `evidence/direct-control-0339.json` binds the complete command, effective driver/Cargo context, environment-capture hash and source inventory; the corresponding log preserves the count. This is the first new direct control; the second was not needed. The coordinator may commit the repaired launcher and its captured input; this worker makes no further commits.

Budget attempt 340 is a direct full-crate run with both generated budget candidates active (ninety walk records, sixteen projections), RUST_MIN_STACK=268435456 bytes and unchanged solver/time limits. Until that run is accepted, the two generated witness modules are unverified candidates; accepted controls/checkpoints 339 and 332/333 cover the preceding eighty-nine/fifteen selection, not these new budget bodies. Generator completion flags grant no proof credit.

Attempt 340 completed with 2,310 verified and four default-rlimit failures, confined to the overflow/exact-budget compose functions and literal model wrappers; no native stack overflow occurred. Launch 341 stopped in the front end because four hide headers followed assertions. The coordinator explicitly ruled that this does not consume a proof attempt. The headers now precede executable/proof statements, and launch 342 is the second and final budget proof attempt, using eight-transition suffix composition and isolated literal facts, with the same 256 MiB worker-stack setting and unchanged solver/time limits. No claim depends on either failed run.


## Bounded direct-budget work ends without a budget checkpoint (2026-11-21; run 342)

The actual budget proof attempts are 340 and 342; 341 is front-end-only under the coordinator's explicit ruling. Run 340 reports **2,310 verified and four errors**, all default solver-resource failures:

- `witness_m3_walk_frozen::model_apng_bad_pixel_budget`
- `witness_m3_walk_frozen::split_apng_bad_pixel_budget_compose`
- `witness_m3_projection::model_apng_bad_pixel_budget_exactly_2_30_then_zlib`
- `witness_m3_projection::split_apng_bad_pixel_budget_exactly_2_30_then_zlib_compose`

Run 342 applies eight-transition suffix composition, checked position exports, opaque state descriptors and isolated literal facts, but Verus panics before producing a final count. The first error is generated ill-typed AIR referencing undeclared `fuel%png_verus!t%document_model.step.`. Its listed hidden states are exact-budget state_0 through state_8, localizing the context to `witness_m3_projection::split_apng_bad_pixel_budget_exactly_2_30_then_zlib_suffix_0`; the panic itself does not print an explicit current-function label. Worker/solver-channel panics follow. This is not a counterexample or a successful proof. No solver/time limits were raised, and no further attempt was made.

Both budget witnesses remain full M3 requirements and unproved. Because neither host budget attempt is clean, no direct i686 budget replay or final-source Cargo confirmation was invoked. The two unverified generated modules and experimental generators were removed from active source by restoring their exact accepted bytes; **all 55 current proof-input hashes now equal accepted direct control 339**. The original 54 inputs still equal accepted Cargo host 332/i686 333. The validated repaired launcher remains as the only extra tool. Handwritten decomposition generators are preserved under `runs/budget-decomposition-0342/`; no generated candidate tree is staged. `evidence/direct-budget-final-0342.json` records each failure and restoration. No scope or category text was reclassified, no new trust was added, and this worker made no further commit or push.

To reproduce direct control 339 in the recorded workspace with its pinned tools and cache artifacts, provision the ignored run inputs from tracked evidence before invoking the launcher: copy `evidence/proof-0332.log` to `runs/0332.log`, `evidence/proof-0333.log` to `runs/0333.log`, and `evidence/cargo-primary-environment-0338.json` to `runs/cargo-primary-environment-capture.json`; then run `python3 -I tools/direct_verify.py --target host --stack-mib 256 --expect-count 1452`. The recorded argv uses the original absolute workspace paths; relocation is not automatic. The coordinator, not this worker, may commit the launcher repair and evidence.

Final post-restoration checks validate all **730 evidence hashes**, the exact 55-input accepted direct-control inventory, the original 54-input Cargo host/i686 inventory, all 301 protected cache-source file hashes/sizes/mtimes, and all twelve vstd source/copy artifact pins. `evidence/direct-budget-cache-after-0342.json` records the cache comparison. No additional worker commit or push was made after the coordinator's instruction.

The two handwritten decomposition generators and exact selection arguments are also preserved as evidence inputs, with their hashes checked against run 342. No generated Rust candidate tree was included.

## Direct budget witnesses proved; Cargo freshness gate remains open (2026-11-21; runs 343–350)

On the first authorized proof attempt, removing `hide(m::step)` from the eight-step suffix lemmas avoided the cross-module opaque-fuel AIR panic. Direct host **run 343 verifies 2,350 obligations with zero errors**; direct copied-cache **i686 run 344 verifies the identical 2,350 with zero errors**. Both runs use the complete crate, `--no-cheating`, two threads, default solver/time limits and `RUST_MIN_STACK=268435456`. Their 55 proof-input hashes agree, and all twelve source/copy vstd artifact hash-and-mtime pins remain unchanged. The second authorized budget attempt was not needed.

The frozen `apng-bad/pixel-budget` record is discharged by `witness_m3_walk_frozen::model_apng_bad_pixel_budget`, `split_apng_bad_pixel_budget_compose`, `public_entry_apng_bad_pixel_budget` and `walk_apng_bad_pixel_budget`: the exact bytes produce independent `MWF_p` `PixelBudgetExceeded`, and the public constructor returns that format error before inflate, without an allocation exception. The frozen `apng-bad/pixel-budget-exactly-2^30-then-zlib` record is discharged by `witness_m3_projection::model_apng_bad_pixel_budget_exactly_2_30_then_zlib`, `split_apng_bad_pixel_budget_exactly_2_30_then_zlib_compose`, `public_preparation_apng_bad_pixel_budget_exactly_2_30_then_zlib` and `projection_apng_bad_pixel_budget_exactly_2_30_then_zlib`: the structural walk accepts the exact pixel limit, and the public constructor returns `Format(TruncatedZlib)` unless a reservation actually fails with `OutOfMemory`. The existing eighty-nine walk records, eight split APNG witnesses, fifteen projections and three truncated-zlib public witnesses remain selected. No claim or category wording was changed here.

**The mandatory Cargo confirmation remains open.** Runs 345–347 of `./verify.sh` stop before PNG verification: the first run's `RUST_MIN_STACK` change invalidates Cargo's PNG-owned vstd build-script fingerprint; after restoring the absent environment, Cargo still marks vstd dirty and rejects `--is-vstd` combined with `--no-cheating`. No run shows `Fresh vstd` together with 2,350/0. Cargo touched the PNG-owned 55-byte `output-lib-vstd` diagnostic during these failed invocations; this worker did not directly edit that file, rebuild vstd or touch `inflate_verus/target`. Its `.rmeta`, `.vir` and `.d` artifact pins still match both accepted direct replays. Do not treat the direct proof checkpoint as final Cargo sign-off until the cache/freshness gate is repaired without rebuilding vstd.

Release runtime tests pass in run 348; `tools/lint_caps.sh` passes in run 349 and `tools/audit_alloc.sh` passes in run 350. `evidence/direct-budget-host-0343.{json,log}`, `evidence/direct-budget-i686-0344.{json,log}`, `evidence/direct-budget-cargo-0345.{json,log}` through `-0347`, `evidence/direct-budget-control-0348.log` through `-0350.log`, and `evidence/direct-budget-final-0350.json` bind the runs, failures and unchanged source/artifact pins. The repaired generator is `evidence/budget-decomposition-generator-walk-0343.py`. No commit or push was made.

## M3 sign-off follow-up: replay bindings and E6 witness accounting (2026-11-21; runs 352–356)

The direct launcher now refuses a replay unless the run-332/333 command, PNG and inflate Cargo manifests, optional PNG lockfile, Verus/rustc versions, target-specific imported inflate `.rmeta`/`.rlib`/`.vir` files, and existing vstd source/copy pins match `evidence/direct-verify-bindings.json`. Host and i686 binding-only checks passed without running the verifier. A temporary pin copy with an incorrect PNG manifest hash exited 1 before any verifier run; `evidence/direct-bindings-pin-refusal.log` records the refusal. No real manifest or dependency artifact was edited.

The recorded sixteen-record `--names ... --split-budget` generator selection was regenerated: four public `TruncatedZlib` records are complete M3 witnesses, while the other twelve are M3 projections with complete witnesses due at M6 under E6. Only comments changed in the generated Rust source; `evidence/m3-projection-witness-inputs-e6.json` preserves the corrected metadata. Direct host run **352** and i686 run **353** each verified **2,350 obligations, zero errors** against identical 55-path source inventories, unchanged bindings, `--no-cheating`, default solver limits and 256 MiB process stack. Release tests **354**, cap lint **355** and allocation audit **356** exited zero. `RUNLOG.tsv` and `evidence/SHA256SUMS` index the retained logs and checkpoints. The two skipped ImageCrateCompat runtime records remain a separate blocking sign-off decision for the owner; this follow-up makes no M3 sign-off claim.

## M5 signed off by the owner (2026-11-23, at 7e3cf27)

The owner signed off M5 at `7e3cf27` and authorized starting M6. Astra's independent review signed off at the same commit (`png/REVIEW-ASTRA-M5-R4.md`) after three fix rounds: the public iterator carries the per-position canvas equation (T8/E6), the 35 M5 content witnesses assert frozen pixel/canvas content (projections, not complete until M6), the mutation-24 kill is against a committed contract, the proof map's Saved bound is `4WH ≤ MAX_OUTPUT ≤ MAX_BYTES`, and the row model (`MC`/`row_domain`) rejects every unreachable colour context, over-wire width and over-area width. Full host run 648 and i686 run 651 each verified 6,106/0 (`--no-cheating`, default solver limits, 256 MiB stacks); runtime 649 held E7 at 846/848 with exactly two ImageCrateCompat skips; control 650 passed 72 public-error calls; no trust shortcuts. Reviews committed at `e99216e`.

Open at M6 by design: the 35 M5 content witnesses and the 12 M3 witnesses moved under E6 become complete at M6; the historical mutation kills (24 at run 633, 25–30 and 32 at runs 597–603) are not fresh at this commit and the M6 mutation campaign (40 mutations plus the alloc-delta set) and CAPS-SYM still have to run.

## T12 reimplementation GATE 2: forward-cursor functional-correctness restructure (2026-12-04, run 876; not committed)

GATE 2 of the approved `m6-t12-aggregate/reimpl-scope/PLAN.md` restructure: the APNG fcTL selector now resumes at the carried data-reader chunk boundary instead of re-walking from the previous frame's data start. This gate is the functional-correctness restructure only; the amortized σ_n work bound (PLAN §3/§4) is GATE 3 and is not attempted here. Built on the uncommitted GATE 1 foundation (reader `boundary()`/`reader_next_frame`/`start_pos`/`next_pos`/`bytes`; `cursor_monotone`/`selector_disjoint`/`frame_start_offset`); builds on but does not revert the still-path T12 calibration in `work.rs`.

Changes (no frozen file touched; THEOREMS.md, ERRATA.md, REVIEW-*.md, spec/limits/policy-frozen, QUESTIONS.md all unchanged):
- `frame_state.rs`: `FrameState::wf`'s `Kind::Anim` cursor clause relaxed from `cursor == cursor_for(...)` to `next_frame(b,cursor) == Some(frames[index].control_offset) && cursor <= control_offset` (and `next_frame(b,cursor).is_none()` for the terminal index); `resume_state` takes the carried `boundary` and seeds `cursor:boundary`, requiring only that the boundary select the same next fcTL as the frame's data start; `FrameState::new`, `select_control`, `FrameJob::select` requires relaxed to the same predicate; `FrameJob::wf` reader branch exposes `reader.start_pos() == frame_start(frames[index])` and `reader.bytes() == b`; `storage_context` additionally exports `source_document`, `actl.is_some()`, `index < frame_count` and the `control_record`.
- `frame_transport_model.rs`: added `resume_cursor_wf`, discharging the resume cursor invariant where `result`/`linked`/`next_frame` are transparent, so the caller pays no fuel.
- `reader.rs`: `next_selected_fctl` requires relaxed to the `next_frame` predicate (kept `select_frame` for `valid_site`); `start_pos()`/`bytes()` exposed on `at`/`new_fdat`/`for_frame`; `start_pos_preserved` lemma (a drained reader keeps its start cursor and backing bytes).
- `png.rs`: `draw_selected` takes `out_boundary: &mut usize`, reads the drained reader's `boundary()` and carries its `next_frame` fact; `finish_job` builds the resume `FrameState` at that forward boundary for fdAT frames (reuse keeps the select-time template) and its `state == job.resume` ensure is projected to `state.index()`/`state.previous()`; `finish_iteration` matches; stale `hide(cursor_for)` removed (it caused an AIR undeclared-fuel panic once png no longer referenced `cursor_for`).
- `witness_frame.rs`: `select_frame`/`cursor_monotone` hint for the relaxed `next_selected_fctl` (cursor 33 is still `header_end`).

The seam the GATE 1 review flagged is resolved by exposing `reader.start_pos() == frame_start(frames[index])` and `reader.bytes() == b` in `FrameJob::wf`: after inflate, `start_pos_preserved` carries them across `decode_frame_image`, so `boundary()`'s `next_frame` equality composes with `linked` (via `resume_cursor_wf`) to `Some(frames[index+1].control_offset)`. No frozen `wf_p` (THEOREMS.md:143) or any other frozen text needed strengthening; `iterator_wf`/`strict_iterator_wf` were left as-is (the monotone-cursor/summed-selector facts belong to GATE 3's work accounting, which is not wired).

Deviation from PLAN §2/§6 (reuse case): for `index==0 && default_is_frame`, the forward boundary is NOT carried; `finish_job` keeps the select-time resume template (cursor = `frame_start(frames[0])`). Carrying the default-image `IdatReader`'s boundary (the headline counterexample) requires `next_frame(b, idat_first) == Some(frames[1].control_offset)`, a transport_model↔frame_transport_model connection that `closed_frame(Source::Idat)==true` does not supply (PLAN §6 open question). This is functionally correct (the template still lands on the right fcTL) but leaves frame 0's selector charge non-amortized; GATE 3 must either prove that cross-model lemma or absorb frame 0's charge into the `|b|` term. No `Frames.resume_cursor` field was added.

Direct HOST checkpoint run **876 verifies 7,415 obligations with 0 errors**, `--no-cheating`, no module filter, default 30M budget, 256 MiB stacks, wall_timeout 3600s, exact run-332 primary command, source/bindings/vstd pins all unchanged (accepted=True). Wall-time **3333.39s** — only ~267s (7.4%) under the 3600s positive-gate cap, a +45% increase over the ~2300s GATE-0 baseline (host run 867 2282.69s / i686 run 868 2309.17s). Because the host run does not clear the cap comfortably and i686 runs no faster than host, the i686 gate was NOT run: raising the cap or scoping to fit is an owner/compute decision. Evidence: `evidence/direct-gate2-host-0876.{json,log}`, resealed into `evidence/SHA256SUMS`; `RUNLOG.tsv` row 876. No commit or push was made.

## T12 reimplementation GATE 2: committed (2026-12-18, runs 878/879)

GATE 2 (the forward-cursor functional-correctness restructure recorded at run 876 above) is committed here after re-verification under the decoupled acceptance gate (commit 5897de2, which removed wall-time from acceptance). Direct full-PNG runs: HOST run 878 = 7,415 verified / 0 errors / accepted=True (1231.95s, --num-threads 8); i686 run 879 = 7,415 / 0 / accepted=True (1171.17s, --num-threads 8). Both --no-cheating, no module filter, default solver limits, 256 MiB stacks, exact run-332 (host) / run-333 (i686) primary commands, source/bindings/vstd pins unchanged. Zero proof holes added (no assume/admit/external_body) and no frozen file touched (THEOREMS.md, ERRATA.md, REVIEW-*.md, spec/limits/policy-frozen, QUESTIONS.md all unchanged). Evidence: evidence/direct-gate2-host-0878.json, evidence/direct-gate2-i686-0879.json, resealed into evidence/SHA256SUMS; RUNLOG rows 878/879. The run-876 "i686 not run / not committed / cap concern" note is superseded: the cap is no longer an acceptance term and i686 passes at run 879.

Frame 0's amortized selector charge remains GATE 3. The decision council ruled unanimously: decision 1 = option (a) (complete the frame-0 selector at construction), decision 2 = no frozen-text change (sealed report kept outside the repo). A follow-up deliberation, after an implementation attempt found the per-call numeric work bound must be built (not merely wired through iterator_wf), confirmed (a) stands and clarified GATE 3 can land internally via a capture-only handoff: the positional cursor is a refinement of wf_p, and the sigma_n bound is expressed as a per-call ghost work-delta postcondition rather than new invariant state; owner sign-off is triggered only by specific avoidable routes (a new Frames field, a work counter inside a wf_p-carrying predicate, a public try_next signature change, a second constructor pass, or fallback to option (b)). The phased implementation plan is parked outside the repo. RUNLOG row 880 is a NO-CREDIT GATE-3 dev probe (frame_transport_model module), not an acceptance run.

## T12 GATE 3 Slice 1: capture + seed handoff (2026-12-18, runs 889/890; committed 231484e)

Frame 0's selector now resumes at the successor captured during the single constructor walk, so frame 1's selector lands on fcTL1 with no IDAT re-walk and no second input pass. This is Slice 1 of GATE 3 only (capture + seed). The positional cost-bearing `wf` (Slice 2) and the σ_n numeric bound (Slice 3) are not attempted; the R1 bridge / R2 induction fallback proofs were not built.

Internal route, per the owner GO decision (no weakening to option (b)): the captured offset is cached in the per-frame cursor record as `frame_state::Kind::Anim::successor: usize`, not as a field on `Doc` or `Frames`. `FrameState::wf`'s Anim branch gains one conjunct, `index == 0 ==> frame_capture::successor_seeds(b, doc.frame_ranges@, successor)`. `successor_seeds(b, frames, successor)` is a predicate on the cached `successor`: it pins `successor` to `frames[1].control_offset` when a second frame exists, and otherwise requires only a cursor that selects no fcTL (the sole-frame branch is not unique — the index-0 constructor seeds `b.len()`, one such cursor). The conjunct enriches the re-walk-cursor component that `wf_p` (png/THEOREMS.md:143, T-ITER) already relates, a refinement rather than a new enumerated component. No frozen `wf_p` or any other frozen text was strengthened. `resume_state` builds index ≥ 1 states with a dummy `successor`, where the `index == 0` conjunct is vacuous; only `FrameState::new` builds the index-0 state, seeded from the captured value.

Proof support lives in a new sibling module `src/frame_capture.rs` (registered in `lib.rs`), so `frame_transport_model.rs` stays byte-identical. Its lemmas: `fctl_fixed_point` (a validated fcTL site is its own `next_frame`), `successor_bridge` (the captured successor selects the same fcTL as frame 0's data start), `step_frame_offsets` (one accepted frames-walk step preserves each existing frame's control offset and, on append, sets the new frame's offset to the stepped-from position), `capture_maintain` (packages the per-step capture-invariant case analysis), `done_frame_offsets` (the IEND accept keeps the frame sequence), and `seeds_terminal` (a sub-two-frame sequence is seeded by any terminal cursor).

The walk captures fcTL1 in `walk_work`'s existing loop using the concrete `state.apng.frames` counter (tied to `doc.frame_ranges@.len()` by `State::wf`): `*cap` starts at the terminal sentinel `b.len()` and becomes the chunk position when the step that appends the second frame runs. `cap: &mut usize` threads out through `walk_work → walk → walk::frames → callers::frames → prepare_image/prepare_image_work → with_trace → from_decoded → FrameState::new`; the still path, the dead `image_preparation_logged`, and `walk::still_work` pass a throwaway `cap`; the R4 APNG-off re-walk in `walk::frames` sets the terminal sentinel (its document carries no frames). Witness call sites (`frame_model`, `witness_frame`, `witness_m3_frozen`, `witness_m3_projection`) were updated mechanically for the new `callers::frames`/`FrameState::new` signatures; none of these is a frozen file (frozen set per SLICE1-SPEC: THEOREMS.md, ERRATA.md, REVIEW-*.md, spec/limits/policy-frozen, QUESTIONS.md).

Solver budget: the capture additions first pushed `walk_work`'s loop over the default rlimit. The fix hides `successor_seeds` inside `walk_work` so the predicate stays opaque across every loop-invariant pass, discharged only through `capture_maintain`'s folded ensures at the step and `done_frame_offsets` at the exit; the heavy case analysis runs in those lemmas' own queries. No rlimit was raised and no solver option on any existing proof was changed.

Gates (both `--num-threads 8`, 256 MiB stacks, default solver limits, no module filter): HOST run 889 = 7,421 verified / 0 errors / accepted=True (841.63s); i686 run 890 = 7,421 / 0 / accepted=True. Identical count cross-target. The count is 7,415 (GATE-2 baseline) + 6 new `frame_capture` items. source/bindings/vstd pins unchanged on both. Zero proof holes added (no `assume`/`admit`/`external_body`/`assume_specification`); no frozen file touched (`frame_transport_model.rs` byte-identical, confirmed by `git diff`). No owner STOP trigger was hit: the carrier is the cursor record (Anim), not independent or Doc/Frames state; `wf_p`'s meaning is refined, not changed; `try_next`'s public signature is unchanged; no second input pass. Evidence: `evidence/direct-gate3-slice1-host-0889.json`, `evidence/direct-gate3-slice1-i686-0890.json`, resealed into `evidence/SHA256SUMS`; RUNLOG rows 889/890. No commit or push was made.

## T12 GATE 3 Phase D: positional cost-bearing FrameState::wf (refinement) (2026-12-18, runs 894/896; not committed)

Frame 0's selector cursor is now seeded at the fcTL0 offset captured during the single constructor walk, so call 0's selector does O(1) work instead of walking `[header_end, fcTL0)`; and `FrameState::wf`'s Anim active-cursor clause is strengthened from the GATE-2 existential form to pin the exact active offset for frame 0. This is Phase D of GATE 3 only — the positional (cost-enabling) facts, MINUS any numeric charge. **The per-call σ_n numeric work bound is NOT machine-checked by this phase**; building the `core_steps` accounting through the iterator and proving `steps(call n) ≤ C_CALL·(Δ_n + …)` is Phase E. Phase D lands only the positional facts that will enable the Phase E bound (round4-fable:13, kimi:16).

Refinement, explicitly (council Q-B, unanimous: pinning the cursor is a refinement of the re-walk cursor `wf_p` (png/THEOREMS.md:143, T-ITER) names). `FrameState::wf`'s Anim active branch (`index < frame_ranges.len()`) gains one conjunct, `index == 0 ==> cursor == doc.frame_ranges@[0].control_offset`. The strengthened `wf` IMPLIES the old existential `wf`: `frame_capture::positional_refines_existential` shows that from `cursor == frames[0].control_offset` and `valid_site(frames[0])` (supplied by `result`), `fctl_fixed_point` re-derives `next_frame(b, cursor) == Some(frames[0].control_offset)` and `cursor ≤ frames[0].control_offset` is the equality — so the GATE-2 clauses remain as consequences (project-away test). The pin sits inside the active branch only, so the terminal branch (`next_frame(b, cursor).is_none()`) and the sub-one-frame / sole-frame cases are unchanged. Only `FrameState::new` builds an index-0 state; `resume_state` builds index ≥ 1 states where the `index == 0` conjunct is vacuous, so no resume path is required to achieve exact successor equality (which, per council astra:17, the boundary-carried resume template cannot in general satisfy). **No numeric charge** was added to `FrameState::wf`, `iterator_wf` or `strict_iterator_wf`, nor to any establisher/consumer re-proved here.

Frame-0 capture: `cap0: &mut usize` threads out beside Slice 1's `cap`, through `walk_work → walk → walk::frames → callers::frames → prepare_image/prepare_image_work → with_trace → from_decoded → FrameState::new`; the still path, `with_logged`, `still_impl_work`, `walk::still_work`, and `receiver_source_witness` pass a throwaway `cap0`; the R4 APNG-off re-walk sets the terminal sentinel `b.len()` (its document carries no frames). `walk_work` sets `*cap0` to the chunk position of the step that appends the FIRST frame (`frames_before == 0 && state.apng.frames == 1`), mirroring Slice 1's second-frame capture. `FrameState::new` takes `first: usize`, seeds `cursor = first`, and proves the pin (`fctl_fixed_point` on frame 0) and the old clauses; it no longer reads `frame_at(b, 8)`. Witness call sites (`frame_model`, `witness_frame`, `witness_m3_frozen` ×25, `witness_m3_projection`) were updated mechanically for the new `callers::frames`/`walk::frames`/`FrameState::new`/`from_decoded` signatures; none is a frozen file. (The M3 witness generators under `tools/` were not regenerated; the committed generated files were hand-edited, so a future regeneration would need the same `cap0` thread — recorded as an open item for the coordinator.)

Proof support in the sibling `src/frame_capture.rs` (so `frame_transport_model.rs` stays byte-identical): new `first_seeds` (pins `cap0` to `frames[0].control_offset`, else a terminal cursor), `positional_refines_existential` (the explicit refinement bridge above), `first_terminal` (sub-one-frame terminal seed), and `first_maintain` (per-step frame-0 capture-invariant case analysis). `first_seeds` is hidden across `walk_work`'s loop like Slice 1's `successor_seeds`, discharged only through `first_maintain` at the step and `first_terminal`/`done_frame_offsets` at the exit, so the loop's solver budget is unchanged. No rlimit was raised and no solver option on any existing proof was changed.

Establishers/consumers re-proved with the stronger invariant, no numeric charge added: `FrameState::new`, `FrameJob::select`/`wf`, `resume_state`, `measure_context`, `storage_context`, `canvas_context`, and the png.rs `source_wf`/`iterator_wf`/`strict_iterator_wf` invariants (the latter unfold `state.wf` only opaquely via `source_wf`; for post-advance index ≥ 1 states the new conjunct is vacuous).

Gates (both `--num-threads 8`, 256 MiB stacks, default solver limits, no module filter): HOST run 894 = 7,424 verified / 0 errors / accepted=True (1137.86s); i686 run 896 = 7,424 / 0 / accepted=True (1140.11s). Identical count cross-target; 7,421 (Slice-1 baseline) + 3 new `frame_capture` items. source/bindings/vstd pins unchanged on both (accepted=True incorporates the pin check). Zero proof holes added (no `assume`/`admit`/`external_body`/`assume_specification`, confirmed by `git diff`); no frozen file touched; `frame_transport_model.rs` byte-identical (confirmed by `git diff`); no `C_CALL`/`C_FIXED`/constant change (`work.rs` untouched). No owner STOP trigger was hit: the strengthened `wf` is a refinement of `wf_p` (implication proved, not asserted by analogy); no numeric charge in any `wf_p`-carrying predicate; the captured fcTL0 lives in the cursor record (seeded into the existing `Anim::cursor` field), not a new `Doc`/`Frames` field; `try_next`'s public signature is unchanged; no second input pass (capture rides the existing walk). Evidence: `evidence/direct-gate3-phaseD-host-0894.json`, `evidence/direct-gate3-phaseD-i686-0896.json`, sealed into `evidence/SHA256SUMS`; RUNLOG rows 894/896. No commit or push was made.

Phase E will still need, from this positional landing: (1) a `work::Work`-style `core_steps` counter threaded through `try_next → finish_job → draw_selected → decode_frame_image` and the selector `next_fctl`/`next_selected_fctl` (no such counter reaches the public iterator path today); (2) the per-call bound `steps(call n) ≤ C_CALL·(Δ_n + A_n + A_{n−1} + …)` proved across the success/error/fused/OOM/SavedAt paths, using the frame-0 pin (call 0's selector walk is now literally 0 because `cursor == control_offset[0]`) plus `cursor_monotone`/`selector_disjoint` for the fdAT gap walks; (3) the R3 disjointness charge of the prefix span `P = [header_end, fcTL0)` and gap span `G = [idat_stop, fcTL1)` to `steps(try_new)` with unchanged `C_CALL`/`C_FIXED`; (4) exposure of the summed σ_n bound through `iterator_wf`/`strict_iterator_wf`. Adding a numeric charge to any `wf_p`-carrying predicate, or a ghost/tracked parameter to public `try_next`, remains an owner decision (round4-fable:73, kimi:33) and was deliberately not taken here.

## T12 GATE 3 Phase E — step 1 of 3: numeric budget lemmas + R_n ≤ 9·A_n (2026-12-18, runs 898/899; not committed)

Astra's step 1 of the Phase-E capstone (round4-astra:13,19): the numeric budget
lemmas plus the coefficient result that keeps the per-call bound inside the
frozen constants. Landed as a new, self-contained sibling proof module
`src/frame_work_budget.rs` (nothing in the crate imports it, so it cannot perturb
any existing proof's triggers or rlimit — the run-880 hazard was an unused lemma
added *inside* `frame_transport_model.rs`; isolation avoids it). `frame_transport_model.rs`
is byte-identical (confirmed by `git diff`). The only other change is a two-line
module declaration in `lib.rs`.

**The R_n ≤ 9·A_n coefficient result (astra's single flagged STOP hazard).** New
lemmas, all machine-checked:
- `filter_rows_le_area(w,h,n)`: `filter_rows(w,h,n) ≤ area_prefix(w,h,n)` by
  induction — every nonempty Adam7 pass contributes `cols·rows ≥ rows` pixels, so
  the running filter-row count never exceeds the running pixel count.
- `scanlines_le_area(interlace,w,h)`: `scanlines(interlace,w,h) ≤ w·h` (plain: `h ≤
  w·h`; interlaced: `filter_rows ≤ area_prefix = w·h` via `layout::adam7_area`).
- `raw_le_9area(interlace,bits,w,h)`: `raw(interlace,bits,w,h) ≤ 9·(w·h)`, from
  `layout::raw_scanline_bound` (`raw ≤ 8·w·h + scanlines`) + `scanlines ≤ w·h`.
- `image_core_fits_ccall(before,after,…,z,segments,setup)`: the numeric budget
  lemma. From `work::image_bound`, the **core** step delta is
  `≤ C_IN·z + C_CALL·(w·h) + C_INFL_FIXED + setup` and the **segment** delta
  `≤ C_SEG·(segments+1)`. The `(C_OUT+100)=108`·raw core term collapses to
  `108·9·A = 972·A ≤ 1024·A = C_CALL·A` — fits with 52 steps/pixel to spare, so
  **no constant changes** (`C_CALL=1024`, `C_FIXED=65536`, `work.rs` untouched).

This discharges the arithmetic that astra warned could otherwise force a
`C_CALL`/`C_FIXED` bump (a STOP trigger); the bound rides the existing lemma
algebra, not an enlarged constant.

Gates (both `--num-threads 8`, 256 MiB stacks, default solver limits, no module
filter): HOST run 898 = 7,433 verified / 0 errors / accepted=True (1117.96s); i686
run 899 = 7,433 / 0 / accepted=True (1099.15s, `--expect-count 7433` matched).
Identical count cross-target; 7,424 (Phase-D baseline) + 9 new `frame_work_budget`
obligations. source/bindings/vstd pins unchanged on both (accepted=True incorporates
the pin check). Zero proof holes added (no `assume`/`admit`/`external_body`/
`assume_specification`, confirmed by `grep`); no frozen file touched (THEOREMS.md,
ERRATA.md, REVIEW-*.md, spec/limits/policy-frozen, QUESTIONS.md unchanged);
`frame_transport_model.rs` byte-identical; no `C_CALL`/`C_FIXED`/constant change.
No `rlimit` raise or solver-option change on any existing proof. No owner STOP
trigger was hit: these are pure spec/proof lemmas over `layout_model` and
`work::image_bound`; no numeric charge was added to any `wf_p`-carrying predicate
(`FrameState::wf`, `iterator_wf`, `strict_iterator_wf` untouched), no `try_next`
signature change, no second input pass, no new `Doc`/`Frames` field. Evidence:
`evidence/direct-gate3-phaseE-host-0898.json`, `evidence/direct-gate3-phaseE-i686-0899.json`,
sealed into `evidence/SHA256SUMS`; RUNLOG rows 898/899 (897 = NO-CREDIT dev probe).
No commit or push was made.

**This does NOT yet machine-check the T12 per-call numeric bound for iterator
calls.** Of astra's three steps, step 1 (budget lemmas + R_n ≤ 9·A_n) is landed
green; the selector-cost contracts of step 1, and steps 2–3, remain:
- Step 1 remainder: a step-cost contract on the exec selector `next_fctl`/
  `next_selected_fctl` (reader.rs:295). This needs a work observation on an exec
  function and was not landed additively here.
- Step 2 (measured transitions): the per-call work-delta **postcondition** on
  `try_next`. Per the unanimous council Q-B ruling (round4-fable:29, kimi:33,54,
  astra:11) this must be a two-state ghost observation using a **fresh `work::Work`
  per call** via the existing erased `last_work` mechanism (png.rs:1142,1572),
  summed OUTSIDE `wf_p` — NOT stored charge state in any `wf_p`-carrying predicate.
  Today the iterator path threads `IteratorActivity` (site-visit counts), not
  `work::Work` (core_steps); the counter must be threaded through `try_next →
  finish_job → draw_selected → decode_frame_image`, and `image_core_fits_ccall`
  consumed to bound each call. An open question records itself here: `last_work`
  currently carries `frame_activity::Work` (site counts), so recording a
  `work::Work` delta needs either a parallel ghost observation slot or a change to
  `CallWork`'s type — the design must stay inside "use the existing last_work
  mechanism / no new stored state" without a `wf_p` charge component.
- Step 3 (full composition): the σ_n sum by induction over the call sequence
  OUTSIDE `wf_p` (span disjointness via `cursor_monotone`/`selector_disjoint`), the
  R3 P/G constructor charge to `steps(try_new)`, and all paths (success/error/fused/
  OOM/SavedAt/disposal/save/normalization/allocation/constructor). `image_core_fits_ccall`
  is the per-image ingredient this composition needs.
Steps 2–3 are the cross-module exec-threading build the council called multi-session;
they were not attempted in this run to keep the tree green and bankable, per the
Phase-E spec's "STOP at the furthest GREEN checkpoint" instruction. No STOP-trigger
owner decision was reached or needed for step 1.

## T12 GATE 3 Phase E — step 1 follow-up: 972·A slack export + σ_n telescoping core (2026-12-18, runs 903/904; not committed)

Built on committed e918a8c. Adds the two per-call ingredients steps 2–3 need,
as additive pure-spec/proof lemmas in the same isolated sibling module
`src/frame_work_budget.rs` (still nothing imports it; `png.rs`,
`frame_transport_model.rs`, `work.rs` all byte-identical — confirmed by `git
diff`). The per-call exec postcondition itself (step 2) and its composition
(step 3) are NOT yet landed — see "What remains" below; this run deliberately
stopped at the furthest GREEN checkpoint rather than risk a red tree on the deep
`png.rs` iterator threading, per the Phase-E spec.

- **Tighter 972·A export (astra's slack guidance).** `image_core_fits_ccall`
  now also ensures the tighter `after.core_steps ≤ before.core_steps + C_IN·z +
  972·(w·h) + C_INFL_FIXED + setup` (52 steps/pixel below `C_CALL=1024`),
  alongside the rounded `C_CALL·(w·h)` form. Step 2/3 composition must stack any
  OTHER per-pixel cost (selector, normalization, disposal) on the 972·A term, not
  on the already-rounded 1024·A, so the per-call total still fits `C_CALL·A`.
- **σ_n summation core (step 3 math, outside wf_p).** `gap_sum(c,n)` sums the
  per-call advances of an abstract monotone cursor sequence `c`; `gap_sum_telescopes`
  proves the sum telescopes to `c[n] − c[0]`; `gap_sum_bounded` proves it lies in
  `[0, limit]` when `c` is monotone nondecreasing and `c[n] ≤ limit`. This is the
  "summation by span disjointness, not a stored potential" the council required
  (round4-fable:29): the selector cursors are monotone (frame_transport_model::
  `cursor_monotone`) and bounded by `|b|`, so the input-span contribution to σ_n
  telescopes to `≤ |b|` with no running counter. Abstract over `c: Seq<nat>`;
  step 2 supplies the concrete cursors.
  CORRECTION (Astra review of fc7119b): these cursor advances are NOT literally
  T12's `Δ_n`. `Δ_n` (THEOREMS.md:68) is frame `n`'s fcTL-to-next-fcTL/IEND span,
  and is 0 for an IDAT-based frame 0 and a static image; a selector cursor still
  advances a positive amount across that boundary, and the cursor telescope has no
  final IEND endpoint. `gap_sum` is correct and reusable as the input-span bound
  (`≤ |b|`); step 3's composition must relate each cursor difference to its `Δ_n`
  charge (repeating the boundary for zero-charge calls and supplying the IEND
  endpoint), not assume cursor-span `== Δ_n`.
- Also fixed the `raw_le_9area` doc comment ("pre-inflate" → "inflated,
  pre-unfilter scanline bytes"; they are decompressed scanline bytes, not the
  compressed input `z`). Comment only; no proof affected.

Gates (both `--num-threads 8`, 256 MiB stacks, default solver limits, no module
filter): HOST run 903 = 7,436 verified / 0 errors / accepted=True; i686 run 904 =
7,436 / 0 / accepted=True (`--expect-count 7436` matched). Identical cross-target;
7,424 (Phase-D baseline) + 12 `frame_work_budget` obligations. Pins unchanged on
both. Zero proof holes (no `assume`/`admit`/`external_body`/`assume_specification`);
no frozen file touched; no `C_CALL`/`C_FIXED`/constant change; no `rlimit`/solver-
option change on any existing proof; module isolation preserved. Evidence:
`evidence/direct-gate3-phaseE-step3math-host-0903.json`,
`evidence/direct-gate3-phaseE-step3math-i686-0904.json`, sealed into
`evidence/SHA256SUMS`; RUNLOG rows 903/904 (900–902 = NO-CREDIT dev probes).
No commit or push.

**What remains — steps 2 and 3 are NOT yet machine-checked. The T12 per-call
numeric bound for iterator calls is NOT claimed.**
- **Step 2 (the per-call postcondition on `try_next`).** Design settled, build
  not landed. Thread a FRESH `work::Work` through the iterator decode path:
  `decode_frame_image` must call `decode_image_work` (not the counter-discarding
  `decode_image`) and expose `work::image_bound`; thread the `&mut work::Work`
  (or a `Ghost<work::Work>` return) up through `draw_selected`, `finish_job`,
  `selected_logged`, `terminal_logged`, `next_logged`; in `try_next` create the
  fresh `work::Work` locally (public exec signature unchanged) and record its
  final core/seg delta into NEW parallel GHOST fields on `Frames` (e.g.
  `last_call_core/last_call_seg: Ghost<nat>`), modelled on the existing
  `last_work` observation and — confirmed here — OUTSIDE `iterator_wf`/
  `strict_iterator_wf`/`FrameState::wf`. Add a `try_next` ensures bounding that
  delta by the canonical T12 per-call form (THEOREMS.md:123)
  `C_CALL·(Δ_n + A_n + A_{n−1} + N·[SavedAt_p(b) = Some(n)])` with `A_n = 0` for a
  frame not reached and `A_{−1} = 0` (a fused call costs 0) — NO per-call additive
  constant (the one-time `C_FIXED` is charged to `try_new`, not per call; a per-call
  `+ fixed` is unsound because arbitrarily many fused calls could never sum to the
  single `C_FIXED`), using `image_core_fits_ccall` (972·A core form) for the image
  core and the reader's `core_steps()`/`seg_steps()` (already instrumented) for the
  selector span. Per-term charging: frame `n`'s inflate → `Δ_n` (compressed bytes in
  its span) and `A_n` (`R_n ≤ 9·A_n`); unfilter+convert → `A_n`; frame `n−1`'s
  disposal+restore → `A_{n−1}`; the `Saved` zero-fill (`4·N` elements) → the `N`
  term of the SavedAt call. Prove on every path (success/error/fused/OOM/SavedAt/
  disposal/save/normalization/allocation/constructor). This re-verifies the whole
  `png.rs` iterator and is the cross-module multi-session build the council
  flagged; it was not attempted here to keep the tree green. No owner STOP trigger
  was reached: the parallel ghost observation avoids both stored exec state inside
  a wf_p predicate and a public `try_next` signature change.
- **Step 3 (composition + σ_n sum).** With step 2 in place: the R3 P/G
  constructor charge (P=[header_end,fcTL0), G=[idat_stop,fcTL1)) to
  `steps(try_new)` with unchanged `C_CALL`/`C_FIXED`, and the σ_n sum over the
  call sequence outside wf_p. The input-span half of that sum is now reduced to
  `gap_sum_bounded` (telescoping of the monotone cursor); the per-frame pixel
  half sums the 972·A terms. Both ingredients landed; wiring them to the
  per-call postcondition is the remaining work.

## M6 T12 GATE 3 Phase E — step-2 plumbing landed (2026-12-18)

**The numeric work counter is now threaded through the whole `png.rs`
iterator decode path, with NO new ensures yet — a bankable both-target-green
checkpoint on its own.** Full host **907** and i686 **908** each verify **7,436
goals, zero errors**, `accepted=True`, against baseline `fc7119b`. The verified
count is **unchanged** from the baseline (7,436): pure state/ghost threading adds
no proof obligation, exactly as the plan predicted, so this isolates the
plumbing from any new bound. Host wall **1,250s**, i686 **1,205s**, `--num-threads
8`, 256 MiB stacks, default solver limits, pins unchanged. Evidence
`evidence/direct-gate3-phaseE-step2plumbing-host-0907.json` and
`-i686-0908.json`, sealed into `evidence/SHA256SUMS`; RUNLOG rows 907/908 (906 =
NO-CREDIT `--verify-module png` dev probe). No commit or push.

What the plumbing changed, all in `png.rs`:
- `decode_frame_image` now calls `image::decode_image_work` instead of the
  counter-discarding `decode_image`, so `work::image_bound` is exposed on the
  frame decode (the constructor's default-image decode at `with_trace` still
  uses `decode_image` — that is the `try_new` P-charge, untouched here).
- A FRESH `work::Work` is created per call inside `next_logged` (one per
  `try_next`), threaded by `&mut` down `terminal_logged`/`selected_logged` →
  `completed_selected` → `finish_iteration` → `finish_job` → `draw_selected` →
  `decode_frame_image`. **Public `try_next` exec signature is unchanged** (its
  body is still `self.next_logged()`); `next_logged`'s signature is unchanged
  too (the fresh counter is a local, like the existing `frame_activity::Trace`).
- Two new `Ghost<nat>` fields on `Frames`, `last_call_core`/`last_call_seg`,
  record the call's core/segment step delta at the five existing `last_work`
  record sites (selected OOM, completed format-error, completed success,
  terminal single, terminal done). They are modelled on `last_work`: neither
  `iterator_wf`, `strict_iterator_wf` nor `FrameState::wf` references them, and
  `work_preserves` does not mention them, so they sit OUTSIDE every wf_p
  predicate — confirmed by both-target green. No owner STOP trigger reached.

No per-call ensures were added, so the **T12 per-call numeric bound is still NOT
claimed**. Corrected target for the step-2 ensures (adversarial review,
2026-12-18; THEOREMS.md:123): `steps(call n) ≤ C_CALL·(Δ_n + A_n + A_{n−1} +
N·[SavedAt_p(b)=Some(n)])`, A_n=0 for a frame not reached, A_{−1}=0, **no
per-call additive constant** (C_FIXED is charged to `try_new` only). A
comment-only fix in `frame_work_budget.rs` relabels the σ_n cursor spans as
selector cursor advances (not literally Δ_n) with the Δ_n relation deferred to
the step-3 composition; lemma statements and proofs are byte-identical.
`frame_transport_model.rs` is byte-identical. Zero proof holes, zero frozen-text
edits, no constant change, no second input pass.

## M6 T12 GATE 3 Phase E — step-2 terminal/fused paths proved zero (2026-12-18)

**The first per-call work-delta ensures landed: the fused, end and single-still
return paths of `try_next` carry a machine-checked `last_call_core = 0 ∧
last_call_seg = 0`** — the correct T12 value for a call that decodes no frame
(A_n = A_{−1} = 0, Δ_n = 0, no SavedAt zero-fill). Full host **910** and i686
**911** each verify **7,436 goals, zero errors**, `accepted=True`, count
unchanged (adding ensures conjuncts to existing items adds no verified item).
Host wall **1,103s**, i686 **1,113s**. Evidence
`evidence/direct-gate3-phaseE-step2fused-{host-0910,i686-0911}.json`, sealed into
`evidence/SHA256SUMS`; RUNLOG rows 910/911 (909 = NO-CREDIT probe). No commit.

The bound rides a postcondition beside wf_p, not stored state: `terminal_logged`
gains `requires old(work).core_steps@ == 0 ∧ old(work).seg_steps@ == 0` (the
fresh per-call counter, supplied by `next_logged`) and `ensures
final(self).last_call_core() == 0 ∧ final(self).last_call_seg() == 0` — provable
because no terminal path advances the counter (the still frame was decoded at
`try_new`, charged there, not per call). `next_logged` and the public `try_next`
then export `matches!(r,Ok(None)) ⇒ 0` and `old(self).is_done() ⇒ 0`; the Frame
arm discharges both vacuously (`selected_logged` never returns `Ok(None)`, and
`begin_source_observed` routes a done receiver to `Step::Done`). Public
`try_next` signature unchanged; the new conjuncts sit beside the existing
`idle(last_work())` observation, outside every wf_p predicate.

**Still NOT claimed — the T12 per-call numeric bound.** Of step 2's paths, only
the zero-cost returns (fused / end / single-still) are proved. The decode paths
remain: success (the real `C_CALL·(Δ_n + A_n + A_{n−1})` bound via
`image_core_fits_ccall`'s 972·A core and the selector `core_steps/seg_steps`
spans), format error, OOM/SavedAt (the `N` zero-fill term), and the
disposal/save/normalization accounting. Those re-verify the full `try_next`
success contract and are the deep cross-module build the council flagged;
deferred to a later session. Step 3 (P/G `try_new` charge and the σ_n sum wired
to `gap_sum_bounded`) is unstarted.

## M6 T12 GATE 3 Phase E — step-2 OOM/SavedAt path proved zero (2026-12-18)

**The per-call work-delta ensures now also covers the OutOfMemory (SavedAt) return
path of `try_next` with a machine-checked `last_call_core = 0 ∧ last_call_seg =
0`.** When the `Saved` reservation at call `SavedAt_p(b) = Some(n)` fails,
`ensure_saved` returns `OutOfMemory` before any decode, so the fresh per-call
`work` counter is never advanced — the recorded delta is 0, trivially below
`C_CALL·(Δ_n + A_n + A_{n−1} + N·[SavedAt_p(b)=Some(n)])`. (The `N` zero-fill term
is reached only on the *success* SavedAt call that actually allocates and fills
the buffer; a failed reservation does no fill, so zero is the correct value here,
not `N`.) Full host **915** and i686 **916** each verify **7,436 goals, zero
errors**, `accepted=True`, count unchanged. Host wall **1,128s**, i686 **1,104s**.
Evidence `evidence/direct-gate3-phaseE-step2oom-{host-0915,i686-0916}.json`, sealed
into `evidence/SHA256SUMS`; RUNLOG rows 915/916 (913 bad-module-name probe and 914
NO-CREDIT `--verify-module png` probe precede them). No commit.

Mechanics: `selected_logged` gains `requires old(work).core_steps@ == 0 ∧
old(work).seg_steps@ == 0` (the same fresh-counter precondition `terminal_logged`
already carries, supplied by `next_logged`) and `ensures matches!(r,Err(OutOfMemory
(_))) ⇒ last_call_core() == 0 ∧ last_call_seg() == 0`. Nothing between function
entry and the OOM record site touches `work` (`ensure_saved` takes no counter), so
the counter still reads its 0 entry value. `completed_selected` gains `ensures
r.is_err() ⇒ matches!(r,Err(Format(_)))` (true because its only error comes from
`finish_iteration`, whose errors are format faults); that lets `selected_logged`
discharge the OOM-zero conjunct vacuously on the completed branch (where the work
is non-zero but the result is never OOM). `next_logged` and the public `try_next`
then export `matches!(r,Err(OutOfMemory(_))) ⇒ 0`. Public `try_next` signature
unchanged; the new conjunct sits beside the existing `idle(last_work())`
observation and the fused/end/single zero conjuncts, outside every wf_p predicate
(`iterator_wf`/`strict_iterator_wf`/`FrameState::wf` reference none of
`last_work`/`last_call_core`/`last_call_seg`).

**Still NOT claimed — the T12 per-call numeric bound.** Of step 2's paths, the
zero-cost returns are now all proved (fused / end / single-still, and OOM/SavedAt).
The remaining paths all run the frame decoder and carry a non-zero counter:
success (the real `C_CALL·(Δ_n + A_n + A_{n−1})` bound via `image_core_fits_ccall`'s
972·A core and the selector `core_steps/seg_steps` spans) and format error.
Honest scoping note for the next session: in this iterator the numeric `work`
counter is advanced **only** inside `decode_frame_image → image::decode_image_work`;
`dispose_and_save`, `ensure_saved`'s `Saved` fill and `normalize_reused` record
only into the `activity` ghost trace, not `work`, so the per-call delta reduces to
`image_bound`'s `C_IN·z + (C_OUT+100)·raw + C_INFL_FIXED + 128` core and
`C_SEG·(seg_count+1)` segment deltas (or 0 on the frame-0 reuse path). Closing the
success path therefore needs (a) a `Δ_n` spec and the cross-module relations
`z = src.concat().len() ≤ Δ_n` and `seg_count() ≤ Δ_n/12` (L-SEG-PNG; the
frame-span machinery in `frame_transport_model` has `frame_start`/`next_frame`/
`cursor_monotone`/`selector_disjoint` but no `Δ_n`/`z`-span relation yet), (b)
`A_n = w·h` with `raw ≤ 9·A_n` from `frame_work_budget::raw_le_9area`, and (c) the
fcTL-33-byte absorption arithmetic for `C_INFL_FIXED + 128 + C_SEG`. That is the
deep cross-module build the council flagged; deferred. Step 3 (P/G `try_new` charge
and the σ_n sum wired to `gap_sum_bounded`) remains unstarted.

### T12 GATE 3 Phase E step-2 cross-module machinery (host run 918 / i686 run 919, both 7447/0, accepted=True)

HEAD `b1108c3`. Built the cross-module machinery the previous entry flagged as the
deferred gap (points (a) and (c)), all additive in the isolated sibling
`src/frame_work_budget.rs` (nothing imports it; `frame_transport_model.rs`
byte-identical; no other file touched). Both targets green, pins and solver
limits unchanged, source/bindings unchanged across each run. Evidence
`direct-gate3-phaseE-step2machinery-{host-0918,i686-0919}.json` sealed in
`SHA256SUMS`. New lemmas:

- `per_call_image_fits` — the per-call composition lemma. From one image decode's
  `work::image_bound(before, after, z, raw(interlace,bits,w,h), segments, 128)`
  (exactly what `image::decode_image_work` exports) plus the three span
  hypotheses `z ≤ Δ`, `12·segments ≤ Δ`, `Δ ≥ 38`, it proves
  `after.steps() ≤ before.steps() + C_CALL·(Δ + w·h)` — the canonical frozen
  per-call budget with `A = w·h`. Pure Work algebra over `image_core_fits_ccall`
  (972·A core) and `raw_le_9area`; all terms are constant·variable (linear once
  `a = w·h` is abstracted). This is the lemma step 2's success-path ensures plugs
  the reader facts into; `C_CALL = 1024` unchanged.
- `fixed_absorbed` — point (c), the absorption arithmetic. Proves
  `(C_CALL − C_IN − C_SEG)·38 ≥ C_INFL_FIXED + 128 + C_SEG` (concretely
  `511·38 = 19418 ≥ 4225`): the per-call fixed work carries NO per-call additive
  constant because the slack in Δ's coefficient covers it once Δ holds the
  38-byte fcTL chunk. (The frozen THEOREMS.md:123 arithmetic cites 33 bytes of
  signature+IHDR / a 38-byte fcTL chunk and 16000; 38 is the fcTL-chunk form for
  a frame call and is the tighter, correct bound here.)
- `reader_stop` / `reader_stop_bounds` / `reader_span` — point (a), the Δ_n span
  spec over the model reader. `reader_stop(b, p, fdat)` is the position where the
  frame data reader halts (first non-in-frame chunk: next fcTL, IEND, or framing
  error); `reader_span` proves BOTH `reader_bytes(b,p,fdat).len() ≤ reader_stop − p`
  and `12·reader_count(b,p,fdat) ≤ reader_stop − p` — the TIGHT frame-span bounds
  (not the loose tail `|b| − p` of `model::reader_shape`), so adjacent frame spans
  stay disjoint for the step-3 `Σ Δ_n ≤ |b|`.
  CORRECTION (Astra review of 84e2a17): `reader_stop − frame_start` is the DATA
  span, NOT the charged Δ_n. THEOREMS.md:68 anchors Δ_n at the fcTL chunk, so the
  charged span is `Δ_n = reader_stop − control_offset = 38 + (reader_stop −
  frame_start)` (frame_start = control_offset + 38, the fcTL chunk). The witness
  (witness_frame.rs:141: fcTL@65, data@103, IEND@131) has a 28-byte data span but a
  66-byte charged span. The wiring MUST instantiate `Δ_n := reader_stop −
  control_offset`, not the data span: the data span can be < 38 and would make
  per_call_image_fits's `Δ ≥ 38` hypothesis unsatisfiable, whereas the charged span
  is ≥ 38 always (data span ≥ 0) and gives exact step-3 disjointness (frame n's
  charged span ends at frame n+1's fcTL). The bounds still hold by widening
  (`z ≤ data span ≤ Δ_n`, `12·seg_count ≤ data span ≤ Δ_n`), so no proof change —
  the label was wrong, not the lemma. This supplies `z = concat().len() ≤ Δ_n` and
  `12·seg_count() ≤ Δ_n` for `per_call_image_fits`.

**NOT yet wired, NOT claimed.** The machinery is bankable but still disconnected
from `try_next`: the iterator's `try_next` ensures carries only the zero-work
conjuncts (Ok(None)/is_done/OOM) from the prior entries; the success and
format-error paths do not yet carry the non-zero per-call bound. The remaining
step-2 wiring is (i) forward `image_bound` from `decode_image_work` up the decode
chain (`decode_frame_image → draw_selected → finish_job → finish_iteration →
completed_selected → selected_logged → next_logged → try_next`, re-verifying the
heavy spinoff_prover functions), (ii) connect `reader_stop(b, frame_start(frame_n))`
to the iterator's frame via `frame_transport_model::next_frame`/`frame_start_offset`
(the 38-byte fcTL gives `Δ_n ≥ 38`), and (iii) record `last_call_core/seg` and
discharge `per_call_image_fits` on the success branch, the format-error path up to
the fault point. Step 3 (P/G `try_new` charge; σ_n sum via `gap_sum_bounded` with
the cursor-vs-Δ_n caveat) still unstarted. The T12 per-call numeric bound is NOT
machine-checked for iterator calls — only this composition/span machinery is.
Canvas work (disposal/restore/zero-fill) remains folded as slack: it is recorded
only into the `activity` ghost trace, not the `work` counter, so the proved
per-call delta is `image_bound`'s core+seg alone (the canonical `A_{n−1}` and `N`
terms are not separately charged). Ghost fields `last_call_core`/`last_call_seg`
stay outside every wf_p predicate. Zero proof holes, zero frozen-text edits, no
constant change, no public `try_next` signature change, no second input pass, no
new concrete Doc/Frames field.

### T12 GATE 3 Phase E step-2 wiring rung 1 — `decode_frame_image` re-exports `work::image_bound` (host run 922 / i686 run 923, both 7447/0, accepted=True)

First rung of the deferred step-2 wiring: the single `decode_image_work` call
inside `decode_frame_image` (png.rs) now forwards its numeric work delta to
`decode_frame_image`'s own postcondition, as the conjunct
`work::image_bound(*old(work), *final(work), old(src).concat().len(),
raw(interlace, bits, w, h), old(src).seg_count(), 128)`. The call site already
threaded a fresh `work: &mut Work` and already called `decode_image_work` (prior
plumbing commit); this adds the ensures that makes the delta visible to callers —
the obligation three prior workers deferred. It follows directly from
`decode_image_work`'s identical ensures (`old(src)` in `decode_frame_image` is the
`old(src)` of the single inner call), so no new proof work beyond the re-export.

Comment-only fix to frame_work_budget.rs:274 (module `frame_work_budget`, folded
into this gate): the doc comment on `reader_span` now states that `reader_span`
bounds the DATA span `reader_stop − p` (p = frame_start), while the CHARGED
per-call span is the fcTL-anchored `Δ_n = reader_stop − control_offset = 38 +
(reader_stop − p)`, which is ≥ 38 always. The lemma's statement and proof are
unchanged; only the label was corrected.

Confirmed in-proof: `work` advances only via `decode_image_work` (the sole `work`
mutation on the chain; `normalize_reused`/dispose/restore/zero-fill take no `work`
argument), so the per-call delta is `image_bound`'s core+seg alone. Canvas work
(disposal/restore/zero-fill) stays folded as slack, recorded only into the
`activity` ghost trace. Ghost fields `last_call_core`/`last_call_seg` remain
outside every wf_p predicate. frame_transport_model.rs byte-identical. Zero proof
holes, zero frozen-text edits, no constant change, no public `try_next` signature
change, no second input pass, no new concrete Doc/Frames field, no rlimit/solver
change.

**NOT yet wired to `try_next`; the T12 per-call numeric bound is NOT
machine-checked for iterator calls.** `image_bound` now reaches
`decode_frame_image` but stops there. The remaining step-2 wiring:
(i) forward the delta up `draw_selected → finish_job → finish_iteration →
completed_selected → selected_logged → next_logged → try_next` (each a heavy
spinoff_prover function). On the reuse branch (`job.reader.is_none()`, frame 0
default) `work` is unchanged, so the numeric inequality
`final(work).steps() ≤ old(work).steps() + C_CALL·(Δ_n + A_n)` holds trivially
(RHS ≥ 0); on the decode branch it needs `per_call_image_fits`.
(ii) discharge `per_call_image_fits` in `draw_selected` (the only scope where the
frame reader `src` is live), with `Δ_n := reader_stop(b, frame_start, true) −
control_offset`. The bridges this needs, none yet proved:
`src.concat() == reader_bytes(b, frame_start, true)` and
`src.seg_count() == reader_count(b, frame_start, true)` — provable from the reader
module's `state_wf` (closed) given the reader is a true-fdat frame reader, so it
needs a new exported reader lemma plus `fdat == true` carried (reader's
`for_frame`→`new_fdat` sets it; `FrameJob::wf` does not yet record it);
`frame_start == control_offset + 38` (`frame_transport_model::frame_start_offset`,
needs `valid_site`, available via `source_wf`→`result`); then `reader_span` gives
`z ≤ reader_stop − frame_start = Δ_n − 38 ≤ Δ_n` and
`12·seg_count ≤ Δ_n − 38 ≤ Δ_n`, with `Δ_n ≥ 38`.
(iii) record and relate at the success + format-error recording sites
(`completed_selected`, the `Err(Format)` branch) so `last_call_core +
last_call_seg = work.steps() ≤ C_CALL·(Δ_n + A_n)` lands in `next_logged`/
`try_next`'s ensures beside the existing zero-work conjuncts.
Step 3 (R3 P/G `try_new` charge; σ_n sum via `gap_sum_bounded` with the
cursor-vs-Δ_n caveat) remains unstarted.

## M6 T12 GATE 3 Phase E — step-2 per-call bound forwarded to `try_next` (host run 930 / i686 run 931, both 7448/0, accepted=True)

Baseline `88fddd7`. The step-2 per-call work bound now reaches the public
iterator boundary: `try_next` carries, on both the decode-success and
format-error paths, the machine-checked postcondition

```
(r = Ok(Some(_)) ∨ r = Err(Format(_))) ∧ old(self).frame_index() = Some(n)
  ⟹ final(self).last_call_core() + final(self).last_call_seg()
        ≤ C_CALL·(Δ_n + A_n)
```

with `Δ_n = reader_stop(b, frame_start(b, frame_n), true) − frame_n.control_offset`
(the fcTL-anchored input span, ≥38) and `A_n = frame_n.width·frame_n.height`
(`per_call_bound`/`per_call_delta`, `frame_work_budget.rs`). The sum
`last_call_core + last_call_seg` is the whole advance of the fresh per-call
`work::Work` counter (it entered at 0), so this is the real counted work, not a
reserved budget. The Ok(None)/OutOfMemory/done/fused/single-still calls keep their
existing `last_call_core = last_call_seg = 0` conjuncts; the new bound rides a
separate ensures beside them, outside every wf_p predicate. Public `try_next` EXEC
signature unchanged — the bound is stated through two new public closed ghost
accessors `frame_index()` and `pending_call_bound()` so the opaque `Frames` fields
stay out of the public interface.

Both targets green, source/bindings unchanged across each run, pins and solver
limits unchanged. Evidence
`direct-gate3-phaseE-step2trynext-{host-0930,i686-0931}.json` sealed in
`SHA256SUMS`. RUNLOG rows 930/931 (NO-CREDIT `--verify-module png` probes 924–929
precede them). No commit.

The three bridges the previous entry flagged, all landed:

- **(a) reader lemma** `DataReader::reader_span_facts` (`reader.rs`): for a
  true-fdat frame reader with `wf()`, `concat() = reader_bytes(bytes, start_pos,
  true)` and `seg_count() = reader_count(bytes, start_pos, true)`, from the closed
  `state_wf` specialised by a new closed accessor `is_fdat()`. `at`/`new_fdat`/
  `for_frame` additionally ensure `is_fdat()` (structural, no numeric content).
- **(b) `FrameJob::wf` conjunct** (`frame_state.rs`): the `Some(reader)` branch
  gains `reader.is_fdat()`. Non-numeric and structural; discharged at construction
  in `select` from `for_frame`'s ensures. It re-gates only the selector; it is NOT
  a wf_p-carrying predicate (`FrameState::wf`/`iterator_wf`/`strict_iterator_wf`
  reference none of `is_fdat`/`last_call_core`/`last_call_seg`), and it adds no
  numeric charge.
- **(c)** `frame_start = control_offset + 38` via `frame_transport_model::
  frame_start_offset` (needs `valid_site`, obtained from `job.wf → resume.wf →
  source_document → result`, then `select_frame`). `reader_span` then gives
  `z ≤ reader_stop − frame_start = Δ_n − 38 ≤ Δ_n` and `12·seg_count ≤ Δ_n − 38 ≤
  Δ_n` with `Δ_n ≥ 38`, exactly `per_call_image_fits`'s hypotheses.

`draw_selected`'s decode branch discharges `per_call_image_fits` (the only scope
where `src` is live) and `control_fields` converts the image's `w·h` to the
modeled `frame.width·frame.height`; the reuse branch leaves `work` untouched so the
inequality holds trivially (RHS ≥ 0). The delta then forwards unchanged up
`finish_job → finish_iteration` (neither `dispose_and_save` nor `commit_source`
touches `work`), and `completed_selected` records it at the success and
`Err(Format)` sites — `last_call_core/seg = work.core_steps@/seg_steps@`, whose sum
is `work.steps()`, bounded because the counter entered at 0 (new `requires
old(work).core_steps@ = seg_steps@ = 0`, supplied by `selected_logged`). The bound
rides through `selected_logged → next_logged → try_next` keyed on the pending frame
index. `frame_work_budget.rs` gains only `per_call_delta`/`per_call_bound` (and the
`frame_transport_model`/`walk_model::Frame` imports); `frame_transport_model.rs`
is byte-identical. No proof holes, no frozen-text edit, no constant change, no
public EXEC signature change, no second input pass, no rlimit/solver change.

**Claimed: the T12 per-call numeric bound is machine-checked for iterator calls**
on every path — zero-work on Ok(None)/OOM/done/fused/single-still, and
`C_CALL·(Δ_n + A_n)` on decode-success and format-error. This is the per-call
half. Canvas/disposal/normalization work is slack (recorded only into the
`activity` ghost trace, never into `work`), so the counted `work` delta is exactly
the image inflate + selector span; the bound has headroom for the uncounted canvas
cost. Step 3 — the R3 P/G `try_new` prefix/gap charge and the σ_n sum over the call
sequence via `gap_sum_bounded` (with the cursor-vs-Δ_n caveat) — remains unstarted;
the summation core is committed but not yet wired to the per-call postcondition.

## M6 T12 GATE 3 Phase E — step 3 capstone: the SUMMED work bound arithmetic (CONDITIONAL, over abstract sequences; host run 934 / i686 run 935, both 7456/0, accepted=True)

Baseline `3470a69`. The T12 summed-bound ARITHMETIC is machine-checked as an
induction over abstract nat sequences, CONDITIONAL on the per-call and
span/area hypotheses — entirely outside every wf_p predicate (council Q-B
ruling). The hypotheses are exactly the shape `try_next` (step 2) and the
document model will supply, but the instantiation that discharges them from a
concrete iterator call trace is NOT built here (see Scope). This run therefore
does NOT claim the crate-level T12 summed theorem end-to-end. Three pure
spec/proof additions in the sibling module
`frame_work_budget.rs` (nothing in the crate imports it — zero blast radius):

- `seq_sum(s: Seq<nat>, n) -> nat` — prefix sum of the first `n` entries.
- `call_steps_sum_bounded(call_steps, delta, area, n)` — given the per-call
  postcondition shape `∀k<n: call_steps[k] ≤ C_CALL·(delta[k]+area[k])`, proves
  `Σ_{k<n} call_steps[k] ≤ C_CALL·(Σ delta + Σ area)` by straight induction.
- `delta_sum_disjoint_bounded(ctrl, stop, delta, n, limit)` — the σ_n input-span
  bound by SPAN DISJOINTNESS. With `ctrl[k]+delta[k] == stop[k]` (Δ_k stated
  additively to avoid truncated nat subtraction) and adjacent spans ordered and
  disjoint (`stop[k] ≤ ctrl[k+1]`), the inter-frame gaps `ctrl[k+1]−stop[k] ≥ 0`
  drop out, so `Σ delta + ctrl[0] ≤ stop[n−1] ≤ limit`. A zero-charge call repeats
  the boundary (`ctrl[k]=stop[k]`, `delta[k]=0`); `stop[n−1] ≤ limit` is the IEND
  endpoint. This handles the cursor-vs-Δ_n caveat by carrying ctrl/stop directly,
  not a monotone-cursor telescope.
- `summed_work_bound(call_steps, delta, area, n, bl, r, nn, p, try_new_steps)` —
  the capstone. Its ensures verbatim:

```
try_new_steps + seq_sum(call_steps, n)
    <= (C_WORK as nat) * (bl + r + nn + p) + (C_FIXED as nat)
```

  from requires: the per-call bound `∀k<n: call_steps[k] ≤ C_CALL·(delta[k]+area[k])`,
  `seq_sum(delta,n) ≤ bl`, `seq_sum(area,n) ≤ p`, and the constructor charge
  `try_new_steps ≤ C_CALL·(bl+r+nn) + C_FIXED`. C_WORK = 2·C_CALL absorbs the sum:
  `C_CALL·(bl+r+nn) + C_CALL·(bl+p) = C_CALL·(2bl+r+nn+p) ≤ 2·C_CALL·(bl+r+nn+p)`.

The per-call hypothesis is exactly the shape step 2 landed on public `try_next`:
`last_call_core() + last_call_seg() ≤ pending_call_bound() = per_call_bound(b,
frame_ranges[n]) = C_CALL·(Δ_n + A_n)`. So the capstone consumes the per-call
postcondition.

**`P` is the frame-area sum, NOT a byte span.** THEOREMS.md:28 defines `P` as the
sum of `A_k` over the frames whose data `MFr` inflates. The step-3 worker brief's
gloss ("P = prefix span `[header_end, fcTL0)`", "P the prefix span") contradicts
the frozen manifest; the frozen definition governs. With `P = Σ A_k` the summed
arithmetic closes against `C_WORK·(|b|+R+N+P)+C_FIXED` exactly. The constructor
charge used is `C_CALL·(|b|+R+N)+C_FIXED`, matching THEOREMS.md:123's
`steps(Frames::try_new) ≤ C_CALL·(|b|+R+N)+C_FIXED` — no prefix/gap decomposition
is introduced.

**Slack, stated precisely (frozen caveat 3).** The LANDED per-call bound is
`C_CALL·(Δ_n + A_n)` only; `area[k]` carries `A_n` once, so the hypothesis
`Σ area ≤ p` MUST be discharged by a caller with `p = P` (that discharge is a
remaining task — see Scope — not done in this run). The canonical `A_{n−1}` (prior-frame
disposal/restore) and `N·[SavedAt=n]` (Saved zero-fill) terms are SLACK —
canvas/disposal/normalization work is recorded only into the `activity` ghost
trace, never into `work`. With the full canonical per-call bound each `A_k` would
appear at most twice (A_n in call n, A_{n−1} in call n+1), giving `Σ ≤ 2P`; the
same `C_WORK = 2·C_CALL` closes it. The lemmas take `area`/`p` abstractly, so they
hold for whichever instrumentation supplies the per-call bound. These lemmas do
NOT imply the A_{n−1}/N terms are tight or that canvas work is counted.

**Scope — green partial, arithmetic core done.** What is machine-checked: the
summation induction and its arithmetic, as reusable lemmas over abstract nat
sequences, consuming the exact per-call postcondition shape and the span-
disjointness/area-sum facts. What remains to call it the fully-wired crate-level
T12 summed theorem: instantiating `call_steps`/`delta`/`area` from a concrete
finite iterator call sequence (a ghost call trace) and discharging
`Σ delta ≤ |b|` from the `doc.frame_ranges` control-offset/reader-stop spans via
`delta_sum_disjoint_bounded` and `Σ area ≤ P` from the model. That instantiation
is cross-module connective tissue (it would read `frame_ranges` disjointness and
`per_call_delta`/area from the document model); it is not built here, to keep the
tree green. The capstone arithmetic it would feed is proved.

STOP-trigger guards, all respected: no stored numeric charge component touched in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs
untouched); C_CALL=1024 / C_WORK=2048 / C_FIXED=65536 read only, unchanged; public
`try_next` EXEC signature unchanged; no second input pass; no new concrete
Doc/Frames field (only pure spec/proof fns in a sibling module); no frozen-text
edit (THEOREMS.md read only); no rlimit/solver/vstd/RUST_MIN_STACK change (recorded
run-332/333 command, default solver limits, num_threads=8 performance knob only).
No proof holes: no assume/admit/external_body/assume_specification in added lines.
`frame_transport_model.rs` byte-identical. Only `frame_work_budget.rs` changed
(+159 lines). Evidence `direct-gate3-phaseE-step3summed-{host-0934,i686-0935}.json`
sealed in `SHA256SUMS`. RUNLOG rows 934/935 (CREDIT); NO-CREDIT probes 932
(`--verify-module png`, 127/0) and 933 (`--verify-module frame_work_budget`, 31/0)
precede them. No commit — the coordinator re-verifies, commits, and pushes.

## M6 T12 GATE 3 Phase E — step 4: the step-3 capstone INSTANTIATED over the real document frames (host run 940 / i686 run 941, both 7461/0, accepted=True)

Baseline `5a53f17`. The step-3 summed-work capstone (`summed_work_bound`, proved
over abstract nat sequences) is now instantiated over the iterator's actual finite
call sequence — the concrete `doc.frames` of a completed walk
(`frame_transport_model::result`) — so the capstone's `Σ delta ≤ bl` hypothesis is
DISCHARGED from the `frame_transport_model` ordering chain rather than assumed.
Five pure spec/proof additions in the sibling module `frame_work_budget.rs`
(nothing imports it — zero blast radius; `frame_transport_model.rs` byte-identical):

- `reader_stop_is_next_frame(b, p, q)` — THE load-bearing new lemma. The
  frame-data reader (`reader_stop`, fdat path) and `next_frame` perform the same
  chunk walk, so whenever `next_frame(b, p) = Some(q)` the reader halts at exactly
  `q`. Induction on `model::frame`: the in-frame step is the existing
  `reader_chunk_next_frame` (one chunk leaves `next_frame` unchanged), the fcTL stop
  is the `Some(p)` base case, IEND/error are vacuous against the `Some(q)`
  hypothesis. No new lemma in `frame_transport_model.rs`.
- `ctrl_seq`/`stop_seq`/`delta_seq`/`area_seq(doc)` — the four `Seq::new` sequences
  over `doc.frames`: `ctrl[k]` = frame k's fcTL offset, `stop[k]` = reader halt,
  `delta[k]` = Δ_k = `per_call_delta`, `area[k]` = A_k = w_k·h_k.
- `per_call_span_shape(b, doc, root, k)` — from `result`: a validated fcTL site is
  38 bytes (`frame_start_offset`) and the reader cannot halt before its own data
  start (`reader_stop_bounds`), giving the additive `ctrl[k] + Δ_k = stop[k]` (no
  truncated nat subtraction) and `stop[k] ≤ |b|`.
- `per_call_span_disjoint(b, doc, root, k)` — the step-3 disjointness, discharged:
  `result ⇒ linked`, whose per-frame clause gives
  `next_frame(b, frame_start(b, frames[k])) = Some(frames[k+1].control_offset)`;
  `reader_stop_is_next_frame` turns that into the EXACT `stop[k] = ctrl[k+1]`
  (frame spans abut, not merely nest).
- `delta_sum_le_input(b, doc, root, n)` (checkpoint 2) — `Σ_{k<n} Δ_k ≤ |b|` over
  the REAL frames. Builds ctrl/stop/delta from `doc.frames`, discharges the three
  `delta_sum_disjoint_bounded` hypotheses pointwise via the two per-call lemmas,
  feeds it with `limit = |b|`.
- `summed_work_bound_doc(b, doc, root, n, call_steps, r, nn, p, try_new_steps)`
  (checkpoint 3 / capstone) — ensures verbatim

```
try_new_steps + seq_sum(call_steps, n)
    <= (C_WORK as nat) * (b.len() + r + nn + p) + (C_FIXED as nat)
```

  from: the per-call postcondition shape `∀k<n: call_steps[k] ≤ per_call_bound(b,
  frames[k])` (EXACTLY step 2's public-`try_next` postcondition `last_call_core()+
  last_call_seg() ≤ pending_call_bound()`), `seq_sum(area_seq(doc), n) ≤ p`, and the
  constructor charge `try_new_steps ≤ C_CALL·(|b|+R+N)+C_FIXED`. Internally it calls
  `delta_sum_le_input` for `Σ delta ≤ |b|`, rewrites `per_call_bound(b, frames[k]) =
  C_CALL·(delta[k]+area[k])` to meet `summed_work_bound`'s pointwise shape, and feeds
  the capstone.

**What this closes.** The abstract step-3 capstone assumed `Σ delta ≤ bl` and the
per-call pointwise bound as hypotheses. Step 4 discharges the `Σ delta ≤ |b|`
hypothesis against the actual `doc.frames` + the frozen `frame_transport_model`
ordering chain (`linked`/`result`/`next_frame`), via the new reader-halts-at-fcTL
lemma. The summed statement now reads over a real completed walk.

**What remains (honest GAP, flagged).** `summed_work_bound_doc` still takes
`call_steps` ABSTRACTLY with the per-call bound as hypothesis: it bounds whatever
sequence of actual per-call recorded works a caller supplies, but does NOT itself
construct that sequence from the iterator's ghost history. Wiring the ACTUAL
per-call `work` advances into a `Seq<nat>` needs a ghost call trace on the iterator
— deliberately NOT added, because the council Q-B ruling and the STOP triggers
forbid a numeric total inside any wf_p predicate, and a ghost trace field threaded
through `try_next` is a larger change than this step's scope. Likewise `p` is an
abstract upper bound on `Σ A_k`; identifying it with the model's `P = Σ_{MFr} A_k`
(THEOREMS.md:28) is a model-level step. Both are the same cross-module connective
tissue step 3's LEDGER named; step 4 removes the `Σ delta` half of it.

STOP-trigger guards, all respected: no stored numeric charge component in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs
untouched); C_CALL=1024 / C_WORK=2048 / C_FIXED=65536 read only; public `try_next`
EXEC signature unchanged; no second input pass; no new concrete Doc/Frames field
(only pure spec/proof fns + `Seq::new` spec fns in a sibling module); no frozen-text
edit (THEOREMS read only); no rlimit/solver/vstd/RUST_MIN_STACK change (recorded
run-332/333 command, default solver limits, num_threads=8 only). No proof holes:
no assume/admit/external_body/assume_specification in added lines.
`frame_transport_model.rs` byte-identical; only `frame_work_budget.rs` changed
(+~150 lines, 5 proof fns + 4 spec fns). Evidence
`direct-gate3-phaseE-step4-{host-0940,i686-0941}.json` sealed in `SHA256SUMS`.
RUNLOG rows 940/941 (CREDIT); NO-CREDIT probe 939 (`--verify-module
frame_work_budget`, 36/0) precedes them. No commit — the coordinator re-verifies,
commits, pushes, and spawns the review.

## M6 T12 GATE 3 Phase E — step 5: budget-prefix summed bound (host run 943 / i686 run 944, both 7464/0, accepted=True) [SUPERSEDED — see the step-5 fix below; the original "two residual gaps closed" claim was FALSE for gap (b)]

> **CORRECTION (2026-12-19, adversarial review, HIGH).** The "Gap (b), resolved"
> claim in this entry is FALSE and has been retracted; see the correction entry at
> the end of this file. `area_total(doc)` is NOT in general `≤ P`, so the step-5
> capstone does NOT imply the frozen `C_WORK·(|b|+R+N+P)+C_FIXED` form. Gap (b) is
> OPEN. The lemma's Verus ensures (stated with `area_total(doc)`) is sound and
> unchanged; only the false prose claim was removed. The subsection below is kept
> for the record with its error marked inline.

Baseline `817508b`. Step 4 left the step-4 capstone `summed_work_bound_doc` with two
open hypotheses: `call_steps` was taken abstractly (gap a), and `p` was an abstract
upper bound on `Σ A_k` not yet tied to the frozen model `P` (gap b). Step 5
discharges gap (a) via the preferred internal route (council Q-B: sum outside wf_p),
with NO new iterator field and NO wf_p predicate touched; its attempt at gap (b) was
unsound (see the CORRECTION above) and gap (b) remains OPEN. Five pure additions in
the sibling module `frame_work_budget.rs` (nothing imports it — zero blast radius;
`frame_transport_model.rs` byte-identical):

- `seq_sum_monotone(s, n, mm)` — prefix sums over a nat sequence are monotone in the
  prefix length (every entry is a `nat`, so a longer prefix only adds non-negative
  terms). One-line induction.
- `area_total(doc)` — the frame-area sum over ALL `doc.frames`,
  `seq_sum(area_seq(doc), doc.frames.len())`.
- `area_prefix_le_total(doc, n)` (gap b) — `seq_sum(area_seq(doc), n) ≤ area_total(doc)`
  for `n ≤ |doc.frames|`, direct from `seq_sum_monotone`.
- `per_call_bound_seq(b, doc)` (gap a) — the per-call budget frame-function
  `Seq::new(|doc.frames|, k ↦ per_call_bound(b, doc.frames[k]))`.
- `summed_work_bound_frames(b, doc, root, n, r, nn, try_new_steps)` — the step-5
  capstone. Ensures verbatim

```
try_new_steps + seq_sum(per_call_bound_seq(b, doc), n)
    <= (C_WORK as nat) * (b.len() + r + nn + area_total(doc)) + (C_FIXED as nat)
```

  from ONLY `transport::result(b, doc, root)`, `n ≤ |doc.frames|`, and the constructor
  charge `try_new_steps ≤ C_CALL·(|b|+R+N)+C_FIXED`. No abstract hypothesis remains: it
  instantiates `summed_work_bound_doc` with `call_steps = per_call_bound_seq` (per-call
  hypothesis holds by reflexivity) and `p = area_total(doc)` (discharged by
  `area_prefix_le_total`).

**Gap (b), ~~resolved~~ FALSE — RETRACTED 2026-12-19 (adversarial review).** The
claim recorded here — "for an animated stream every `k < count(doc) = |doc.frames|`
is inflated, so `area_total(doc) = P`, hence `area_total(doc) ≤ P` always" — is
WRONG. Not every recorded frame is inflated. `MFr`'s `suffix`
(`iterator_data_model` lines 26-38) recurses only on `Some(Ok(_))` and returns
`End::Format` at the first frame whose data fails, so it inflates frames `0..f` and
the failing frame `f`, then stops; `P = Σ_{k≤f} A_k`. The walk still records every
later frame into `doc.frames` (a frame is pushed from its fcTL, before its data is
read), so those frames are counted in `area_total` but not in `P`. Counterexample:
an animated stream with a valid default IDAT and two structurally valid fdAT frames
(good framing + CRCs) whose FIRST animation frame has invalid zlib data — the walk
records both frames (`doc.frames.len() == 2`) and the constructor succeeds, but
`suffix` returns `End::Format` on frame 0, so `P = A_0`, while `area_total =
A_0 + A_1 > P`. So `area_total(doc) > P` is reachable, and the summed bound stated
with `area_total` is WEAKER than — and does NOT imply — the frozen
`C_WORK·(|b|+R+N+P)+C_FIXED`. `area_total ≤ P` was never a Verus obligation here,
only this prose. Gap (b) is OPEN.

**Gap (a), resolved — concrete `call_steps`, no stored total.** The council Q-B route:
express `call_steps` as a function of the document and sum it OUTSIDE every wf_p
predicate. `per_call_bound_seq` is that frame-function; `call_steps[k] =
per_call_bound(b, doc.frames[k]) = C_CALL·(Δ_k + A_k)`. For an INDEXED animation call
(`frame_index().is_some()`), the actual per-call recorded work
`last_call_core()+last_call_seg()` is bounded by this exact value by step-2's
already-landed PUBLIC `try_next` postcondition (png.rs:2047, `… ≤ pending_call_bound()
= per_call_bound(b, frame_ranges@[k])`); and `frame_ranges@ = doc.view().frames`
(`walk_state::Doc::view`), so the per-call summand here is the SAME quantity. A
non-animated `Kind::Single` call has `index()==None` and no budget entry — its A_0=N
charge rides the constructor N term, handled separately. Summing the budget
frame-function therefore bounds the indexed animation calls' recorded work termwise;
it does NOT by itself form a single mechanized sum of the whole run's actual work (see
the Honest scope paragraph and the step-5 fix below). No ghost call trace and no running numeric total were added, so nothing
new enters `iterator_wf`/`strict_iterator_wf`/`FrameState::wf`.

**Honest scope of what step 5 proves (as corrected 2026-12-19).**
`summed_work_bound_frames` is the summed T12 BUDGET statement over the real completed
walk: the sum of the per-call BUDGETS plus the constructor charge fits
`C_WORK·(|b|+R+N+area_total)+C_FIXED`, with `area_total` the frame-area sum over ALL
recorded `doc.frames`. It does NOT reach the frozen `P` form — `area_total ≤ P` is
FALSE in general (see the retraction above), so gap (b) is OPEN. The per-call
BUDGET's tie to actual recorded work is termwise and covers INDEXED frame calls only:
the public `try_next` postcondition (png.rs:2047) is guarded by
`frame_index().is_some()`, so a successful non-animated `Kind::Single` call is not
covered — its `A_0 = N` charge rides the constructor `N` term, not a per-call budget
entry. Step 5 forms no single mechanized `Σ actual_work` object (doing so would need
a stored numeric total — a HARD STOP trigger — or a ghost call-trace Seq); the council
Q-B ruling directs the summation to be of the doc-level frame-function instead. No
STOP trigger was crossed.

STOP-trigger guards, all respected: no stored numeric charge/total component in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs untouched);
C_CALL=1024 / C_WORK=2048 / C_FIXED=65536 read only; public `try_next` EXEC signature
unchanged; no second input pass; no new concrete Doc/Frames field (only pure spec/proof
fns in a sibling module); no frozen-text edit (THEOREMS read only); no
rlimit/solver/vstd/RUST_MIN_STACK change (recorded run-332/333 command, default solver
limits, num_threads=8 only). No proof holes: no assume/admit/external_body/
assume_specification in added lines. `frame_transport_model.rs` byte-identical; only
`frame_work_budget.rs` changed (+3 proof fns, +2 spec fns; 36→39 module-verified fns →
7461→7464 crate-wide). Evidence
`direct-gate3-phaseE-step5-{host-0943,i686-0944}.json` sealed in `SHA256SUMS`. RUNLOG
rows 943/944 (CREDIT); NO-CREDIT probe 942 (`--verify-module frame_work_budget`, 39/0)
precedes them. No commit — the coordinator re-verifies, commits, pushes, and spawns the
review.

## M6 T12 GATE 3 Phase E — step-5 fix: retract the false `area_total ≤ P` claim, gap (b) left OPEN (2026-12-19)

Baseline `66982ec`. An adversarial review found a HIGH-severity overclaim in step 5:
`summed_work_bound_frames` states the summed bound with `area_total(doc) = Σ over ALL
doc.frames of w_k·h_k`, and the step-5 LEDGER/commit/source comments CLAIMED
`area_total(doc) ≤ P` (frozen `P = Σ_{MFr} A_k`, THEOREMS.md:28) and therefore that the
lemma implies the frozen `C_WORK·(|b|+R+N+P)+C_FIXED`. That claim is FALSE.

Counterexample: an animated stream with a valid default IDAT and two structurally valid
fdAT frames (good framing + CRCs) whose FIRST animation frame has invalid zlib data. The
walk records both frames (`doc.frames.len() == 2`) and the constructor succeeds, but
`iterator_data_model::suffix` (lines 26-38) recurses only on `Some(Ok(_))` and returns
`End::Format` on frame 0, so `MFr` inflates only frame 0: `P = A_0 = 1`, while
`area_total = A_0 + A_1 = 2`. So `area_total > P` is reachable; the bound stated with
`area_total` is WEAKER than the frozen one and does NOT imply it. `area_total ≤ P` was
never a Verus obligation, only prose. Gap (b) is NOT closed.

This fix is the honest narrowing the review prescribed (honesty over closure): keep each
lemma's true Verus ensures unchanged (the bound stated with `area_total(doc)` is sound),
remove every false prose claim, and mark gap (b) OPEN. Source change is COMMENT-ONLY in
`frame_work_budget.rs` — no signature, body, ensures, requires, constant, or proof-hole
change — so verification is identical to run 943/944. Corrected:

- `area_total` doc comment — stated that it is NOT in general `≤ P`, with the
  counterexample and the reason (frames recorded after the first data error are in
  `doc.frames` but not inflated by `MFr`).
- `area_prefix_le_total`, `per_call_bound_seq`, `summed_work_bound_frames`,
  `summed_work_bound`, `summed_work_bound_doc` doc comments and the step-3/step-5 header
  blocks — removed "implies the frozen P", "a fortiori", "actual iterator run", "actual
  finite call sequence", "`area_total(doc) = P` exactly"; restated each as a BUDGET sum
  over a document prefix, with gap (b) flagged OPEN at every site.
- MEDIUM wording fix: the termwise tie from `per_call_bound` to actual recorded work is
  now stated to hold only for INDEXED frame calls — png.rs:2047's postcondition is
  guarded by `old(self).frame_index().is_some()`, and a successful non-animated
  `Kind::Single` call has `index() == None` (frame_state.rs:106-107) with no zero-charge
  clause (png.rs:2038-2040 cover only `Ok(None)`/OOM/done), so its `A_0 = N` charge rides
  the still/constructor `nn = N` term, handled separately, not a per-call budget entry.
- LEDGER step-5 entry — the "Gap (b), resolved" subsection retracted inline with a
  CORRECTION banner; the "Honest scope" paragraph corrected.

**What remains OPEN (gap b).** Tying the area sum to the frozen `P` needs reachability
facts that `summed_work_bound_frames` does not take: it has only `transport::result(b,
doc, root)` — no `Policy`, no data-success model, and no Verus definition of `P` exists
anywhere in the crate. Closing it requires (1) threading a `Policy` and
`iterator_data_model`'s `suffix`/`reached`/`End` into the lemma, (2) defining `P` in
Verus as `seq_sum(area_seq(doc), reached)` where `reached` is `MFr`'s inflated-frame
count (the failing frame included), and (3) a `suffix`-mirroring induction proving that
sum equals `P`, with the frames past `reached` contributing `A_n = 0` (THEOREMS.md:123)
and fused calls costing 0 so they drop from both sides. This was judged too large and
too risky to land one-shot on a frozen target this session.

STOP-trigger guards, all respected: no stored numeric charge/total in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs untouched);
C_CALL/C_WORK/C_FIXED read only; public `try_next` EXEC signature unchanged; no second
input pass; no new concrete Doc/Frames field; no frozen-text edit (THEOREMS read only);
no rlimit/solver/vstd/RUST_MIN_STACK change. No proof holes. `frame_transport_model.rs`
byte-identical; only `frame_work_budget.rs` (comments) and this LEDGER changed. The
`frame_work_budget.rs` diff is comment-only — every changed line is a `//`/`///`
comment, the proof content byte-identical — so verification is unchanged from 943/944.

Full host run **946** (7464 verified, 0 errors, accepted=True, 1119.50s) then i686 run
**947** (7464 verified, 0 errors, accepted=True, 1114.08s), both `--stack-mib 256
--num-threads 8 --timeout-seconds 1500`. NO-CREDIT probe 945 (`--verify-module
frame_work_budget`, 39/0) precedes them. Evidence
`direct-gate3-phaseE-step5fix-{host-0946,i686-0947}.json` sealed in `SHA256SUMS`. No
commit — the coordinator re-verifies, commits, pushes, and re-reviews.

## M6 T12 GATE 3 Phase E — gap (b) CLOSED: the summed work bound tied to the FROZEN P (host run 951 / i686 run 952, both 7469/0, accepted=True) [SUPERSEDED — see the gap-(b) FIX below; this entry's exact-P claim was UNQUALIFIED and FALSE: it skipped MFr's constructor gate, so `frozen_p > P` on a structurally-valid APNG with a corrupt default IDAT. Also the "no stream extracted, nothing inflated" None rationale here is wrong — inflate can return OutsideDomain AFTER extraction.]

Baseline `cd3bc8d`. The step-5-fix left gap (b) OPEN: `summed_work_bound_frames`
states the summed bound with `area_total(doc) = Σ over ALL doc.frames of w_k·h_k`,
which is NOT `≤` the frozen `P = Σ A_k over the frames MFr inflates` (THEOREMS.md:28)
— an animated stream with a mid-stream frame-data error records later frames in
`doc.frames` (hence in `area_total`) that `MFr` never inflates. This session closes
it: there is now a Verus definition of `P`, a proof it is the structural
MFr-inflated sum, and a summed capstone with the EXACT frozen RHS. Internal closure,
no STOP trigger crossed.

Seven purely additive items in the sibling module `frame_work_budget.rs` (nothing
imports it — zero blast radius), plus two `use` lines (`iterator_data_model as idm`,
`policy::Policy`). `frame_transport_model.rs` byte-identical; `+187` lines, all in
`frame_work_budget.rs`.

- `reached_from(b, doc, p, start)` / `reached_count(b, doc, p)` — MFr's
  inflated-frame count read off `iterator_data_model::suffix`: the success prefix
  `suffix(start).frames` PLUS one when the walk stopped on an attempted failing frame
  (`End::Format`). An `End::OutsideDomain` stop (`None`: no stream extracted, nothing
  inflated) and an `End::Iend` stop add nothing. `reached_count = reached_from(..,0)`.
- `frozen_p(b, doc, p)` — the Verus `P = seq_sum(area_seq(doc), reached_count)`:
  THEOREMS.md:28's `Σ_{k < reached} A_k`.
- `p_inflated_from(b, doc, p, start)` — `Σ A_k over frames MFr inflates` written as
  the `suffix`-mirroring recursion itself (add `A_k` across `Some(Ok)` success frames
  and the one `Some(Err)` attempted frame; stop at `None`/past `count`). The faithful
  form of THEOREMS.md:28, read directly off the model.
- `reached_le_count` — `reached ≤ count(doc)` (success prefix `≤ count` by
  `summary_bounds`; an attempted failing frame sits strictly below `count`, so `+1`
  stays `≤ count`). Keeps the length-`reached` prefix of `area_seq`/`per_call_bound_seq`
  in bounds.
- `p_struct_prefix` (the real obligation) — suffix-mirroring induction proving
  `seq_sum(area_seq, reached_from(start)) == seq_sum(area_seq, start) +
  p_inflated_from(start)`; and `p_correspondence` instantiates it at `start=0` to give
  `frozen_p == p_inflated_from(0)`. This is the tie from the prefix-sum `P` to the
  model's inflated-frame sum — not prose, a discharged Verus obligation.
- `summed_work_bound_frames_p(b, doc, root, p, r, nn, try_new_steps)` — the capstone.
  Ensures verbatim

```
try_new_steps + seq_sum(per_call_bound_seq(b, doc), reached_count(b, doc, p))
    <= (C_WORK as nat) * (b.len() + r + nn + frozen_p(b, doc, p)) + (C_FIXED as nat)
```

  from `transport::result(b, doc, root)`, `doc.actl.is_some()`, and the constructor
  charge `try_new_steps ≤ C_CALL·(|b|+R+N)+C_FIXED`. It is `summed_work_bound_frames`
  with `n = reached_count` and `p = frozen_p`: the `Σ area ≤ p` hypothesis of
  `summed_work_bound_doc` now holds with EQUALITY (`frozen_p` IS
  `seq_sum(area_seq, reached_count)`), not the over-counting `area_total`.

**Why the LHS sums only to `reached`.** The frames recorded after `reached` have
fused, zero-cost calls (THEOREMS.md:123, "A_n = 0 for a frame not reached and fused
calls cost 0, so they drop from both the work sum and P"); a fused call records 0
actual steps, so the actual total over the whole call sequence equals the total over
the `reached` prefix, which this budget over `reached` bounds. Dropping them from
both the work sum and `P` is exactly the frozen statement's own reduction.

**Scope and honesty.** The capstone is scoped to the ANIMATED case
(`doc.actl.is_some()`), where `count(doc) == |doc.frames|` so MFr's frame indices are
exactly `area_seq`/`per_call_bound_seq`'s indices — and where gap (b) lives (the
counterexample is an animated stream). A non-animated stream's single default frame
carries area N on the constructor `nn = N` term, with no `per_call_bound_seq` entry
(unchanged from step 5). The pre-existing `summed_work_bound_frames` (the true
`area_total` BUDGET bound) is kept unchanged alongside — no false claim removed or
added; the new lemma is the exact-`P` form. No `area_total ≤ P` claim is made
anywhere; the exact form sums over `reached` instead.

**No council ambiguity surfaced.** Matching THEOREMS.md:28 to the model's
reachability is unambiguous: the `Some(Err)` attempted failing frame IS inflated (its
zlib stream was fed to inflate) and is counted (task-directed); a `None`
(`End::OutsideDomain`) frame has no extracted stream, so nothing is inflated and it is
not counted — and `OutsideDomain` is the not-a-reachable-domain marker (THEOREMS.md:32),
never a public terminal in T-ITER. No genuine option split to escalate.

STOP-trigger guards, all respected: no stored numeric charge/total in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs untouched);
C_CALL=1024 / C_WORK=2048 / C_FIXED=65536 read only; public `try_next` EXEC signature
unchanged; no second input pass; no new concrete Doc/Frames field (pure spec/proof fns
in a sibling module); no frozen-text edit (THEOREMS/ERRATA/REVIEW/*-frozen/QUESTIONS
read only); no rlimit/solver-option/vstd/RUST_MIN_STACK change (default solver limits,
`--num-threads 8` only). No proof holes: no assume/admit/external_body/
assume_specification in added lines. The prior worker's "internal, sibling-module, no
wf_p touch" assessment held.

NO-CREDIT probe 950 (`--verify-module frame_work_budget`, 44/0, up from 39) precedes
the gates. Full host run **951** (7469 verified, 0 errors, accepted=True, 1112.83s)
then i686 run **952** (7469 verified, 0 errors, accepted=True, 1146.89s), both
`--stack-mib 256 --num-threads 8 --timeout-seconds 1500`; crate-wide 7464→7469 (+5
verified: `reached_le_count`, `p_struct_prefix`, `p_correspondence`,
`summed_work_bound_frames_p`, and the induction's base). `source_unchanged=True`,
`bindings_unchanged=True` both targets. Evidence
`direct-gate3-phaseE-gapb-{host-0951,i686-0952}.json` sealed in `SHA256SUMS`. No
commit — the coordinator re-verifies, commits, pushes, and re-reviews.

## M6 T12 GATE 3 Phase E — gap (b) FIX: the exact-P summed bound narrowed to the SUCCESSFUL-CONSTRUCTOR ANIMATED domain; constructor-failure accounted separately (host run 954 / i686 run 955, both 7472/0, accepted=True)

Baseline `cd3bc8d`. This supersedes the "gap (b) CLOSED" entry above, which an
adversarial review flagged (HIGH, confirmed, pre-commit — the SECOND HIGH overclaim
in this P-formalization after `area_total ≤ P`). Nothing committed; the fix lands the
HONEST narrowed version green.

**The overclaim.** `summed_work_bound_frames_p` claimed the EXACT frozen `P =
Σ A_k over the frames MFr inflates` (THEOREMS.md:28) on its RHS from only
`transport::result(b, doc, root)` and `doc.actl.is_some()`. Those skip MFr's
CONSTRUCTOR GATE. `frozen_p`/`reached_count` are read off `iterator_data_model::suffix`,
which walks the fdAT frames from index 0 and never consults the default-image (IDAT)
success. But MFr inflates a frame's data only after the gate succeeds: `MFr_data_p`
(iterator_data_model:294-307) returns `ConstructorError` on a walk error or a
default-image `Some(Err)`, and `OutsideDomain` on a default-image `None`, BEFORE
entering `suffix`. So on a structurally-valid APNG with a CORRUPT DEFAULT IDAT and
valid fdAT frames, MFr inflates no animation frame (real `P = 0`) while `frozen_p > 0`:
the budget inequality stayed true but the unqualified exact-P LABEL was false.

**The fix (review's prescription, all in the sibling module `frame_work_budget.rs`;
`frame_transport_model.rs` byte-identical; `iterator_data_model.rs` untouched —
additions only, zero edits to existing lemmas).**

- `summed_work_bound_frames_p` now additionally REQUIRES `idm::from_walk(b, doc, p)`
  AND `idm::default_success(b, doc, p)` — the constructor gate. The ensures (the
  budget inequality with RHS `frozen_p`) is unchanged; the preconditions confine the
  lemma to the domain where `frozen_p` genuinely IS the frozen `P`. Its docstring and
  the step-5-fix module header are rewritten to say so.
- New `frozen_p_is_mfr_inflated(b, doc, p)` — the correspondence. Under
  `from_walk ∧ default_success ∧ actl.is_some()`, `idm::canonical_saved_at`
  (iterator_data_model:317-324) gives `MFr_data_p(b, p) == Frames(MFr_data(b, doc, p))`
  with `MFr_data = suffix(0)`, so the frames MFr inflates are exactly those
  `reached_count` counts; `p_correspondence` makes `frozen_p = p_inflated_from(0)` the
  area over them. This is the MECHANIZED tie of `frozen_p` to MFr through the existing
  bridge, not prose.
- New `summed_work_bound_constructor_failure(b, r, nn, try_new_steps)` — the
  CONSTRUCTOR-ONLY inequality (not a new proof of failure classification). It proves
  arithmetic only: the whole public cost is the constructor charge
  `steps(try_new) ≤ C_CALL·(|b|+R+N)+C_FIXED`, which fits `C_WORK·(|b|+R+N)+C_FIXED`
  since `C_CALL ≤ C_WORK = 2·C_CALL` — a STRONGER bound with the nonnegative `P` term
  omitted, so it holds regardless of P's interpretation. The failure branches already
  do not enter the frame walk: `iterator_data_model::constructor_projection` (idm:507-519,
  already exported) mechanizes that `MFr_data_p` on a walk error / default-IDAT failure
  does not reach `suffix`, so no animation-frame call runs; the animation-frame capstone
  is simply not claimed in this domain.
- The wrong `None` rationale is corrected everywhere (module header,
  `p_inflated_from`, and the superseded entry's note): `frame_data = None` is
  EITHER no stream extracted (`frame_stream` = None) OR inflate reporting
  `OutsideDomain` on an EXTRACTED stream (`raster_model::data`:136-143,
  `InflateStatus::OutsideDomain` arm). Either way the frame yields no modeled
  success-or-error, so it is not among MFr's inflated frames and adds nothing to `P`;
  `OutsideDomain` is the not-a-reachable-domain marker (THEOREMS.md:32), never a
  public terminal in T-ITER. The conclusion (adds nothing to `P`) is unchanged; only
  the "could not even be extracted" reason was false.

**Scope, honest.** The exact-`P` summed bound covers ONLY the SUCCESSFUL-CONSTRUCTOR
ANIMATED domain (`from_walk ∧ default_success ∧ actl.is_some()`). The
constructor-failure domain is bounded by the constructor charge (`P = 0`, above). The
empty-acTL stream is the degenerate sub-case (`reached_count = 0`, `frozen_p = 0`,
empty sum). The NON-ANIMATED `Step::Single` call (`actl.is_none()`) is OPEN/out of
scope: it reuses the constructor canvas via `Step::Single`, has `frame_index() == None`
so step-2's per-call postcondition does not reach it, and its `A_0 = N` charge rides
the constructor `nn = N` term — not a `per_call_bound_seq` entry. No `area_total ≤ P`
claim is made anywhere. The general budget lemma `summed_work_bound_frames` (with
`area_total`) is kept UNCHANGED.

STOP-trigger guards, all respected: no stored numeric charge/total in
`FrameState::wf`/`iterator_wf`/`strict_iterator_wf` (png.rs/frame_state.rs untouched);
C_CALL=1024 / C_WORK=2048 / C_FIXED=65536 read only; public `try_next` EXEC signature
unchanged; no second input pass; no new concrete Doc/Frames field (pure spec/proof fns
in the sibling module); no frozen-text edit (THEOREMS/ERRATA/REVIEW/*-frozen/QUESTIONS
read only); no rlimit/solver-option/vstd/RUST_MIN_STACK change (default solver limits,
`--num-threads 8` only). No proof holes: no assume/admit/external_body/
assume_specification in added lines.

NO-CREDIT probe 953 (`--verify-module frame_work_budget`, 47/0, up from 44) precedes
the gates. Full host run **954** (7472 verified, 0 errors, accepted=True, 1133.59s)
then i686 run **955** (7472 verified, 0 errors, accepted=True, 1113.20s), both
`--stack-mib 256 --num-threads 8 --timeout-seconds 1500`; crate-wide 7469→7472 (+3:
`frozen_p_is_mfr_inflated`, `summed_work_bound_constructor_failure`, and the narrowed
`summed_work_bound_frames_p`). `source_unchanged=True`, `bindings_unchanged=True`,
`vstd_pins_unchanged=True` both targets. Evidence
`direct-gate3-phaseE-gapb-fix-{host-0954,i686-0955}.json` sealed in `SHA256SUMS`. No
commit — the coordinator re-verifies, commits, pushes, and re-reviews.

## ⚠ CORRECTION / RETRACTION (2026-12-19) — T12 scope council: per-call bound does NOT yet establish frozen `steps`

A four-seat scope council (astra, fable, kimi, opus45) convened on whether the
current mechanized state discharges T12's summed clause was **unanimous: it does
not**, and surfaced a soundness/faithfulness gap that **retracts two earlier claims
in this ledger and in the coordinator's reports**:

1. **RETRACTED — "canvas/disposal/normalization work is slack; the C_CALL·(Δ_n+A_n)
   bound has headroom for the uncounted canvas cost"** (the claim at LEDGER ~2538-2542
   and in the source comments at `frame_work_budget.rs:415-419`, `:51`, `:1116-1121`).
   This is **false as a general inequality** (kimi, with a concrete counterexample;
   astra independently). THEOREMS.md:68 defines `steps = core_steps + seg_steps` and
   charges `k` for each library/guard call that fills or copies `k` elements;
   THEOREMS.md:123 explicitly charges frame n−1's disposal/restore to the `A_{n−1}`
   term and the `Saved` zero fill (`4·N` elements) to the `N·[SavedAt=n]` term. The
   implementation counts NONE of that into `work`: `dispose_and_save`/`clear_rect`/
   `copy_rect`/`normalize_reused`/`next_fctl` take no `Work` counter, and the
   `try_zeroed(Saved, 4·N)` guard fill adds no steps. `frame_activity::Work` records
   only SITE-OCCURRENCE counts (how many disposals happened), not their element cost,
   so nothing bounds the copied/filled elements. `image_core_fits_ccall` leaves only
   ~`52·A_n` headroom after rounding `972·A_n` to `1024·A_n`; a successful SavedAt call
   fills `4·N`, and a small frame in a large canvas (`N > 13·A_n`) makes the fill alone
   exceed that headroom. So the per-call bound `C_CALL·(Δ_n+A_n)` is a true statement
   about the implementation's `work` counter, but that counter is a strict UNDERCOUNT
   of frozen `steps`; for true `steps` the dropped-term bound is FALSE on save-point
   calls. Only the frozen full-canonical `C_CALL·(Δ_n+A_n+A_{n−1}+N·[SavedAt=n])` is
   true.

2. **RETRACTED — "the T12 per-call numeric bound is machine-checked for iterator calls
   / the per-call σ_n amortization is sign-off-ready as its own item."** It is
   machine-checked only as a bound on the decode/selector counter, which is not the
   frozen `steps` quantity. Sign-off of the per-call clause needs the paint-layer work
   counted and the full canonical per-call bound proved.

The decoder's runtime behaviour is NOT in question — the frozen T12 theorem is sound
(the summed RHS `C_WORK·(|b|+R+N+P)+C_FIXED`, with `C_WORK=2·C_CALL` and the one-time
`N` term, has the headroom to cover disposal `Σ A_{n−1} ≤ 2P` and the one-time `4·N`
fill). What is missing is the MECHANIZATION: the paint-layer element-copy work is
uncounted, and the per-call bound was reduced on the false slack argument above.

**Council-identified work to actually discharge T12's summed clause (all internal; no
frozen-text change; does not weaken the guarantee):**
- **Instrumentation (the decisive one):** thread a `Work` counter through
  `dispose_and_save`, `clear_rect`, `copy_rect`, `normalize_reused`, `next_fctl`, and
  the `Saved` zero fill, and prove the FULL canonical per-call bound
  `C_CALL·(Δ_n+A_n+A_{n−1}+N·[SavedAt=n])` on the true `core_steps+seg_steps`. Also fix
  the `Δ_0` span: THEOREMS.md:68 sets `Δ_0 = 0` for an IDAT-based frame 0, but
  `per_call_delta` always uses `reader_stop − control_offset ≥ 38`.
- **Gap (a):** a trace-level capstone (append-only `Ghost<Seq<nat>>` through `try_next`,
  summed in an a-posteriori sibling lemma) so `Σ_n steps(call n)` is a definable Verus
  term tied to the executable calls — NOT a stored numeric total in any `wf_p`
  predicate (`FrameState::wf`/`iterator_wf`/`strict_iterator_wf`).
- **Gap (b):** the non-animated `Step::Single` call (`frame_index()==None`): expose its
  per-call bound at the public boundary (`terminal_logged` gives internal zero-work;
  `P=N` for this domain). The frozen clause quantifies over streams without acTL, so
  this is mandatory, not optional.
- **Gap (c):** the constructor charge `steps(try_new) ≤ C_CALL·(|b|+R+N)+C_FIXED` is
  currently an undischarged `requires` hypothesis of every summed lemma — `try_new`/
  `with_logged`/`with_record`/`with_trace` export no `Work` observation. Thread/export
  the constructor's actual full work (walk/R4 fallback, Raw/Output zero fills, default
  decode, canvas clear, failure paths) and prove the charge. fable flags this as the
  one place a frozen-text decision could arise, IF the `frames==true` constructor does
  not fit the frozen cap (then R3 escalation) — to be checked, not assumed.

Sealed seat verdicts: `/home/ws/council-t12/scope-round-{astra,fable,kimi,opus45}.txt`;
synthesis `/home/ws/council-t12/scope-synthesis.txt`. The source comments at
`frame_work_budget.rs:415-419,51,1116-1121` still state the retracted slack/closure
claims and are to be corrected in the next gated checkpoint (editing them now would
change `source_sha256` and desync the 3f13684 evidence). Commit 3f13684 stands as the
exact-P gap-(b) fix (which the council confirmed is NOT an overclaim), but its framing
of the per-call bound as a `steps` bound is superseded by this correction.
