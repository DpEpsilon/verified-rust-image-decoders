//! GATE 3 Slice 1 — capture + seed support.
//!
//! The animated iterator seeds frame 0's resume cursor from an offset captured
//! during the single constructor walk, so frame 1's selector resumes at fcTL1
//! with no IDAT re-walk. The cached offset lives inside the Anim cursor record
//! (`frame_state::Kind::Anim::successor`); this module proves it is a pure
//! function of (b, frames) — the control offset the walk already derived — and
//! supplies the fixed-point and bridge facts the seed needs. Lemmas that reach
//! into `frame_transport_model` live here (a new sibling module) so that heavy
//! module stays byte-identical.
use vstd::prelude::*;
#[cfg(verus_only)]
use crate::{document_model as m, frame_transport_model as transport,
    walk_model::{Name, Frame}, critical_model as critical};

verus! {

/// `succ` is a valid resume cursor for the frame after frame 0: it selects
/// fcTL1 when frame 1 exists, else it selects no fcTL (the sole-frame terminal
/// case). It is pinned to a pure function of (b, frames): fcTL1's control
/// offset, or any terminal position. Carried as an Anim-cursor-record conjunct
/// guarded by `index == 0`, so it adds no new enumerated state component.
pub open spec fn successor_seeds(b: Seq<u8>, frames: Seq<Frame>, succ: nat) -> bool {
    if frames.len() >= 2 { succ == frames[1].control_offset }
    else { transport::next_frame(b, succ).is_none() }
}

/// `c0` is the captured control offset of frame 0 itself (fcTL0), so the
/// iterator seeds frame 0's OWN selector cursor there and call 0 does O(1)
/// selector work (no walk of `[header_end, fcTL0)`). It is pinned to a pure
/// function of (b, frames): frame 0's control offset, or any terminal position
/// when the animation has no frames. Carried through the existing cursor
/// plumbing (seeded into the `cursor` field), so it adds no new state component.
pub open spec fn first_seeds(b: Seq<u8>, frames: Seq<Frame>, c0: nat) -> bool {
    if frames.len() >= 1 { c0 == frames[0].control_offset }
    else { transport::next_frame(b, c0).is_none() }
}

/// Phase D refinement bridge (explicit). The positional index-0 pin
/// `cursor == frames[0].control_offset` re-derives the GATE-2 existential
/// active-cursor clause: via `fctl_fixed_point`, `next_frame(b, cursor) ==
/// Some(frames[0].control_offset)`, and `cursor <= frames[0].control_offset` is
/// the equality. So the strengthened `wf` IMPLIES the old existential `wf`;
/// pinning the cursor is a refinement of the re-walk cursor `wf_p` names.
pub proof fn positional_refines_existential(b: Seq<u8>, frame: Frame, cursor: nat)
    requires transport::valid_site(b, frame), cursor == frame.control_offset,
    ensures transport::next_frame(b, cursor) == Some(frame.control_offset),
        cursor <= frame.control_offset,
{
    fctl_fixed_point(b, frame);
}

/// A frame sequence with no frame yet is seeded by any terminal cursor for the
/// frame-0 capture. Folds `first_seeds` for the walk loop (predicate opaque).
pub proof fn first_terminal(b: Seq<u8>, frames: Seq<Frame>, c0: nat)
    requires frames.len() < 1, transport::next_frame(b, c0).is_none(),
    ensures first_seeds(b, frames, c0),
{}

/// Frame-0 capture maintenance across one accepted frames-walk step, mirroring
/// `capture_maintain`. `old_c0` seeds the frame-0 offset before the step;
/// `new_c0` is the walk's update: the stepped-from position exactly when this
/// step appends the FIRST frame, otherwise unchanged. Either way `new_c0` still
/// seeds frame 0 for the post-step frame sequence.
pub proof fn first_maintain(b: Seq<u8>, policy: m::Policy, state: m::State, next: m::State,
    old_c0: nat, cap_pos: nat, new_c0: nat)
    requires
        m::step(b, policy, true, false, state) == m::Step::Next(next),
        first_seeds(b, state.doc.frames, old_c0),
        cap_pos == state.pos,
        (state.doc.frames.len() == 0 && next.doc.frames.len() == 1) ==> new_c0 == cap_pos,
        !(state.doc.frames.len() == 0 && next.doc.frames.len() == 1) ==> new_c0 == old_c0,
    ensures first_seeds(b, next.doc.frames, new_c0),
{
    step_frame_offsets(b, policy, state, next);
    let sl = state.doc.frames.len();
    let nl = next.doc.frames.len();
    assert(nl == sl || nl == sl + 1);
    if nl >= 1 {
        if sl == 0 && nl == 1 {
            assert(next.doc.frames.last() == next.doc.frames[0]);
            assert(next.doc.frames.last().control_offset == state.pos);
            assert(new_c0 == next.doc.frames[0].control_offset);
        } else {
            assert(sl >= 1);
            assert(old_c0 == state.doc.frames[0].control_offset);
            assert(next.doc.frames[0].control_offset == state.doc.frames[0].control_offset);
            assert(new_c0 == next.doc.frames[0].control_offset);
        }
    } else {
        assert(sl < 1);
        assert(transport::next_frame(b, old_c0).is_none());
    }
}

/// A validated fcTL site is its own next frame: `next_frame` returns the
/// control offset itself. One unfolding of the boundary branch of `next_frame`.
pub proof fn fctl_fixed_point(b: Seq<u8>, frame: Frame)
    requires transport::valid_site(b, frame),
    ensures transport::next_frame(b, frame.control_offset) == Some(frame.control_offset),
{
    match crate::model::frame(b, frame.control_offset) {
        Ok(c) => { assert(c.ty == seq![b'f', b'c', b'T', b'L']); },
        Err(_) => { assert(false); },
    }
}

/// The captured successor selects the same next fcTL as frame 0's data start,
/// which is exactly the resume-state precondition for index 0. When frame 1
/// exists both sides are `Some(frames[1].control_offset)` (linked + fixed
/// point); in the sole-frame case both are `None`.
pub proof fn successor_bridge(b: Seq<u8>, doc: m::Doc, root: nat, succ: nat)
    requires
        transport::result(b, doc, root),
        doc.frames.len() >= 1,
        successor_seeds(b, doc.frames, succ),
    ensures
        transport::next_frame(b, succ)
            == transport::next_frame(b, transport::frame_start(b, doc.frames[0])),
{
    assert(transport::linked(b, doc.frames, root, b.len()));
    if doc.frames.len() >= 2 {
        assert(transport::next_frame(b, transport::frame_start(b, doc.frames[0]))
            == Some(doc.frames[1].control_offset)) by {
            assert(0 < 1 < doc.frames.len());
        }
        fctl_fixed_point(b, doc.frames[1]);
    } else {
        assert(doc.frames.last() == doc.frames[0]);
        assert(transport::next_frame(b, transport::frame_start(b, doc.frames.last()))
            == transport::next_frame(b, b.len()));
        assert(transport::next_frame(b, b.len()).is_none());
    }
}

/// Milestone 0 advance bridge. After the moved selector scan (`advance_to_fctl`)
/// walks from the drained boundary `bnd` to the next fcTL (`out`), this closes
/// the two facts `finish_job` needs: the carried-forward boundary still selects
/// the same next fcTL (resume_state's precondition), and when a next frame
/// exists `out` is EXACTLY its control offset (the positional pin). Packaged as
/// a sibling lemma so `draw_selected` pays no inline transport fuel.
pub proof fn advance_pin(b: Seq<u8>, doc: m::Doc, root: nat, index: nat, bnd: nat, out: nat, some: bool)
    requires
        transport::result(b, doc, root),
        index < doc.frames.len(),
        transport::next_frame(b, bnd)
            == transport::next_frame(b, transport::frame_start(b, doc.frames[index as int])),
        some ==> transport::next_frame(b, bnd) == Some(out) && out < b.len(),
        !some ==> transport::next_frame(b, bnd).is_none() && out == bnd,
    ensures
        transport::next_frame(b, out)
            == transport::next_frame(b, transport::frame_start(b, doc.frames[index as int])),
        (index + 1 < doc.frames.len()) ==> out == doc.frames[(index + 1) as int].control_offset,
{
    transport::resume_cursor_wf(b, doc, root, index, bnd);
    if index + 1 < doc.frames.len() {
        // next_frame(bnd) == Some(control_offset[k+1]) ⇒ `some`, and out is it.
        transport::select_frame(b, doc, root, index + 1);
        fctl_fixed_point(b, doc.frames[(index + 1) as int]);
    }
}

/// A single accepted frames-walk step preserves every existing frame's control
/// offset and, when it appends a frame, sets that frame's control offset to the
/// chunk position it stepped from. The capture invariant rides on this.
pub proof fn step_frame_offsets(b: Seq<u8>, policy: m::Policy, state: m::State, next: m::State)
    requires m::step(b, policy, true, false, state) == m::Step::Next(next),
    ensures
        next.doc.frames.len() == state.doc.frames.len()
            || next.doc.frames.len() == state.doc.frames.len() + 1,
        forall|i: int| 0 <= i < state.doc.frames.len()
            ==> (#[trigger] next.doc.frames[i]).control_offset == state.doc.frames[i].control_offset,
        next.doc.frames.len() == state.doc.frames.len() + 1
            ==> next.doc.frames.last().control_offset == state.pos,
{
    reveal(m::step);
    transport::active_step_shape(b, policy, state);
    transport::read_frame(b, state.pos, state.phase, policy.allow_eof_iend);
    match critical::read(b, state.pos, state.phase, policy.allow_eof_iend) {
        Err(_) => { assert(false); },
        Ok(c) => {
            let name = crate::walk_model::classify(c.ty);
            // frames_effect(b,state,next,name,c.data,c.len) holds (active_step_shape).
            if name == Name::Fctl {
                // next.frames = state.frames.push(last); drop_last == state.frames.
                assert(next.doc.frames.drop_last() == state.doc.frames);
                assert(next.doc.frames.len() == state.doc.frames.len() + 1);
                assert forall|i: int| 0 <= i < state.doc.frames.len()
                    implies (#[trigger] next.doc.frames[i]).control_offset
                        == state.doc.frames[i].control_offset by {
                    assert(next.doc.frames[i] == next.doc.frames.drop_last()[i]);
                }
                // last.control_offset == c.data - 8, and c.data == state.pos + 8.
                assert(next.doc.frames.last().control_offset == (c.data - 8) as nat);
                assert(c.data == state.pos + 8);
            } else if name == Name::Fdat {
                assert(next.doc.frames.len() == state.doc.frames.len());
                assert forall|i: int| 0 <= i < state.doc.frames.len()
                    implies (#[trigger] next.doc.frames[i]).control_offset
                        == state.doc.frames[i].control_offset by {
                    if i < state.doc.frames.len() - 1 {
                        assert(next.doc.frames[i] == state.doc.frames[i]);
                    }
                }
            } else {
                assert(next.doc.frames == state.doc.frames);
            }
        },
    }
}

/// The accepting (IEND) step keeps the frame sequence: `Done` carries the
/// pre-step doc unchanged but for `info.frame_count`. Lets the walk's exit
/// re-establish the capture at the final doc from the pre-step seed.
pub proof fn done_frame_offsets(b: Seq<u8>, policy: m::Policy, state: m::State, d: m::Doc, e: m::Events)
    requires m::step(b, policy, true, false, state) == m::Step::Done(d, e),
    ensures d.frames == state.doc.frames,
{
    reveal(m::step);
    transport::active_step_shape(b, policy, state);
    match critical::read(b, state.pos, state.phase, policy.allow_eof_iend) {
        Err(_) => { assert(false); },
        Ok(_) => {},
    }
}

/// A frame sequence shorter than two frames is seeded by any terminal cursor
/// (one selecting no fcTL). Folds `successor_seeds` for callers that keep the
/// predicate opaque (the walk loop) to stay within their solver budget.
pub proof fn seeds_terminal(b: Seq<u8>, frames: Seq<Frame>, succ: nat)
    requires frames.len() < 2, transport::next_frame(b, succ).is_none(),
    ensures successor_seeds(b, frames, succ),
{}

/// Capture-invariant maintenance across one accepted frames-walk step, packaged
/// as a single query so the walk loop body stays cheap. `old_cap` seeds the
/// successor before the step; `new_cap` is the walk's updated cache: it becomes
/// the stepped-from position exactly when this step appends the second frame,
/// and is otherwise unchanged. Either way `new_cap` still seeds the successor
/// for the post-step frame sequence.
pub proof fn capture_maintain(b: Seq<u8>, policy: m::Policy, state: m::State, next: m::State,
    old_cap: nat, cap_pos: nat, new_cap: nat)
    requires
        m::step(b, policy, true, false, state) == m::Step::Next(next),
        successor_seeds(b, state.doc.frames, old_cap),
        cap_pos == state.pos,
        (state.doc.frames.len() == 1 && next.doc.frames.len() == 2) ==> new_cap == cap_pos,
        !(state.doc.frames.len() == 1 && next.doc.frames.len() == 2) ==> new_cap == old_cap,
    ensures successor_seeds(b, next.doc.frames, new_cap),
{
    step_frame_offsets(b, policy, state, next);
    let sl = state.doc.frames.len();
    let nl = next.doc.frames.len();
    assert(nl == sl || nl == sl + 1);
    if nl >= 2 {
        if sl == 1 && nl == 2 {
            assert(next.doc.frames.last() == next.doc.frames[1]);
            assert(next.doc.frames.last().control_offset == state.pos);
            assert(new_cap == next.doc.frames[1].control_offset);
        } else {
            assert(sl >= 2);
            assert(old_cap == state.doc.frames[1].control_offset);
            assert(next.doc.frames[1].control_offset == state.doc.frames[1].control_offset);
            assert(new_cap == next.doc.frames[1].control_offset);
        }
    } else {
        assert(sl < 2);
        assert(transport::next_frame(b, old_cap).is_none());
    }
}

} // verus!
