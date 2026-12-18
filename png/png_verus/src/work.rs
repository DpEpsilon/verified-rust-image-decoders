//! Erased observations at production loop boundaries. Segment advances belong
//! only to the inflater's segment observation, never to PNG core work.
use vstd::prelude::*;

verus! {

pub const C_CALL: u64 = 1024;
pub const C_WORK: u64 = 2*C_CALL;
pub const C_FIXED: u64 = 64*C_CALL;

pub struct Work {
    pub core_steps: Ghost<nat>,
    pub seg_steps: Ghost<nat>,
}

impl Work {
    pub fn new() -> (r: Self)
        ensures r.core_steps@==0,r.seg_steps@==0,
    { Self {core_steps:Ghost(0nat),seg_steps:Ghost(0nat)} }

    pub(crate) fn core(&mut self, n: usize)
        ensures final(self).core_steps@==old(self).core_steps@+n,
            final(self).seg_steps@==old(self).seg_steps@,
    { proof { self.core_steps=Ghost(self.core_steps@+n as nat); } }

    pub(crate) fn inflate(&mut self, core: Ghost<nat>, seg: Ghost<nat>)
        ensures final(self).core_steps@==old(self).core_steps@+core@,
            final(self).seg_steps@==old(self).seg_steps@+seg@,
    {
        proof {
            self.core_steps=Ghost(self.core_steps@+core@);
            self.seg_steps=Ghost(self.seg_steps@+seg@);
        }
    }

    pub open spec fn steps(self) -> nat { self.core_steps@+self.seg_steps@ }
}

pub open spec fn core_bound(before: Work, after: Work, limit: nat) -> bool {
    before.core_steps@<=after.core_steps@<=before.core_steps@+limit
    && after.seg_steps@==before.seg_steps@
}

pub open spec fn image_bound(before: Work, after: Work, z: nat, raw: nat, segments: nat, setup: nat) -> bool {
    before.core_steps@<=after.core_steps@
    && after.core_steps@<=before.core_steps@+inflate_verus::limits::C_IN*z
        +(inflate_verus::limits::C_OUT+100)*raw+inflate_verus::limits::C_INFL_FIXED+setup
    && before.seg_steps@<=after.seg_steps@
    && after.seg_steps@<=before.seg_steps@+inflate_verus::limits::C_SEG*(segments+1)
}

pub open spec fn still_shape(b: Seq<u8>) -> (nat,nat) {
    match crate::document_model::MW_p(b,crate::document_model::strict()) {
        crate::document_model::Outcome::Done(doc,_)=>
            (crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr),doc.ihdr.width as nat,doc.ihdr.height as nat),
                (doc.ihdr.width as nat)*(doc.ihdr.height as nat)),
        _=>(0,0),
    }
}

pub open spec fn still_inner_bound(b: Seq<u8>, before: Work, after: Work) -> bool {
    before.core_steps@<=after.core_steps@ && before.seg_steps@<=after.seg_steps@
    && after.steps()+3<=before.steps()+C_WORK*(b.len()+still_shape(b).0+still_shape(b).1)+C_FIXED
}

pub open spec fn still_bound(b: Seq<u8>, before: Work, after: Work) -> bool {
    before.core_steps@<=after.core_steps@ && before.seg_steps@<=after.seg_steps@
    && after.steps()<=before.steps()+C_WORK*(b.len()+still_shape(b).0+still_shape(b).1)+C_FIXED
}

} // verus!
