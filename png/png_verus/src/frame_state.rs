//! Checked source-state transitions used by the public frame iterator.
//! Pixel decoding, disposal and allocation remain in the public caller.
use vstd::prelude::*;
use crate::{walk::Doc,apng::Fctl,reader::DataReader,framing::frame_at};
#[cfg(verus_only)]
use crate::{model,document_model as m,frame_transport_model as transport};
#[cfg(verus_only)]
use inflate_verus::Segments;

verus! {

pub(crate) type Previous = Option<((u32,u32,u32,u32),u8)>;
pub(crate) open spec fn previous_needs_saved(previous: Previous) -> bool {
    match previous {Some((_,op))=>op==2,None=>false}
}
pub(crate) open spec fn previous_fits(previous: Previous,header: crate::model::Ihdr) -> bool {
    match previous {
        None=>true,
        Some(((x,y,w,h),dispose))=>1<=w && 1<=h && x as int+w as int<=header.width
            && y as int+h as int<=header.height && dispose<=2,
    }
}

#[derive(Clone,Copy)]
pub(crate) enum Kind {
    Single,
    /// `successor` caches frame 1's control offset (fcTL1), captured during the
    /// constructor walk, so frame 0's reuse resume seeds frame 1 with no IDAT
    /// re-walk. It is meaningful only on the index-0 record (see `wf`); a pure
    /// function of (b, frames), so it enriches the re-walk cursor component of
    /// wf_p rather than adding an enumerated state component.
    Anim { index: u32, cursor: usize, previous: Previous, successor: usize },
    Done,
}

#[derive(Clone,Copy)]
pub(crate) struct FrameState { pub(crate) kind: Kind }

pub(crate) struct FrameJob<'a> {
    pub index: u32,
    pub control: Fctl,
    pub previous: Previous,
    pub effective_dispose: u8,
    pub reader: Option<DataReader<'a>>,
    pub resume: FrameState,
}

pub(crate) enum Step<'a> { Done, Single, Frame(FrameJob<'a>) }

#[verifier::opaque]
pub(crate) open spec fn source_document(b: Seq<u8>, doc: Doc) -> bool {
    doc.wf(b) && doc.source_partition() && b.len()<=crate::limits::MAX_INPUT
    && doc.info.frame_count==doc.frame_ranges@.len() && model::mh(b).is_ok()
    && (doc.actl.is_some() ==> transport::result(b,doc.view(),transport::header_end(b)))
}

/// Expose the existing source invariant to allocation-free model certificates.
pub(crate) proof fn source_context(b: Seq<u8>,doc: Doc)
    requires source_document(b,doc),
    ensures doc.wf(b),doc.source_partition(),b.len()<=crate::limits::MAX_INPUT,
        doc.info.frame_count==doc.frame_ranges@.len(),
{reveal(source_document);}

pub(crate) proof fn source_palette(b: Seq<u8>,doc: Doc)
    requires source_document(b,doc),
    ensures doc.ihdr.ct==3 ==> doc.plte.is_some(),
{hide(Doc::wf);hide(transport::result);reveal(source_document);}

pub(crate) proof fn source_frame_count(b: Seq<u8>,doc: Doc)
    requires source_document(b,doc),
    ensures doc.info.frame_count==doc.frame_ranges@.len(),
{hide(Doc::wf);hide(transport::result);reveal(source_document);}

/// Expose the frame-transport result of an animated source without leaving the
/// heavy source_document definition revealed in the caller's proof scope.
pub(crate) proof fn source_result(b: Seq<u8>,doc: Doc)
    requires source_document(b,doc),doc.actl.is_some(),
    ensures transport::result(b,doc.view(),transport::header_end(b)),
{hide(Doc::wf);reveal(source_document);}

/// Carry a concrete num_plays-only update through the source predicates.
pub(crate) proof fn plays_preserve_source(b: Seq<u8>, before: Doc, after: Doc, plays: Option<u32>)
    requires source_document(b,before),after==(Doc {info:before.info.with_plays(plays),..before}),
    ensures source_document(b,after),after.view()==(m::Doc {info:m::Info {num_plays:plays,..before.view().info},..before.view()}),
{
    hide(crate::png::Info::view);
    hide(transport::result);
    reveal(source_document);
    crate::png::Info::plays_view(before.info,plays);
    transport::result_same_frames(b,before.view(),after.view(),transport::header_end(b));
}

pub(crate) fn constructor_info(b: &[u8], doc: &mut Doc)
    requires source_document(b@,*old(doc)),
    ensures source_document(b@,*final(doc)),
        final(doc).info.view()==m::constructor_info(old(doc).view()),
        *final(doc)==(Doc {info:old(doc).info.with_plays(match old(doc).actl {Some(a)=>Some(a.num_plays),None=>None}),..*old(doc)}),
{
    let ghost before=*doc;
    let plays=match doc.actl {Some(a)=>Some(a.num_plays),None=>None};
    doc.info.set_num_plays(plays);
    proof {plays_preserve_source(b@,before,*doc,plays);}
}

impl FrameState {
    pub(crate) open spec fn index(self) -> Option<nat> {
        match self.kind {Kind::Anim {index,..}=>Some(index as nat),_=>None}
    }
    pub(crate) open spec fn previous(self) -> Previous {
        match self.kind {Kind::Anim {previous,..}=>previous,_=>None}
    }
    pub(crate) open spec fn done(self) -> bool {matches!(self.kind,Kind::Done)}
    pub(crate) open spec fn single(self) -> bool {matches!(self.kind,Kind::Single)}
    /// The live Anim selector cursor, exposed so `resume_state` can report where
    /// the next call will resume (Milestone 0 positional pin).
    pub(crate) open spec fn cursor(self) -> Option<nat> {
        match self.kind {Kind::Anim {cursor,..}=>Some(cursor as nat),_=>None}
    }
    /// Milestone 0 positional pin (PURELY positional — no numeric charge). For a
    /// COMMITTED live Anim state, the selector cursor sits EXACTLY on its own
    /// frame's control offset (fcTL_index), generalizing the index-0 pin in
    /// `FrameState::wf` to every live index. Carried as a conjunct of
    /// `Frames::source_wf` (NOT of `FrameState::wf`, whose provisional index≥1
    /// resume is built at the frame's data start and must not satisfy it). Via
    /// `frame_capture::positional_refines_existential` this REFINES the
    /// existential re-walk-cursor clause already in `FrameState::wf`.
    pub(crate) open spec fn pinned(self, doc: Doc) -> bool {
        match self.kind {
            Kind::Anim {index,cursor,..}=>
                (index as nat)<doc.frame_ranges@.len()
                    ==> cursor as nat==doc.frame_ranges@[index as int].control_offset,
            _=>true,
        }
    }
    pub(crate) open spec fn wf(self, b: Seq<u8>, doc: Doc) -> bool {
        source_document(b,doc) && match self.kind {
            Kind::Done=>true,Kind::Single=>doc.actl.is_none(),
            Kind::Anim {index,cursor,previous,successor}=>doc.actl.is_some() && index<=doc.info.frame_count
                && previous_fits(previous,doc.ihdr.view())
                && previous==crate::iterator_canvas_model::previous(doc.view(),index as nat)
                && (index==0 ==> crate::frame_capture::successor_seeds(b,doc.frame_ranges@,successor as nat))
                && if (index as nat)<doc.frame_ranges@.len() {
                    transport::next_frame(b,cursor as nat)==Some(doc.frame_ranges@[index as int].control_offset)
                    && cursor as nat<=doc.frame_ranges@[index as int].control_offset
                    // Phase D positional pin (refinement): frame 0's cursor is
                    // pinned EXACTLY at its own control offset (fcTL0), so call 0's
                    // selector does O(1) work. Via fctl_fixed_point this implies the
                    // two clauses above, so it is a refinement of the GATE-2 wf (see
                    // frame_capture::positional_refines_existential). No numeric charge.
                    && (index==0 ==> cursor as nat==doc.frame_ranges@[0].control_offset)
                } else {transport::next_frame(b,cursor as nat).is_none()},
        }
    }
    pub(crate) fn new(b: &[u8], doc: &Doc, first: usize, succ: usize) -> (r: Self)
        requires source_document(b@,*doc),
            doc.actl.is_some() ==> crate::frame_capture::successor_seeds(b@,doc.frame_ranges@,succ as nat),
            doc.actl.is_some() ==> crate::frame_capture::first_seeds(b@,doc.frame_ranges@,first as nat),
        ensures r.wf(b@,*doc),r.single()==doc.actl.is_none(),
            doc.actl.is_some() ==> r.index()==Some(0nat),!r.done(),r.previous()==None,
            r.pinned(*doc),
    {
        hide(Doc::wf);hide(Doc::source_partition);hide(transport::result);
        proof {reveal(source_document);}
        if doc.actl.is_none() {Self {kind:Kind::Single}} else {
            // Phase D: seed frame 0's selector cursor at the captured fcTL0
            // (`first`) rather than header_end, so call 0 does O(1) selector work.
            proof {
                source_frame_count(b@,*doc);
                if doc.frame_ranges@.len()>0 {
                    // valid_site(frame 0) comes from `result`; the pin
                    // cursor==control_offset[0] holds because first_seeds pins
                    // `first` there, and fctl_fixed_point re-derives the old clauses.
                    transport::select_frame(b@,doc.view(),transport::header_end(b@),0);
                    assert(doc.view().frames==doc.frame_ranges@);
                    crate::frame_capture::fctl_fixed_point(b@,doc.frame_ranges@[0]);
                    // Milestone 0 pin at construction: first_seeds pins `first`
                    // exactly at fcTL0, so the index-0 state is positionally pinned.
                    assert(first as nat==doc.frame_ranges@[0].control_offset);
                } else {
                    reveal(transport::result);
                    assert(transport::next_frame(b@,b@.len()).is_none());
                }
            }
            Self {kind:Kind::Anim {index:0,cursor:first,previous:None,successor:succ}}
        }
    }
    /// Select before any pixel work and fuse the receiver immediately. Only
    /// the returned resume state can continue after successful image work.
    #[verifier::spinoff_prover]
    pub(crate) fn begin_next<'a>(&mut self, b: &'a [u8], doc: &Doc) -> (r: Step<'a>)
        requires old(self).wf(b@,*doc),old(self).pinned(*doc),
        ensures final(self).wf(b@,*doc),final(self).done(),
            match r {
                Step::Done=>old(self).done() || (old(self).index()==Some(doc.info.frame_count as nat)),
                Step::Single=>old(self).single(),
                Step::Frame(job)=>job.wf(b@,*doc) && old(self).index()==Some(job.index as nat)
                    && job.previous==old(self).previous(),
            },
            old(self).done() ==> matches!(r,Step::Done),
            old(self).single() ==> matches!(r,Step::Single),
            match old(self).index() {
                Some(k)=>if k<doc.info.frame_count {matches!(r,Step::Frame(_))}else{matches!(r,Step::Done)},
                None=>true,
            },
    {
        let tracked mut activity=crate::frame_activity::Trace::new();
        self.begin_next_observed(b,doc,Tracked(&mut activity))
    }

    #[verifier::spinoff_prover]
    pub(crate) fn begin_next_observed<'a>(&mut self, b: &'a [u8], doc: &Doc,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>) -> (r: Step<'a>)
        requires old(self).wf(b@,*doc),old(self).pinned(*doc),
        ensures final(activity).view()==if matches!(r,Step::Frame(_)) {crate::frame_activity::recorded(old(activity).view(),crate::frame_activity::Site::Select)}else{old(activity).view()},
            final(self).wf(b@,*doc),final(self).done(),
            match r {
                Step::Done=>old(self).done() || (old(self).index()==Some(doc.info.frame_count as nat)),
                Step::Single=>old(self).single(),
                Step::Frame(job)=>job.wf(b@,*doc) && old(self).index()==Some(job.index as nat)
                    && job.previous==old(self).previous(),
            },
            old(self).done() ==> matches!(r,Step::Done),
            old(self).single() ==> matches!(r,Step::Single),
            match old(self).index() {
                Some(k)=>if k<doc.info.frame_count {matches!(r,Step::Frame(_))}else{matches!(r,Step::Done)},
                None=>true,
            },
    {
        let prior=self.kind;
        self.kind=Kind::Done;
        match prior {
            Kind::Done=>Step::Done,
            Kind::Single=>Step::Single,
            Kind::Anim {index,cursor,previous,successor}=> {
                if index>=doc.info.frame_count {return Step::Done;}
                proof {source_frame_count(b@,*doc);}
                // Milestone 0: the positional pin gives cursor == fcTL_index
                // exactly, so `select` reads the control directly (no entry scan).
                proof {assert(cursor as nat==doc.frame_ranges@[index as int].control_offset);}
                proof {activity.record(crate::frame_activity::Site::Select);}
                Step::Frame(FrameJob::select(b,doc,index,cursor,previous,successor))
            },
        }
    }
}

impl<'a> FrameJob<'a> {
    #[verifier::spinoff_prover]
    fn select(b: &'a [u8], doc: &Doc, index: u32, cursor: usize, previous: Previous, successor: usize) -> (r: Self)
        requires source_document(b@,*doc),doc.actl.is_some(),index<doc.info.frame_count,
            previous_fits(previous,doc.ihdr.view()),
            previous==crate::iterator_canvas_model::previous(doc.view(),index as nat),
            cursor as nat==doc.frame_ranges@[index as int].control_offset,
            index==0 ==> crate::frame_capture::successor_seeds(b@,doc.frame_ranges@,successor as nat),
        ensures r.wf(b@,*doc),r.index==index,r.previous==previous,
    {
        hide(m::frame_stream);hide(transport::control_record);hide(transport::frame_start);hide(model::mh);
        hide(Doc::wf);hide(Doc::source_partition);hide(transport::result);
        proof {reveal(source_document);}
        let (control,start)=select_control(b,doc,index,cursor);
        proof {
            doc.selected_frame_fits(b@,index as nat);
            if index==0 && doc.info.default_is_frame {doc.selected_reuse_geometry(b@);}
        }

        let reader=if index==0 && doc.info.default_is_frame {None} else {
            Some(DataReader::for_frame(b,doc,index,start))
        };
        proof {reveal(transport::control_record);}
        let effective_dispose=if index==0 && control.dispose==2 {1} else {control.dispose};
        // Reuse (frame 0 is the default image): seed the resume at the captured
        // successor (fcTL1, or terminal for a sole frame) so frame 1's selector
        // does not re-walk the IDAT run. Other frames seed at the frame's data
        // start; finish_job overrides those with the drained reader boundary.
        let resume_boundary=if index==0 && doc.info.default_is_frame {successor} else {start};
        proof {
            if index==0 && doc.info.default_is_frame {
                source_result(b@,*doc);
                source_frame_count(b@,*doc);
                crate::frame_capture::successor_bridge(b@,doc.view(),transport::header_end(b@),successor as nat);
            }
        }
        let resume=resume_state(b,doc,index,resume_boundary,control,effective_dispose);
        proof {
            // Milestone 0: the reuse resume carries the positional pin. Its
            // cursor is `successor`, which successor_seeds pins at fcTL1 whenever
            // frame 1 exists (resume index 1 < frame_ranges.len()).
            if index==0 && doc.info.default_is_frame {
                source_frame_count(b@,*doc);
                assert(resume.cursor()==Some(successor as nat));
                if doc.frame_ranges@.len()>=2 {
                    assert(successor as nat==doc.frame_ranges@[1].control_offset);
                }
                assert(resume.pinned(*doc));
            }
        }
        proof {reveal(FrameJob::wf);reveal(transport::control_record);}
        Self {index,control,previous,effective_dispose,reader,resume}
    }

    pub(crate) proof fn reused_source(self,b: Seq<u8>,doc: Doc)
        requires self.wf(b,doc),self.reader.is_none(),
        ensures m::frame_stream(b,doc.view(),self.index as nat)==m::default_stream(b,doc.view()),
    {
        reveal(FrameJob::wf);reveal(source_document);
        doc.selected_reuse_geometry(b);
        m::reused_stream(b,doc.view());
    }

    /// Selected-source facts for the fixed-window measuring certificate.
    pub(crate) proof fn measure_context(self,b: Seq<u8>,doc: Doc)
        requires self.wf(b,doc),
        ensures self.index<doc.frame_ranges@.len(),self.resume.wf(b,doc),self.resume.index()==Some(self.index as nat+1),
            1<=self.control.w<=doc.ihdr.w,1<=self.control.h<=doc.ihdr.h,
            match self.reader {Some(reader)=>reader.wf() && reader.pos()==0
                && m::frame_stream(b,doc.view(),self.index as nat)==Some(reader.concat()),None=>true},
    {reveal(FrameJob::wf);}

    /// Relate the selected source and dimensions to the independent data model.
    pub(crate) proof fn data_context(self,b: Seq<u8>,doc: Doc,p: crate::policy::Policy)
        requires self.wf(b,doc),
        ensures doc.actl.is_some(),self.index<crate::iterator_data_model::count(doc.view()),
            crate::iterator_data_model::frame_data(b,doc.view(),p,self.index as nat)==match m::frame_stream(b,doc.view(),self.index as nat) {
                Some(z)=>crate::raster_model::data(z,crate::image::raster_context(doc,self.control.w,self.control.h,p),p),None=>None},
            self.reader.is_none() ==> crate::iterator_data_model::frame_data(b,doc.view(),p,self.index as nat)==crate::raster_model::document_data(b,doc.view(),p),
    {
        hide(crate::raster_model::data);
        reveal(FrameJob::wf);
        crate::iterator_data_model::frame_rule(b,doc.view(),p,self.index as nat);
        if self.reader.is_none() {self.reused_source(b,doc);}
    }

    pub(crate) proof fn reuse_data_context(self,b: Seq<u8>,doc: Doc,p: crate::policy::Policy)
        requires self.wf(b,doc),crate::iterator_data_model::default_success(b,doc.view(),p),
        ensures doc.actl.is_some(),self.index<crate::iterator_data_model::count(doc.view()),
            self.reader.is_none() ==> crate::iterator_data_model::frame_ok(b,doc.view(),p,self.index as nat),
    {
        self.data_context(b,doc,p);crate::iterator_data_model::default_context(b,doc.view(),p);
    }

    /// Export disposal/storage metadata without exposing frame-stream models.
    pub(crate) proof fn storage_context(self,b: Seq<u8>,doc: Doc)
        requires self.wf(b,doc),
        ensures self.index<doc.frame_ranges@.len(),self.resume.wf(b,doc),
            self.resume.index()==Some(self.index as nat+1),
            self.resume.previous()==Some(((self.control.x,self.control.y,self.control.w,self.control.h),self.effective_dispose)),
            previous_fits(self.previous,doc.ihdr.view()),
            1<=self.control.w,1<=self.control.h,
            self.control.x as int+self.control.w as int<=doc.ihdr.w,
            self.control.y as int+self.control.h as int<=doc.ihdr.h,
            self.effective_dispose<=2,
            self.effective_dispose==(if self.index==0 && self.control.dispose==2 {1}else{self.control.dispose}),
            doc.frame_ranges@[self.index as int].dispose==self.control.dispose,
            source_document(b,doc),doc.actl.is_some(),self.index<doc.info.frame_count,
            transport::control_record(doc.frame_ranges@[self.index as int],self.control.view()),
            self.reader.is_none() ==> doc.info.default_is_frame && self.index==0 && self.control.x==0 && self.control.y==0
                && self.control.w==doc.ihdr.w && self.control.h==doc.ihdr.h,
    {
        reveal(FrameJob::wf);
        transport::control_dispose(doc.frame_ranges@[self.index as int],self.control.view());
        source_frame_count(b,doc);
    }

    /// Retain raw controls; the canvas proof separately uses effective disposal.
    pub(crate) proof fn raw_controls(self,b: Seq<u8>,doc: Doc)
        requires self.wf(b,doc),
        ensures doc.actl.is_some(),self.index<doc.frame_ranges@.len(),
            doc.frame_ranges@[self.index as int].delay_num==self.control.delay_num,
            doc.frame_ranges@[self.index as int].delay_den==self.control.delay_den,
            doc.frame_ranges@[self.index as int].dispose==self.control.dispose,
            doc.frame_ranges@[self.index as int].blend==self.control.blend,
            crate::iterator_canvas_model::rectangle(doc.view(),self.index as nat)
                ==crate::composite_model::rect(self.control.x,self.control.y,self.control.w,self.control.h),
    {
        reveal(FrameJob::wf);
        transport::control_fields(doc.frame_ranges@[self.index as int],self.control.view());
    }

    pub(crate) proof fn canvas_context(self,b: Seq<u8>,doc: Doc,p: crate::policy::Policy)
        requires self.wf(b,doc),
        ensures self.previous==crate::iterator_canvas_model::previous(doc.view(),self.index as nat),
            crate::iterator_canvas_model::rectangle(doc.view(),self.index as nat)==crate::composite_model::rect(self.control.x,self.control.y,self.control.w,self.control.h),
            crate::iterator_canvas_model::blend(doc.view(),self.index as nat)==(self.control.blend==1),
            crate::iterator_canvas_model::effective(doc.view(),self.index as nat)==self.effective_dispose,
            crate::iterator_canvas_model::reuse(doc.view(),self.index as nat)==self.reader.is_none(),
            crate::image::raster_context(doc,self.control.w,self.control.h,p)==crate::iterator_canvas_model::shape(doc.view(),p,self.index as nat),
            self.resume.previous()==crate::iterator_canvas_model::previous(doc.view(),self.index as nat+1),
    {
        reveal(FrameJob::wf);
        transport::control_fields(doc.frame_ranges@[self.index as int],self.control.view());
    }

    #[verifier::opaque]
    pub(crate) open spec fn wf(self, b: Seq<u8>, doc: Doc) -> bool {
        doc.actl.is_some() && self.index<doc.frame_ranges@.len() && self.resume.wf(b,doc)
        && previous_fits(self.previous,doc.ihdr.view())
        && self.previous==crate::iterator_canvas_model::previous(doc.view(),self.index as nat)
        && self.resume.index()==Some(self.index as nat+1)
        && self.resume.previous()==Some(((self.control.x,self.control.y,self.control.w,self.control.h),self.effective_dispose))
        // Milestone 0: the reuse resume (frame 0 default image) is committed as-is
        // by finish_job, seeded at the captured fcTL1, so it carries the pin.
        && (self.reader.is_none() ==> self.resume.pinned(doc))
        && self.effective_dispose<=2
        && transport::control_record(doc.frame_ranges@[self.index as int],self.control.view())
        && crate::walk_state::frame_fits(doc.frame_ranges@[self.index as int],doc.ihdr.view())
        && 1<=self.control.w<=doc.ihdr.w && 1<=self.control.h<=doc.ihdr.h
        && self.control.x as int+self.control.w as int<=doc.ihdr.w
        && self.control.y as int+self.control.h as int<=doc.ihdr.h
        && self.effective_dispose==(if self.index==0 && self.control.dispose==2 {1}else{self.control.dispose})
        && match self.reader {
            None=>self.index==0 && doc.info.default_is_frame
                && self.control.x==0 && self.control.y==0 && self.control.w==doc.ihdr.w && self.control.h==doc.ihdr.h,
            Some(reader)=>!(self.index==0 && doc.info.default_is_frame)
                && reader.wf() && reader.pos()==0 && reader.seg_steps()==0 && reader.core_steps()==0
                && reader.start_pos()==transport::frame_start(b,doc.frame_ranges@[self.index as int])
                && reader.bytes()==b && reader.is_fdat()
                && m::frame_stream(b,doc.view(),self.index as nat)==Some(reader.concat()),
        }
    }
}

/// Parse only after the checked selector supplies the validated wire site.
/// Milestone 0: with the positional pin `cursor == fcTL_index`, the control is
/// read DIRECTLY at the pinned offset (frame_at + parse) — the entry selector
/// loop (`next_selected_fctl`/`next_fctl`) is removed for every index. The
/// validated site comes from the successful walk (`select_frame`), so the direct
/// read needs no re-scan and no CRC.
#[verifier::spinoff_prover]
fn select_control(b: &[u8], doc: &Doc, index: u32, cursor: usize) -> (r: (Fctl,usize))
    requires source_document(b@,*doc),doc.actl.is_some(),index<doc.info.frame_count,
        cursor as nat==doc.frame_ranges@[index as int].control_offset,
    ensures transport::control_record(doc.frame_ranges@[index as int],r.0.view()),
        r.1==transport::frame_start(b@,doc.frame_ranges@[index as int]),
{
    proof {
        reveal(source_document);
        source_result(b@,*doc);
        source_frame_count(b@,*doc);
        transport::select_frame(b@,doc.view(),transport::header_end(b@),index as nat);
        assert(doc.view().frames==doc.frame_ranges@);
        // valid_site at fcTL_index gives model::frame(b,cursor).len==26 and the
        // control_record for the parsed fcTL; frame_start==its .next.
        assert(transport::valid_site(b@,doc.frame_ranges@[index as int]));
    }
    read_control(b,cursor)
}

fn read_control(b: &[u8], offset: usize) -> (r: (Fctl,usize))
    requires match model::frame(b@,offset as nat) {Ok(c)=>c.len==26,Err(_)=>false},
    ensures match model::frame(b@,offset as nat) {
        Ok(c)=>r.0.view()==crate::apng_model::parse_fctl(b@.subrange(c.data as int,(c.data+c.len) as int))
            && r.1==c.next,Err(_)=>false,
    },
{
    let c=match frame_at(b,offset) {Ok(c)=>c,Err(_)=>{assert(false);return (Fctl {w:0,h:0,x:0,y:0,delay_num:0,delay_den:0,dispose:0,blend:0},0);}};
    let control=Fctl::parse(&b[c.data..c.data+26]);
    (control,c.next)
}

/// Seed the next frame's state at the carried data-reader boundary. The
/// boundary need not equal this frame's data start; it only has to select the
/// same next fcTL (next_frame-invariant), which the forward cursor guarantees.
pub(crate) fn resume_state(b: &[u8], doc: &Doc, index: u32, boundary: usize, control: Fctl, dispose: u8) -> (r: FrameState)
    requires source_document(b@,*doc),doc.actl.is_some(),index<doc.info.frame_count,
        transport::next_frame(b@,boundary as nat)
            ==transport::next_frame(b@,transport::frame_start(b@,doc.frame_ranges@[index as int])),
        1<=control.w,1<=control.h,control.x as int+control.w as int<=doc.ihdr.w,
        control.y as int+control.h as int<=doc.ihdr.h,dispose<=2,
        transport::control_record(doc.frame_ranges@[index as int],control.view()),
        dispose==(if index==0 && control.dispose==2 {1}else{control.dispose}),
    ensures r.wf(b@,*doc),r.index()==Some(index as nat+1),
        r.previous()==Some(((control.x,control.y,control.w,control.h),dispose)),
        r.cursor()==Some(boundary as nat),
        // Milestone 0: the resume is positionally pinned when its boundary lands
        // on the next frame's control offset (or no next frame exists). finish_job
        // supplies this from the moved selector advance's terminal fcTL.
        (index as nat+1>=doc.frame_ranges@.len()
            || boundary as nat==doc.frame_ranges@[index as int+1].control_offset)
            ==> r.pinned(*doc),
{
    proof {
        source_frame_count(b@,*doc);
        source_result(b@,*doc);
        transport::control_fields(doc.frame_ranges@[index as int],control.view());
        assert((index as nat)<doc.frame_ranges@.len());
        assert(crate::iterator_canvas_model::previous(doc.view(),index as nat+1)==Some(((control.x,control.y,control.w,control.h),dispose)));
        transport::resume_cursor_wf(b@,doc.view(),transport::header_end(b@),index as nat,boundary as nat);
    }
    FrameState {kind:Kind::Anim {index:index+1,cursor:boundary,
        previous:Some(((control.x,control.y,control.w,control.h),dispose)),successor:0}}
}

} // verus!
