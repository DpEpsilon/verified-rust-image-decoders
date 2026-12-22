//! Entry points (SPEC P1, P15–P17): `try_decode_still`, `try_decode_still16`,
//! their policy variants, the frame iterator `Frames` and `try_icc_profile`;
//! the closed error list (P18); `Info` (P8.3).
//!
//! Every entry point runs the structural walk to IEND first (`walk.rs`); only
//! then does it reserve, through the sealed guard, in the order of SPEC P20.
//! M3 guard helpers borrow a real sealed log owned by each call's Trace.
//! The Strict ICC entry composes its full result/log equation; complete public
//! still/frame log/decoder composition remains separate from these helpers.

use alloc::vec::Vec;

use inflate_verus::limits::WINDOW_MAX;
use inflate_verus::{inflate_zlib_into, inflate_zlib_measure, InflateError, InflateOptions, SegmentSlices, Status};

use crate::alloc_guard::sites::{try_empty, TryError};
use crate::alloc_guard::{try_zeroed, AllocLog, AllocSite, OutOfMemory};
use crate::image::{decode_image, raw_size, Sink};
use crate::limits::MAX_ICC;
use crate::policy::{Policy, Profile, STRICT};
use crate::reader::IdatReader;
use crate::frame_state::{FrameState, Step};
#[cfg(verus_only)]
use crate::raster_model as raster;
#[cfg(verus_only)]
use crate::composite_model as composite;
#[cfg(verus_only)]
use crate::paint_model as paint;
#[cfg(verus_only)]
use crate::iterator_log_model as iterlog;
#[cfg(verus_only)]
use crate::iterator_data_model as iterdata;
#[cfg(verus_only)]
use crate::iterator_canvas_model as canvas_model;
#[cfg(verus_only)]
use inflate_verus::Segments;
use crate::walk::{Doc, Ihdr};

use vstd::prelude::*;

// Native builds retain only the zero-sized carrier of the erased history.
#[cfg(verus_only)]
type CallHistory = crate::iterator_data_model::History;
#[cfg(not(verus_only))]
type CallHistory = ();
#[cfg(verus_only)]
type CallCanvas = crate::iterator_canvas_model::Trace;
#[cfg(not(verus_only))]
type CallCanvas = ();
#[cfg(verus_only)]
type CallWork = crate::frame_activity::Work;
#[cfg(not(verus_only))]
type CallWork = ();
#[cfg(verus_only)]
pub(crate) type IteratorActivity = crate::frame_activity::Trace;
#[cfg(not(verus_only))]
pub(crate) type IteratorActivity = ();

verus! {

/// The closed, case-sensitive error set of P18 (62 names), in check order.
/// Allocation failure is not in this set (`TryError::OutOfMemory`, P20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    FileTooLarge,
    BadSignature,
    TruncatedChunk,
    ChunkTooLong,
    InvalidChunkType,
    CrcMismatch,
    MissingIhdr,
    InvalidChunkLength,
    InvalidDimensions,
    OutputTooLarge,
    InvalidColorTypeDepth,
    UnsupportedCompressionMethod,
    UnsupportedFilterMethod,
    UnsupportedInterlaceMethod,
    UnknownCriticalChunk,
    DuplicateChunk,
    ChunkOutOfOrder,
    MissingPalette,
    UnexpectedPalette,
    InvalidPalette,
    NonConsecutiveIdat,
    MissingImageData,
    MissingIend,
    TrailingBytes,
    InvalidTransparency,
    InvalidGamma,
    InvalidSrgb,
    InvalidIccp,
    InvalidSbit,
    InvalidCicp,
    InvalidBackground,
    InvalidHistogram,
    InvalidPhys,
    InvalidSplt,
    InvalidExif,
    InvalidTime,
    InvalidText,
    MissingAnimationControl,
    InvalidAnimationControl,
    TooManyFrames,
    InvalidFrameControl,
    SequenceError,
    UnexpectedFrameData,
    MissingFrameData,
    FrameCountMismatch,
    PixelBudgetExceeded,
    InvalidZlibHeader,
    UnsupportedZlibMethod,
    ZlibPresetDictionary,
    InvalidBlockType,
    StoredLengthMismatch,
    InvalidCodeLengths,
    InvalidSymbol,
    DistanceTooFar,
    TruncatedZlib,
    AdlerMismatch,
    TrailingZlibData,
    TruncatedImageData,
    ExcessImageData,
    InvalidFilterType,
    PaletteIndexOutOfRange,
    IccProfileTooLarge,
}

impl Error {
    /// The P18 spelling. `'static`, never allocates.
    pub fn name(&self) -> &'static str {
        match self {
            Error::FileTooLarge => "FileTooLarge",
            Error::BadSignature => "BadSignature",
            Error::TruncatedChunk => "TruncatedChunk",
            Error::ChunkTooLong => "ChunkTooLong",
            Error::InvalidChunkType => "InvalidChunkType",
            Error::CrcMismatch => "CrcMismatch",
            Error::MissingIhdr => "MissingIhdr",
            Error::InvalidChunkLength => "InvalidChunkLength",
            Error::InvalidDimensions => "InvalidDimensions",
            Error::OutputTooLarge => "OutputTooLarge",
            Error::InvalidColorTypeDepth => "InvalidColorTypeDepth",
            Error::UnsupportedCompressionMethod => "UnsupportedCompressionMethod",
            Error::UnsupportedFilterMethod => "UnsupportedFilterMethod",
            Error::UnsupportedInterlaceMethod => "UnsupportedInterlaceMethod",
            Error::UnknownCriticalChunk => "UnknownCriticalChunk",
            Error::DuplicateChunk => "DuplicateChunk",
            Error::ChunkOutOfOrder => "ChunkOutOfOrder",
            Error::MissingPalette => "MissingPalette",
            Error::UnexpectedPalette => "UnexpectedPalette",
            Error::InvalidPalette => "InvalidPalette",
            Error::NonConsecutiveIdat => "NonConsecutiveIdat",
            Error::MissingImageData => "MissingImageData",
            Error::MissingIend => "MissingIend",
            Error::TrailingBytes => "TrailingBytes",
            Error::InvalidTransparency => "InvalidTransparency",
            Error::InvalidGamma => "InvalidGamma",
            Error::InvalidSrgb => "InvalidSrgb",
            Error::InvalidIccp => "InvalidIccp",
            Error::InvalidSbit => "InvalidSbit",
            Error::InvalidCicp => "InvalidCicp",
            Error::InvalidBackground => "InvalidBackground",
            Error::InvalidHistogram => "InvalidHistogram",
            Error::InvalidPhys => "InvalidPhys",
            Error::InvalidSplt => "InvalidSplt",
            Error::InvalidExif => "InvalidExif",
            Error::InvalidTime => "InvalidTime",
            Error::InvalidText => "InvalidText",
            Error::MissingAnimationControl => "MissingAnimationControl",
            Error::InvalidAnimationControl => "InvalidAnimationControl",
            Error::TooManyFrames => "TooManyFrames",
            Error::InvalidFrameControl => "InvalidFrameControl",
            Error::SequenceError => "SequenceError",
            Error::UnexpectedFrameData => "UnexpectedFrameData",
            Error::MissingFrameData => "MissingFrameData",
            Error::FrameCountMismatch => "FrameCountMismatch",
            Error::PixelBudgetExceeded => "PixelBudgetExceeded",
            Error::InvalidZlibHeader => "InvalidZlibHeader",
            Error::UnsupportedZlibMethod => "UnsupportedZlibMethod",
            Error::ZlibPresetDictionary => "ZlibPresetDictionary",
            Error::InvalidBlockType => "InvalidBlockType",
            Error::StoredLengthMismatch => "StoredLengthMismatch",
            Error::InvalidCodeLengths => "InvalidCodeLengths",
            Error::InvalidSymbol => "InvalidSymbol",
            Error::DistanceTooFar => "DistanceTooFar",
            Error::TruncatedZlib => "TruncatedZlib",
            Error::AdlerMismatch => "AdlerMismatch",
            Error::TrailingZlibData => "TrailingZlibData",
            Error::TruncatedImageData => "TruncatedImageData",
            Error::ExcessImageData => "ExcessImageData",
            Error::InvalidFilterType => "InvalidFilterType",
            Error::PaletteIndexOutOfRange => "PaletteIndexOutOfRange",
            Error::IccProfileTooLarge => "IccProfileTooLarge",
        }
    }

    /// The eleven inflate errors keep their names (P9, P10).
    pub(crate) fn from_inflate(e: InflateError) -> (r: Error)
        ensures r==crate::icc_model::inflate_error(e),
    {
        match e {
            InflateError::TruncatedZlib => Error::TruncatedZlib,
            InflateError::InvalidZlibHeader => Error::InvalidZlibHeader,
            InflateError::UnsupportedZlibMethod => Error::UnsupportedZlibMethod,
            InflateError::ZlibPresetDictionary => Error::ZlibPresetDictionary,
            InflateError::InvalidBlockType => Error::InvalidBlockType,
            InflateError::StoredLengthMismatch => Error::StoredLengthMismatch,
            InflateError::InvalidCodeLengths => Error::InvalidCodeLengths,
            InflateError::InvalidSymbol => Error::InvalidSymbol,
            InflateError::DistanceTooFar => Error::DistanceTooFar,
            InflateError::AdlerMismatch => Error::AdlerMismatch,
            InflateError::TrailingZlibData => Error::TrailingZlibData,
        }
    }
}

} // verus!

verus! {

/// The `recovered` events reachable in RecommendedBeta (OPTIONS.md R1, R3,
/// R4; R2 and R5 are unreachable there). Strict never sets one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Events {
    pub r1: bool,
    pub r3: bool,
    pub r4: bool,
}

impl Events {
    pub(crate) open spec fn view(self) -> crate::document_model::Events {
        crate::document_model::Events {r1:self.r1,r3:self.r3,r4:self.r4}
    }
    pub(crate) fn discard_trns(&mut self, kind: crate::kind::Kind, ct: u8)
        ensures final(self).r1 == (old(self).r1 || (kind.view()==crate::walk_model::Name::Trns && (ct==0 || ct==2 || ct==3))),
            final(self).r3==old(self).r3,final(self).r4==old(self).r4,
    {
        if matches!(kind,crate::kind::Kind::Trns) && (ct==0 || ct==2 || ct==3) {self.r1=true;}
    }
    pub(crate) fn any(&self) -> (r: bool)
        ensures r==(self.r1 || self.r3 || self.r4),
    {
        self.r1 || self.r3 || self.r4
    }
    /// The event names in sorted order (`None` for an event that did not occur).
    #[cfg(feature = "test-records")]
    fn names(&self) -> [Option<&'static str>; 3] {
        [
            if self.r1 { Some("R1") } else { None },
            if self.r3 { Some("R3") } else { None },
            if self.r4 { Some("R4") } else { None },
        ]
    }
}

/// Three-valued metadata access (PNG-Q4, P8.3): absent, discarded by the
/// profile, or present. Strict never reports `Discarded` (it fails instead).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Meta<T> {
    Absent,
    Discarded,
    Present(T),
}

impl<T> Meta<T> {
    pub(crate) fn discard(&mut self)
        ensures *final(self) == match *old(self) {Self::Absent=>Self::Discarded,other=>other},
    {
        if let Meta::Absent = self {
            *self = Meta::Discarded;
        }
    }
}

/// tIME (P8.1), raw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// P8.3: the IHDR fields and the raw values of the colour and metadata chunks.
/// Byte ranges are `(offset, length)` into the caller's input; nothing is
/// copied. No ancillary value except tRNS changes a pixel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info {
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub color_type: u8,
    pub interlace: u8,
    /// PLTE entries (0 without PLTE).
    pub palette_entries: u32,
    pub trns: Meta<()>,
    pub gama: Meta<u32>,
    pub chrm: Meta<[u32; 8]>,
    pub srgb: Meta<u8>,
    /// The iCCP profile name's byte range.
    pub iccp_name: Meta<(usize, usize)>,
    /// sBIT values and their count (1–4).
    pub sbit: Meta<([u8; 4], u8)>,
    pub cicp: Meta<[u8; 4]>,
    pub mdcv: Meta<[u8; 24]>,
    pub clli: Meta<[u32; 2]>,
    /// bKGD: the palette index, the grey value, or the RGB values.
    pub bkgd: Meta<[u16; 3]>,
    /// pHYs: x and y pixels per unit, unit.
    pub phys: Meta<(u32, u32, u8)>,
    /// eXIf's byte range.
    pub exif: Meta<(usize, usize)>,
    pub time: Meta<Time>,
    /// acTL `num_plays` (raw), for the frame iterator; `None` without acTL.
    pub num_plays: Option<u32>,
    /// fcTL frames in the stream (0 without acTL).
    pub frame_count: u32,
    /// Whether the default image is frame 0 (an fcTL precedes the first IDAT).
    pub default_is_frame: bool,
}

impl Info {
    pub(crate) fn new(h: &Ihdr) -> (r: Info)
        ensures r.view() == crate::document_model::initial_info(h.view()),r.ranges_wf(0),r.repr_wf(),
    {
        let r=Info {
            width: h.w,
            height: h.h,
            bit_depth: h.depth,
            color_type: h.ct,
            interlace: h.interlace,
            palette_entries: 0,
            trns: Meta::Absent,
            gama: Meta::Absent,
            chrm: Meta::Absent,
            srgb: Meta::Absent,
            iccp_name: Meta::Absent,
            sbit: Meta::Absent,
            cicp: Meta::Absent,
            mdcv: Meta::Absent,
            clli: Meta::Absent,
            bkgd: Meta::Absent,
            phys: Meta::Absent,
            exif: Meta::Absent,
            time: Meta::Absent,
            num_plays: None,
            frame_count: 0,
            default_is_frame: false,
        };
        proof { assert(r.view().slots =~= crate::document_model::initial_info(h.view()).slots); }
        r
    }
}

} // verus!

verus! {

/// The default image as RGBA8 (P15): `4·width·height` bytes, top row first,
/// non-premultiplied.
#[derive(Debug, Clone)]
pub struct Still {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub info: Info,
}

/// The default image as RGBA16 (P13.3): `8·width·height` bytes, four samples
/// per pixel, each big-endian.
#[derive(Debug, Clone)]
pub struct Still16 {
    pub width: u32,
    pub height: u32,
    pub rgba16: Vec<u8>,
    pub info: Info,
}

/// No byte-range metadata changes while assembling the returned still.
fn assemble_still(doc: Doc,rgba: Vec<u8>) -> (r: Still)
    ensures r.width==doc.ihdr.w,r.height==doc.ihdr.h,r.info==doc.info,r.rgba==rgba,
{Still {width:doc.ihdr.w,height:doc.ihdr.h,rgba,info:doc.info}}
fn assemble_still16(doc: Doc,rgba16: Vec<u8>) -> (r: Still16)
    ensures r.width==doc.ihdr.w,r.height==doc.ihdr.h,r.info==doc.info,r.rgba16==rgba16,
{Still16 {width:doc.ihdr.w,height:doc.ihdr.h,rgba16,info:doc.info}}

/// One public call's runtime request record and owned, sealed logical log.
pub(crate) struct Trace {
    sites: [(AllocSite, usize); 3],
    n: usize,
    log: Tracked<AllocLog>,
}
impl Trace {
    closed spec fn log_view(&self) -> Seq<(AllocSite,nat,bool)> {self.log@.view()}
    closed spec fn prefix_recorded(&self, count: nat) -> bool {
        count<=3 && count<=self.log_view().len()
        && forall|i: int| 0<=i<count ==> self.sites@[i].0==self.log_view()[i].0
            && self.sites@[i].1==self.log_view()[i].1
    }
    closed spec fn wf(&self) -> bool {
        self.n==self.log_view().len() && self.prefix_recorded(self.n as nat)
    }
    fn new() -> (r: Self)
        ensures r.wf(),r.n==0,r.log_view()==Seq::<(AllocSite,nat,bool)>::empty(),
    {
        let tracked log=crate::alloc_guard::new_log();
        Self {sites:[(AllocSite::Raw,0);3],n:0,log:Tracked(log)}
    }
    /// Record after the guard logs its success/failure; public return traces
    /// include the request on both paths, without an unsealed log mutation.
    fn record(&mut self, site: AllocSite, elements: usize)
        requires old(self).n<3,old(self).log_view().len()==old(self).n+1,
            old(self).prefix_recorded(old(self).n as nat),
            old(self).log_view().last().0==site,old(self).log_view().last().1==elements,
        ensures final(self).wf(),final(self).n==old(self).n+1,
            final(self).log_view()==old(self).log_view(),
    {
        self.sites[self.n]=(site,elements);
        self.n+=1;
    }
    fn into_log(self) -> (r: Tracked<AllocLog>)
        ensures r@.view()==self.log_view(),
    {self.log}
    #[cfg(feature = "test-records")]
    fn list(&self) -> (r: ([(AllocSite, usize); 3], usize))
        ensures r==(self.sites,self.n),
    {(self.sites,self.n)}
}
fn oom(o: OutOfMemory) -> (r: TryError)
    ensures r==TryError::OutOfMemory(o),
{TryError::OutOfMemory(o)}

} // verus!

verus! {

/// Actual Raw/Output prefix, borrowing this call's sealed log.
fn reserve_image(doc: &Doc, out_bytes: usize, trace: &mut Trace) -> (r: Result<(Vec<u8>,Vec<u8>),TryError>)
    requires doc.ihdr.wf(),1<=out_bytes<=crate::alloc_guard::MAX_BYTES,
        old(trace).wf(),old(trace).n==0,
    ensures final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        crate::alloc_guard::req_of_log(final(trace).log_view()).is_prefix_of(seq![
            (AllocSite::Raw,crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)),
            (AllocSite::Output,out_bytes as nat)]),
        match r {Ok((raw,out))=>
            raw@==Seq::new(crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat),|_i: int|0u8)
            && out@==Seq::new(out_bytes as nat,|_i: int|0u8)
            && final(trace).log_view()==seq![(AllocSite::Raw,raw@.len(),true),(AllocSite::Output,out_bytes as nat,true)],
            Err(TryError::Format(_))=>false,
            Err(TryError::OutOfMemory(_))=>final(trace).log_view().len()==1 || final(trace).log_view().len()==2},
{
    let mut work=crate::work::Work::new();
    reserve_image_work(doc,out_bytes,trace,&mut work)
}

fn reserve_image_work(doc: &Doc, out_bytes: usize, trace: &mut Trace, work: &mut crate::work::Work) -> (r: Result<(Vec<u8>,Vec<u8>),TryError>)
    requires doc.ihdr.wf(),1<=out_bytes<=crate::alloc_guard::MAX_BYTES,
        old(trace).wf(),old(trace).n==0,
    ensures crate::work::core_bound(*old(work),*final(work),(7+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)+out_bytes) as nat),
        final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        crate::alloc_guard::req_of_log(final(trace).log_view()).is_prefix_of(seq![
            (AllocSite::Raw,crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)),
            (AllocSite::Output,out_bytes as nat)]),
        match r {Ok((raw,out))=>
            raw@==Seq::new(crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat),|_i: int|0u8)
            && out@==Seq::new(out_bytes as nat,|_i: int|0u8)
            && final(trace).log_view()==seq![(AllocSite::Raw,raw@.len(),true),(AllocSite::Output,out_bytes as nat,true)],
            Err(TryError::Format(_))=>false,
            Err(TryError::OutOfMemory(_))=>final(trace).log_view().len()==1 || final(trace).log_view().len()==2},
{
    let bytes=crate::image::raw_size_work(&doc.ihdr,doc.ihdr.w,doc.ihdr.h, work);
    proof {crate::limits::caps_ok();}
    let n=bytes as usize;
    let result=try_zeroed(AllocSite::Raw,n,Tracked(trace.log.borrow_mut()));
    trace.record(AllocSite::Raw,n);
    let raw=match result {Ok(v)=>{work.core(n);v},Err(o)=>return Err(oom(o))};
    let result=try_zeroed(AllocSite::Output,out_bytes,Tracked(trace.log.borrow_mut()));
    trace.record(AllocSite::Output,out_bytes);
    match result {Ok(out)=>{work.core(out_bytes);Ok((raw,out))},Err(o)=>Err(oom(o))}
}

fn reserve_saved(n: usize,Tracked(log): Tracked<&mut AllocLog>) -> (r: Result<Vec<u8>,TryError>)
    requires 1<=n<=crate::alloc_guard::MAX_BYTES,old(log).view().len()==2,crate::alloc_guard::all_ok(old(log).view()),
    ensures final(log).view()==old(log).view().push((AllocSite::Saved,n as nat,r.is_ok())),
        crate::alloc_guard::sites::log_tied(r,final(log).view()),
        match r {Ok(v)=>v@==Seq::new(n as nat,|_i: int|0u8),Err(TryError::OutOfMemory(_))=>true,_=>false},
{
    let result=try_zeroed(AllocSite::Saved,n,Tracked(log));
    match result {Ok(v)=>Ok(v),Err(o)=>Err(oom(o))}
}

fn reserve_icc_window(trace: &mut Trace) -> (r: Result<Vec<u8>,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        final(trace).log_view()==seq![(AllocSite::IccWindow,WINDOW_MAX as nat,r.is_ok())],
        match r {Ok(v)=>v@==Seq::new(WINDOW_MAX as nat,|_i: int|0u8),Err(TryError::OutOfMemory(_))=>true,_=>false},
{
    proof {crate::limits::caps_ok();assert(1<=WINDOW_MAX) by (bit_vector);}
    let result=try_zeroed(AllocSite::IccWindow,WINDOW_MAX,Tracked(trace.log.borrow_mut()));
    trace.record(AllocSite::IccWindow,WINDOW_MAX);
    match result {Ok(v)=>Ok(v),Err(o)=>Err(oom(o))}
}

fn reserve_icc(n: usize, trace: &mut Trace) -> (r: Result<Vec<u8>,TryError>)
    requires n<=MAX_ICC,old(trace).wf(),old(trace).n==1,
        crate::alloc_guard::all_ok(old(trace).log_view()),
    ensures final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        final(trace).log_view()==old(trace).log_view().push((AllocSite::Icc,n as nat,r.is_ok())),
        match r {Ok(v)=>v@==Seq::new(n as nat,|_i: int|0u8),Err(TryError::OutOfMemory(_))=>n>0,_=>false},
{
    proof {crate::limits::caps_ok();}
    let result=if n==0 {try_empty(AllocSite::Icc,Tracked(trace.log.borrow_mut()))}
        else {try_zeroed(AllocSite::Icc,n,Tracked(trace.log.borrow_mut()))};
    trace.record(AllocSite::Icc,n);
    match result {Ok(v)=>Ok(v),Err(o)=>Err(oom(o))}
}

spec fn prepared_image_view(r: Result<(Doc,Vec<u8>,Vec<u8>),TryError>) -> Result<crate::document_model::Doc,TryError> {
    match r {Ok((doc,_,_))=>Ok(doc.view()),Err(e)=>Err(e)}
}

/// Gap (c) (T12 M3): the constructor prefix's `(R, N)` shape, as a pure spec of
/// `(b, pol)`. On a successful walk `MWF_p(b) = Done(doc)` it is `(raw(doc),
/// w·h)`; on a walk/format failure it is `(0, 0)` (no document, so the failure
/// charge collapses to the walk's `≤ 32|b|+512`). This lets `prepare_image_work`
/// export an UNCONDITIONAL frames work bound (holding on the walk-failure early
/// return too), so `with_trace` can bound the counter on every error return.
pub(crate) open spec fn frames_shape(b: Seq<u8>, pol: Policy) -> (nat,nat) {
    match crate::document_model::MWF_p(b, pol.walk_view()) {
        crate::document_model::Outcome::Done(doc,_)=>
            (crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr),doc.ihdr.width as nat,doc.ihdr.height as nat),
                (doc.ihdr.width as nat)*(doc.ihdr.height as nat)),
        _=>(0,0),
    }
}

/// The actual still/constructor prefix: walk fully before either reservation.
fn prepare_image(b: &[u8], pol: &Policy, frames: bool, wide: bool,
    ev: &mut Events, trace: &mut Trace, cap: &mut usize, cap0: &mut usize) -> (r: Result<(Doc,Vec<u8>,Vec<u8>),TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures *pol==STRICT ==> final(ev).view()==crate::document_model::no_events(),
        frames && *pol==STRICT ==> crate::frame_equivalence::request_bounds(b@),
        !frames ==> crate::policy_still_equivalence::header_facts(b@,*pol,wide),
        !frames && *pol==STRICT ==> crate::still_equivalence::header_facts(b@,wide),
        final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        crate::allocation_model::image_prepared(b@,pol.walk_view(),frames,wide,prepared_image_view(r),final(ev).view(),final(trace).log_view()),
        match r {Ok((doc,raw,out))=>doc.wf(b@) && (doc.ihdr.ct==3 ==> doc.plte.is_some()) && doc.ihdr.wf() && b.len()<=crate::limits::MAX_INPUT && crate::transport_model::idat_result(b@,doc.view())
            && crate::layout_model::image_buffers(doc.ihdr.view(),wide,raw@,out@)
            && out.len()<=crate::alloc_guard::MAX_BYTES
            && raw@==Seq::new(raw@.len(),|_i: int|0u8) && out@==Seq::new(out@.len(),|_i: int|0u8)
            && (frames ==> crate::frame_state::source_document(b@,doc))
            && (frames ==> crate::frame_capture::successor_seeds(b@,doc.frame_ranges@,*final(cap) as nat))
            && (frames ==> crate::frame_capture::first_seeds(b@,doc.frame_ranges@,*final(cap0) as nat)),Err(_)=>true},
{
    let mut work=crate::work::Work::new();
    prepare_image_work(b,pol,frames,wide,ev,trace,&mut work,cap,cap0)
}

fn prepare_image_work(b: &[u8], pol: &Policy, frames: bool, wide: bool,
    ev: &mut Events, trace: &mut Trace, work: &mut crate::work::Work, cap: &mut usize, cap0: &mut usize) -> (r: Result<(Doc,Vec<u8>,Vec<u8>),TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures !frames && *pol==STRICT ==> crate::work::core_bound(*old(work),*final(work),(16*b.len()+263+crate::work::still_shape(b@).0+8*crate::work::still_shape(b@).1) as nat),
        !frames && *pol==STRICT ==> match r {Ok((doc,raw,_))=>
            crate::work::still_shape(b@).0==raw.len()
            && crate::work::still_shape(b@).1==(doc.ihdr.w as nat)*(doc.ihdr.h as nat),_=>true},
        // Milestone 1: the STRICT-pinned `still_shape` bound above is the STRICT
        // corollary of this policy-independent form. The loop counts are the
        // same for every option tuple (policy drives event recording and
        // recovery, not which loops run), so the still-path work bound holds for
        // EVERY record, stated against the ACTUAL returned document's raw size
        // and area (sound where a lenient policy recovers a document STRICT does
        // not). Discharged directly from the unguarded inner bounds of
        // `callers::still_work` and `reserve_image_work` (no STRICT needed).
        !frames ==> match r {Ok((doc,raw,_))=>crate::work::core_bound(*old(work),*final(work),
            (16*b.len()+263+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)
                +8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) as nat),_=>true},
        // Gap (c) (T12 M3): the frames path routes still+constructor through ONE
        // `Work` via `callers::frames_work`, which charges the walk and its R4
        // re-walk at the policy-uniform `32|b|+512`, then `reserve_image_work`
        // adds `7 + raw(doc) + out_bytes` with `out_bytes <= 8·(w·h)`. Stated
        // against the ACTUAL returned document (policy-independent), like the
        // still form above.
        frames ==> match r {Ok((doc,raw,_))=>crate::work::core_bound(*old(work),*final(work),
            (32*b.len()+519+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)
                +8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) as nat),_=>true},
        // Gap (c) (T12 M3): the UNCONDITIONAL frames bound — holds on the
        // walk-failure early return (`frames_shape = (0,0)`, work `≤ 32|b|+512`)
        // and on reservation/data error returns (`frames_shape = (raw(doc),w·h)`
        // of the walked document). Lets `with_trace` bound the counter at every
        // error return and discharge `constructor_failure_capstone`.
        frames ==> crate::work::core_bound(*old(work),*final(work),
            (32*b.len()+519+frames_shape(b@,*pol).0+8*frames_shape(b@,*pol).1) as nat),
        *pol==STRICT ==> final(ev).view()==crate::document_model::no_events(),
        frames && *pol==STRICT ==> crate::frame_equivalence::request_bounds(b@),
        !frames ==> crate::policy_still_equivalence::header_facts(b@,*pol,wide),
        !frames && *pol==STRICT ==> crate::still_equivalence::header_facts(b@,wide),
        final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        crate::allocation_model::image_prepared(b@,pol.walk_view(),frames,wide,prepared_image_view(r),final(ev).view(),final(trace).log_view()),
        match r {Ok((doc,raw,out))=>doc.wf(b@) && (doc.ihdr.ct==3 ==> doc.plte.is_some()) && doc.ihdr.wf() && b.len()<=crate::limits::MAX_INPUT && crate::transport_model::idat_result(b@,doc.view())
            && crate::layout_model::image_buffers(doc.ihdr.view(),wide,raw@,out@)
            && out.len()<=crate::alloc_guard::MAX_BYTES
            && raw@==Seq::new(raw@.len(),|_i: int|0u8) && out@==Seq::new(out@.len(),|_i: int|0u8)
            && (frames ==> crate::frame_state::source_document(b@,doc))
            && (frames ==> crate::frame_capture::successor_seeds(b@,doc.frame_ranges@,*final(cap) as nat))
            && (frames ==> crate::frame_capture::first_seeds(b@,doc.frame_ranges@,*final(cap0) as nat)),Err(_)=>true},
{
    hide(Doc::wf);hide(crate::transport_model::idat_result);hide(crate::layout_model::raw);
    hide(crate::document_model::MWF_p);hide(crate::document_model::MW_p);
    let result=if frames {crate::callers::frames_work(b,pol,ev,work,cap,cap0)}else{crate::callers::still_work(b,pol,ev, work)};
    // Milestone 1: on the still path, `still_work` charged `work` by at most
    // 16*|b|+256 (unguarded, policy-independent). Snapshot here to chain with
    // the reserve charge into the doc-form bound without STRICT.
    let ghost w_mid=*work;
    proof {
        if !frames && *pol==STRICT {
            crate::walk_policy::profiles_project_exactly();
            match &result {
                Ok(doc)=>{
                    crate::still_equivalence::header_request_bounds(doc.ihdr.view(),wide);
                    assert(crate::still_equivalence::header_facts(b@,wide));
                },Err(_)=>{assert(crate::still_equivalence::header_facts(b@,wide));},
            }
        }
    }
    proof {
        if !frames {
            crate::policy_still_model::walk_exact(*pol);
            match &result {
                Ok(doc)=>{crate::still_equivalence::header_request_bounds(doc.ihdr.view(),wide);},
                Err(_)=>{},
            }
            assert(crate::policy_still_equivalence::header_facts(b@,*pol,wide));
        }
    }
    proof {
        if frames && *pol==STRICT {
            crate::walk_policy::profiles_project_exactly();
            match &result {
                Ok(doc)=>{crate::still_equivalence::header_request_bounds(doc.ihdr.view(),false);},
                Err(_)=>{},
            }
            assert(crate::frame_equivalence::request_bounds(b@));
        }
    }
    // Gap (c): the walk-failure early return. `frames_work` left `work` at `w_mid`
    // (`≤ 32|b|+512`) and the walk error makes `MWF_p` an `Error`, so
    // `frames_shape = (0,0)` and the UNCONDITIONAL frames bound holds here.
    proof {
        if frames {
            // work == w_mid ≤ 32|b|+512 (frames_work). frames_shape components are
            // `nat` (≥ 0), so 32|b|+512 ≤ 32|b|+519+fs.0+8·fs.1 — the unconditional
            // bound widens from the walk charge alone, no MWF_p reduction needed.
            assert(crate::work::core_bound(*old(work),*work,(32*b.len()+512) as nat));
            assert(32*b.len()+512 <= 32*b.len()+519+frames_shape(b@,*pol).0+8*frames_shape(b@,*pol).1);
        }
    }
    let doc=match result {Err(e)=>return Err(e),Ok(doc)=>doc};
    proof {if frames {crate::frame_state::source_palette(b@,doc);}}
    proof {
        if !frames && *pol==STRICT {
            assert(crate::work::still_shape(b@).0==crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat));
            assert(crate::work::still_shape(b@).1==(doc.ihdr.w as nat)*(doc.ihdr.h as nat));
        }
    }
    let out_bytes=crate::image::output_size(&doc.ihdr,wide);
    proof {
        assert(out_bytes<=8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) by (nonlinear_arith)
            requires out_bytes==(if wide {8int}else{4int})*(doc.ihdr.w as int)*(doc.ihdr.h as int);
    }
    let rr=reserve_image_work(&doc,out_bytes,trace, work);
    proof {
        // Chain the two unguarded core_bound facts for the still path: entry ->
        // w_mid (still_work, <= 16*|b|+256) and w_mid -> final (reserve_image_work,
        // <= 7 + raw(doc) + out_bytes, with out_bytes <= 8*w*h). core_bound is
        // additive and seg is preserved by both, so the sum bound holds for every
        // policy, stated against the actual returned document.
        if !frames {
            assert(out_bytes<=8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) by (nonlinear_arith)
                requires out_bytes==(if wide {8int}else{4int})*(doc.ihdr.w as int)*(doc.ihdr.h as int);
            assert(crate::work::core_bound(*old(work),w_mid,(16*b.len()+256) as nat));
            assert(crate::work::core_bound(w_mid,*work,
                (7+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)+out_bytes) as nat));
            assert(crate::work::core_bound(*old(work),*work,
                (16*b.len()+263+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)
                    +8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) as nat));
        }
        // Gap (c): the parallel chain for the frames path. frames_work charged
        // entry -> w_mid by <= 32|b|+512 (two policy-uniform passes), then
        // reserve_image_work charged w_mid -> final by <= 7 + raw(doc) + out_bytes.
        if frames {
            assert(out_bytes<=8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) by (nonlinear_arith)
                requires out_bytes==(if wide {8int}else{4int})*(doc.ihdr.w as int)*(doc.ihdr.h as int);
            assert(crate::work::core_bound(*old(work),w_mid,(32*b.len()+512) as nat));
            assert(crate::work::core_bound(w_mid,*work,
                (7+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)+out_bytes) as nat));
            assert(crate::work::core_bound(*old(work),*work,
                (32*b.len()+519+crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat)
                    +8*((doc.ihdr.w as nat)*(doc.ihdr.h as nat))) as nat));
            // Gap (c): the walk succeeded, so `MWF_p = Done(doc.view())` and
            // `frames_shape = (raw(doc), w·h)` — tying the unconditional bound to
            // the just-proved doc-form (holds on the reservation-error return too,
            // since reserve_image_work's core_bound is unconditional).
            assert(frames_shape(b@,*pol).0==crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat));
            assert(frames_shape(b@,*pol).1==(doc.ihdr.w as nat)*(doc.ihdr.h as nat));
        }
    }
    match rr {
        Err(e)=>Err(e),Ok((raw,out))=>Ok((doc,raw,out)),
    }
}

spec fn prepared_icc_view(r: Result<Option<(Doc,Vec<u8>)>,TryError>) -> Result<Option<crate::document_model::Doc>,TryError> {
    match r {Ok(Some((doc,_)))=>Ok(Some(doc.view())),Ok(None)=>Ok(None),Err(e)=>Err(e)}
}

/// The actual ICC prefix: no profile means no reservation; otherwise Window
/// precedes zlib validation, after the successful structural walk.
fn prepare_icc(b: &[u8], ev: &mut Events, trace: &mut Trace) -> (r: Result<Option<(Doc,Vec<u8>)>,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures final(trace).wf(),crate::alloc_guard::sites::log_tied(r,final(trace).log_view()),
        crate::allocation_model::icc_prepared(b@,prepared_icc_view(r),final(ev).view(),final(trace).log_view()),
        match r {Ok(Some((doc,ring)))=>doc.wf(b@) && b.len()<=crate::limits::MAX_INPUT && doc.iccp.is_some()
            && ring@==Seq::new(WINDOW_MAX as nat,|_i: int|0u8),_=>true},
{
    proof {crate::walk_policy::profiles_project_exactly();}
    let doc=match crate::callers::still(b,&STRICT,ev) {Err(e)=>return Err(e),Ok(doc)=>doc};
    if doc.iccp.is_none() {return Ok(None);}
    match reserve_icc_window(trace) {Err(e)=>Err(e),Ok(ring)=>Ok(Some((doc,ring)))}
}

/// Returned logs are the owned capabilities used by the shared production prefix.
fn image_preparation_logged(b: &[u8],pol: &Policy,frames: bool,wide: bool)
    -> (r: (Result<(Doc,Vec<u8>,Vec<u8>),TryError>,Events,Tracked<AllocLog>))
    ensures crate::allocation_model::image_prepared(b@,pol.walk_view(),frames,wide,prepared_image_view(r.0),r.1.view(),r.2@.view()),
        crate::alloc_guard::sites::log_tied(r.0,r.2@.view()),
        match r.0 {Ok((doc,raw,out))=>doc.wf(b@) && crate::transport_model::idat_result(b@,doc.view())
            && crate::layout_model::image_buffers(doc.ihdr.view(),wide,raw@,out@)
            && out.len()<=crate::alloc_guard::MAX_BYTES
            && raw@==Seq::new(raw@.len(),|_i: int|0u8) && out@==Seq::new(out@.len(),|_i: int|0u8)
            && (frames ==> crate::frame_state::source_document(b@,doc)),_=>true},
{
    let mut trace=Trace::new();
    let mut ev=Events {r1:false,r3:false,r4:false};
    let mut cap_unused=b.len();
    let mut cap0_unused=b.len();
    let result=prepare_image(b,pol,frames,wide,&mut ev,&mut trace,&mut cap_unused,&mut cap0_unused);
    let log=trace.into_log();
    (result,ev,log)
}

fn icc_preparation_logged(b: &[u8])
    -> (r: (Result<Option<(Doc,Vec<u8>)>,TryError>,Events,Tracked<AllocLog>))
    ensures crate::allocation_model::icc_prepared(b@,prepared_icc_view(r.0),r.1.view(),r.2@.view()),
        crate::alloc_guard::sites::log_tied(r.0,r.2@.view()),
        match r.0 {Ok(Some((doc,ring)))=>doc.wf(b@) && b.len()<=crate::limits::MAX_INPUT && doc.iccp.is_some()
            && ring@==Seq::new(WINDOW_MAX as nat,|_i: int|0u8),_=>true},
{
    let mut trace=Trace::new();
    let mut ev=Events {r1:false,r3:false,r4:false};
    let result=prepare_icc(b,&mut ev,&mut trace);
    let log=trace.into_log();
    (result,ev,log)
}

/// P15 for RGBA8 (`wide = false`) or RGBA16: walk, reserve, decode.
fn still_impl(b: &[u8],pol: &Policy,wide: bool,ev: &mut Events,trace: &mut Trace) -> (r: Result<(Doc,Vec<u8>),TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures crate::policy_still_equivalence::header_facts(b@,*pol,wide),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,wide),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok((_,out))=>paint::still_pixels(b@,*pol,wide,out@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,wide,r,final(trace).log_view()),
        match r {Ok((doc,out))=>doc.wf(b@) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,doc.info.view())
            && out.len()==crate::layout_model::output_count(doc.ihdr.view(),wide),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,*pol,false,r),
        raster::fmt_eq(b@,*pol,wide,r),
        match r {Ok((doc,out))=>raster::shape_matches(b@,*pol,wide,doc.ihdr.w,doc.ihdr.h,out.len() as nat),_=>true},
{
    let mut work=crate::work::Work::new();
    still_impl_work(b,pol,wide,ev,trace,&mut work)
}

fn still_impl_work(b: &[u8],pol: &Policy,wide: bool,ev: &mut Events,trace: &mut Trace, work: &mut crate::work::Work) -> (r: Result<(Doc,Vec<u8>),TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures *pol==STRICT ==> crate::work::still_inner_bound(b@,*old(work),*final(work)),
        crate::policy_still_equivalence::header_facts(b@,*pol,wide),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,wide),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok((_,out))=>paint::still_pixels(b@,*pol,wide,out@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,wide,r,final(trace).log_view()),
        match r {Ok((doc,out))=>doc.wf(b@) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,doc.info.view())
            && out.len()==crate::layout_model::output_count(doc.ihdr.view(),wide),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,*pol,false,r),
        raster::fmt_eq(b@,*pol,wide,r),
        match r {Ok((doc,out))=>raster::shape_matches(b@,*pol,wide,doc.ihdr.w,doc.ihdr.h,out.len() as nat),_=>true},
{
    hide(Doc::wf);hide(crate::document_model::MW_p);hide(inflate_verus::model::Inflate);
    let mut cap_unused=b.len();
    let mut cap0_unused=b.len();
    let prepared=prepare_image_work(b,pol,false,wide,ev,trace, work,&mut cap_unused,&mut cap0_unused);
    proof {crate::allocation_model::prepared_exit::<(Doc,Vec<u8>)>(b@,pol.walk_view(),false,wide,prepared_image_view(prepared),ev.view(),trace.log_view());}
    proof {crate::allocation_model::prepared_inflate_error::<(Doc,Vec<u8>)>(b@,*pol,false,wide,prepared_image_view(prepared),ev.view(),trace.log_view());}
    proof {raster::prepared_result::<(Doc,Vec<u8>)>(b@,*pol,wide,prepared_image_view(prepared),ev.view(),trace.log_view());}
    let (doc,mut raw,mut out)=match prepared {Ok(v)=>v,Err(e)=>return Err(e)};
    proof {
        crate::limits::caps_ok();crate::icc_model::short_log(trace.log_view());
        assert(crate::allocation_model::returned_info(b@,pol.walk_view(),false,doc.info.view()));
        crate::allocation_model::prepared_still_document(b@,pol.walk_view(),wide,doc.view(),ev.view(),trace.log_view());
    }
    let ghost walked_events=ev.view();
    let ghost output_len=out.len();
    let ghost default_z=crate::document_model::default_stream(b@,doc.view()).unwrap();
    {
        let mut src=IdatReader::for_doc(b,&doc);
        proof {
            assert(src.concat().len()<=b.len());
            assert(12*src.seg_count()<=b.len());
            if *pol==STRICT {
                assert(crate::work::still_shape(b@).0==raw.len());
                assert(crate::work::still_shape(b@).1==(doc.ihdr.w as nat)*(doc.ihdr.h as nat));
            }
        }
        let mut sink=Sink::image(&mut out,doc.ihdr.w,doc.ihdr.h,wide);
        let ghost before_pixels=sink.pixels();
        let ghost after_pixels;
        let decoded=crate::image::decode_image_work(&doc,b,&mut src,&mut raw,doc.ihdr.w,doc.ihdr.h,pol,ev,&mut sink, work);
        assert(raster::document_data(b@,doc.view(),*pol)==Some(decoded));
        proof {
            if decoded.is_ok() {
                crate::policy_still_model::walk_exact(*pol);
                assert(crate::policy_still_model::events_match(b@,*pol,ev.view()));
            }
        }
        proof {
            if *pol==STRICT {
                crate::still_equivalence::document_context(b@,doc);
                assert(crate::still_model::walk_context(b@));
            }
        }
        proof {after_pixels=sink.pixels();}
        sink.finish();
        match decoded {Err(e)=>return Err(TryError::Format(e)),Ok(())=>{}}
        proof {
            paint::image_from_progress(raster::inflated(default_z,paint::default_raster(doc.view(),*pol),*pol).out,
                paint::default_raster(doc.view(),*pol),crate::colour_model::from_doc(doc.view(),b@),before_pixels,after_pixels,wide,
                pol.palette_index==crate::policy::PaletteIndex::Black);
        }

    }
    assert(out.len()==output_len);
    assert(crate::allocation_model::returned_info(b@,pol.walk_view(),false,doc.info.view()));
    proof {paint::still_pixels_intro(b@,doc.view(),*pol,wide,out@,default_z,walked_events);}
    Ok((doc,out))
}

fn still8(b: &[u8],pol: &Policy,ev: &mut Events,trace: &mut Trace) -> (r: Result<Still,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures crate::policy_still_equivalence::header_facts(b@,*pol,false),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,false),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,*pol,false,s.rgba@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,false,r,final(trace).log_view()),
        match r {Ok(s)=>s.info.ranges_wf(b.len() as nat) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,s.info.view()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,*pol,false,r),
        raster::fmt_eq(b@,*pol,false,r),
        match r {Ok(s)=>raster::shape_matches(b@,*pol,false,s.width,s.height,s.rgba.len() as nat),_=>true},
{
    let mut work=crate::work::Work::new();
    still8_work(b,pol,ev,trace,&mut work)
}

fn still8_work(b: &[u8],pol: &Policy,ev: &mut Events,trace: &mut Trace, work: &mut crate::work::Work) -> (r: Result<Still,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures *pol==STRICT ==> crate::work::still_inner_bound(b@,*old(work),*final(work)),
        crate::policy_still_equivalence::header_facts(b@,*pol,false),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,false),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,*pol,false,s.rgba@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,false,r,final(trace).log_view()),
        match r {Ok(s)=>s.info.ranges_wf(b.len() as nat) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,s.info.view()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,*pol,false,r),
        raster::fmt_eq(b@,*pol,false,r),
        match r {Ok(s)=>raster::shape_matches(b@,*pol,false,s.width,s.height,s.rgba.len() as nat),_=>true},
{
    let (doc,rgba)=match still_impl_work(b,pol,false,ev,trace, work) {Ok(v)=>v,Err(e)=>return Err(e)};
    Ok(assemble_still(doc,rgba))
}
fn still16(b: &[u8],pol: &Policy,ev: &mut Events,trace: &mut Trace) -> (r: Result<Still16,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures crate::policy_still_equivalence::header_facts(b@,*pol,true),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,true),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,*pol,true,s.rgba16@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,true,r,final(trace).log_view()),
        match r {Ok(s)=>s.info.ranges_wf(b.len() as nat) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,s.info.view()),_=>true},
        raster::fmt_eq(b@,*pol,true,r),
        match r {Ok(s)=>raster::shape_matches(b@,*pol,true,s.width,s.height,s.rgba16.len() as nat),_=>true},
{
    let mut work=crate::work::Work::new();
    still16_work(b,pol,ev,trace,&mut work)
}

fn still16_work(b: &[u8],pol: &Policy,ev: &mut Events,trace: &mut Trace, work: &mut crate::work::Work) -> (r: Result<Still16,TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures *pol==STRICT ==> crate::work::still_inner_bound(b@,*old(work),*final(work)),
        crate::policy_still_equivalence::header_facts(b@,*pol,true),
        match r {Ok(_)=>crate::policy_still_model::events_match(b@,*pol,final(ev).view()),_=>true},
        *pol==STRICT ==> crate::still_equivalence::header_facts(b@,true),
        *pol==STRICT ==> match r {Ok(_)=>crate::still_model::walk_context(b@),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,*pol,true,s.rgba16@),_=>true},
        final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),false,true,r,final(trace).log_view()),
        match r {Ok(s)=>s.info.ranges_wf(b.len() as nat) && crate::allocation_model::returned_info(b@,pol.walk_view(),false,s.info.view()),_=>true},
        raster::fmt_eq(b@,*pol,true,r),
        match r {Ok(s)=>raster::shape_matches(b@,*pol,true,s.width,s.height,s.rgba16.len() as nat),_=>true},
{
    let (doc,rgba)=match still_impl_work(b,pol,true,ev,trace, work) {Ok(v)=>v,Err(e)=>return Err(e)};
    Ok(assemble_still16(doc,rgba))
}

/// Strict RGBA8 public entry: checked walk-error dispatch and Info forwarding.
pub fn try_decode_still(b: &[u8]) -> (r: Result<Still,TryError>)
    ensures crate::still_equivalence::oom_member(crate::still_equivalence::requests(b@,false),r),
        crate::still_equivalence::eq(b@,false,crate::still_equivalence::native8(r)),
        match crate::still_equivalence::native8(r) {Ok(value)=>crate::still_equivalence::success_package(b@,false,value),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,STRICT,false,s.rgba@),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r==Err(TryError::Format(e)),
        match r {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,STRICT,false,r),
        raster::fmt_eq(b@,STRICT,false,r),
        match r {Ok(s)=>raster::shape_matches(b@,STRICT,false,s.width,s.height,s.rgba.len() as nat),_=>true},
{
    let (result,log)=try_decode_still_logged(b);
    proof {crate::still_equivalence::failure_member(crate::still_equivalence::requests(b@,false),result,log@.view());}
    result
}

pub fn try_decode_still16(b: &[u8]) -> (r: Result<Still16,TryError>)
    ensures crate::still_equivalence::oom_member(crate::still_equivalence::requests(b@,true),r),
        crate::still_equivalence::eq(b@,true,crate::still_equivalence::native16(r)),
        match crate::still_equivalence::native16(r) {Ok(value)=>crate::still_equivalence::success_package(b@,true,value),_=>true},
        match r {Ok(s)=>paint::still_pixels(b@,STRICT,true,s.rgba16@),_=>true},
        raster::fmt_eq(b@,STRICT,true,r),
        match r {Ok(s)=>raster::shape_matches(b@,STRICT,true,s.width,s.height,s.rgba16.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r==Err(TryError::Format(e)),
        match r {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
{
    let (result,log)=try_decode_still16_logged(b);
    proof {crate::still_equivalence::failure_member(crate::still_equivalence::requests(b@,true),result,log@.view());}
    result
}

/// Strict result and the owned sealed log used by this same call.
pub fn try_decode_still_logged(b: &[u8]) -> (r: (Result<Still,TryError>,Tracked<AllocLog>))
    ensures crate::still_equivalence::G(b@,false,crate::still_equivalence::native8(r.0),r.1@.view()),
        crate::still_equivalence::Prog(b@,false,crate::still_equivalence::native8(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match crate::still_equivalence::native8(r.0) {Ok(value)=>crate::still_equivalence::success_package(b@,false,value),_=>true},
        match r.0 {Ok(s)=>paint::still_pixels(b@,STRICT,false,s.rgba@),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,STRICT,false,r.0),
        raster::fmt_eq(b@,STRICT,false,r.0),
        match r.0 {Ok(s)=>raster::shape_matches(b@,STRICT,false,s.width,s.height,s.rgba.len() as nat),_=>true},
{
    let mut work=crate::work::Work::new();
    try_decode_still_logged_work(b,&mut work)
}

pub(crate) fn try_decode_still_logged_work(b: &[u8], work: &mut crate::work::Work) -> (r: (Result<Still,TryError>,Tracked<AllocLog>))
    ensures crate::work::still_bound(b@,*old(work),*final(work)),
        crate::still_equivalence::G(b@,false,crate::still_equivalence::native8(r.0),r.1@.view()),
        crate::still_equivalence::Prog(b@,false,crate::still_equivalence::native8(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match crate::still_equivalence::native8(r.0) {Ok(value)=>crate::still_equivalence::success_package(b@,false,value),_=>true},
        match r.0 {Ok(s)=>paint::still_pixels(b@,STRICT,false,s.rgba@),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,STRICT,false,r.0),
        raster::fmt_eq(b@,STRICT,false,r.0),
        match r.0 {Ok(s)=>raster::shape_matches(b@,STRICT,false,s.width,s.height,s.rgba.len() as nat),_=>true},
{
    proof {crate::walk_policy::profiles_project_exactly();}
    let mut ev=Events {r1:false,r3:false,r4:false};let mut trace=Trace::new();
    work.core(3);
    let result=still8_work(b,&STRICT,&mut ev,&mut trace, work);
    proof {if let Ok(s)=&result {s.info.public_observations(b.len() as nat);}}
    proof {
        let logical=crate::still_equivalence::native8(result);
        assert(raster::fmt_eq(b@,STRICT,false,logical));
        crate::still_equivalence::complete(b@,false,logical);
        if let Ok(value)=logical {crate::still_equivalence::success(b@,false,value);}
        assert(crate::allocation_model::image_call(b@,crate::document_model::strict(),false,false,logical,trace.log_view()));
        crate::still_equivalence::allocation_complete(b@,false,logical,trace.log_view());
    }
    let log=trace.into_log();
    (result,log)
}

/// Strict result and the owned sealed log used by this same call.
pub fn try_decode_still16_logged(b: &[u8]) -> (r: (Result<Still16,TryError>,Tracked<AllocLog>))
    ensures crate::still_equivalence::G(b@,true,crate::still_equivalence::native16(r.0),r.1@.view()),
        crate::still_equivalence::Prog(b@,true,crate::still_equivalence::native16(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match crate::still_equivalence::native16(r.0) {Ok(value)=>crate::still_equivalence::success_package(b@,true,value),_=>true},
        match r.0 {Ok(s)=>paint::still_pixels(b@,STRICT,true,s.rgba16@),_=>true},
        raster::fmt_eq(b@,STRICT,true,r.0),
        match r.0 {Ok(s)=>raster::shape_matches(b@,STRICT,true,s.width,s.height,s.rgba16.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
{
    let mut work=crate::work::Work::new();
    try_decode_still16_logged_work(b,&mut work)
}

pub(crate) fn try_decode_still16_logged_work(b: &[u8], work: &mut crate::work::Work) -> (r: (Result<Still16,TryError>,Tracked<AllocLog>))
    ensures crate::work::still_bound(b@,*old(work),*final(work)),
        crate::still_equivalence::G(b@,true,crate::still_equivalence::native16(r.0),r.1@.view()),
        crate::still_equivalence::Prog(b@,true,crate::still_equivalence::native16(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match crate::still_equivalence::native16(r.0) {Ok(value)=>crate::still_equivalence::success_package(b@,true,value),_=>true},
        match r.0 {Ok(s)=>paint::still_pixels(b@,STRICT,true,s.rgba16@),_=>true},
        raster::fmt_eq(b@,STRICT,true,r.0),
        match r.0 {Ok(s)=>raster::shape_matches(b@,STRICT,true,s.width,s.height,s.rgba16.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,crate::document_model::strict())==crate::document_model::Outcome::Error(e,ev)
            ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok(s)=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,crate::document_model::strict(),false,s.info.model_value()),_=>true},
{
    proof {crate::walk_policy::profiles_project_exactly();}
    let mut ev=Events {r1:false,r3:false,r4:false};let mut trace=Trace::new();
    work.core(3);
    let result=still16_work(b,&STRICT,&mut ev,&mut trace, work);
    proof {if let Ok(s)=&result {s.info.public_observations(b.len() as nat);}}
    proof {
        let logical=crate::still_equivalence::native16(result);
        assert(raster::fmt_eq(b@,STRICT,true,logical));
        crate::still_equivalence::complete(b@,true,logical);
        if let Ok(value)=logical {crate::still_equivalence::success(b@,true,value);}
        assert(crate::allocation_model::image_call(b@,crate::document_model::strict(),false,true,logical,trace.log_view()));
        crate::still_equivalence::allocation_complete(b@,true,logical,trace.log_view());
    }
    let log=trace.into_log();
    (result,log)
}

pub fn try_decode_still_with_policy(b: &[u8],p: Profile) -> (r: Result<(Still,bool),TryError>)
    ensures crate::still_equivalence::oom_member(crate::policy_still_equivalence::requests(b@,raster::profile(p),false),r),
        crate::policy_still_equivalence::eq(b@,raster::profile(p),false,crate::policy_still_equivalence::native8(r)),
        match r {Ok((s,_))=>paint::still_pixels(b@,raster::profile(p),false,s.rgba@),_=>true},
        raster::fmt_eq(b@,raster::profile(p),false,r),
        match r {Ok((s,_))=>raster::shape_matches(b@,raster::profile(p),false,s.width,s.height,s.rgba.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,p.walk_model())==crate::document_model::Outcome::Error(e,ev) ==> r==Err(TryError::Format(e)),
        match r {Ok((s,_))=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,p.walk_model(),false,s.info.model_value()),_=>true},
{
    let (result,log)=try_decode_still_with_policy_logged(b,p);
    proof {crate::still_equivalence::failure_member(crate::policy_still_equivalence::requests(b@,raster::profile(p),false),result,log@.view());}
    result
}

/// Named-policy complete result and the sealed log from this same decode.
pub fn try_decode_still_with_policy_logged(b: &[u8],p: Profile) -> (r: (Result<(Still,bool),TryError>,Tracked<AllocLog>))
    ensures crate::policy_still_equivalence::G(b@,raster::profile(p),false,crate::policy_still_equivalence::native8(r.0),r.1@.view()),
        crate::policy_still_equivalence::Prog(b@,raster::profile(p),false,crate::policy_still_equivalence::native8(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match r.0 {Ok((s,_))=>paint::still_pixels(b@,raster::profile(p),false,s.rgba@),_=>true},
        raster::fmt_eq(b@,raster::profile(p),false,r.0),
        match r.0 {Ok((s,_))=>raster::shape_matches(b@,raster::profile(p),false,s.width,s.height,s.rgba.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,p.walk_model())==crate::document_model::Outcome::Error(e,ev) ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok((s,_))=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,p.walk_model(),false,s.info.model_value()),_=>true},
{
    let pol=p.checked_policy();let mut ev=Events {r1:false,r3:false,r4:false};let mut trace=Trace::new();
    let decoded=still8(b,&pol,&mut ev,&mut trace);
    let result=match decoded {
        Ok(s)=>{
            proof {s.info.public_observations(b.len() as nat);}
            Ok((s,ev.any()))
        },Err(e)=>Err(e),
    };
    proof {
        crate::policy_still_model::walk_exact(pol);
        let logical=crate::policy_still_equivalence::native8(result);
        assert(raster::fmt_eq(b@,pol,false,logical));
        if logical.is_ok() {crate::policy_still_equivalence::bind_recovery(b@,pol,ev.view());}
        crate::policy_still_equivalence::complete(b@,pol,false,logical);
        assert(crate::allocation_model::image_call(b@,pol.walk_view(),false,false,logical,trace.log_view()));
        crate::policy_still_equivalence::allocation_complete(b@,pol,false,logical,trace.log_view());
    }
    let log=trace.into_log();
    (result,log)
}

pub fn try_decode_still16_with_policy(b: &[u8],p: Profile) -> (r: Result<(Still16,bool),TryError>)
    ensures crate::still_equivalence::oom_member(crate::policy_still_equivalence::requests(b@,raster::profile(p),true),r),
        crate::policy_still_equivalence::eq(b@,raster::profile(p),true,crate::policy_still_equivalence::native16(r)),
        match r {Ok((s,_))=>paint::still_pixels(b@,raster::profile(p),true,s.rgba16@),_=>true},
        raster::fmt_eq(b@,raster::profile(p),true,r),
        match r {Ok((s,_))=>raster::shape_matches(b@,raster::profile(p),true,s.width,s.height,s.rgba16.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,p.walk_model())==crate::document_model::Outcome::Error(e,ev) ==> r==Err(TryError::Format(e)),
        match r {Ok((s,_))=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,p.walk_model(),false,s.info.model_value()),_=>true},
{
    let (result,log)=try_decode_still16_with_policy_logged(b,p);
    proof {crate::still_equivalence::failure_member(crate::policy_still_equivalence::requests(b@,raster::profile(p),true),result,log@.view());}
    result
}

/// Named-policy complete result and the sealed log from this same decode.
pub fn try_decode_still16_with_policy_logged(b: &[u8],p: Profile) -> (r: (Result<(Still16,bool),TryError>,Tracked<AllocLog>))
    ensures crate::policy_still_equivalence::G(b@,raster::profile(p),true,crate::policy_still_equivalence::native16(r.0),r.1@.view()),
        crate::policy_still_equivalence::Prog(b@,raster::profile(p),true,crate::policy_still_equivalence::native16(r.0),r.1@.view()),
        crate::still_equivalence::only_still_sites(r.1@.view()),
        match r.0 {Ok((s,_))=>paint::still_pixels(b@,raster::profile(p),true,s.rgba16@),_=>true},
        raster::fmt_eq(b@,raster::profile(p),true,r.0),
        match r.0 {Ok((s,_))=>raster::shape_matches(b@,raster::profile(p),true,s.width,s.height,s.rgba16.len() as nat),_=>true},
        forall|e: Error,ev: crate::document_model::Events|
        crate::document_model::MW_p(b@,p.walk_model())==crate::document_model::Outcome::Error(e,ev) ==> r.0==Err(TryError::Format(e)),
        match r.0 {Ok((s,_))=>s.info.ranges_within(b.len() as nat) && crate::allocation_model::returned_info(b@,p.walk_model(),false,s.info.model_value()),_=>true},
{
    let pol=p.checked_policy();let mut ev=Events {r1:false,r3:false,r4:false};let mut trace=Trace::new();
    let decoded=still16(b,&pol,&mut ev,&mut trace);
    let result=match decoded {
        Ok(s)=>{
            proof {s.info.public_observations(b.len() as nat);}
            Ok((s,ev.any()))
        },Err(e)=>Err(e),
    };
    proof {
        crate::policy_still_model::walk_exact(pol);
        let logical=crate::policy_still_equivalence::native16(result);
        assert(raster::fmt_eq(b@,pol,true,logical));
        if logical.is_ok() {crate::policy_still_equivalence::bind_recovery(b@,pol,ev.view());}
        crate::policy_still_equivalence::complete(b@,pol,true,logical);
        assert(crate::allocation_model::image_call(b@,pol.walk_view(),false,true,logical,trace.log_view()));
        crate::policy_still_equivalence::allocation_complete(b@,pol,true,logical,trace.log_view());
    }
    let log=trace.into_log();
    (result,log)
}

} // verus!

/// Test-only (feature `test-records`): the profiled RGBA8 still with its event
/// names (sorted) and the request trace.
#[cfg(feature = "test-records")]
#[doc(hidden)]
pub fn try_decode_still_traced(b: &[u8], p: Profile) -> (Result<(Still, [Option<&'static str>; 3]), TryError>, ([(AllocSite, usize); 3], usize)) {
    let mut ev = Events::default();
    let mut trace = Trace::new();
    let r = still8(b, &p.policy(), &mut ev, &mut trace).map(|s| (s, ev.names()));
    (r, trace.list())
}

/// Test-only: the profiled RGBA16 still with its event names.
#[cfg(feature = "test-records")]
#[doc(hidden)]
pub fn try_decode_still16_traced(b: &[u8], p: Profile) -> (Result<(Still16, [Option<&'static str>; 3]), TryError>, ([(AllocSite, usize); 3], usize)) {
    let mut ev = Events::default();
    let mut trace = Trace::new();
    let r = still16(b, &p.policy(), &mut ev, &mut trace).map(|s| (s, ev.names()));
    (r, trace.list())
}

// ------------------------------------------------------------------ P16 frames

verus! {

/// One frame (P16): the whole canvas after the frame is composited, borrowed
/// from the decoder, plus the frame's fields. `rect` is `(x, y, w, h)`; `delay`
/// is the raw `(delay_num, delay_den)` (`None` without acTL).
#[derive(Debug)]
pub struct FrameView<'f> {
    pub rgba: &'f [u8],
    pub rect: (u32, u32, u32, u32),
    pub delay: Option<(u16, u16)>,
    pub dispose: u8,
    pub blend: u8,
    pub recovered: bool,
    #[cfg_attr(not(feature = "test-records"), allow(dead_code))]
    events: Events,
}

impl FrameView<'_> {
    /// Test-only: this frame's event names (sorted).
    #[cfg(feature = "test-records")]
    #[doc(hidden)]
    pub fn event_names(&self) -> [Option<&'static str>; 3] {
        self.events.names()
    }
}

impl<'f> FrameView<'f> {
    pub closed spec fn byte_len(&self) -> nat {self.rgba@.len()}
    pub closed spec fn pixels(&self) -> Seq<u8> {self.rgba@}
    pub closed spec fn is_recovered(&self) -> bool {self.recovered}
    pub closed spec fn model_value(&self) -> crate::frame_model::Frame {
        crate::frame_model::Frame {rgba:self.rgba@,rect:crate::composite_model::rect(self.rect.0,self.rect.1,self.rect.2,self.rect.3),
            delay:self.delay,dispose:self.dispose,blend:self.blend}
    }
    pub closed spec fn rectangle(&self) -> (u32,u32,u32,u32) {self.rect}
    pub closed spec fn raw_delay(&self) -> Option<(u16,u16)> {self.delay}
    pub closed spec fn raw_dispose(&self) -> u8 {self.dispose}
    pub closed spec fn raw_blend(&self) -> u8 {self.blend}
    pub proof fn model_observations(&self)
        ensures self.model_value().rgba==self.pixels(),self.byte_len()==self.pixels().len(),
            self.model_value().rect==crate::composite_model::rect(self.rectangle().0,self.rectangle().1,self.rectangle().2,self.rectangle().3),
            self.model_value().delay==self.raw_delay(),self.model_value().dispose==self.raw_dispose(),self.model_value().blend==self.raw_blend(),
    {}
}


/// The frame decoder (P16). Borrows the input; owns `Raw` (filtered data of the
/// full image, reused by every frame), `Output` (the canvas) and, from step S
/// on, `Saved`. Not an `Iterator`: each view borrows the canvas.
pub struct Frames<'a> {
    b: &'a [u8],
    pol: Policy,
    doc: Doc,
    raw: Vec<u8>,
    canvas: Vec<u8>,
    saved: Option<Vec<u8>>,
    /// Erased reference captured from the actual canvas before frame painting.
    snapshot: Ghost<Option<Seq<u8>>>,
    history: Ghost<CallHistory>,
    pixel_history: Ghost<CallCanvas>,
    last_work: Ghost<CallWork>,
    /// Phase E (T12): the numeric core/segment step delta of the LAST call,
    /// modelled on `last_work` (an erased two-state observation), recorded at
    /// the same per-call sites. NEITHER `iterator_wf`/`strict_iterator_wf` nor
    /// `FrameState::wf` references these, so they sit OUTSIDE every wf_p
    /// predicate (a numeric charge inside wf_p is an owner STOP trigger).
    last_call_core: Ghost<nat>,
    last_call_seg: Ghost<nat>,
    /// Gap (c) (T12 M3): the numeric core/segment step delta the CONSTRUCTOR
    /// accumulated (the counting walk with its R4 fallback, the Raw/Output zero
    /// fills, the default-image decode, and the conditional canvas clear). Set
    /// once at `from_decoded`; `try_next` never touches it. Like `last_call_*`
    /// these sit OUTSIDE every wf_p predicate (`FrameState::wf`,
    /// `iterator_wf`/`strict_iterator_wf` do not reference them).
    ctor_core: Ghost<nat>,
    ctor_seg: Ghost<nat>,
    log: Tracked<AllocLog>,
    base: Events,
    state: FrameState,
}

pub closed spec fn constructor_log(result: &(Result<Frames<'_>,TryError>,Tracked<Option<AllocLog>>)) -> Seq<(AllocSite,nat,bool)> {
    match result.0 {Ok(receiver)=>receiver.log_view(),Err(_)=>match result.1@ {Some(log)=>log.view(),None=>Seq::empty()}}
}

impl<'a> Frames<'a> {
    pub closed spec fn saved_present(&self) -> bool {self.saved.is_some()}
    pub closed spec fn canvas_len(&self) -> nat {self.canvas@.len()}
    pub closed spec fn is_done(&self) -> bool {self.state.done()}
    pub closed spec fn log_view(&self) -> Seq<(AllocSite,nat,bool)> {self.log@.view()}
    pub closed spec fn history_view(&self) -> iterdata::History {self.history@}
    pub closed spec fn call_count(&self) -> nat {self.history@.calls}
    pub closed spec fn model_input(&self) -> Seq<u8> {self.b@}
    pub closed spec fn model_document(&self) -> crate::document_model::Doc {self.doc.view()}
    pub closed spec fn model_policy(&self) -> Policy {self.pol}
    pub closed spec fn raw_len(&self) -> nat {self.raw@.len()}
    pub closed spec fn canvas_pixels(&self) -> Seq<u8> {self.canvas@}
    pub closed spec fn restore_reference(&self) -> Option<Seq<u8>> {self.snapshot@}
    pub closed spec fn canvas_trace(&self) -> canvas_model::Trace {self.pixel_history@}
    pub closed spec fn last_work(&self) -> crate::frame_activity::Work {self.last_work@}
    pub closed spec fn last_call_core(&self) -> nat {self.last_call_core@}
    pub closed spec fn last_call_seg(&self) -> nat {self.last_call_seg@}
    pub closed spec fn ctor_core(&self) -> nat {self.ctor_core@}
    pub closed spec fn ctor_seg(&self) -> nat {self.ctor_seg@}
    /// The constructor's total counted work (core + segment steps). Gap (c).
    pub open spec fn ctor_steps(&self) -> nat {self.ctor_core()+self.ctor_seg()}
    /// The exported constructor charge (T12 gap (c), THEOREMS.md:123):
    /// `steps(try_new) ≤ C_CALL·(|b| + R + N) + C_FIXED`, with `R` the Raw
    /// reservation (`raw_len`) and `N = canvas_area` the default image's pixel
    /// area. Stated against the ACTUAL returned receiver (policy-independent),
    /// so it discharges the summed lemmas' free `try_new_steps` hypothesis at
    /// `r = raw_len`, `nn = canvas_area`.
    pub open spec fn ctor_charge(&self) -> bool {
        self.ctor_steps()
            <= (crate::work::C_CALL as nat)*(self.model_input().len()+self.raw_len()
                +crate::frame_work_budget::canvas_area(self.model_document()))
                +(crate::work::C_FIXED as nat)
    }
    /// Gap (c) (T12 M3) — the constructor-SUCCESS capstone (animated domain).
    /// Discharges the free `try_new_steps` hypothesis of `summed_work_bound_frames_p`
    /// FROM the proved receiver fact `ctor_charge`: it invokes the generic summed
    /// lemma with this receiver's ACTUAL `ctor_steps()`, `raw_len()` and
    /// `canvas_area(model_document())`, so the summed success bound no longer
    /// carries a free numeric constructor charge — it is tied to what the
    /// constructor counted. Exposed for the gap-(a) trace capstone (M5).
    pub proof fn constructor_success_capstone(&self, doc: crate::document_model::Doc, root: nat)
        requires
            self.ctor_charge(),
            self.model_document() == doc,
            doc.actl.is_some(),
            crate::frame_transport_model::result(self.model_input(), doc, root),
            iterdata::from_walk(self.model_input(), doc, self.model_policy()),
            iterdata::default_success(self.model_input(), doc, self.model_policy()),
        ensures
            self.ctor_steps()
                + crate::frame_work_budget::seq_sum(
                    crate::frame_work_budget::per_call_bound_seq(self.model_input(), doc, self.model_policy()),
                    crate::frame_work_budget::reached_count(self.model_input(), doc, self.model_policy()))
              <= (crate::work::C_WORK as nat)
                    *(self.model_input().len() + self.raw_len()
                        + crate::frame_work_budget::canvas_area(doc)
                        + crate::frame_work_budget::frozen_p(self.model_input(), doc, self.model_policy()))
                + (crate::work::C_FIXED as nat),
    {
        crate::frame_work_budget::summed_work_bound_frames_p(
            self.model_input(), doc, root, self.model_policy(),
            self.raw_len(), crate::frame_work_budget::canvas_area(doc), self.ctor_steps());
    }
    /// Gap (b) (T12 M4) — the constructor-SUCCESS capstone for the NON-ANIMATED
    /// domain (no `acTL`). A stream without `acTL` produces one default frame via a
    /// single `Kind::Single` `try_next` call whose own recorded work is zero: the
    /// default image was inflated in the constructor (T10 precedence), so `Δ_0 = 0`
    /// (THEOREMS.md:68) and `terminal_logged` records `last_call_core = last_call_seg
    /// = 0`; the public `try_next` bound exports that zero because
    /// `pending_call_bound()` is `0` for the `frame_index()==None` Single call. Its
    /// area `A_0 = N` (THEOREMS.md:28) is the frozen `P` for this domain, so the
    /// summed form `steps(try_new) + Σ_n steps(call n) ≤ C_WORK·(|b|+R+N+P)+C_FIXED`
    /// becomes `≤ C_WORK·(|b|+R+2N)+C_FIXED`. This discharges the budget lemma's free
    /// constructor hypothesis FROM the proved receiver fact `ctor_charge` (at `r =
    /// raw_len`, `nn = canvas_area`), composing it with the single call's `single_steps`
    /// (accounted to `P = N`, so `≤ N`; the run supplies `0`) and the fused zeros.
    pub proof fn constructor_success_capstone_single(&self, doc: crate::document_model::Doc, single_steps: nat, fused_steps: nat)
        requires
            self.ctor_charge(),
            self.model_document() == doc,
            doc.actl.is_none(),
            single_steps <= crate::frame_work_budget::canvas_area(doc),
            fused_steps == 0,
        ensures
            self.ctor_steps() + single_steps + fused_steps
                <= (crate::work::C_WORK as nat)
                    *(self.model_input().len() + self.raw_len()
                        + 2*crate::frame_work_budget::canvas_area(doc))
                + (crate::work::C_FIXED as nat),
    {
        crate::frame_work_budget::summed_work_bound_single(
            self.model_input().len(), self.raw_len(), crate::frame_work_budget::canvas_area(doc),
            self.ctor_steps(), single_steps, fused_steps);
    }
    pub closed spec fn previous_control(&self) -> Option<((u32,u32,u32,u32),u8)> {self.state.previous()}
    /// Public view of the pending frame index (the frame a `try_next` call will
    /// produce), so the per-call work bound can be stated in `try_next`'s ensures
    /// without exposing the private `FrameState::index`.
    pub closed spec fn frame_index(&self) -> Option<nat> {self.state.index()}
    /// The T12 per-call work budget C_CALL*(Delta_n + A_n) for the pending frame
    /// n = `frame_index()`. A public closed accessor so `try_next`'s ensures can
    /// bound the erased `last_call_core/seg` observation without referencing the
    /// opaque `Frames` fields in the public interface. Zero when no frame pends.
    pub closed spec fn pending_call_bound(&self) -> nat {
        match self.state.index() {
            Some(k)=>crate::frame_work_budget::per_call_bound(self.b@,self.doc.view(),self.pol,k),
            None=>0,
        }
    }
    closed spec fn pixel_conditions(&self) -> bool {
        canvas_model::wf(self.b@,self.doc.view(),self.pol,self.pixel_history@)
        && self.pixel_history@.after.len()==self.history@.returned
        && ((matches!(self.history_view().phase,iterdata::Phase::Active) || matches!(self.history_view().phase,iterdata::Phase::Iend))
            ==> self.canvas@==canvas_model::canvas_before(self.pixel_history@,self.history@.returned))
        && (matches!(self.history_view().phase,iterdata::Phase::Active) ==> match canvas_model::previous(self.doc.view(),self.history@.returned) {
            Some((_,2))=>self.snapshot@==canvas_model::reference(self.pixel_history@,self.history@.returned),_=>true})
    }
    /// Public-boundary pixel history: the reference is the derived before-draw
    /// canvas of the preceding frame, not an arbitrary saved-buffer witness.
    #[verifier::opaque]
    pub closed spec fn pixel_wf(&self) -> bool {self.pixel_conditions()}
    proof fn close_pixels(&self)
        requires self.pixel_conditions(),
        ensures self.pixel_wf(),
    {reveal(Frames::pixel_wf);}
    pub proof fn pixel_context(&self)
        requires self.pixel_wf(),
        ensures canvas_model::wf(self.model_input(),self.model_document(),self.model_policy(),self.canvas_trace()),
            self.canvas_trace().after.len()==self.history_view().returned,
            (matches!(self.history_view().phase,iterdata::Phase::Active) || matches!(self.history_view().phase,iterdata::Phase::Iend))
                ==> self.canvas_pixels()==canvas_model::canvas_before(self.canvas_trace(),self.history_view().returned),
            (matches!(self.history_view().phase,iterdata::Phase::Active) || matches!(self.history_view().phase,iterdata::Phase::Iend))
                ==> self.canvas_pixels().len()==4*(self.model_document().ihdr.width as nat)*(self.model_document().ihdr.height as nat),
            matches!(self.history_view().phase,iterdata::Phase::Active) ==> match canvas_model::previous(self.model_document(),self.history_view().returned) {
                Some((_,2))=>self.restore_reference()==canvas_model::reference(self.canvas_trace(),self.history_view().returned),_=>true},
    {reveal(Frames::pixel_wf);canvas_model::current_len(self.b@,self.doc.view(),self.pol,self.pixel_history@);}

    proof fn pixels_preserve_iterator(before: Frames<'a>,after: Frames<'a>)
        requires before.iterator_wf(),after.b==before.b,after.doc==before.doc,after.pol==before.pol,
            after.raw==before.raw,after.canvas==before.canvas,after.state==before.state,
            after.history==before.history,after.log==before.log,
        ensures after.iterator_wf(),
    {reveal(Frames::iterator_wf);}

    pub proof fn canvas_geometry(&self)
        requires self.buffers_wf(),
        ensures paint::domain(paint::default_raster(self.model_document(),self.model_policy())),
            self.canvas_pixels().len()==4*(self.model_document().ihdr.width as nat)*(self.model_document().ihdr.height as nat),1<=self.model_document().ihdr.width,
    {crate::limits::caps_ok();}

    proof fn pixels_idle(before: Frames<'a>,after: Frames<'a>)
        requires before.pixel_wf(),after.b==before.b,after.doc==before.doc,after.pol==before.pol,
            after.pixel_history==before.pixel_history,after.history@.returned==before.history@.returned,
            (matches!(after.history_view().phase,iterdata::Phase::Active) || matches!(after.history_view().phase,iterdata::Phase::Iend))
                ==> (matches!(before.history_view().phase,iterdata::Phase::Active) || matches!(before.history_view().phase,iterdata::Phase::Iend)) && after.canvas@==before.canvas@,
            matches!(after.history_view().phase,iterdata::Phase::Active) ==> matches!(before.history_view().phase,iterdata::Phase::Active) && after.snapshot==before.snapshot,
        ensures after.pixel_wf(),
    {before.pixel_context();after.close_pixels();}

    proof fn pixels_returned(before: Frames<'a>,after: Frames<'a>)
        requires before.pixel_wf(),before.buffers_wf(),after.b==before.b,after.doc==before.doc,after.pol==before.pol,
            after.canvas@.len()==before.canvas@.len(),
            before.history@.returned<iterdata::count(before.doc.view()),
            canvas_model::step(before.b@,before.doc.view(),before.pol,before.history@.returned,before.canvas@,
                canvas_model::reference(before.pixel_history@,before.history@.returned),after.canvas@),
            after.pixel_history@==canvas_model::append(before.doc.view(),before.pixel_history@,after.canvas@),
            after.history@.returned==before.history@.returned+1,
            matches!(before.history_view().phase,iterdata::Phase::Active),
            matches!(after.history_view().phase,iterdata::Phase::Active) || matches!(after.history_view().phase,iterdata::Phase::Iend),
            match canvas_model::previous(after.doc.view(),after.history@.returned) {
                Some((_,2))=>after.snapshot@==Some(canvas_model::before_draw(before.doc.view(),before.pixel_history@,before.history@.returned)),_=>true},
        ensures after.pixel_wf(),
    {
        before.pixel_context();canvas_model::context(before.b@,before.doc.view(),before.pol,before.pixel_history@);
        canvas_model::append_wf(before.b@,before.doc.view(),before.pol,before.pixel_history@,after.canvas@);
        after.close_pixels();
    }

    closed spec fn native_history(&self,h: iterdata::History) -> bool {
        match h.phase {
            iterdata::Phase::Active=>if self.doc.actl.is_some() {self.state.index()==Some(h.returned)}else{self.state.single() && h.returned==0},
            _=>self.state.done(),
        }
    }
    #[verifier::opaque]
    pub closed spec fn iterator_wf(&self) -> bool {
        iterdata::from_walk(self.b@,self.doc.view(),self.pol)
        && iterdata::history_wf(self.b@,self.doc.view(),self.pol,self.history@)
        && self.native_history(self.history@)
        && self.log_view()==iterdata::log_for(self.b@,self.doc.view(),self.pol,self.history@,self.raw@.len(),self.canvas@.len())
    }
    proof fn history_preserves_state(before: Frames<'a>,after: Frames<'a>)
        requires before.source_wf(),after.b==before.b,after.doc==before.doc,after.state==before.state,
            after.pol==before.pol,after.base==before.base,after.raw==before.raw,after.canvas==before.canvas,
            after.saved==before.saved,after.snapshot==before.snapshot,after.log==before.log,
        ensures after.source_wf(),before.buffers_wf() ==> after.buffers_wf(),
            before.allocation_wf() ==> after.allocation_wf(),before.initial_wf() ==> after.initial_wf(),
            after.log_view()==before.log_view(),after.raw@==before.raw@,after.canvas@==before.canvas@,
    {reveal(Frames::source_wf);}
    proof fn iterator_context(&self)
        requires self.iterator_wf(),
        ensures iterdata::from_walk(self.b@,self.doc.view(),self.pol),
            iterdata::history_wf(self.b@,self.doc.view(),self.pol,self.history@),self.native_history(self.history@),
            self.log_view()==iterdata::log_for(self.b@,self.doc.view(),self.pol,self.history@,self.raw@.len(),self.canvas@.len()),
    {reveal(Frames::iterator_wf);}
    proof fn execution_context(&self)
        requires self.iterator_wf(),
        ensures iterdata::history_wf(self.b@,self.doc.view(),self.pol,self.history@),self.native_history(self.history@),
    {self.iterator_context();}

    #[verifier::spinoff_prover]
    proof fn compose_call(before: Frames<'a>,after: Frames<'a>,call: iterdata::Call)
        requires before.iterator_wf(),before.buffers_wf(),after.buffers_wf(),after.b==before.b,after.doc==before.doc,after.pol==before.pol,
            after.raw@.len()==before.raw@.len(),after.canvas@.len()==before.canvas@.len(),
            after.history@.calls==before.history@.calls+1,
            iterdata::history_wf(after.b@,after.doc.view(),after.pol,after.history@),after.native_history(after.history@),
            iterdata::is_saved_at(before.b@,before.doc.view(),before.pol,before.history@.calls) ==> !iterdata::is_oom(before.history@),
            !iterdata::is_saved_at(before.b@,before.doc.view(),before.pol,before.history@.calls) ==> iterdata::is_oom(after.history@)==iterdata::is_oom(before.history@),
            iterdata::is_oom(after.history@) && !iterdata::is_oom(before.history@) ==> after.history@.returned==before.history@.calls,
            after.log_view()==before.log_view()+if iterdata::is_saved_at(before.b@,before.doc.view(),before.pol,before.history@.calls)
                {seq![(AllocSite::Saved,before.canvas@.len(),!iterdata::is_oom(after.history@))]}else{Seq::<(AllocSite,nat,bool)>::empty()},
            match call {
                iterdata::Call::Frame=>matches!(before.history_view().phase,iterdata::Phase::Active) && after.history@.returned==before.history@.returned+1,
                iterdata::Call::Format(e)=>matches!(before.history_view().phase,iterdata::Phase::Active) && after.history@.phase==iterdata::Phase::Format(e) && after.history@.returned==before.history@.returned,
                iterdata::Call::End=>matches!(before.history_view().phase,iterdata::Phase::Active) ==> matches!(after.history_view().phase,iterdata::Phase::Iend) && after.history@.returned==before.history@.returned,
                iterdata::Call::Oom=>true,
            },
        ensures after.iterator_wf(),iterdata::call_eq(before.b@,before.doc.view(),before.pol,before.history@,call),after.model_input()==before.model_input(),after.model_document()==before.model_document(),after.model_policy()==before.model_policy(),crate::alloc_guard::req_of_log(after.log_view())==crate::alloc_guard::req_of_log(before.log_view())+iterdata::request_p(before.b@,before.pol,before.history@.calls),
            iterdata::is_oom(after.history@) && !iterdata::is_oom(before.history@) ==> iterdata::SavedAt_p(before.b@,before.pol)==Some(before.history@.calls),
    {
        hide(iterdata::log_for);hide(iterdata::is_saved_at);hide(raster::document_data);
        before.iterator_context();
        iterdata::log_step(before.b@,before.doc.view(),before.pol,before.history@,after.history@,before.raw@.len(),before.canvas@.len());
        after.close_iterator();
        iterdata::call_transition(before.b@,before.doc.view(),before.pol,before.history@,after.history@,call);
        before.allocation_clauses();after.allocation_clauses();iterdata::requests_step(before.b@,before.pol,before.history@.calls);
        if iterdata::is_oom(after.history@) && !iterdata::is_oom(before.history@) {
            iterdata::history_context(after.b@,after.doc.view(),after.pol,after.history@);
            iterdata::default_intro(after.b@,after.doc.view(),after.pol);
            iterdata::canonical_saved_at(after.b@,after.doc.view(),after.pol);
            iterdata::saved_at_unique(after.b@,after.doc.view(),after.pol,after.history@.returned,after.history@.returned);
        }
    }

    proof fn close_iterator(&self)
        requires iterdata::from_walk(self.b@,self.doc.view(),self.pol),
            iterdata::history_wf(self.b@,self.doc.view(),self.pol,self.history@),self.native_history(self.history@),
            self.log_view()==iterdata::log_for(self.b@,self.doc.view(),self.pol,self.history@,self.raw@.len(),self.canvas@.len()),
        ensures self.iterator_wf(),
    {reveal(Frames::iterator_wf);}
    /// Expose mathematical per-call requests without exposing receiver fields.
    pub proof fn allocation_history(&self)
        requires self.iterator_wf(),
        ensures iterdata::from_walk(self.model_input(),self.model_document(),self.model_policy()),
            iterdata::history_wf(self.model_input(),self.model_document(),self.model_policy(),self.history_view()),
            self.log_view()==iterdata::log_for(self.model_input(),self.model_document(),self.model_policy(),self.history_view(),self.raw_len(),self.canvas_len()),
            iterdata::is_oom(self.history_view()) ==> iterdata::SavedAt(self.model_input(),self.model_document(),self.model_policy())==Some(self.history_view().returned),
    {
        self.iterator_context();iterdata::history_context(self.b@,self.doc.view(),self.pol,self.history@);
        if iterdata::is_oom(self.history@) {iterdata::saved_at_unique(self.b@,self.doc.view(),self.pol,self.history@.returned,self.history@.returned);}
    }
    #[verifier::spinoff_prover]
    proof fn allocation_sizes(&self)
        requires self.buffers_wf(),
        ensures self.raw_len()==crate::layout_model::raw(self.model_document().ihdr.interlace,
                crate::layout_model::bits(self.model_document().ihdr),self.model_document().ihdr.width as nat,self.model_document().ihdr.height as nat),
            self.canvas_len()==crate::layout_model::output_count(self.model_document().ihdr,false),
    {reveal(Frames::buffers_wf);}

    /// A-PNG-4 clauses 1-2: completed calls determine the exact cumulative
    /// requests; the OOM phase retains its unique failed Saved entry.
    pub proof fn allocation_clauses(&self)
        requires self.iterator_wf(),self.buffers_wf(),
        ensures crate::alloc_guard::req_of_log(self.log_view())==iterdata::requests_p(self.model_input(),self.model_policy(),self.call_count()),
            crate::alloc_guard::all_ok(self.log_view())==!iterdata::is_oom(self.history_view()),
            iterdata::is_oom(self.history_view()) ==> iterdata::SavedAt_p(self.model_input(),self.model_policy())==Some(self.history_view().returned)
                && self.log_view()==seq![(AllocSite::Raw,self.raw_len(),true),(AllocSite::Output,self.canvas_len(),true),(AllocSite::Saved,self.canvas_len(),false)],
    {
        self.iterator_context();self.allocation_sizes();
        iterdata::history_context(self.b@,self.doc.view(),self.pol,self.history@);
        iterdata::default_intro(self.b@,self.doc.view(),self.pol);
        iterdata::canonical_saved_at(self.b@,self.doc.view(),self.pol);
        iterdata::requests_canonical(self.b@,self.doc.view(),self.pol,self.history@.calls);
        iterdata::log_properties(self.b@,self.doc.view(),self.pol,self.history@,self.raw@.len(),self.canvas@.len());
        if iterdata::is_oom(self.history@) {iterdata::oom_log(self.b@,self.doc.view(),self.pol,self.history@,self.raw@.len(),self.canvas@.len());}
    }

    proof fn request_context(&self)
        requires self.iterator_wf(),self.source_wf(),self.buffers_wf(),
        ensures (self.saved_call() && self.saved.is_none())==iterdata::is_saved_at(self.b@,self.doc.view(),self.pol,self.history@.calls),
    {
        hide(Frames::buffers_wf);
        self.iterator_context();self.saved_context();
        iterdata::history_context(self.b@,self.doc.view(),self.pol,self.history@);
        match self.history@.phase {
            iterdata::Phase::Active=>{
                if self.doc.actl.is_some() && self.history@.returned<iterdata::count(self.doc.view()) {
                    iterdata::cache_request(self.b@,self.doc.view(),self.pol,self.history@.returned);
                }
            },
            _=>{iterdata::history_fused(self.b@,self.doc.view(),self.pol,self.history@);},
        }
    }
    pub closed spec fn default_data_ok(&self) -> bool {iterdata::default_success(self.b@,self.doc.view(),self.pol)}
    pub closed spec fn allocation_wf(&self) -> bool {
        iterlog::wf(self.log_view(),self.raw@.len(),self.canvas@.len(),self.saved.is_some(),self.state.done())
    }
    proof fn allocation_context(&self)
        requires self.allocation_wf(),
        ensures self.log_view().len()==2 || self.log_view().len()==3,
            self.log_view().take(2)==iterlog::initial(self.raw@.len(),self.canvas@.len()),
            crate::alloc_guard::all_ok(self.log_view())==(self.log_view().len()==2 || self.saved.is_some()),
            !self.state.done() && self.saved.is_none() ==> self.log_view().len()==2,
    {iterlog::all_ok_cases(self.log_view(),self.raw@.len(),self.canvas@.len(),self.saved.is_some(),self.state.done());}

    /// Source/metadata invariant only; buffer layout and pixel semantics are
    /// separate obligations of the image and allocation stages.
    #[verifier::opaque]
    pub closed spec fn source_wf(&self) -> bool {
        self.state.wf(self.b@,self.doc)
        && self.doc.info.num_plays==match self.doc.actl {Some(a)=>Some(a.num_plays),None=>None}
        // Milestone 0 positional pin (refinement of the existential re-walk
        // cursor in state.wf, NOT a new wf clause): every COMMITTED live Anim
        // cursor sits exactly on its own fcTL. PURELY positional — no numeric
        // charge. Lives here, not in FrameState::wf, so the provisional index≥1
        // resume built at the data start need not satisfy it.
        && self.state.pinned(self.doc)
    }

    /// Strict-local event invariant, separate from source geometry predicates.
    pub closed spec fn strict_events_wf(&self) -> bool {
        self.pol==STRICT ==> self.base.view()==crate::document_model::no_events()
    }

    /// Storage lengths and presence of the snapshot required by cached disposal.
    pub closed spec fn buffers_wf(&self) -> bool {
        self.doc.ihdr.wf()
        && crate::layout_model::image_buffers(self.doc.ihdr.view(),false,self.raw@,self.canvas@)
        && (match self.saved {None=>true,Some(v)=>v@.len()==self.canvas@.len()})
        && (crate::frame_state::previous_needs_saved(self.state.previous()) ==> self.saved.is_some())
        && self.restores_previous(self.state.previous())
        && (match self.state.index() {Some(k)=>self.saved.is_some()==crate::frame_transport_model::saved_before(self.doc.frame_ranges@,k),None=>true})
    }

    /// Current pixels have the constructor's independent default/initial values.
    pub closed spec fn initial_pixels(&self) -> bool {
        paint::initial_canvas(self.b@,self.doc.view(),self.pol,self.canvas@)
    }

    pub closed spec fn initial_wf(&self) -> bool {
        (self.state.single() || self.state.index()==Some(0nat) ==> self.initial_pixels())
        && (self.state.index()==Some(0nat) ==> self.state.previous()==None)
    }
    proof fn initial_context(&self)
        requires self.initial_wf(),
        ensures self.state.single() || self.state.index()==Some(0nat) ==> self.initial_pixels(),
            self.state.index()==Some(0nat) ==> self.state.previous()==None,
    {}

    closed spec fn restores_previous(&self,previous: crate::frame_state::Previous) -> bool {
        match previous {
            Some(((x,y,w,h),2))=>composite::saved_before_frame(self.canvas@,self.saved_pixels(),self.snapshot@,
                self.doc.ihdr.w as nat,composite::rect(x,y,w,h)),
            _=>true,
        }
    }

    /// The current reached call qualifies; prior qualifiers are captured by buffers_wf.
    pub closed spec fn saved_call(&self) -> bool {
        match self.state.index() {
            Some(k)=>0<k<self.doc.frame_ranges@.len() && self.doc.frame_ranges@[k as int].dispose==2,
            None=>false,
        }
    }

    closed spec fn saved_pixels(&self) -> Option<Seq<u8>> {
        match self.saved {None=>None,Some(v)=>Some(v@)}
    }

    fn from_decoded(b: &'a [u8], pol: Policy, mut doc: Doc,
        raw: Vec<u8>, canvas: Vec<u8>, base: Events, succ: usize, first: usize,
        ctor_core: Ghost<nat>, ctor_seg: Ghost<nat>) -> (r: Self)
        requires pol==STRICT ==> base.view()==crate::document_model::no_events(),
            crate::frame_state::source_document(b@,doc),
            crate::layout_model::image_buffers(doc.ihdr.view(),false,raw@,canvas@),
            doc.actl.is_some() ==> crate::frame_capture::successor_seeds(b@,doc.frame_ranges@,succ as nat),
            doc.actl.is_some() ==> crate::frame_capture::first_seeds(b@,doc.frame_ranges@,first as nat),
        ensures r.ctor_core()==ctor_core@,r.ctor_seg()==ctor_seg@,r.strict_events_wf(),
            r.source_wf(),r.buffers_wf(),r.history@==iterdata::initial(),r.native_history(iterdata::initial()),r.log_view()==Seq::<(AllocSite,nat,bool)>::empty(),r.b==b,r.pol==pol,r.base==base,r.saved.is_none(),
            r.raw@==raw@,r.canvas@==canvas@,r.pixel_history@==canvas_model::empty(canvas@),
            paint::initial_canvas(b@,doc.view(),pol,canvas@) ==> r.initial_pixels() && r.initial_wf() && r.pixel_wf(),
            r.doc.view()==iterdata::constructor_doc(doc.view()),
            r.doc.info.view()==crate::document_model::constructor_info(doc.view()),r.doc.info.ranges_wf(b.len() as nat),
            r.state.single()==doc.actl.is_none(),!r.state.done(),r.state.previous()==None,
            r.state.index()==if doc.actl.is_some() {Some(0nat)}else{None},
    {
        let ghost original_doc=doc.view();
        let ghost original_pixels=canvas@;
        crate::frame_state::constructor_info(b,&mut doc);
        proof {paint::initial_metadata_preserved(b@,original_doc,doc.view(),pol,canvas@);}
        let state=FrameState::new(b,&doc,first,succ);
        proof {crate::frame_transport_model::saved_before_start(doc.frame_ranges@);}
        proof {reveal(Frames::source_wf);reveal(Frames::buffers_wf);reveal(crate::frame_state::source_document);}
        {
            let tracked log=crate::alloc_guard::new_log();
            let r=Self {b,pol,doc,raw,canvas,saved:None,snapshot:Ghost(None),history:Ghost(iterdata::initial()),
                pixel_history:Ghost(canvas_model::empty(original_pixels)),last_work:Ghost(crate::frame_activity::zero()),
                last_call_core:Ghost(0nat),last_call_seg:Ghost(0nat),ctor_core,ctor_seg,log:Tracked(log),base,state};
            proof {
                if paint::initial_canvas(b@,original_doc,pol,original_pixels) {
                    canvas_model::initial(b@,r.doc.view(),pol,original_pixels);
                    r.close_pixels();
                }
            }
            r
        }
    }

    fn begin_source(&mut self) -> (r: Step<'a>)
        requires old(self).source_wf(),
        ensures final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),
            old(self).buffers_wf() ==> final(self).buffers_wf(),final(self).state.done(),
            final(self).doc==old(self).doc,final(self).b==old(self).b,
            final(self).raw==old(self).raw,final(self).canvas==old(self).canvas,
            final(self).saved==old(self).saved,final(self).base==old(self).base,
            final(self).pol==old(self).pol,
            final(self).snapshot==old(self).snapshot,
            old(self).state.done() ==> matches!(r,Step::Done),
            match r {Step::Done=>old(self).state.done() || old(self).state.index()==Some(old(self).doc.info.frame_count as nat),
                Step::Single=>old(self).state.single(),Step::Frame(_)=>true},
            match r {Step::Frame(job)=>job.wf(final(self).b@,final(self).doc)
                && (old(self).buffers_wf() ==> final(self).restores_previous(job.previous))
                && job.previous==old(self).state.previous() && old(self).state.index()==Some(job.index as nat)
                && (old(self).buffers_wf() && crate::frame_state::previous_needs_saved(job.previous) ==> final(self).saved.is_some()),_=>true},
    {
        let tracked mut activity=crate::frame_activity::Trace::new();
        self.begin_source_observed(Tracked(&mut activity))
    }

    fn begin_source_observed(&mut self,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>) -> (r: Step<'a>)
        requires old(self).source_wf(),
        ensures final(activity).view()==if matches!(r,Step::Frame(_)) {crate::frame_activity::recorded(old(activity).view(),crate::frame_activity::Site::Select)}else{old(activity).view()},
            final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),
            old(self).buffers_wf() ==> final(self).buffers_wf(),final(self).state.done(),
            final(self).doc==old(self).doc,final(self).b==old(self).b,
            final(self).raw==old(self).raw,final(self).canvas==old(self).canvas,
            final(self).saved==old(self).saved,final(self).base==old(self).base,
            final(self).pol==old(self).pol,
            final(self).snapshot==old(self).snapshot,
            old(self).state.done() ==> matches!(r,Step::Done),
            match r {Step::Done=>old(self).state.done() || old(self).state.index()==Some(old(self).doc.info.frame_count as nat),
                Step::Single=>old(self).state.single(),Step::Frame(_)=>true},
            match r {Step::Frame(job)=>job.wf(final(self).b@,final(self).doc)
                && (old(self).buffers_wf() ==> final(self).restores_previous(job.previous))
                && job.previous==old(self).state.previous() && old(self).state.index()==Some(job.index as nat)
                && (old(self).buffers_wf() && crate::frame_state::previous_needs_saved(job.previous) ==> final(self).saved.is_some()),_=>true},
    {
        proof {reveal(Frames::source_wf);reveal(Frames::buffers_wf);}
        self.state.begin_next_observed(self.b,&self.doc,Tracked(activity))
    }

    fn commit_source(&mut self, resume: FrameState)
        requires old(self).source_wf(),
            old(self).allocation_wf() ==> crate::alloc_guard::all_ok(old(self).log_view()),resume.wf(old(self).b@,old(self).doc),resume.pinned(old(self).doc),old(self).restores_previous(resume.previous()),
            crate::frame_state::previous_needs_saved(resume.previous()) ==> old(self).saved.is_some(),
            match resume.index() {Some(k)=>old(self).saved.is_some()==crate::frame_transport_model::saved_before(old(self).doc.frame_ranges@,k),None=>true},
        ensures final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),
            old(self).buffers_wf() ==> final(self).buffers_wf(),final(self).state==resume,
            final(self).doc==old(self).doc,final(self).b==old(self).b,
            final(self).raw==old(self).raw,final(self).canvas==old(self).canvas,
            final(self).saved==old(self).saved,final(self).base==old(self).base,
            final(self).pol==old(self).pol,
            final(self).snapshot==old(self).snapshot,
    {
        proof {reveal(Frames::source_wf);reveal(Frames::buffers_wf);}
        self.state=resume;
    }

    // Milestone 1: the Saved reservation's `try_zeroed(Saved, 4*N)` fills 4*N =
    // canvas.len() zero bytes on success; charge that into the (parallel) paint
    // `work` (THEOREMS.md:68: a fill of k elements adds k). A failed reservation
    // fills nothing, so it charges zero (Saved-OOM zero-work). The early-return
    // paths (no reservation attempted) charge zero too. `charge == fill count`
    // is the work ensures.
    fn ensure_saved(&mut self,needed: bool,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,work: &mut crate::work::Work) -> (r: Result<(),TryError>)
        requires old(self).source_wf(),old(self).buffers_wf(),old(self).allocation_wf(),old(self).state.done(),
            needed && old(self).saved.is_none() ==> old(self).log_view().len()==2,
        ensures final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).buffers_wf(),final(self).allocation_wf(),
            final(self).doc==old(self).doc,final(self).state==old(self).state,
            final(self).raw==old(self).raw,final(self).canvas==old(self).canvas,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).snapshot==old(self).snapshot,
            !needed || old(self).saved.is_some() ==> final(self).log_view()==old(self).log_view(),
            needed && old(self).saved.is_none() ==> final(self).log_view()==old(self).log_view()+seq![(AllocSite::Saved,old(self).canvas@.len(),r.is_ok())],
            r.is_ok() && needed ==> final(self).saved.is_some(),
            r.is_ok() ==> final(self).saved.is_some()==(old(self).saved.is_some() || needed),
            old(self).saved.is_some() || !needed ==> final(self).saved==old(self).saved,
            r.is_err() ==> needed && old(self).saved.is_none(),
            r.is_err() ==> matches!(r,Err(TryError::OutOfMemory(_))) && final(self).saved.is_none(),
            r.is_err() ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            final(work).core_steps@==old(work).core_steps@
                +(if needed && old(self).saved.is_none() && r.is_ok() {old(self).canvas@.len()}else{0nat}),
            final(work).seg_steps@==old(work).seg_steps@,
    {
        proof {
            reveal(Frames::source_wf);reveal(Frames::buffers_wf);
            self.allocation_context();reveal(Frames::allocation_wf);crate::limits::caps_ok();
        }
        if !needed || self.saved.is_some() {return Ok(());}
        let n=self.canvas.len();
        proof {
            assert(4*(self.doc.ihdr.w as int)*(self.doc.ihdr.h as int)>=4) by (nonlinear_arith)
                requires self.doc.ihdr.w>=1,self.doc.ihdr.h>=1;
            assert(1<=n<=crate::limits::MAX_OUTPUT<=crate::alloc_guard::MAX_BYTES);
        }
        proof {iterlog::all_ok_cases(self.log_view(),self.raw@.len(),self.canvas@.len(),self.saved.is_some(),self.state.done());}
        let ghost prior=self.log_view();
        proof {activity.record(crate::frame_activity::Site::ReserveSaved);}
        let result=reserve_saved(n,Tracked(self.log.borrow_mut()));
        proof {iterlog::append_saved(prior,self.raw@.len(),n as nat,result.is_ok());}
        match result {Err(e)=>Err(e),Ok(v)=>{work.core(n);self.saved=Some(v);Ok(())}}

    }

    proof fn source_unchanged(before: Frames<'a>,after: Frames<'a>)
        requires before.source_wf(),after.b==before.b,after.doc==before.doc,after.state==before.state,
        ensures after.source_wf(),
    {reveal(Frames::source_wf);}
    proof fn work_preserves(before: Frames<'a>,after: Frames<'a>)
        requires before.source_wf(),before.pixel_wf(),before.iterator_wf(),
            after.b==before.b,after.pol==before.pol,after.doc==before.doc,
            after.raw==before.raw,after.canvas==before.canvas,after.saved==before.saved,
            after.snapshot==before.snapshot,after.history==before.history,
            after.pixel_history==before.pixel_history,after.log==before.log,
            after.base==before.base,after.state==before.state,
        ensures after.source_wf(),after.pixel_wf(),after.iterator_wf(),
            before.strict_wf() ==> after.strict_wf(),before.buffers_wf() ==> after.buffers_wf(),
            before.allocation_wf() ==> after.allocation_wf(),before.initial_wf() ==> after.initial_wf(),
    {
        Frames::history_preserves_state(before,after);
        Frames::pixels_preserve_iterator(before,after);
        Frames::pixels_idle(before,after);
    }
    /// Complete Strict model history over the receiver's actual call count.
    pub closed spec fn strict_wf(&self) -> bool {
        self.pol==STRICT ==> crate::frame_equivalence::wf(self.b@,self.doc.view(),
            self.doc.info.model_value(),self.pixel_history@,self.history@)
    }
    #[verifier::spinoff_prover]
    pub proof fn bind_strict(&self)
        requires self.source_wf(),self.pixel_wf(),self.iterator_wf(),
        ensures self.strict_wf(),
    {
        reveal(Frames::source_wf);
        if self.pol==STRICT {
            crate::frame_state::source_context(self.b@,self.doc);
            crate::frame_model::document_context(self.b@,self.doc);
            self.pixel_context();self.iterator_context();
            self.doc.info.public_observations(self.b.len() as nat);
            crate::frame_equivalence::establish(self.b@,self.doc.view(),self.doc.info.model_value(),self.pixel_history@,self.history@);
        }
    }
    #[verifier::spinoff_prover]
    proof fn complete_call(&self,before: Frames<'a>,call: crate::frame_equivalence::Call)
        requires before.source_wf(),before.pixel_wf(),before.iterator_wf(),
            self.source_wf(),self.pixel_wf(),self.iterator_wf(),self.buffers_wf(),
            self.b==before.b,self.doc==before.doc,self.pol==before.pol,
            match call {
                crate::frame_equivalence::Call::Frame(frame)=>matches!(before.history_view().phase,iterdata::Phase::Active)
                    && self.history_view().returned==before.history_view().returned+1
                    && self.canvas_trace().after[before.history_view().returned as int]==frame.rgba
                    && crate::frame_equivalence::controls_eq(frame,crate::frame_model::record(before.model_input(),before.model_document(),before.history_view().returned)),
                crate::frame_equivalence::Call::Format(e)=>matches!(before.history_view().phase,iterdata::Phase::Active)
                    && self.history_view().returned==before.history_view().returned && self.history_view().phase==iterdata::Phase::Format(e),
                crate::frame_equivalence::Call::End=>matches!(before.history_view().phase,iterdata::Phase::Active) ==>
                    self.history_view().returned==before.history_view().returned && self.history_view().phase==iterdata::Phase::Iend,
                crate::frame_equivalence::Call::Oom(o)=>matches!(before.history_view().phase,iterdata::Phase::Active)
                    && iterdata::SavedAt_p(before.model_input(),STRICT)==Some(before.call_count())
                    && o.site_spec()==AllocSite::Saved && o.elements_spec() as nat==crate::frame_canvas_model::bytes(before.model_document())
                    && iterdata::is_oom(self.history_view()),
            },
        ensures self.model_policy()==STRICT ==> crate::frame_equivalence::call_eq(before.model_input(),before.model_document(),before.history_view(),call)
            && crate::frame_equivalence::Prog_ITER(before.model_input(),before.model_document(),before.history_view(),call,self.log_view()),
    {
        if self.pol==STRICT {
            before.bind_strict();self.bind_strict();self.allocation_clauses();
            before.strict_context();self.strict_context();
            crate::frame_equivalence::call_complete(self.b@,self.doc.view(),self.doc.info.model_value(),
                before.pixel_history@,before.history@,self.pixel_history@,self.history@,call);
        }
    }
    /// Complete public boundary invariant; the existing concrete predicates
    /// retain ownership, source cursor, buffers, fusion and sealed-log facts.
    pub closed spec fn strict_iterator_wf(&self) -> bool {
        self.pol==STRICT && self.source_wf() && self.buffers_wf() && self.pixel_wf()
        && self.iterator_wf() && self.initial_wf() && self.allocation_wf()
        && self.default_data_ok() && self.strict_wf() && self.strict_events_wf()
    }
    pub proof fn strict_iterator_context(&self)
        requires self.strict_iterator_wf(),
        ensures self.model_policy()==STRICT,self.source_wf(),self.buffers_wf(),self.pixel_wf(),
            self.iterator_wf(),self.initial_wf(),self.allocation_wf(),self.default_data_ok(),self.strict_wf(),self.strict_events_wf(),
    {}
    #[verifier::spinoff_prover]
    pub proof fn strict_allocation_history(&self)
        requires self.source_wf(),self.pixel_wf(),self.iterator_wf(),self.buffers_wf(),self.model_policy()==STRICT,
        ensures crate::frame_equivalence::G_iter(self.model_input(),self.model_document(),self.info_value().model_value(),
            self.canvas_trace(),self.history_view(),self.log_view()),
            match crate::frame_model::MFr(self.model_input()) {
                crate::frame_model::Outcome::Done(value)=>crate::frame_model::resources(value),_=>false},
    {
        self.bind_strict();self.strict_context();self.allocation_clauses();self.allocation_sizes();
        self.iterator_context();self.canvas_geometry();
        crate::frame_equivalence::canonical_requests(self.b@,self.doc.view(),self.history@.calls);
        crate::frame_equivalence::document_projection(self.b@,self.doc.view());
        crate::walk_policy::profiles_project_exactly();iterdata::from_walk_rule(self.b@,self.doc.view(),STRICT);
        crate::frame_equivalence::resources_complete(self.b@,self.doc.view(),self.doc.info.model_value(),self.pixel_history@,self.history@);
    }
    /// T10 observes the established history without executing another walk.
    pub proof fn precedence_context(&self)
        requires self.strict_iterator_wf(),
        ensures iterdata::history_wf(self.model_input(),self.model_document(),STRICT,self.history_view()),
            iterdata::from_walk(self.model_input(),self.model_document(),STRICT),
    {
        self.strict_iterator_context();self.iterator_context();self.strict_context();
        crate::frame_equivalence::context(self.model_input(),self.model_document(),self.info_value().model_value(),self.canvas_trace(),self.history_view());
    }
    /// Work absence follows from the actual site's observation, not from the
    /// returned value or from equality of allocation logs.
    pub proof fn terminal_no_work(&self)
        requires crate::frame_activity::idle(self.last_work()),
        ensures self.last_work().select==0,self.last_work().reserve==0,self.last_work().dispose==0,
            self.last_work().decode==0,self.last_work().normalize==0,self.last_work().resume==0,
    {crate::frame_activity::idle_excludes_work(self.last_work());}
    pub proof fn fused_state(&self)
        requires self.iterator_wf(),
        ensures self.is_done()==!matches!(self.history_view().phase,iterdata::Phase::Active),
    {self.execution_context();}
    pub closed spec fn raw_num_plays(&self) -> Option<u32> {self.doc.info.num_plays}
    pub proof fn strict_plays(&self)
        requires self.strict_iterator_wf(),
        ensures match crate::frame_model::MFr(self.model_input()) {
            crate::frame_model::Outcome::Done(value)=>self.raw_num_plays()==value.num_plays,_=>false},
    {
        self.strict_context();self.iterator_context();self.doc.info.public_observations(self.b.len() as nat);
        crate::frame_equivalence::document_projection(self.b@,self.doc.view());
    }
    proof fn strict_base(&self)
        requires self.strict_events_wf(),
        ensures self.model_policy()==STRICT ==> self.base.view()==crate::document_model::no_events(),
    {}
    pub proof fn strict_context(&self)
        requires self.strict_wf(),self.model_policy()==STRICT,
        ensures crate::frame_equivalence::wf(self.model_input(),self.model_document(),
            self.info_value().model_value(),self.canvas_trace(),self.history_view()),
            crate::frame_equivalence::info_eq(self.model_input(),self.info_value().model_value()),
    {
        crate::frame_equivalence::info_complete(self.b@,self.doc.view(),self.doc.info.model_value(),self.pixel_history@,self.history@);
    }
    pub closed spec fn info_value(&self) -> Info {self.doc.info}

    /// IHDR, the colour chunks and raw num_plays (P8.3).
    pub fn info(&self) -> (r: &Info)
        ensures *r==self.info_value(),
            self.strict_wf() && self.model_policy()==STRICT ==>
                crate::frame_equivalence::info_eq(self.model_input(),r.model_value()),
    {
        proof {if self.strict_wf() && self.pol==STRICT {self.strict_context();}}
        &self.doc.info
    }

}

/// Source/metadata composition only: supplied buffers are never decoded here.
#[cfg(verus_only)]
pub(crate) fn receiver_source_witness(b: &[u8], pol: &Policy, raw: Vec<u8>, canvas: Vec<u8>) {
    hide(crate::frame_transport_model::result);
    let mut events=Events {r1:true,r3:true,r4:true};
    let mut cap=b.len();
    let mut cap0=b.len();
    let result=crate::callers::frames(b,pol,&mut events,&mut cap,&mut cap0);
    match result {Err(_)=>{},Ok(doc)=> {
        let ghost before=doc.view();
        proof {reveal(crate::frame_state::source_document);}
        let raw_len=raw_size(&doc.ihdr,doc.ihdr.w,doc.ihdr.h);
        let out_len=crate::image::output_size(&doc.ihdr,false);
        if raw.len() as u64!=raw_len || canvas.len()!=out_len {return;}
        let mut receiver=Frames::from_decoded(b,*pol,doc,raw,canvas,events,cap,cap0,Ghost(0nat),Ghost(0nat));
        let info=receiver.info();
        proof {assert(info.view()==crate::document_model::constructor_info(before));}
        let step=receiver.begin_source();
        // begin_source preserves source_wf (including the Milestone 0 pin).
        proof {assert(receiver.source_wf());}
        match step {Step::Frame(job)=> {
            proof {reveal(crate::frame_state::FrameJob::wf);assert(job.index==0);assert(job.effective_dispose!=2);crate::frame_transport_model::saved_before_start(receiver.doc.frame_ranges@);}
            // Milestone 0: only the reuse resume (the default-image frame 0) is
            // committed as-is in the real decoder, and it carries the positional
            // pin (FrameJob::wf). The non-reuse provisional resume sits at the
            // frame's data start and is NEVER committed directly — finish_job
            // builds a fresh pinned resume from the moved selector advance.
            if job.reader.is_none() {
                proof {assert(job.resume.pinned(receiver.doc));}
                receiver.commit_source(job.resume);
                proof {assert(receiver.source_wf());}
            }
        },_=>{}}
    }}
}

// Milestone 1 (Astra review): charge one core step per byte written INSIDE the
// loop, so the charge is machine-tied to the concrete iteration count
// (THEOREMS.md:68/:7) rather than to the slice width asserted after the fact.
// The loop runs exactly `out.len()` iterations, so the core delta equals the
// element count the fill actually wrote.
fn zero_all(out: &mut [u8],work: &mut crate::work::Work)
    ensures final(out).len()==old(out).len(),
        forall|j: int| 0<=j<final(out).len() ==> #[trigger] final(out)[j]==0,
        final(work).core_steps@==old(work).core_steps@+old(out).len(),
        final(work).seg_steps@==old(work).seg_steps@,
{
    let ghost core0=work.core_steps@;
    let n=out.len();let mut i=0usize;
    while i<n
        invariant i<=n,out.len()==n,
            work.core_steps@==core0+(i as nat),work.seg_steps@==old(work).seg_steps@,
            forall|j: int| 0<=j<i ==> #[trigger] out[j]==0,
        decreases n-i,
    {work.core(1);out[i]=0;i+=1;}
}

impl<'a> Frames<'a> {
    /// The Strict frame decoder (D1: the unqualified entry is Strict). Defined
    /// as `try_new_with_policy(b, Profile::Strict)`, with the same errors and
    /// guard requests (council M1BQ-Q5b; THEOREMS.md writes it
    /// `Frames::try_new(b, Strict)`).
    pub fn try_new(b: &'a [u8]) -> (r: Result<Frames<'a>,TryError>)
        ensures match r {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            match r {Ok(receiver)=>receiver.strict_iterator_wf(),_=>true},
            crate::frame_equivalence::request_bounds(b@),
            crate::frame_equivalence::constructor_eq(b@,r),crate::still_equivalence::oom_member(crate::frame_equivalence::requests(b@),r),match r {Ok(receiver)=>receiver.strict_wf(),_=>true},
            iterdata::constructor_eq(b@,STRICT,r),match r {Ok(receiver)=>receiver.ctor_charge(),_=>true},match r {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels() && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==STRICT
            && receiver.info_value().ranges_within(b.len() as nat)
            && crate::allocation_model::returned_frame_info(b@,crate::document_model::strict(),receiver.info_value().model_value()),_=>true},
            forall|e: Error,ev: crate::document_model::Events| crate::document_model::MWF_p(b@,crate::document_model::strict())
                ==crate::document_model::Outcome::Error(e,ev) ==> r==Err(TryError::Format(e)),
        crate::allocation_model::propagated_inflate_error(b@,STRICT,true,r),
    {
        proof {crate::walk_policy::profiles_project_exactly();}
        let result=Self::with_record(b,STRICT);
        proof {if let Ok(receiver)=&result {receiver.info_value().public_observations(b.len() as nat);}}
        result
    }

    /// Confined transport bridge (T12 M5): derive `transport::result` for the
    /// animated source from `source_wf`, revealing `source_wf`/`source_document`
    /// ONLY inside this proof fn. Keeping the reveal out of
    /// `animated_trace_capstone` is load-bearing: `reveal` is a function-scope
    /// fuel directive, so a `reveal(source_wf)` in the driver leaks `Doc::wf`'s
    /// fuel into the loop's invariant AIR (the invariant mentions `source_wf`),
    /// which Verus miscompiles to an undeclared-fuel-variable internal error. The
    /// reveal confined here never reaches the loop.
    proof fn source_transport(&self)
        requires self.source_wf(), self.model_document().actl.is_some(),
        ensures crate::frame_transport_model::result(self.model_input(), self.model_document(),
            crate::frame_transport_model::header_end(self.model_input())),
    {
        reveal(Frames::source_wf);
        // Doc::view maps actl Some->Some, so self.doc.actl.is_some().
        assert(self.doc.actl.is_some());
        crate::frame_state::source_result(self.b@, self.doc);
    }

    /// Gap (a) (T12 M5) — the Σ-of-ACTUALS capstone. Consumes a freshly
    /// constructed ANIMATED receiver (as `try_new`/`try_new_with_policy` returns
    /// on a stream whose constructor gate succeeded and whose `acTL` is present)
    /// and drives it to exhaustion through REAL `try_next` calls, accumulating a
    /// ghost call TRACE from the public per-call accessors
    /// `last_call_core()/last_call_seg()`. This is the client-side history
    /// extension plan:125 blesses: the trace is NOT a receiver field and
    /// `try_next`'s contract is unchanged; each entry is one concrete call's
    /// ACTUAL recorded work. The loop invariant carries a single running-sum
    /// inequality `seq_sum(trace, returned) <= seq_sum(per_call_bound_seq,
    /// returned)` — no per-entry quantifier — maintained one step per active call
    /// (E1: `frame_index()==returned` from `native_history`; the per-call
    /// postcondition bounds the new entry `x <= per_call_bound(returned)`). At the
    /// terminal call the E2 bridge (`reached_at_format`/`reached_covers_prefix`)
    /// lifts that running sum to `seq_sum(per_call_bound_seq, reached_count)` (the
    /// single terminal entry is a proved-zero Iend/OOM call, or a Format attempt
    /// at `reached_count == returned+1`), and `trace_sum_bound` discharges the
    /// whole object: the constructor charge plus the WHOLE recorded trace sum fits
    /// the frozen policy-indexed T12 envelope
    /// `C_WORK*(|b|+R+N+frozen_p(b,doc,p))+C_FIXED`. Not a disconnected
    /// existential (THEOREMS.md:7): the receiver is concrete, the calls are real.
    #[cfg(verus_only)]
    #[verifier::spinoff_prover]
    pub fn animated_trace_capstone(mut self)
        requires
            self.strict_events_wf(), self.pixel_wf(), self.source_wf(), self.iterator_wf(),
            self.buffers_wf(), self.initial_wf(), self.allocation_wf(), self.default_data_ok(),
            self.ctor_charge(),
            self.model_document().actl.is_some(),
            self.history_view() == iterdata::initial(),
    {
        // Keep the budget specs folded for the whole driver loop. The witness for
        // the Σ-of-actuals object is a `nat` accumulator `recorded` (NOT a pushed
        // Seq): profiling the earlier pushed-Seq witness showed the rlimit was
        // spent in vstd's broadcast `lemma_seq_subrange_index` (s[j..k][i]==s[i+j])
        // firing ~26k times — the per-iteration `Seq::push` and `seq_sum` unfolds
        // set off a subrange trigger storm. The `nat` accumulator carries no Seq in
        // the loop, so the storm cannot start; the budget specs stay folded
        // (`per_call_bound`/`budget_prefix` reference doc.frames and would else
        // unfold into the transport quantifiers), and the per-step `budget_step`
        // lemma does the `nat` arithmetic opaquely. The
        // `reveal_with_fuel(Doc::wf, 1)` is a workaround for a Verus codegen bug:
        // once any fuel directive is present Verus must emit a fuel declaration
        // for every fuel-bearing spec the function references but misses
        // `walk_state::Doc::wf` (reached via the loop invariant's `source_wf`),
        // producing an undeclared-fuel-variable ill-typed-AIR internal error;
        // naming Doc::wf here forces its declaration at its default fuel (1).
        hide(crate::frame_work_budget::per_call_bound);
        hide(crate::frame_work_budget::budget_prefix);
        hide(crate::frame_work_budget::reached_count);
        hide(crate::frame_transport_model::result);
        reveal_with_fuel(Doc::wf, 1);
        let ghost bb = self.model_input();
        let ghost doc = self.model_document();
        let ghost pol = self.model_policy();
        let ghost rawl = self.raw_len();
        let ghost ca = crate::frame_work_budget::canvas_area(doc);
        let ghost ctor_steps = self.ctor_steps();
        let ghost root = crate::frame_transport_model::header_end(bb);
        proof {
            // transport::result(bb, doc, root): derived in a confined helper so the
            // source_wf reveal never reaches the loop invariant's AIR (see
            // source_transport). No reveal of source_wf/Doc::wf in this driver.
            self.source_transport();
            // from_walk(bb, doc, pol) from iterator_wf.
            self.allocation_history();
            // default_success(bb, doc, pol) from default_data_ok (closed spec whose
            // body IS default_success; transparent in-module, no reveal needed).
            assert(iterdata::default_success(bb, doc, pol));
        }
        // The Σ-of-ACTUALS accumulator: a ghost `nat` running total of each
        // concrete call's real counted work. plan:125 "client-side history
        // extension" — a driver-local erased observation, NOT a Frames field and
        // NOT in any wf predicate, so it perturbs neither try_next's contract nor
        // the near-rlimit neighbours. Every increment below is exactly
        // last_call_core()+last_call_seg() of one real call; it is never a free nat.
        let ghost mut recorded: nat = 0;
        proof {
            // Base case of the running-budget invariant (budget_prefix hidden):
            // recorded == 0 == budget_prefix(.., 0).
            crate::frame_work_budget::budget_prefix_zero(bb, doc, pol);
        }
        loop
            invariant
                self.model_input() == bb, self.model_document() == doc, self.model_policy() == pol,
                doc.actl.is_some(),
                // Pin the canvas-area equation verbatim: `canvas_area` is an open
                // spec, so the pre-loop `let ca = canvas_area(doc)` stores the
                // UNFOLDED `ca == doc.ihdr.w*doc.ihdr.h`. Carrying the folded form in
                // the invariant lets it match `capstone_discharge`'s `ca ==
                // canvas_area(doc)` precondition syntactically in the terminal arms
                // (otherwise the zero-work arms, which call no `doc`-mentioning
                // budget lemma, never re-fold the term). ca, doc immutable ⟹ trivial.
                ca == crate::frame_work_budget::canvas_area(doc),
                self.strict_events_wf(), self.pixel_wf(), self.source_wf(), self.iterator_wf(),
                self.buffers_wf(), self.initial_wf(), self.allocation_wf(), self.default_data_ok(),
                matches!(self.history_view().phase, iterdata::Phase::Active),
                self.history_view().returned == self.call_count(),
                self.history_view().returned <= iterdata::count(doc),
                // Running-budget invariant: the ACTUAL recorded work so far is at
                // most the summed per-call budget over the same number of returned
                // calls, stated with the `nat`-recursion `budget_prefix` (no Seq),
                // so the loop carries nothing for the subrange broadcast storm. The
                // terminal step lifts this to the reached_count budget sum.
                recorded <= crate::frame_work_budget::budget_prefix(bb, doc, pol,
                    self.history_view().returned),
                crate::frame_transport_model::result(bb, doc, root),
                iterdata::from_walk(bb, doc, pol),
                iterdata::default_success(bb, doc, pol),
                ctor_steps
                    <= (crate::work::C_CALL as nat) * (bb.len() + rawl + ca)
                        + (crate::work::C_FIXED as nat),
            decreases iterdata::count(doc) - self.history_view().returned,
        {
            let ghost or = self.history_view().returned;
            let ghost old_hist = self.history_view();
            let ghost old_recorded = recorded;
            let ghost pcb_or = self.pending_call_bound();
            proof {
                // E1: in the Active animated phase, frame_index()==Some(returned),
                // so the pending per-call bound is per_call_bound(..., or).
                self.execution_context();
                assert(self.frame_index() == Some(or));
                assert(pcb_or == crate::frame_work_budget::per_call_bound(bb, doc, pol, or));
                // The inflated prefix of length `or` holds (history_wf), feeding the
                // E2 reached_count lemmas after the terminal call.
                iterdata::history_context(bb, doc, pol, old_hist);
                assert(iterdata::prefix(bb, doc, pol, or));
                assert(self.call_count() == or);
            }
            match self.try_next_counted() {
                Ok(Some(_)) => {
                    let ghost x = (self.last_call_core() + self.last_call_seg()) as nat;
                    proof {
                        // Active continues: returned'==or+1. Charge this call's real
                        // work x into recorded; x is bounded by its per-call budget
                        // (E1 positional fact + the landed per-call postcondition), so
                        // budget_step extends the running-budget invariant to or+1.
                        recorded = old_recorded + x;
                        self.execution_context();
                        iterdata::history_context(bb, doc, pol, self.history_view());
                        assert(self.history_view().returned == or + 1);
                        assert(iterdata::count(doc) == doc.frames.len());
                        assert(or < iterdata::count(doc));
                        assert(x <= crate::frame_work_budget::per_call_bound(bb, doc, pol, or));
                        crate::frame_work_budget::budget_step(bb, doc, pol, old_recorded, x, or);
                    }
                    // fall through: loop back (decreases: returned grew).
                },
                Ok(None) => {
                    let ghost x = (self.last_call_core() + self.last_call_seg()) as nat;
                    proof {
                        // Terminal exhaustion/fused: this call's work is zero. or <=
                        // reached_count (reached_covers_prefix), so recorded lifts by
                        // monotonicity to the reached_count budget sum.
                        assert(x == 0);
                        recorded = old_recorded + x;
                        let rc = crate::frame_work_budget::reached_count(bb, doc, pol);
                        crate::frame_work_budget::reached_covers_prefix(bb, doc, pol, or);
                        crate::frame_work_budget::budget_prefix_monotone(bb, doc, pol, or, rc);
                        Self::capstone_discharge(bb, doc, root, pol, rawl, ca, ctor_steps, recorded);
                    }
                    return;
                },
                Err(TryError::Format(e)) => {
                    let ghost x = (self.last_call_core() + self.last_call_seg()) as nat;
                    proof {
                        // Terminal Format: call_eq on the PRE-call history gives
                        // frame_data(or)==Some(Err(e)) and or<count, so the attempt is
                        // the charged call and reached_count==or+1. x<=pcb_or.
                        assert(x <= pcb_or);
                        recorded = old_recorded + x;
                        let rc = crate::frame_work_budget::reached_count(bb, doc, pol);
                        iterdata::call_context(bb, doc, pol, old_hist, iterdata::Call::Format(e));
                        assert(iterdata::count(doc) == doc.frames.len());
                        assert(or < iterdata::count(doc));
                        crate::frame_work_budget::reached_at_format(bb, doc, pol, or, e);
                        assert(rc == (or + 1) as nat);
                        // x<=per_call_bound(or); budget_step lands recorded at the
                        // length or+1 == rc budget sum.
                        assert(x <= crate::frame_work_budget::per_call_bound(bb, doc, pol, or));
                        crate::frame_work_budget::budget_step(bb, doc, pol, old_recorded, x, or);
                        Self::capstone_discharge(bb, doc, root, pol, rawl, ca, ctor_steps, recorded);
                    }
                    return;
                },
                Err(TryError::OutOfMemory(_)) => {
                    let ghost x = (self.last_call_core() + self.last_call_seg()) as nat;
                    proof {
                        // Terminal OOM: a Saved reservation failed; this call's work is
                        // zero. Same monotone lift as Iend.
                        assert(x == 0);
                        recorded = old_recorded + x;
                        let rc = crate::frame_work_budget::reached_count(bb, doc, pol);
                        crate::frame_work_budget::reached_covers_prefix(bb, doc, pol, or);
                        crate::frame_work_budget::budget_prefix_monotone(bb, doc, pol, or, rc);
                        Self::capstone_discharge(bb, doc, root, pol, rawl, ca, ctor_steps, recorded);
                    }
                    return;
                },
            }
        }
    }

    /// Terminal discharge shared by the three `animated_trace_capstone` exits:
    /// given the driver's established running-budget hypothesis `seq_sum(trace,
    /// calls) <= budget_prefix(.., reached_count)` — the whole recorded sum is at
    /// most the summed per-call budget over the reached prefix — hand off to
    /// `trace_sum_bound`, which bridges `budget_prefix` to the M4 seq_sum envelope,
    /// adds the constructor charge, and closes the frozen policy-indexed envelope.
    #[verifier::spinoff_prover]
    proof fn capstone_discharge(
        bb: Seq<u8>, doc: crate::document_model::Doc, root: nat, pol: Policy,
        rawl: nat, ca: nat, ctor_steps: nat, recorded: nat,
    )
        requires
            crate::frame_transport_model::result(bb, doc, root),
            doc.actl.is_some(),
            iterdata::from_walk(bb, doc, pol),
            iterdata::default_success(bb, doc, pol),
            ca == crate::frame_work_budget::canvas_area(doc),
            ctor_steps
                <= (crate::work::C_CALL as nat) * (bb.len() + rawl + ca) + (crate::work::C_FIXED as nat),
            recorded
                <= crate::frame_work_budget::budget_prefix(bb, doc, pol,
                    crate::frame_work_budget::reached_count(bb, doc, pol)),
        ensures
            ctor_steps + recorded
                <= (crate::work::C_WORK as nat)
                    * (bb.len() + rawl + ca + crate::frame_work_budget::frozen_p(bb, doc, pol))
                    + (crate::work::C_FIXED as nat),
    {
        crate::frame_work_budget::trace_sum_bound(bb, doc, root, pol, rawl, ca, ctor_steps, recorded);
    }

    /// The frame decoder under a named profile: the walk (with the R4 fallback
    /// of `apng_errors = Static`), `Raw` and `Output`, and the default image;
    /// its errors are the constructor's. THEOREMS.md writes it
    /// `Frames::try_new(b, p)` (council M1BQ-Q5b).
    pub fn try_new_with_policy(b: &'a [u8],p: Profile) -> (r: Result<Frames<'a>,TryError>)
        ensures match r {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            iterdata::constructor_eq(b@,raster::profile(p),r),match r {Ok(receiver)=>receiver.ctor_charge(),_=>true},match r {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels() && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==raster::profile(p)
            && receiver.info_value().ranges_within(b.len() as nat)
            && crate::allocation_model::returned_frame_info(b@,p.walk_model(),receiver.info_value().model_value()),_=>true},
            forall|e: Error,ev: crate::document_model::Events| crate::document_model::MWF_p(b@,p.walk_model())
                ==crate::document_model::Outcome::Error(e,ev) ==> r==Err(TryError::Format(e)),
    {
        let pol=p.checked_policy();let result=Self::with_record(b,pol);
        proof {if let Ok(receiver)=&result {receiver.info_value().public_observations(b.len() as nat);}}
        result
    }

    /// Test-only: the constructor under an arbitrary record (D1: arbitrary
    /// records are never reachable from a consumer). Used for the council's
    /// mixed-record cases (M1BQ-Q1 record scope, M1BQ-Q2).
    #[cfg(feature = "test-records")]
    #[doc(hidden)]
    pub fn try_new_with_record(b: &'a [u8], pol: Policy) -> Result<Frames<'a>, TryError> {
        Frames::with_record(b, pol)
    }

    pub fn try_new_logged(b: &'a [u8]) -> (r: (Result<Frames<'a>,TryError>,Tracked<Option<AllocLog>>))
        ensures match r.0 {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            match r.0 {Ok(receiver)=>receiver.strict_iterator_wf(),_=>true},
            crate::frame_equivalence::G_new(b@,r.0,constructor_log(&r)),crate::frame_equivalence::Prog_new(b@,r.0,constructor_log(&r)),match r.0 {Ok(receiver)=>receiver.strict_wf(),_=>true},
            iterdata::constructor_eq(b@,STRICT,r.0),crate::allocation_model::image_call(b@,crate::document_model::strict(),true,false,r.0,constructor_log(&r)),
            match r.0 {Ok(receiver)=>receiver.ctor_charge(),_=>true},
            match r.0 {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==STRICT && r.1@.is_none(),Err(_)=>r.1@.is_some()},
    {
        proof {crate::walk_policy::profiles_project_exactly();}
        Self::with_logged(b,STRICT)
    }

    /// The named-profile constructor moves its actual sealed log into the
    /// decoder on success and returns that log alongside an error on failure.
    pub fn try_new_with_policy_logged(b: &'a [u8],p: Profile)
        -> (r: (Result<Frames<'a>,TryError>,Tracked<Option<AllocLog>>))
        ensures match r.0 {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            iterdata::constructor_eq(b@,raster::profile(p),r.0),crate::allocation_model::image_call(b@,p.walk_model(),true,false,r.0,constructor_log(&r)),
            match r.0 {Ok(receiver)=>receiver.ctor_charge(),_=>true},
            match r.0 {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels()
                && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==raster::profile(p) && r.1@.is_none(),Err(_)=>r.1@.is_some()},
    {Self::with_logged(b,p.checked_policy())}

    #[verifier::spinoff_prover]
    fn with_logged(b: &'a [u8],pol: Policy) -> (r: (Result<Frames<'a>,TryError>,Tracked<Option<AllocLog>>))
        ensures match r.0 {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            pol==STRICT ==> match r.0 {Ok(receiver)=>receiver.strict_iterator_wf(),_=>true},
            pol==STRICT ==> crate::frame_equivalence::G_new(b@,r.0,constructor_log(&r)) && crate::frame_equivalence::Prog_new(b@,r.0,constructor_log(&r)) && match r.0 {Ok(receiver)=>receiver.strict_wf(),_=>true},
            iterdata::constructor_eq(b@,pol,r.0),crate::allocation_model::image_call(b@,pol.walk_view(),true,false,r.0,constructor_log(&r)),
            match r.0 {Ok(receiver)=>receiver.ctor_charge(),_=>true},
            match r.0 {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels() && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==pol
                && receiver.doc.info.ranges_wf(b.len() as nat)
                && crate::allocation_model::returned_frame_info(b@,pol.walk_view(),receiver.info_value().view()) && r.1@.is_none(),Err(_)=>r.1@.is_some()},
            forall|e: Error,ev: crate::document_model::Events| crate::document_model::MWF_p(b@,pol.walk_view())
                ==crate::document_model::Outcome::Error(e,ev) ==> r.0==Err(TryError::Format(e)),
            crate::allocation_model::propagated_inflate_error(b@,pol,true,r.0),
    {
        proof {reveal(Frames::source_wf);}
        let mut trace=Trace::new();
        let result=Self::with_trace(b,pol,&mut trace);
        let owned=trace.into_log();
        let result=match result {
            Ok(mut receiver)=>{
                proof {receiver.pixel_context();}
                receiver.log=owned;
                proof {
                    iterlog::initial_wf(receiver.raw@.len(),receiver.canvas@.len());
                    iterdata::default_context(b@,receiver.doc.view(),pol);
                    iterdata::history_initial(b@,receiver.doc.view(),pol);
                    receiver.close_iterator();
                    receiver.close_pixels();receiver.bind_strict();
                }
                (Ok(receiver),Tracked(None))
            },
            Err(e)=>{let tracked log=owned.get();(Err(e),Tracked(Some(log)))},
        };
        proof {
            if pol==STRICT {
                crate::walk_policy::profiles_project_exactly();
                crate::frame_equivalence::constructor_complete(b@,result.0);
                crate::frame_equivalence::allocation_complete(b@,result.0,constructor_log(&result));
            }
        }
        result
    }

    fn with_record(b: &'a [u8],pol: Policy) -> (r: Result<Frames<'a>,TryError>)
        ensures match r {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            pol==STRICT ==> match r {Ok(receiver)=>receiver.strict_iterator_wf(),_=>true},
            pol==STRICT ==> crate::frame_equivalence::request_bounds(b@),
            pol==STRICT ==> crate::frame_equivalence::constructor_eq(b@,r) && crate::still_equivalence::oom_member(crate::frame_equivalence::requests(b@),r) && match r {Ok(receiver)=>receiver.strict_wf(),_=>true},
            iterdata::constructor_eq(b@,pol,r),match r {Ok(receiver)=>receiver.ctor_charge(),_=>true},match r {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels() && receiver.initial_wf() && receiver.pixel_wf() && receiver.allocation_wf() && receiver.default_data_ok() && receiver.iterator_wf() && receiver.history_view()==iterdata::initial() && receiver.model_input()==b@ && receiver.model_policy()==pol
            && receiver.doc.info.ranges_wf(b.len() as nat)
            && crate::allocation_model::returned_frame_info(b@,pol.walk_view(),receiver.info_value().view()),_=>true},
            forall|e: Error,ev: crate::document_model::Events| crate::document_model::MWF_p(b@,pol.walk_view())
                ==crate::document_model::Outcome::Error(e,ev) ==> r==Err(TryError::Format(e)),
        crate::allocation_model::propagated_inflate_error(b@,pol,true,r),
    {
        let result=Self::with_logged(b,pol);
        proof {
            if pol==STRICT {
                crate::still_equivalence::failure_member(crate::frame_equivalence::requests(b@),result.0,constructor_log(&result));
            }
        }
        result.0
    }

    #[verifier::spinoff_prover]
    fn with_trace(b: &'a [u8],pol: Policy,trace: &mut Trace) -> (r: Result<Frames<'a>,TryError>)
        requires old(trace).wf(),old(trace).n==0,
        ensures match r {Ok(receiver)=>receiver.strict_events_wf(),_=>true},
            pol==STRICT ==> crate::frame_equivalence::request_bounds(b@),
            iterdata::constructor_eq(b@,pol,r),final(trace).wf(),crate::allocation_model::image_call(b@,pol.walk_view(),true,false,r,final(trace).log_view()),
            // Gap (c) (T12 M3): the proved constructor charge over the ACTUAL
            // threaded `Work` (walk + R4 fallback + Raw/Output fills + default
            // decode + conditional canvas clear).
            match r {Ok(receiver)=>receiver.ctor_charge(),_=>true},
            match r {Ok(receiver)=>receiver.source_wf() && receiver.buffers_wf() && receiver.initial_pixels() && receiver.initial_wf() && receiver.pixel_wf()
                && receiver.doc.info.ranges_wf(b.len() as nat)
                && crate::allocation_model::returned_frame_info(b@,pol.walk_view(),receiver.info_value().view())
                && receiver.saved.is_none() && !receiver.state.done() && receiver.history@==iterdata::initial() && receiver.native_history(iterdata::initial()) && receiver.b==b && receiver.pol==pol
                && iterdata::default_success(b@,receiver.doc.view(),pol) && iterdata::from_walk(b@,receiver.doc.view(),pol)
                && final(trace).log_view()==iterlog::initial(receiver.raw@.len(),receiver.canvas@.len()),_=>true},
        crate::allocation_model::propagated_inflate_error(b@,pol,true,r),
    {
        hide(Doc::wf);hide(crate::document_model::MWF_p);hide(inflate_verus::model::Inflate);
        let mut ev=Events {r1:false,r3:false,r4:false};
        let mut cap=b.len();
        let mut cap0=b.len();
        let mut work=crate::work::Work::new();
        let prepared=prepare_image_work(b,&pol,true,false,&mut ev,trace,&mut work,&mut cap,&mut cap0);
        proof {crate::allocation_model::prepared_exit::<Frames<'a>>(b@,pol.walk_view(),true,false,prepared_image_view(prepared),ev.view(),trace.log_view());}
        proof {crate::allocation_model::prepared_inflate_error::<Frames<'a>>(b@,pol,true,false,prepared_image_view(prepared),ev.view(),trace.log_view());}
        proof {iterdata::prepared_constructor::<Frames<'a>>(b@,pol,prepared_image_view(prepared),ev.view(),trace.log_view());}
        let (doc,mut raw,mut canvas)=match prepared {Ok(v)=>v,Err(e)=>{
            // Gap (c) Finding 1: bound and discharge the constructor-FAILURE work
            // on the prepare-error return (walk/format failure or Raw/Output OOM).
            // prepare_image_work's UNCONDITIONAL frames bound gives work.core ≤
            // 32|b|+519+fs.0+8·fs.1 (fs = frames_shape = walked shape, or (0,0) on
            // a walk failure), work.seg == 0. No animation frame inflated (P=0).
            proof {
                let ghost fs=frames_shape(b@,pol);
                assert(work.core_steps@ <= 32*b.len()+519+fs.0+8*fs.1);
                assert(work.seg_steps@ == 0);
                assert(work.core_steps@ <= 544*b.len()+109*fs.0+12*fs.1+4743);
                assert(work.seg_steps@ <= b.len()+1);
                crate::frame_work_budget::constructor_failure_capstone(b@,fs.0,fs.1,work.core_steps@,work.seg_steps@);
            }
            return Err(e);
        }};
        let ghost r_layout=crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),doc.ihdr.w as nat,doc.ihdr.h as nat);
        let ghost n_area=(doc.ihdr.w as nat)*(doc.ihdr.h as nat);
        // Gap (c): on the frames Ok path `prepare_image_work` charged `work` by at
        // most `32|b|+519 + R + 8N` core steps (walk+R4 fallback then Raw/Output
        // reserve), with `seg` untouched (it starts at 0 from `Work::new`).
        proof {
            assert(work.core_steps@ <= 32*b.len()+519+r_layout+8*n_area);
            assert(work.seg_steps@ == 0);
        }
        let ghost c_prep=work.core_steps@;
        proof {iterdata::from_walk_rule(b@,iterdata::constructor_doc(doc.view()),pol);}
        proof {crate::limits::caps_ok();crate::icc_model::short_log(trace.log_view());}
        let ghost before=doc.view();
        let ghost output_len=canvas.len();
        // Gap (c): fix `output_len == 4N` here, where `image_buffers` is fresh
        // (the decode below rewrites canvas content but preserves its length).
        proof {
            assert(canvas@.len() == crate::layout_model::output_count(doc.ihdr.view(),false));
            assert(crate::layout_model::output_count(doc.ihdr.view(),false) == 4*(doc.ihdr.w as nat)*(doc.ihdr.h as nat));
            assert(4*(doc.ihdr.w as nat)*(doc.ihdr.h as nat) == 4*n_area) by (nonlinear_arith)
                requires n_area == (doc.ihdr.w as nat)*(doc.ihdr.h as nat);
            assert(output_len == 4*n_area);
        }
        let ghost default_z;
        let ghost z_len;
        let ghost seg_n;
        {
            let mut src=IdatReader::for_doc(b,&doc);
            proof {default_z=src.concat();z_len=src.concat().len();seg_n=src.seg_count();
                assert(src.concat().len()<=b.len());assert(12*src.seg_count()<=b.len());}
            let mut sink=Sink::image(&mut canvas,doc.ihdr.w,doc.ihdr.h,false);
            let ghost before_pixels=sink.pixels();
            let decoded=crate::image::decode_image_work(&doc,b,&mut src,&mut raw,doc.ihdr.w,doc.ihdr.h,&pol,&mut ev,&mut sink,&mut work);
            proof {assert(raster::document_data(b@,doc.view(),pol)==Some(decoded));}
            let ghost after_pixels=sink.pixels();
            sink.finish();
            proof {assert(canvas@==after_pixels);}
            match decoded {Err(e)=>{
                proof {iterdata::constructor_data_error::<Frames<'a>>(b@,doc.view(),pol,e);}
                // Gap (c) Finding 1: bound and discharge the constructor-FAILURE
                // work on the default-image-data error return. The walk + Raw/Output
                // fills ran (prepare, Ok) AND the default decode ran (image_bound);
                // the canvas clear has NOT. No animation frame inflated (P=0).
                proof {
                    assert(inflate_verus::limits::C_IN == 512 && inflate_verus::limits::C_OUT == 8
                        && inflate_verus::limits::C_INFL_FIXED == 4096 && inflate_verus::limits::C_SEG == 1) by (compute);
                    assert(work.core_steps@ <= c_prep + 512*z_len + 108*r_layout + 4096 + 128);
                    assert(work.seg_steps@ <= seg_n + 1);
                    assert(z_len <= b.len());
                    assert(seg_n <= b.len()) by (nonlinear_arith) requires 12*seg_n<=b.len();
                    assert(c_prep <= 32*b.len()+519+r_layout+8*n_area);
                    assert(work.core_steps@ <= 544*b.len()+109*r_layout+12*n_area+4743);
                    assert(work.seg_steps@ <= b.len()+1);
                    crate::frame_work_budget::constructor_failure_capstone(b@,r_layout,n_area,work.core_steps@,work.seg_steps@);
                }
                return Err(TryError::Format(e));
            },Ok(())=>{}}
            proof {
                if pol==STRICT {
                    crate::still_recovery::reject_inert(raster::inflated(default_z,crate::image::raster_context(doc,doc.ihdr.w,doc.ihdr.h,pol),pol).out,
                        crate::image::raster_context(doc,doc.ihdr.w,doc.ihdr.h,pol));
                    assert(ev.view()==crate::document_model::no_events());
                }
                paint::image_from_progress(raster::inflated(default_z,paint::default_raster(doc.view(),pol),pol).out,
                    paint::default_raster(doc.view(),pol),crate::colour_model::from_doc(doc.view(),b@),before_pixels,after_pixels,false,
                    pol.palette_index==crate::policy::PaletteIndex::Black);
            }
        }
        // Gap (c): the decode charged core by `≤ 512·z + 108·R + 4096 + 128` and
        // seg by `≤ seg_count + 1` (`image_bound`, setup 128). `z = z_len ≤ |b|`
        // and `12·seg_count ≤ |b|` from the IDAT reader; `seg` started at 0.
        proof {
            assert(inflate_verus::limits::C_IN == 512 && inflate_verus::limits::C_OUT == 8
                && inflate_verus::limits::C_INFL_FIXED == 4096 && inflate_verus::limits::C_SEG == 1) by (compute);
            assert(work.core_steps@ <= c_prep + 512*z_len + 108*r_layout + 4096 + 128);
            assert(work.seg_steps@ <= seg_n + 1);
            assert(z_len <= b.len());
            assert(seg_n <= b.len()) by (nonlinear_arith) requires 12*seg_n<=b.len();
        }
        let ghost c_dec=work.core_steps@;
        let ghost s_dec=work.seg_steps@;
        assert(canvas.len()==output_len);
        // `canvas@.len() == output_len == 4N` (output_len fixed before decode); so
        // the `zero_all` charge is `4N`.
        assert(canvas@.len() == 4*n_area);
        if doc.actl.is_some() && !doc.info.default_is_frame {
            // Constructor canvas clear: now charged onto the SAME threaded `work`,
            // adding `canvas@.len() = 4N` core steps.
            zero_all(&mut canvas,&mut work);
            proof {paint::initial_transparent(b@,doc.view(),pol,canvas@);}
        }else{proof {paint::initial_decoded(b@,doc.view(),pol,canvas@,default_z);}}
        // Gap (c): assemble the full constructor charge. core ≤ 544|b| + 109R +
        // 12N + 4743 (prepare 32|b|+519+R+8N, decode 512z+108R+4224 with z≤|b|,
        // clear ≤ 4N); seg ≤ |b|+1 (unchanged by the clear).
        proof {
            assert(work.core_steps@ <= c_dec + 4*n_area);
            assert(work.seg_steps@ == s_dec);
            assert(c_dec <= (32*b.len()+519+r_layout+8*n_area) + 512*b.len() + 108*r_layout + 4224);
            assert(work.core_steps@ <= 544*b.len()+109*r_layout+12*n_area+4743);
            assert(work.seg_steps@ <= b.len()+1);
            crate::frame_work_budget::constructor_charge_arith(b.len() as nat,r_layout,n_area,work.core_steps@,work.seg_steps@);
        }
        proof {iterdata::constructor_default(b@,doc.view(),pol);iterdata::from_walk_rule(b@,iterdata::constructor_doc(doc.view()),pol);}
        let receiver=Frames::from_decoded(b,pol,doc,raw,canvas,ev,cap,cap0,Ghost(work.core_steps@),Ghost(work.seg_steps@));
        proof {
            // Tie the exported receiver quantities to the proved bound: R = raw_len,
            // N = canvas_area(model_document).
            assert(receiver.raw_len()==r_layout);
            assert(crate::frame_work_budget::canvas_area(receiver.model_document())==n_area);
            assert(receiver.ctor_charge());
        }
        assert(crate::allocation_model::returned_frame_info(b@,pol.walk_view(),receiver.info_value().view()));
        proof {iterdata::default_intro(b@,receiver.doc.view(),pol);}
        assert(iterdata::default_success(b@,receiver.doc.view(),pol));
        assert(iterdata::from_walk(b@,receiver.doc.view(),pol));
        let result=Ok(receiver);
        proof {iterdata::constructor_ready(b@,result.get_Ok_0().doc.view(),pol,result);}
        result
    }
}

impl<'a> Frames<'a> {
    /// The next frame, `Ok(None)` after the last one, or the error that ends
    /// the sequence. Fused: after `Ok(None)` or any error every later call
    /// returns `Ok(None)` without allocating or decoding (D3).
    pub fn try_next(&mut self) -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires old(self).strict_events_wf(),
            old(self).pixel_wf(),old(self).source_wf(),old(self).iterator_wf(),old(self).buffers_wf(),old(self).initial_wf(),old(self).allocation_wf(),old(self).default_data_ok(),
        ensures old(self).model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER_native(old(self).model_input(),old(self).model_document(),old(self).history_view(),r,final(self).log_view()),
            final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(Some(view))=>!view.is_recovered(),_=>true},
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::native_call_eq(old(self).model_input(),old(self).model_document(),old(self).history_view(),r),
            !matches!(old(self).history_view().phase,iterdata::Phase::Active) ==> final(self).history_view().phase==old(self).history_view().phase,
            final(self).model_policy()==STRICT ==> final(self).strict_iterator_wf(),
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER(old(self).model_input(),old(self).model_document(),old(self).history_view(),crate::frame_equivalence::native_call(r),final(self).log_view()),
            matches!(r,Ok(None)) ==> crate::frame_activity::idle(final(self).last_work()),
            old(self).is_done() ==> crate::frame_activity::idle(final(self).last_work()),
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::call_eq(old(self).model_input(),old(self).model_document(),old(self).history_view(),crate::frame_equivalence::native_call(r)),
            final(self).strict_wf(),
            final(self).pixel_wf(),
            match r {
                Ok(Some(view))=>view.pixels()==final(self).canvas_pixels()
                    && canvas_model::step(old(self).model_input(),old(self).model_document(),old(self).model_policy(),old(self).history_view().returned,
                        old(self).canvas_pixels(),canvas_model::reference(old(self).canvas_trace(),old(self).history_view().returned),view.pixels())
                    && final(self).canvas_trace()==canvas_model::append(old(self).model_document(),old(self).canvas_trace(),view.pixels()),
                _=>final(self).canvas_trace()==old(self).canvas_trace(),
            },
            final(self).source_wf(),
            iterdata::call_eq(old(self).model_input(),old(self).model_document(),old(self).model_policy(),old(self).history_view(),iterdata::kind(r)),
            final(self).model_input()==old(self).model_input(),final(self).model_document()==old(self).model_document(),final(self).model_policy()==old(self).model_policy(),
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().phase==if old(self).model_document().actl.is_some() {iterdata::Phase::Active}else{iterdata::Phase::Iend},
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned,
            matches!(r,Ok(None)) ==> final(self).is_done(),
            crate::alloc_guard::req_of_log(final(self).log_view())==crate::alloc_guard::req_of_log(old(self).log_view())+iterdata::request_p(old(self).model_input(),old(self).model_policy(),old(self).call_count()),final(self).iterator_wf(),final(self).call_count()==old(self).call_count()+1,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> iterdata::is_oom(final(self).history_view())
                && iterdata::SavedAt_p(old(self).model_input(),old(self).model_policy())==Some(old(self).call_count()),
            !iterdata::is_oom(old(self).history_view()) && !matches!(r,Err(TryError::OutOfMemory(_))) ==> !iterdata::is_oom(final(self).history_view()),
            iterdata::is_oom(old(self).history_view()) ==> iterdata::is_oom(final(self).history_view()) && final(self).history_view().returned==old(self).history_view().returned && matches!(r,Ok(None)) && final(self).log_view()==old(self).log_view(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),final(self).default_data_ok(),final(self).info_value()==old(self).info_value(),
            final(self).log_view().len()<=3,
            final(self).log_view()==old(self).log_view()+if old(self).saved_call() && !old(self).saved_present()
                {seq![(AllocSite::Saved,old(self).canvas_len(),final(self).saved_present())]}else{Seq::<(AllocSite,nat,bool)>::empty()},
            r.is_err() ==> final(self).is_done(),
            old(self).is_done() ==> matches!(r,Ok(None)) && final(self).log_view()==old(self).log_view(),
            old(self).saved_present() ==> final(self).saved_present() && final(self).log_view()==old(self).log_view(),
            matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            matches!(r,Ok(None)) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            old(self).is_done() ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            // Phase E (T12): the machine-checked per-call numeric work bound at
            // the public iterator boundary, stated UNCONDITIONALLY over the two
            // work-bearing outcomes. A produced animation frame n costs at most
            // C_CALL*(Delta_n + A_n) of counted work (Delta_n the fcTL-anchored
            // input span, A_n = width*height); Ok(None)/OOM/done calls cost zero
            // (clauses above). Gap (b) (M4): for a NON-ANIMATED Single call
            // frame_index()==None, so pending_call_bound()==0 (its definition's
            // None arm), and this bound states last_call_core+seg <= 0 — the
            // correct zero charge for that reachable call, now EXPORTED (previously
            // the bound was guarded by frame_index().is_some() and so vacuous on the
            // Single Ok(Some) path). The public EXEC signature is unchanged: this is
            // an added ensures over the erased observation.
            (matches!(r,Ok(Some(_))) || matches!(r,Err(TryError::Format(_)))) ==>
                final(self).last_call_core()+final(self).last_call_seg() <= old(self).pending_call_bound(),
    {
        self.next_logged()
    }

    /// T12 M5 capstone-local narrowing of `try_next`: a REAL `try_next` call
    /// whose exported postcondition is the SMALL subset the Σ-of-actuals driver
    /// needs. `try_next`'s full postcondition carries four heavy STRICT
    /// equivalence predicates (Prog_ITER_native, native_call_eq, Prog_ITER,
    /// call_eq over frame_equivalence); keeping them in the driver loop's solver
    /// context blows the per-query rlimit, and the driver cannot `hide` them (a
    /// function-scope fuel directive in a loop whose invariant mentions
    /// `source_wf` triggers a Verus `Doc::wf` ill-typed-AIR bug). This wrapper
    /// re-exports only the wf-preservation, model-constant, history-advance,
    /// per-call numeric bound, zero-charge, and `call_eq` facts — proved by
    /// matching against `try_next`'s ensures in this wrapper's own (one-shot)
    /// query, not the loop's. The decoder call itself is unchanged.
    #[cfg(verus_only)]
    #[verifier::spinoff_prover]
    fn try_next_counted(&mut self) -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires old(self).strict_events_wf(),
            old(self).pixel_wf(),old(self).source_wf(),old(self).iterator_wf(),old(self).buffers_wf(),old(self).initial_wf(),old(self).allocation_wf(),old(self).default_data_ok(),
        ensures
            final(self).strict_events_wf(),final(self).pixel_wf(),final(self).source_wf(),final(self).iterator_wf(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),final(self).default_data_ok(),
            final(self).model_input()==old(self).model_input(),final(self).model_document()==old(self).model_document(),final(self).model_policy()==old(self).model_policy(),
            final(self).call_count()==old(self).call_count()+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned+1
                && (old(self).model_document().actl.is_some() ==> final(self).history_view().phase==iterdata::Phase::Active),
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned,
            (matches!(r,Ok(Some(_))) || matches!(r,Err(TryError::Format(_)))) ==>
                final(self).last_call_core()+final(self).last_call_seg() <= old(self).pending_call_bound(),
            matches!(r,Ok(None)) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            iterdata::call_eq(old(self).model_input(),old(self).model_document(),old(self).model_policy(),old(self).history_view(),iterdata::kind(r)),
    {
        self.try_next()
    }

    proof fn source_context(&self)
        requires self.source_wf(),
        ensures self.doc.wf(self.b@),self.doc.ihdr.ct==3 ==> self.doc.plte.is_some(),self.b.len()<=crate::limits::MAX_INPUT,
            self.doc.info.frame_count==self.doc.frame_ranges@.len(),
    {
        reveal(Frames::source_wf);reveal(crate::frame_state::source_document);
    }

    proof fn saved_context(&self)
        requires self.source_wf(),self.buffers_wf(),
        ensures self.doc.info.frame_count==self.doc.frame_ranges@.len(),
            match self.state.index() {Some(k)=>self.saved.is_some()==crate::frame_transport_model::saved_before(self.doc.frame_ranges@,k),None=>true},
    {
        reveal(Frames::buffers_wf);
        self.source_context();
    }

    // Milestone 1: the disposal half of dispose_and_save, factored into its own
    // solver query (dispose_and_save already sat near the rlimit before the paint
    // work was threaded). Applies the prior frame's effective disposal to its
    // rectangle (A_{n−1}) and charges `rect_cost(pw,ph)` of the (parallel) paint
    // `work`; dispose∉{1,2} charges nothing.
    #[verifier::spinoff_prover]
    fn dispose_prev(&mut self,prev: crate::frame_state::Previous,work: &mut crate::work::Work)
        requires old(self).source_wf(),old(self).buffers_wf(),old(self).state.done(),old(self).restores_previous(prev),
            crate::frame_state::previous_fits(prev,old(self).doc.ihdr.view()),
            crate::frame_state::previous_needs_saved(prev) ==> old(self).saved.is_some(),
        ensures final(self).source_wf(),final(self).buffers_wf(),
            final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).state==old(self).state,final(self).raw==old(self).raw,
            final(self).saved==old(self).saved,final(self).snapshot==old(self).snapshot,
            prev.is_none() ==> final(self).canvas@==old(self).canvas@,
            composite::dispose_regions(old(self).canvas@,old(self).saved_pixels(),old(self).doc.ihdr.w as nat,previous_regions(prev))==Some(final(self).canvas@),
            crate::frame_state::previous_needs_saved(prev) ==> old(self).snapshot@.is_some()
                && final(self).canvas@==old(self).snapshot@.unwrap(),
            final(work).core_steps@==old(work).core_steps@
                +(match prev {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat}),
            final(work).seg_steps@==old(work).seg_steps@,
    {
        hide(rect_cost);
        let ghost before_source=*self;
        proof {reveal(Frames::buffers_wf);crate::limits::caps_ok();}
        let w=self.doc.ihdr.w;let h=self.doc.ihdr.h;
        let ghost disposed=composite::dispose_regions(self.canvas@,self.saved_pixels(),w as nat,previous_regions(prev));
        if let Some(((px,py,pw,ph),dispose))=prev {
            proof {
                assert(4*(py as int+ph as int)*(w as int)<=self.canvas.len()) by (nonlinear_arith)
                    requires py as int+ph as int<=h,0<=w,self.canvas.len()==4*(w as int)*(h as int);
            }
            if dispose==1 {clear_rect(&mut self.canvas,w,px,py,pw,ph,work);}
            else if dispose==2 {
                proof {composite::saved_before_frame_restore(self.canvas@,self.saved_pixels(),self.snapshot@,w as nat,composite::rect(px,py,pw,ph));}
                assert(self.saved.is_some());
                if let Some(s)=&self.saved {copy_rect(&mut self.canvas,s,w,px,py,pw,ph,work);}
            }
        }
        proof {assert(disposed==Some(self.canvas@));Frames::source_unchanged(before_source,*self);}
    }

    // Milestone 1: the op==2 save half of dispose_and_save, factored into its own
    // solver query. Snapshots the (post-disposal) canvas into `saved` over the
    // current frame's rectangle (A_n) and charges `rect_cost(rw,rh)` of the paint
    // `work`. The canvas itself is unchanged by the save.
    #[verifier::spinoff_prover]
    fn save_snapshot(&mut self,current: (u32,u32,u32,u32),work: &mut crate::work::Work)
        requires old(self).source_wf(),old(self).buffers_wf(),old(self).state.done(),
            crate::frame_state::previous_fits(Some((current,2u8)),old(self).doc.ihdr.view()),
            old(self).saved.is_some(),
        ensures final(self).source_wf(),final(self).buffers_wf(),
            final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).state==old(self).state,final(self).raw==old(self).raw,
            final(self).canvas@==old(self).canvas@,
            final(self).saved.is_some(),
            final(self).snapshot@==Some(final(self).canvas@),
            match final(self).saved {Some(s)=>composite::snapshot_effect(s@,final(self).canvas@,
                old(self).doc.ihdr.w as nat,composite::rect(current.0,current.1,current.2,current.3)),None=>false},
            final(work).core_steps@==old(work).core_steps@+rect_cost(current.2 as nat,current.3 as nat),
            final(work).seg_steps@==old(work).seg_steps@,
    {
        hide(rect_cost);
        let ghost before_source=*self;
        proof {reveal(Frames::buffers_wf);crate::limits::caps_ok();}
        let w=self.doc.ihdr.w;let h=self.doc.ihdr.h;
        proof {self.snapshot=Ghost(Some(self.canvas@));}
        let (x,y,rw,rh)=current;
        proof {
            assert(4*(y as int+rh as int)*(w as int)<=self.canvas.len()) by (nonlinear_arith)
                requires y as int+rh as int<=h,0<=w,self.canvas.len()==4*(w as int)*(h as int);
        }
        assert(self.saved.is_some());
        if let Some(s)=self.saved.as_mut() {
            let ghost prior=s@;
            copy_rect(s,&self.canvas,w,x,y,rw,rh,work);
            proof {
                composite::matching_restore(self.canvas@,self.canvas@,prior,w as nat,composite::rect(x,y,rw,rh));
                assert(composite::copy_rect(self.canvas@,self.canvas@,w as nat,composite::rect(x,y,rw,rh))=~=self.canvas@);
            }
        }
        proof {Frames::source_unchanged(before_source,*self);}
    }

    /// Exact pre-paint rectangle disposal and snapshot restore effect. The
    /// integrated MK relation to preceding source-frame pixels remains separate.
    // Milestone 1: thread the (parallel) paint `work` through disposal and save.
    // The prior frame's disposal (clear/copy of its rectangle, area A_{n−1}) and
    // the op==2 snapshot save (copy of the current rectangle, area A_n) each
    // charge `h + 4*w*h` of their respective rectangle; the aggregate charge is
    // the sum, stated exactly below. No disposal (dispose∉{1,2}) and no save
    // (op!=2) charge nothing. The two halves run in their own solver queries
    // (dispose_prev / save_snapshot); this function is their thin composition.
    fn dispose_and_save(&mut self,prev: crate::frame_state::Previous,current: (u32,u32,u32,u32),op: u8,work: &mut crate::work::Work)
        requires old(self).source_wf(),old(self).buffers_wf(),old(self).state.done(),old(self).restores_previous(prev),
            crate::frame_state::previous_fits(prev,old(self).doc.ihdr.view()),
            crate::frame_state::previous_fits(Some((current,op)),old(self).doc.ihdr.view()),
            crate::frame_state::previous_needs_saved(prev) || op==2 ==> old(self).saved.is_some(),
        ensures final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).buffers_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).state==old(self).state,final(self).raw==old(self).raw,
            prev.is_none() ==> final(self).canvas@==old(self).canvas@,
            final(self).saved.is_some()==old(self).saved.is_some(),
            composite::dispose_regions(old(self).canvas@,old(self).saved_pixels(),old(self).doc.ihdr.w as nat,previous_regions(prev))==Some(final(self).canvas@),
            op!=2 ==> final(self).saved==old(self).saved && final(self).snapshot==old(self).snapshot,
            op==2 ==> final(self).snapshot@==Some(final(self).canvas@),
            crate::frame_state::previous_needs_saved(prev) ==> old(self).snapshot@.is_some()
                && final(self).canvas@==old(self).snapshot@.unwrap(),
            op==2 ==> match final(self).saved {Some(s)=>composite::snapshot_effect(s@,final(self).canvas@,
                old(self).doc.ihdr.w as nat,composite::rect(current.0,current.1,current.2,current.3)),None=>false},
            // Milestone 1 charge-equals-count: disposal rectangle (A_{n−1}) plus
            // the op==2 save rectangle (A_n), each `h + 4*w*h`.
            final(work).core_steps@==old(work).core_steps@
                + (match prev {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat})
                + (if op==2 {rect_cost(current.2 as nat,current.3 as nat)}else{0nat}),
            final(work).seg_steps@==old(work).seg_steps@,
    {
        self.dispose_prev(prev,work);
        if op==2 {
            self.save_snapshot(current,work);
        }
    }

    /// Keep the independent IDAT source/normalization equation out of the
    /// query that also handles fdAT inflation and the Saved invariant.
    proof fn reused_values(&self,job: crate::frame_state::FrameJob<'a>,before: Seq<u8>)
        requires self.source_wf(),self.buffers_wf(),job.wf(self.b@,self.doc),job.reader.is_none(),
            paint::initial_canvas(self.b@,self.doc.view(),self.pol,before),
            self.canvas@==if job.control.blend==1 {composite::zero_alpha(before)}else{before},
        ensures composite::drawing_frame(before,self.canvas@,
                (2,before.len(),self.doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                job.control.w as nat,job.control.h as nat),
            match crate::document_model::frame_stream(self.b@,self.doc.view(),job.index as nat) {
                Some(z)=>paint::progress(raster::inflated(z,crate::image::raster_context(self.doc,job.control.w,job.control.h,self.pol),self.pol).out,
                    crate::image::raster_context(self.doc,job.control.w,job.control.h,self.pol),crate::colour_model::from_doc(self.doc.view(),self.b@),
                    (2,before.len(),self.doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                    Seq::new(before.len(),|j: int| 0u8),self.canvas@,
                    raster::count(crate::image::raster_context(self.doc,job.control.w,job.control.h,self.pol)),0,
                    self.pol.palette_index==crate::policy::PaletteIndex::Black),
                None=>false,
            },
    {
        hide(raster::inflated);hide(Doc::wf);hide(crate::document_model::frame_stream);
        reveal(Frames::source_wf);reveal(Frames::buffers_wf);
        job.storage_context(self.b@,self.doc);job.reused_source(self.b@,self.doc);
        self.doc.info.animation_view();
        paint::initial_default_source(self.b@,self.doc.view(),self.pol,before);
        let z=crate::document_model::default_stream(self.b@,self.doc.view()).unwrap();
        paint::reuse_progress(raster::inflated(z,paint::default_raster(self.doc.view(),self.pol),self.pol).out,
            paint::default_raster(self.doc.view(),self.pol),crate::colour_model::from_doc(self.doc.view(),self.b@),before,
            job.control.blend==1,self.pol.palette_index==crate::policy::PaletteIndex::Black);
        composite::full_drawing_frame(before,self.canvas@,self.doc.ihdr.w as nat,self.doc.ihdr.h as nat,job.control.blend==1);
    }

    /// Milestone 0: after a frame's reader has drained, scan from its forward
    /// boundary to the next fcTL and return that fcTL, charging each trailing
    /// in-span reader chunk to THIS call's `work` (so frame n's trailing empty
    /// chunks land in Δ_n, not Δ_{n+1}). Factored out of `draw_selected` so the
    /// transport / per-call-work reasoning gets its OWN solver query — the
    /// decode path in `draw_selected` already sits near the rlimit.
    #[verifier::spinoff_prover]
    fn advance_past_frame(&self,src: &crate::reader::DataReader<'a>,index: u32,
        w0: Ghost<crate::work::Work>,z: Ghost<nat>,segments: Ghost<nat>,delta: Ghost<nat>,
        work: &mut crate::work::Work) -> (out: usize)
        requires
            crate::frame_state::source_document(self.b@,self.doc),self.doc.actl.is_some(),
            self.doc.ihdr.wf(),
            (index as nat)<self.doc.frame_ranges@.len(),
            src.wf(),src.is_fdat(),src.bytes()==self.b@,
            src.start_pos()==crate::frame_transport_model::frame_start(self.b@,self.doc.frame_ranges@[index as int]),
            src.seg_count()==segments@,
            crate::work::image_bound(w0@,*old(work),z@,
                crate::layout_model::raw(self.doc.ihdr.interlace,crate::layout_model::bits(self.doc.ihdr.view()),
                    self.doc.frame_ranges@[index as int].width as nat,self.doc.frame_ranges@[index as int].height as nat),
                segments@,128),
            z@<=delta@,12*segments@<=delta@,delta@>=38,
            delta@==crate::frame_work_budget::physical_delta(self.b@,self.doc.frame_ranges@[index as int]),
            // fdAT frame: charged Δ equals the physical span (`source` is Fdat),
            // established by the caller from the fdAT reader.
            crate::frame_work_budget::per_call_delta(self.b@,self.doc.frame_ranges@[index as int])==delta@,
            self.doc.ihdr.interlace<=1,crate::layout_model::bits(self.doc.ihdr.view())<=64,
            self.doc.frame_ranges@[index as int].width>=1,self.doc.frame_ranges@[index as int].height>=1,
        ensures
            final(work).steps() <= w0@.steps()
                + crate::frame_work_budget::tight_image_budget(self.b@,self.doc.frame_ranges@[index as int]),
            crate::frame_transport_model::next_frame(self.b@,out as nat)
                ==crate::frame_transport_model::next_frame(self.b@,
                    crate::frame_transport_model::frame_start(self.b@,self.doc.frame_ranges@[index as int])),
            ((index as nat)+1<self.doc.frame_ranges@.len()
                ==> out as nat==self.doc.frame_ranges@[index as int+1].control_offset),
    {
        // Keep the recursive reader / next-frame model specs opaque in THIS
        // query; every obligation below is discharged through sibling-lemma
        // ensures inside isolated `assert ... by` blocks, none unfolding them.
        hide(crate::frame_transport_model::next_frame);
        hide(crate::model::reader_count);
        hide(crate::model::reader_chunk);
        hide(crate::model::reader_bytes);
        let ghost frame=self.doc.frame_ranges@[index as int];
        let bnd=src.boundary();
        assert(crate::model::reader_count(self.b@,bnd as nat,true) <= segments@) by {
            src.remaining_le_count();
        }
        // The moved advance charges one core step per reader chunk PLUS the
        // terminal returning iteration (advance_to_fctl: reader_count + 1).
        let ghost adv=crate::model::reader_count(self.b@,bnd as nat,true)+1;
        let radv=crate::reader::advance_to_fctl(self.b,bnd,work);
        // Per-call work bound WITH the moved advance (own query). The tight form
        // keeps the 972-per-pixel core; with the charged Δ equal to the physical
        // span (fdAT frame) this is exactly `tight_image_budget`.
        assert(work.steps() <= w0@.steps()
            + crate::frame_work_budget::tight_image_budget(self.b@,frame)) by {
            crate::frame_work_budget::per_call_image_fits_advance(w0@,*old(work),*work,
                self.doc.ihdr.interlace,crate::layout_model::bits(self.doc.ihdr.view()),
                frame.width as nat,frame.height as nat,z@,segments@,delta@,adv);
            assert(crate::frame_work_budget::tight_image_budget(self.b@,frame)
                == (crate::work::C_CALL as nat)*delta@ + 972*(frame.width as nat * frame.height as nat));
        }
        let out=match radv {Some(q)=>q,None=>bnd};
        // frames==frame_ranges bridge (own query; the source_document reveal
        // pulls in Doc::wf, so keep it off every other query).
        assert(self.doc.view().frames==self.doc.frame_ranges@) by {
            reveal(crate::frame_state::source_document);
            crate::frame_state::source_result(self.b@,self.doc);
            crate::frame_state::source_frame_count(self.b@,self.doc);
            crate::frame_transport_model::select_frame(self.b@,self.doc.view(),
                crate::frame_transport_model::header_end(self.b@),index as nat);
        }
        // Boundary + positional-pin facts via the sibling lemma (own query).
        assert(crate::frame_transport_model::next_frame(self.b@,out as nat)
                ==crate::frame_transport_model::next_frame(self.b@,
                    crate::frame_transport_model::frame_start(self.b@,frame))
            && ((index as nat)+1<self.doc.frame_ranges@.len()
                ==> out as nat==self.doc.frame_ranges@[index as int+1].control_offset)) by {
            src.reader_next_frame();
            crate::frame_state::source_result(self.b@,self.doc);
            assert(crate::frame_transport_model::next_frame(self.b@,bnd as nat)
                ==crate::frame_transport_model::next_frame(self.b@,
                    crate::frame_transport_model::frame_start(self.b@,frame)));
            crate::frame_capture::advance_pin(self.b@,self.doc.view(),
                crate::frame_transport_model::header_end(self.b@),index as nat,
                bnd as nat,out as nat,radv.is_some());
        }
        out
    }

    /// Weak selected-image continuation: preserve layout and source metadata.
    #[verifier::spinoff_prover]
    fn draw_selected(&mut self,job: crate::frame_state::FrameJob<'a>,out_boundary: &mut usize,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,work: &mut crate::work::Work) -> (r: Result<Events,TryError>)
        requires old(self).strict_events_wf(),
            old(self).source_wf(),old(self).buffers_wf(),old(self).state.done(),job.wf(old(self).b@,old(self).doc),
            job.effective_dispose==2 ==> old(self).snapshot@==Some(old(self).canvas@)
                && match old(self).saved {Some(v)=>composite::snapshot_effect(v@,old(self).canvas@,old(self).doc.ihdr.w as nat,
                    composite::rect(job.control.x,job.control.y,job.control.w,job.control.h)),None=>false},
            job.effective_dispose==2 ==> old(self).saved.is_some(),
            job.reader.is_none() ==> iterdata::frame_ok(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
            job.reader.is_none() ==> old(self).initial_pixels(),
        ensures final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(events)=>events.view()==crate::document_model::no_events(),_=>true},
            final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,iterdata::result_eq(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat,r),final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).buffers_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).state==old(self).state,final(self).saved==old(self).saved,final(self).snapshot==old(self).snapshot,
            composite::drawing_frame(old(self).canvas@,final(self).canvas@,
                (2,old(self).canvas@.len(),old(self).doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                job.control.w as nat,job.control.h as nat),
            final(self).restores_previous(Some(((job.control.x,job.control.y,job.control.w,job.control.h),job.effective_dispose))),
            r.is_ok() ==> match crate::document_model::frame_stream(old(self).b@,old(self).doc.view(),job.index as nat) {
                Some(z)=>paint::progress(raster::inflated(z,crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),old(self).pol).out,
                    crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),crate::colour_model::from_doc(old(self).doc.view(),old(self).b@),
                    (2,old(self).canvas@.len(),old(self).doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                    if job.reader.is_none() {Seq::new(old(self).canvas@.len(),|j: int| 0u8)}else{old(self).canvas@},
                    final(self).canvas@,raster::count(crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol)),0,
                    old(self).pol.palette_index==crate::policy::PaletteIndex::Black),
                None=>false,
            },
            r.is_err() ==> matches!(r,Err(TryError::Format(_))),
            r.is_ok() && job.reader.is_some() ==>
                crate::frame_transport_model::next_frame(old(self).b@,(*final(out_boundary)) as nat)
                ==crate::frame_transport_model::next_frame(old(self).b@,
                    crate::frame_transport_model::frame_start(old(self).b@,old(self).doc.frame_ranges@[job.index as int])),
            // Milestone 0: the returned boundary is the next fcTL EXACTLY (the
            // moved selector advance walked there), so the committed resume is
            // positionally pinned for the next call.
            r.is_ok() && job.reader.is_some() && (job.index as nat+1)<old(self).doc.frame_ranges@.len() ==>
                (*final(out_boundary)) as nat==old(self).doc.frame_ranges@[job.index as int+1].control_offset,
            // Phase E (T12) M2 rung 2: the fresh per-call work counter advances by
            // at most the TIGHT decode budget `C_CALL*Δ_n + 972*A_n` on EVERY path
            // (reuse charges the zero_alpha normalize N = A_0 ≤ 972*A_0; the
            // decode/format-error path discharges it through per_call_image_fits).
            // The 972-per-pixel core leaves A_n slack for finish_job's op==2 save.
            final(work).steps() <= old(work).steps()
                + crate::frame_work_budget::tight_image_budget(old(self).b@,old(self).doc.frame_ranges@[job.index as int]),
    {
        hide(raster::data);hide(raster::completed);hide(raster::inflated);
        hide(Doc::wf);hide(crate::document_model::frame_stream);
        hide(crate::frame_transport_model::control_record);
        // Milestone 0: the moved selector advance brings the recursive reader /
        // next-frame model specs into this (already very large) query via
        // `advance_to_fctl`'s ensures. Keep them opaque here — every new
        // obligation is discharged through sibling-lemma ensures in isolated
        // `assert ... by` blocks, none of which unfolds these.
        hide(crate::frame_transport_model::next_frame);
        hide(crate::model::reader_count);
        hide(crate::model::reader_chunk);
        hide(crate::model::reader_bytes);
        // The per-call work predicates unfold into recursive span arithmetic;
        // keep them opaque in the main query and reveal each only inside the
        // `assert ... by` block that discharges its obligation.
        hide(crate::work::image_bound);
        hide(crate::frame_work_budget::tight_image_budget);
        hide(crate::frame_work_budget::per_call_delta);
        hide(crate::frame_work_budget::physical_delta);
        hide(crate::frame_work_budget::reader_stop);
        proof {reveal(Frames::source_wf);reveal(Frames::buffers_wf);reveal(crate::frame_state::FrameJob::wf);crate::limits::caps_ok();self.source_context();}
        proof {job.data_context(self.b@,self.doc,self.pol);}
        let ghost before=self.canvas@;
        let w=self.doc.ihdr.w;let h=self.doc.ihdr.h;let f=job.control;
        let ghost geometry=(2nat,before.len(),w as nat,f.x as nat,f.y as nat,f.blend==1);
                let mut fev=self.base;
                if job.reader.is_none() {
                    proof {activity.record(crate::frame_activity::Site::NormalizeReused);}
                    let ghost w0=*work;
                    normalize_reused(&mut self.canvas,f.blend==1,work);
                    proof {self.reused_values(job,before);}
                    // Milestone 2: the reuse path forwards the normalize charge
                    // (≤ canvas.len()/4 = N) into the real `work`. For the default
                    // frame 0, A_0 = control.w·control.h = W·H = N (job.wf reuse
                    // branch + control_fields), and Δ_0 ≥ 0, so the charge fits the
                    // tight budget `C_CALL·Δ_0 + 972·A_0` with 972·A_0 ≥ A_0 = N.
                    assert(work.steps() <= w0.steps()
                        + crate::frame_work_budget::tight_image_budget(self.b@,self.doc.frame_ranges@[job.index as int])) by {
                        reveal(crate::frame_work_budget::tight_image_budget);
                        crate::frame_transport_model::control_fields(self.doc.frame_ranges@[job.index as int],f.view());
                        let fr=self.doc.frame_ranges@[job.index as int];
                        assert(f.w==self.doc.ihdr.w && f.h==self.doc.ihdr.h);
                        assert(self.canvas@.len()==4*(self.doc.ihdr.w as nat)*(self.doc.ihdr.h as nat));
                        assert(crate::frame_work_budget::frame_area(fr)
                            == (self.doc.ihdr.w as nat)*(self.doc.ihdr.h as nat));
                        assert(self.canvas@.len()/4 == crate::frame_work_budget::frame_area(fr)) by (nonlinear_arith)
                            requires self.canvas@.len()==4*(self.doc.ihdr.w as nat)*(self.doc.ihdr.h as nat),
                                crate::frame_work_budget::frame_area(fr)==(self.doc.ihdr.w as nat)*(self.doc.ihdr.h as nat);
                        assert(crate::frame_work_budget::frame_area(fr) <= 972*crate::frame_work_budget::frame_area(fr)) by (nonlinear_arith);
                    }
                }else {
                    let mut src=job.reader.unwrap();
                    let ghost src0=src;
                    proof {
                        assert(4*(f.y as int+f.h as int)*(w as int)<=self.canvas.len()) by (nonlinear_arith)
                            requires f.y as int+f.h as int<=h,0<=w,self.canvas.len()==4*(w as int)*(h as int);
                    }
                    let mut sink=Sink::canvas(&mut self.canvas,w,f.x,f.y,f.w,f.h,f.blend==1);
                    proof {crate::layout_model::raw_dimensions(self.doc.ihdr.interlace,crate::layout_model::bits(self.doc.ihdr.view()),
                        f.w as nat,f.h as nat,w as nat,h as nat);}
                    let ghost w0=*work;
                    let decoded=decode_frame_image(&self.doc,self.b,&mut src,&mut self.raw,f.w,f.h,&self.pol,&mut fev,&mut sink,Tracked(activity),work);
                    let ghost mid=*work;
                    let ghost frame=self.doc.frame_ranges@[job.index as int];
                    // Milestone 2: the DECODE path is an fdAT frame, so the charged
                    // Δ_n (`per_call_delta`) equals the physical span. The reader-
                    // present branch of `FrameJob::wf` gives `!(index==0 &&
                    // default_is_frame)`, and `source_partition` pins `source is
                    // Idat ⟺ (i==0 && default_is_frame)`, so `source` is Fdat.
                    let ghost delta=crate::frame_work_budget::physical_delta(self.b@,frame);
                    assert(crate::frame_work_budget::per_call_delta(self.b@,frame)==delta) by {
                        reveal(crate::frame_work_budget::per_call_delta);
                        reveal(crate::frame_work_budget::physical_delta);
                        reveal(crate::frame_state::source_document);
                        crate::frame_state::source_result(self.b@,self.doc);
                        assert(self.doc.source_partition());
                        assert(!(job.index==0 && self.doc.info.default_is_frame));
                        assert(!matches!(frame.source,crate::walk_model::Source::Idat));
                    }
                    // Δ_n span facts (physical span), isolated in their own query.
                    assert(src0.concat().len()<=delta && 12*src0.seg_count()<=delta && delta>=38
                        && self.doc.ihdr.interlace<=1 && crate::layout_model::bits(self.doc.ihdr.view())<=64) by {
                        reveal(crate::frame_work_budget::physical_delta);
                        reveal(crate::frame_work_budget::reader_stop);
                        crate::frame_state::source_result(self.b@,self.doc);
                        crate::frame_transport_model::select_frame(self.b@,self.doc.view(),
                            crate::frame_transport_model::header_end(self.b@),job.index as nat);
                        crate::frame_transport_model::frame_start_offset(self.b@,frame);
                        let fs=crate::frame_transport_model::frame_start(self.b@,frame);
                        src0.reader_span_facts();
                        crate::frame_work_budget::reader_span(self.b@,fs,true);
                        let rs=crate::frame_work_budget::reader_stop(self.b@,fs,true);
                        assert(fs==frame.control_offset+38);
                        assert(delta==(rs-frame.control_offset) as nat);
                    }
                    // Format-error path: the decode alone fits the TIGHT budget
                    // (the advance never runs on that path). Isolated query.
                    assert(mid.steps() <= w0.steps()
                        + crate::frame_work_budget::tight_image_budget(self.b@,frame)) by {
                        reveal(crate::frame_work_budget::tight_image_budget);
                        crate::frame_work_budget::per_call_image_fits(w0,mid,
                            self.doc.ihdr.interlace,crate::layout_model::bits(self.doc.ihdr.view()),
                            f.w as nat,f.h as nat,src0.concat().len(),src0.seg_count(),delta);
                        crate::frame_transport_model::control_fields(frame,f.view());
                    }
                    proof {assert(iterdata::frame_data(self.b@,self.doc.view(),self.pol,job.index as nat)==Some(decoded));}
                    let ghost after=sink.pixels();
                    sink.finish();
                    proof {assert(self.canvas@==after);}
                    match decoded {Err(e)=>{
                        proof {
                            if job.effective_dispose==2 {composite::drawing_restores_before(before,self.canvas@,self.saved_pixels().unwrap(),w as nat,composite::rect(f.x,f.y,f.w,f.h),f.blend==1);}
                        }
                        return Err(TryError::Format(e));
                    },Ok(())=>{}}
                    // Milestone 0: the drained reader may stop SHORT of the next
                    // fcTL (IgnoreTail / any early-Ok inflate leaves trailing
                    // in-span empty chunks). Advance to the next fcTL HERE,
                    // counting each trailing chunk into THIS call's `work` — so
                    // frame n's trailing chunks are charged to Δ_n, not Δ_{n+1}.
                    // The advance is a suffix of frame n's own reader chunks plus
                    // the terminal returning iteration (`adv ≤ seg_count + 1`,
                    // `12·seg_count ≤ Δ_n`), absorbed by the span-coefficient
                    // slack. Each obligation is an isolated query.
                    // Establish the helper's drained-reader and Δ_n / A_n
                    // preconditions here (cheap: all are decode/job hypotheses),
                    // then run the advance in `advance_past_frame`'s own query.
                    let ghost z=src0.concat().len();
                    let ghost segs=src0.seg_count();
                    assert(src.wf() && src.is_fdat() && src.bytes()==self.b@
                        && src.start_pos()==crate::frame_transport_model::frame_start(self.b@,frame)
                        && src.seg_count()==segs
                        && frame.width>=1 && frame.height>=1
                        && crate::work::image_bound(w0,*work,z,
                            crate::layout_model::raw(self.doc.ihdr.interlace,crate::layout_model::bits(self.doc.ihdr.view()),
                                frame.width as nat,frame.height as nat),segs,128)) by {
                        reveal(crate::work::image_bound);
                        crate::reader::DataReader::start_pos_preserved(src0,src);
                        crate::frame_transport_model::control_fields(frame,f.view());
                    }
                    let out=self.advance_past_frame(&src,job.index,Ghost(w0),Ghost(z),Ghost(segs),Ghost(delta),work);
                    *out_boundary=out;
                }
        proof {
            if job.effective_dispose==2 {composite::drawing_restores_before(before,self.canvas@,self.saved_pixels().unwrap(),w as nat,composite::rect(f.x,f.y,f.w,f.h),f.blend==1);}
        }
        proof {if self.pol==STRICT {assert(fev.view()==crate::document_model::no_events());}}
        Ok(fev)
    }

    /// M2 finish_job area bounds, isolated so finish_job's main query stays under
    /// the solver budget: the disposal charge fits 5·A_{n−1}, the op==2 save fits
    /// 5·A_n, and the model `frames` equal the exec `frame_ranges` view. `previous`
    /// carries frame k−1's (w,h) (`iterator_canvas_model::previous`), `control_fields`
    /// ties the current rect to frame k, and `previous_fits` gives both w ≥ 1.
    #[verifier::spinoff_prover]
    proof fn finish_area_bounds(&self,job: &crate::frame_state::FrameJob<'a>,disposal: nat,save: nat)
        requires
            self.source_wf(),
            job.wf(self.b@,self.doc),
            disposal==(match job.previous {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat}),
            save==(if job.effective_dispose==2 {rect_cost(job.control.w as nat,job.control.h as nat)}else{0nat}),
        ensures
            self.doc.view().frames==self.doc.frame_ranges@,
            (job.index as nat)<self.doc.view().frames.len(),
            disposal<=5*crate::frame_work_budget::prev_area(self.doc.view(),job.index as nat),
            save<=5*crate::frame_work_budget::frame_area(self.doc.view().frames[job.index as int]),
    {
        let f=job.control;let k=job.index;let disp=job.effective_dispose;
        reveal(crate::frame_state::FrameJob::wf);
        assert(self.doc.view().frames==self.doc.frame_ranges@) by {
            reveal(crate::frame_state::source_document);
            crate::frame_state::source_result(self.b@,self.doc);
            crate::frame_state::source_frame_count(self.b@,self.doc);
        }
        assert((k as nat)<self.doc.view().frames.len());
        let fr=self.doc.frame_ranges@[k as int];
        crate::frame_transport_model::control_fields(fr,f.view());
        if disp==2 {
            crate::frame_work_budget::rect_cost_le_5area(f.w as nat,f.h as nat);
            assert(crate::frame_work_budget::frame_area(fr)==(f.w as nat)*(f.h as nat));
        }
        assert(fr==self.doc.view().frames[k as int]);
        assert(save<=5*crate::frame_work_budget::frame_area(self.doc.view().frames[k as int]));
        assert(job.previous==crate::iterator_canvas_model::previous(self.doc.view(),k as nat));
        match job.previous {
            Some(((_px,_py,pw,ph),d))=>{
                assert(k>0);
                assert((pw as nat)*(ph as nat)==crate::frame_work_budget::prev_area(self.doc.view(),k as nat));
                assert(pw>=1);
                if d==1||d==2 {crate::frame_work_budget::rect_cost_le_5area(pw as nat,ph as nat);}
            },
            None=>{ assert(k==0); },
        }
        assert(disposal<=5*crate::frame_work_budget::prev_area(self.doc.view(),k as nat));
    }

    /// M5: thin caller preserving `finish_job`'s exact external contract (same
    /// signature/requires/ensures as before the split, incl the `paint::MK`
    /// postcondition). It delegates all exec work + the non-MK postconditions to
    /// `finish_job_work`, which also forwards `MK`'s two ingredients (`progress` +
    /// `drawing_frame`); this fn then runs `mk_intro` to assemble `MK` and emits it.
    /// The `MK`-unfold (vstd array/seq_new broadcast storm) now lives in THIS query
    /// with its own full rlimit budget, not stacked on the exec query.
    fn finish_job(&mut self,job: crate::frame_state::FrameJob<'a>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,work: &mut crate::work::Work) -> (r: Result<Events,TryError>)
        requires old(self).strict_events_wf(),
            old(self).source_wf(),old(self).allocation_wf(),crate::alloc_guard::all_ok(old(self).log_view()),old(self).buffers_wf(),old(self).state.done(),job.wf(old(self).b@,old(self).doc),
            old(self).restores_previous(job.previous),
            job.reader.is_none() ==> iterdata::frame_ok(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
            job.reader.is_none() ==> old(self).initial_pixels() && job.previous.is_none(),
            crate::frame_state::previous_needs_saved(job.previous) || job.effective_dispose==2 ==> old(self).saved.is_some(),
            old(self).saved.is_some()==crate::frame_transport_model::saved_before(old(self).doc.frame_ranges@,job.index as nat+1),
        ensures final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(events)=>events.view()==crate::document_model::no_events(),_=>true},
            final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,iterdata::result_eq(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat,r),final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).buffers_wf(),final(self).initial_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).saved.is_some()==old(self).saved.is_some(),
            r.is_err() ==> final(self).state.done() && matches!(r,Err(TryError::Format(_))),
            r.is_ok() ==> final(self).state.index()==Some(job.index as nat+1)
                && final(self).state.previous()==job.resume.previous(),
            job.effective_dispose==2 ==> final(self).snapshot@==Some(paint::disposed_reference(old(self).canvas@,old(self).snapshot@,
                old(self).doc.ihdr.w as nat,previous_regions(job.previous))),

            r.is_ok() ==> match crate::document_model::frame_stream(old(self).b@,old(self).doc.view(),job.index as nat) {
                Some(z)=>paint::MK(z,crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),
                    crate::colour_model::from_doc(old(self).doc.view(),old(self).b@),old(self).pol,old(self).doc.ihdr.w as nat,
                    composite::rect(job.control.x,job.control.y,job.control.w,job.control.h),job.control.blend==1,
                    previous_regions(job.previous),old(self).snapshot@,old(self).canvas@,final(self).canvas@,job.reader.is_none()),
                None=>false,
            },
            final(work).steps() <= old(work).steps()
                + (match job.previous {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat})
                + (if job.effective_dispose==2 {rect_cost(job.control.w as nat,job.control.h as nat)}else{0nat})
                + crate::frame_work_budget::tight_image_budget(old(self).b@,old(self).doc.frame_ranges@[job.index as int]),
    {
        hide(Doc::wf);hide(crate::frame_transport_model::control_record);
        hide(crate::png::rect_cost);
        hide(crate::frame_work_budget::tight_image_budget);
        let f=job.control;let k=job.index;let reuse=job.reader.is_none();
        let ghost prev=job.previous;
        let ghost original=self.canvas@;
        let ghost reference=self.snapshot@;
        let r=self.finish_job_work(job,Tracked(activity),work);
        proof {
            // Assemble MK from finish_job_work's forwarded progress+drawing_frame
            // ingredients (mk_intro's exact requires, stated over old canvas@ =
            // `before` and final canvas@ = `after`). This is the ONLY heavy content
            // in this query — the MK open-unfold storm — now on its own budget.
            if r.is_ok() {
                let z=crate::document_model::frame_stream(self.b@,self.doc.view(),k as nat).unwrap();
                paint::mk_intro(z,crate::image::raster_context(self.doc,f.w,f.h,self.pol),crate::colour_model::from_doc(self.doc.view(),self.b@),
                    self.pol,self.doc.ihdr.w as nat,composite::rect(f.x,f.y,f.w,f.h),f.blend==1,previous_regions(prev),reference,
                    original,self.canvas@,reuse);
            }
        }
        r
    }

    /// Paint/dispose state composition is separate from the allocation-log query.
    /// M5: this bears the exec work (dispose/draw/resume/commit) and ALL of
    /// `finish_job`'s postconditions EXCEPT the `paint::MK` frame-composition one;
    /// in its place it ensures `MK`'s two ingredients — the per-pixel `progress`
    /// predicate (forwarded from `draw_selected`) and the `drawing_frame` relation.
    /// `finish_job` (its thin caller) assembles `MK` from these via `mk_intro` and
    /// emits the `MK` postcondition. The split gives the `MK`-unfold query (which
    /// storms the vstd `lemma_array_index`/`lemma_seq_new_index` broadcasts over the
    /// `Seq::new(before.len(),|_|0)` initial) its own full per-function rlimit
    /// budget, separate from the exec/precondition budget here — M5's module growth
    /// had tipped the combined query marginally over. No solver option, spinoff, or
    /// contract change; `finish_job`'s external contract is preserved exactly.
    fn finish_job_work(&mut self,job: crate::frame_state::FrameJob<'a>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,work: &mut crate::work::Work) -> (r: Result<Events,TryError>)
        requires old(self).strict_events_wf(),
            old(self).source_wf(),old(self).allocation_wf(),crate::alloc_guard::all_ok(old(self).log_view()),old(self).buffers_wf(),old(self).state.done(),job.wf(old(self).b@,old(self).doc),
            old(self).restores_previous(job.previous),
            job.reader.is_none() ==> iterdata::frame_ok(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
            job.reader.is_none() ==> old(self).initial_pixels() && job.previous.is_none(),
            crate::frame_state::previous_needs_saved(job.previous) || job.effective_dispose==2 ==> old(self).saved.is_some(),
            old(self).saved.is_some()==crate::frame_transport_model::saved_before(old(self).doc.frame_ranges@,job.index as nat+1),
        ensures final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(events)=>events.view()==crate::document_model::no_events(),_=>true},
            final(self).source_wf(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,iterdata::result_eq(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat,r),final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).buffers_wf(),final(self).initial_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).saved.is_some()==old(self).saved.is_some(),
            r.is_err() ==> final(self).state.done() && matches!(r,Err(TryError::Format(_))),
            r.is_ok() ==> final(self).state.index()==Some(job.index as nat+1)
                && final(self).state.previous()==job.resume.previous(),
            job.effective_dispose==2 ==> final(self).snapshot@==Some(paint::disposed_reference(old(self).canvas@,old(self).snapshot@,
                old(self).doc.ihdr.w as nat,previous_regions(job.previous))),

            // M5: ingredients of `MK` (mk_intro's two requires), stated over
            // `old(self).canvas@` (= mk_intro's `before`) and `final(self).canvas@`
            // (= `after`), so the thin `finish_job` caller can run `mk_intro` and
            // emit `MK` in its own budget. Established here exactly as before
            // (reference_disposal + draw_selected's `progress` ensure +
            // full_drawing_frame for reuse). `initial` is the reuse zero-canvas or
            // the disposed reference, matching mk_intro's `initial`.
            r.is_ok() ==> match crate::document_model::frame_stream(old(self).b@,old(self).doc.view(),job.index as nat) {
                Some(z)=>paint::progress(raster::inflated(z,crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),old(self).pol).out,
                    crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),crate::colour_model::from_doc(old(self).doc.view(),old(self).b@),
                    (2nat,old(self).canvas@.len(),old(self).doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                    if job.reader.is_none() {Seq::new(old(self).canvas@.len(),|j: int| 0u8)} else {paint::disposed_reference(old(self).canvas@,old(self).snapshot@,old(self).doc.ihdr.w as nat,previous_regions(job.previous))},
                    final(self).canvas@,raster::count(crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol)),0,
                    old(self).pol.palette_index==crate::policy::PaletteIndex::Black)
                    && composite::drawing_frame(
                        if job.reader.is_none() {Seq::new(old(self).canvas@.len(),|j: int| 0u8)} else {paint::disposed_reference(old(self).canvas@,old(self).snapshot@,old(self).doc.ihdr.w as nat,previous_regions(job.previous))},
                        final(self).canvas@,
                        (2nat,old(self).canvas@.len(),old(self).doc.ihdr.w as nat,job.control.x as nat,job.control.y as nat,job.control.blend==1),
                        job.control.w as nat,job.control.h as nat),
                None=>false,
            },
            // Phase E (T12) M2 rung 3: forward the TOTAL into the real `work` — the
            // dispose_and_save exact charge (disposal rect_cost A_{n−1} + op==2 save
            // rect_cost A_n) PLUS draw_selected's tight decode. commit_source does
            // not touch `work`. This RAW bound is composed into `finish_budget` one
            // level up in finish_iteration (which owns the area bounds), keeping the
            // area/compose reasoning out of this (already large) query.
            final(work).steps() <= old(work).steps()
                + (match job.previous {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat})
                + (if job.effective_dispose==2 {rect_cost(job.control.w as nat,job.control.h as nat)}else{0nat})
                + crate::frame_work_budget::tight_image_budget(old(self).b@,old(self).doc.frame_ranges@[job.index as int]),
    {
        hide(Doc::wf);hide(crate::frame_transport_model::control_record);
        // M2: keep rect_cost and the tight decode budget opaque in this query — the
        // RAW work bound matches dispose_and_save's (rect_cost) charge and
        // draw_selected's (tight_image_budget) ensure as opaque symbols, so no
        // unfolding is needed; finish_iteration unfolds them to compose.
        hide(crate::png::rect_cost);
        hide(crate::frame_work_budget::tight_image_budget);
        proof {job.storage_context(self.b@,self.doc);}
        let f=job.control;let template=job.resume;let k=job.index;let disp=job.effective_dispose;
        let reuse=job.reader.is_none();
        let ghost original=self.canvas@;
        let ghost reference=self.snapshot@;
        proof {paint::reference_disposal(original,self.saved_pixels(),reference,self.doc.ihdr.w as nat,previous_regions(job.previous));}
        // Milestone 0: capture the reuse resume's pin before `job` is moved into
        // draw_selected (the reuse template is committed as-is). Isolate the wf
        // reveal in a `by` block so the whole body pays no fuel for it.
        proof {assert(reuse ==> template.pinned(self.doc)) by {reveal(crate::frame_state::FrameJob::wf);}}
        proof {activity.record(crate::frame_activity::Site::DisposeSave);}
        // Milestone 2: forward the disposal/save charge AND draw_selected's tight
        // decode into the REAL `work` (no scratch). finish_job exposes only the RAW
        // sum (dispose exact + tight); finish_iteration owns the area bounds and
        // composes it into finish_budget, keeping that reasoning out of this query.
        self.dispose_and_save(job.previous,(f.x,f.y,f.w,f.h),job.effective_dispose,work);
        let mut bnd=0usize;
        let events=match self.draw_selected(job,&mut bnd,Tracked(activity),work) {Ok(events)=>events,Err(e)=>return Err(e)};
        proof {
            if reuse {
                let zero=Seq::new(original.len(),|j: int| 0u8);
                composite::full_drawing_frame(zero,self.canvas@,self.doc.ihdr.w as nat,self.doc.ihdr.h as nat,f.blend==1);
            }
        }
        // M5: the `MK` assembly (mk_intro + emit) moved to the thin `finish_job`
        // caller; here we only need `progress` (draw_selected's ensure) and
        // `drawing_frame` (above / draw_selected) to hold, which they now do, and
        // which this fn forwards as its `MK`-ingredient postconditions.
        proof {activity.record(crate::frame_activity::Site::Resume);}
        // Reuse keeps the template (its data was drained by the constructor's
        // default-image pass); otherwise resume at the carried forward boundary.
        let resume=if reuse {template} else {crate::frame_state::resume_state(self.b,&self.doc,k,bnd,f,disp)};
        proof {
            // Milestone 0: the committed resume is positionally pinned. Reuse
            // commits the template (pinned via FrameJob::wf, captured above).
            // Otherwise the moved advance set `bnd` to fcTL_{k+1} exactly
            // (draw_selected's pin postcondition), which resume_state turns into
            // the pin via its conditional ensures.
            if reuse {
                assert(resume==template);
            } else {
                assert((k as nat+1>=self.doc.frame_ranges@.len())
                    || bnd as nat==self.doc.frame_ranges@[k as int+1].control_offset);
            }
            assert(resume.pinned(self.doc));
        }
        self.commit_source(resume);
        Ok(events)
    }

    /// Keep per-position paint-model terms out of the cumulative-log query.
    fn finish_iteration(&mut self,job: crate::frame_state::FrameJob<'a>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,work: &mut crate::work::Work) -> (r: Result<Events,TryError>)
        requires old(self).strict_events_wf(),
            old(self).source_wf(),old(self).allocation_wf(),crate::alloc_guard::all_ok(old(self).log_view()),old(self).buffers_wf(),old(self).state.done(),job.wf(old(self).b@,old(self).doc),
            old(self).restores_previous(job.previous),
            job.reader.is_none() ==> iterdata::frame_ok(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
            job.reader.is_none() ==> old(self).initial_pixels() && job.previous.is_none(),
            crate::frame_state::previous_needs_saved(job.previous) || job.effective_dispose==2 ==> old(self).saved.is_some(),
            old(self).saved.is_some()==crate::frame_transport_model::saved_before(old(self).doc.frame_ranges@,job.index as nat+1),
        ensures final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(events)=>events.view()==crate::document_model::no_events(),_=>true},
            final(self).source_wf(),final(self).raw@.len()==old(self).raw@.len(),final(self).canvas@.len()==old(self).canvas@.len(),final(self).history==old(self).history,final(self).pixel_history==old(self).pixel_history,iterdata::result_eq(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat,r),final(self).log_view()==old(self).log_view(),
            old(self).allocation_wf() ==> final(self).allocation_wf(),final(self).buffers_wf(),final(self).initial_wf(),final(self).doc==old(self).doc,
            final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).saved.is_some()==old(self).saved.is_some(),
            r.is_err() ==> final(self).state.done() && matches!(r,Err(TryError::Format(_))),
            r.is_ok() ==> final(self).state.index()==Some(job.index as nat+1)
                && final(self).state.previous()==job.resume.previous(),
            job.effective_dispose==2 ==> final(self).snapshot@==Some(paint::disposed_reference(old(self).canvas@,old(self).snapshot@,
                old(self).doc.ihdr.w as nat,previous_regions(job.previous))),
            r.is_ok() ==> match crate::document_model::frame_stream(old(self).b@,old(self).doc.view(),job.index as nat) {
                Some(z)=>paint::MK(z,crate::image::raster_context(old(self).doc,job.control.w,job.control.h,old(self).pol),
                    crate::colour_model::from_doc(old(self).doc.view(),old(self).b@),old(self).pol,old(self).doc.ihdr.w as nat,
                    composite::rect(job.control.x,job.control.y,job.control.w,job.control.h),job.control.blend==1,
                    previous_regions(job.previous),old(self).snapshot@,old(self).canvas@,final(self).canvas@,job.reader.is_none()),
                None=>false,
            },
            // Phase E (T12) M2 rung 4: compose finish_job's RAW work bound (dispose
            // rect_costs + tight decode) into finish_budget. The area bounds and the
            // finish_compose arithmetic live HERE (a thin wrapper with solver
            // headroom), not in finish_job's large paint query.
            final(work).steps() <= old(work).steps()
                + crate::frame_work_budget::finish_budget(old(self).b@,old(self).doc.view(),job.index as nat),
    {
        // Exact dispose_and_save charge (= finish_job's raw bound terms) and the
        // area bounds, captured before `job` is moved into finish_job.
        let ghost disposal=match job.previous {Some(((_px,_py,pw,ph),d))=>if d==1||d==2 {rect_cost(pw as nat,ph as nat)}else{0nat},None=>0nat};
        let ghost save=if job.effective_dispose==2 {rect_cost(job.control.w as nat,job.control.h as nat)}else{0nat};
        let ghost wb=*work;
        let ghost k=job.index as nat;
        proof { self.finish_area_bounds(&job,disposal,save); }
        let r=self.finish_job(job,Tracked(activity),work);
        proof {
            // finish_job's raw bound is over frame_ranges@[k]; finish_compose over
            // doc.view().frames[k]; doc is unchanged, and the bridge equates them.
            assert(self.doc.view().frames[k as int]==self.doc.frame_ranges@[k as int]);
            crate::frame_work_budget::finish_compose(wb,*work,self.b@,self.doc.view(),k,disposal,save);
        }
        r
    }

    #[verifier::spinoff_prover]
    fn selected_logged(&mut self,job: crate::frame_state::FrameJob<'a>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,Ghost(prior_receiver): Ghost<Frames<'a>>,work: &mut crate::work::Work)
        -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires prior_receiver.strict_events_wf(),
            prior_receiver.pixel_wf(),old(self).source_wf(),old(self).buffers_wf(),old(self).allocation_wf(),old(self).state.done(),
            prior_receiver.source_wf(),prior_receiver.buffers_wf(),prior_receiver.initial_wf(),prior_receiver.allocation_wf(),prior_receiver.default_data_ok(),prior_receiver.iterator_wf(),
            old(self).doc==prior_receiver.doc,old(self).b==prior_receiver.b,old(self).pol==prior_receiver.pol,old(self).base==prior_receiver.base,
            old(self).raw==prior_receiver.raw,old(self).canvas==prior_receiver.canvas,old(self).saved==prior_receiver.saved,old(self).snapshot==prior_receiver.snapshot,
            old(self).history==prior_receiver.history,old(self).pixel_history==prior_receiver.pixel_history,old(self).log_view()==prior_receiver.log_view(),
            job.wf(old(self).b@,old(self).doc),prior_receiver.state.index()==Some(job.index as nat),job.previous==prior_receiver.state.previous(),
            old(self).restores_previous(job.previous),crate::frame_state::previous_needs_saved(job.previous) ==> old(self).saved.is_some(),
            old(work).core_steps@==0,old(work).seg_steps@==0,
        ensures prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER_native(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r,final(self).log_view()),
            final(self).strict_events_wf(),
            prior_receiver.model_policy()==STRICT ==> match r {Ok(Some(view))=>!view.is_recovered(),_=>true},
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::native_call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r),
            !matches!(prior_receiver.history_view().phase,iterdata::Phase::Active) ==> final(self).history_view().phase==prior_receiver.history_view().phase,
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r),final(self).log_view()),
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r)),
            final(self).strict_wf(),
            final(self).pixel_wf(),
            match r {
                Ok(Some(view))=>view.pixels()==final(self).canvas_pixels()
                    && canvas_model::step(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view().returned,
                        prior_receiver.canvas_pixels(),canvas_model::reference(prior_receiver.canvas_trace(),prior_receiver.history_view().returned),view.pixels())
                    && final(self).canvas_trace()==canvas_model::append(prior_receiver.model_document(),prior_receiver.canvas_trace(),view.pixels()),
                _=>final(self).canvas_trace()==prior_receiver.canvas_trace(),
            },
            final(self).source_wf(),
            iterdata::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view(),iterdata::kind(r)),
            final(self).model_input()==prior_receiver.model_input(),final(self).model_document()==prior_receiver.model_document(),final(self).model_policy()==prior_receiver.model_policy(),
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().phase==if prior_receiver.model_document().actl.is_some() {iterdata::Phase::Active}else{iterdata::Phase::Iend},
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned,
            matches!(r,Ok(None)) ==> final(self).is_done(),
            r.is_ok() ==> matches!(r,Ok(Some(_))),
            crate::alloc_guard::req_of_log(final(self).log_view())==crate::alloc_guard::req_of_log(prior_receiver.log_view())+iterdata::request_p(prior_receiver.model_input(),prior_receiver.model_policy(),prior_receiver.call_count()),final(self).iterator_wf(),final(self).call_count()==prior_receiver.call_count()+1,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> iterdata::is_oom(final(self).history_view())
                && iterdata::SavedAt_p(prior_receiver.model_input(),prior_receiver.model_policy())==Some(prior_receiver.call_count()),
            !iterdata::is_oom(prior_receiver.history_view()) && !matches!(r,Err(TryError::OutOfMemory(_))) ==> !iterdata::is_oom(final(self).history_view()),
            iterdata::is_oom(prior_receiver.history_view()) ==> iterdata::is_oom(final(self).history_view()) && final(self).history_view().returned==prior_receiver.history_view().returned && matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),
            final(self).doc==prior_receiver.doc,final(self).b==prior_receiver.b,final(self).pol==prior_receiver.pol,final(self).base==prior_receiver.base,
            final(self).log_view().len()<=3,
            prior_receiver.saved.is_some() ==> final(self).saved.is_some() && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() ==> final(self).state.done(),
            matches!(r,Ok(None)) ==> final(self).canvas==prior_receiver.canvas && final(self).saved==prior_receiver.saved,
            prior_receiver.state.done() ==> matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() && matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            final(self).log_view()==prior_receiver.log_view()+if prior_receiver.saved_call() && prior_receiver.saved.is_none()
                {seq![(AllocSite::Saved,prior_receiver.canvas@.len(),final(self).saved.is_some())]}
                else {Seq::<(AllocSite,nat,bool)>::empty()},
            // Phase E (T12): the OOM branch (Saved reservation failed) runs no
            // decode and never touches the fresh per-call `work` counter, so its
            // recorded delta is zero — below C_CALL*(Delta_n+A_n+A_{n-1}+N).
            matches!(r,Err(TryError::OutOfMemory(_))) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            // Phase E (T12) M2 rung 6: carry the completed-selection per-call bound
            // (the FULL 4-term canonical bound, Saved term included). The OOM branch
            // returns before any decode (covered by the zero-work clause above);
            // every other outcome flows through completed_selected.
            (matches!(r,Ok(Some(_))) || matches!(r,Err(TryError::Format(_)))) ==>
                final(self).last_call_core()+final(self).last_call_seg()
                    <= crate::frame_work_budget::per_call_bound(prior_receiver.b@,prior_receiver.doc.view(),prior_receiver.pol,job.index as nat),
    {
        hide(Frames::buffers_wf);hide(Frames::allocation_wf);
        hide(iterdata::is_saved_at);hide(iterdata::prefix);hide(iterdata::frame_ok);hide(raster::document_data);
        let ghost prior_history=prior_receiver.history@;
        let ghost prior_state=prior_receiver.state;
        let ghost prior_saved=prior_receiver.saved.is_some();
        let ghost wanted=prior_receiver.saved_call();
        let ghost before_log=prior_receiver.log_view();
        proof {
            prior_receiver.execution_context();prior_receiver.request_context();prior_receiver.saved_context();prior_receiver.initial_context();prior_receiver.allocation_context();
            iterdata::history_context(self.b@,self.doc.view(),self.pol,prior_history);
        }

                proof {
                    job.storage_context(self.b@,self.doc);job.reuse_data_context(self.b@,self.doc,self.pol);
                    crate::frame_transport_model::saved_before_step(self.doc.frame_ranges@,job.index as nat);
                    assert(prior_state.index()==Some(job.index as nat));
                    assert(prior_saved==crate::frame_transport_model::saved_before(self.doc.frame_ranges@,job.index as nat));
                }
                let k=job.index;let f=job.control;let resume=job.resume;
                proof {
                    assert(!prior_state.done());
                    if !prior_saved {assert(before_log.len()==2);}
                }
                proof {
                    assert(wanted==(k>0 && f.dispose==2));
                    if job.reader.is_none() {assert(k==0);assert(job.previous.is_none());assert(self.initial_pixels());}
                }
                match self.ensure_saved(k>0 && f.dispose==2,Tracked(activity),work) {Ok(())=>{},Err(e)=>{
                    let ghost next_history=iterdata::History {calls:prior_history.calls+1,returned:prior_history.returned,phase:iterdata::Phase::Oom};
                proof {
                    iterdata::history_oom(self.b@,self.doc.view(),self.pol,prior_history);
                    let ghost before_history_update=*self;
                    self.history=Ghost(next_history);Frames::history_preserves_state(before_history_update,*self);Frames::compose_call(prior_receiver,*self,iterdata::Call::Oom);Frames::pixels_idle(prior_receiver,*self);self.bind_strict();
                    if self.pol==STRICT {
                        self.allocation_clauses();
                        if let TryError::OutOfMemory(o)=e {
                            assert(matches!(prior_history.phase,iterdata::Phase::Active));
                            assert(iterdata::SavedAt_p(self.b@,STRICT)==Some(prior_history.calls));
                            assert(crate::alloc_guard::sites::log_tied(Result::<(),TryError>::Err(e),self.log_view()));
                            assert(self.log_view().len()==3);
                            assert(self.log_view()[2]==(AllocSite::Saved,self.canvas_len(),false));
                            assert(self.log_view()[2]==(o.site_spec(),o.elements_spec() as nat,false));
                            self.canvas_geometry();
                            self.complete_call(prior_receiver,crate::frame_equivalence::Call::Oom(o));
                        }
                    }
                }
                proof {let ghost before_work=*self;self.last_work=Ghost(activity.view());self.last_call_core=Ghost(work.core_steps@);self.last_call_seg=Ghost(work.seg_steps@);Frames::work_preserves(before_work,*self);}
                return Err(e);
                }}
                proof {self.allocation_context();assert(crate::alloc_guard::all_ok(self.log_view()));}
                // Milestone 2: ensure_saved charged the Saved fill into the real
                // `work`. Bound it by the per-call bound's Saved term so
                // completed_selected can compose it with finish_budget. The charge
                // is canvas.len() = 4·N exactly when (saved_call && !prior_saved),
                // which request_context pins to is_saved_at(...,calls); the Active
                // phase (prior not done) gives calls == returned == job.index, so
                // saved_fill(...,job.index) = N and 4·N ≤ C_CALL·N.
                proof {
                    reveal(crate::frame_work_budget::saved_fill);
                    prior_receiver.request_context();
                    prior_receiver.iterator_context();
                    // Active phase ⟹ state.index()==Some(returned); history_wf ⟹
                    // calls==returned. With state.index()==Some(job.index): calls==index.
                    assert(self.doc.actl.is_some());
                    assert(!prior_state.done());
                    assert(prior_receiver.history@.calls==job.index as nat);
                    self.canvas_geometry();
                    let ghost cw=self.doc.view().ihdr.width as nat;
                    let ghost ch=self.doc.view().ihdr.height as nat;
                    // canvas_geometry (via canvas_pixels/model_document) gives
                    // canvas@.len() == 4·cw·ch = (4·cw)·ch; canvas_area == cw·ch;
                    // bridge the product association.
                    assert(self.canvas@.len()==4*cw*ch);
                    assert(crate::frame_work_budget::canvas_area(self.doc.view())==cw*ch);
                    assert(4*cw*ch==4*(cw*ch)) by (nonlinear_arith);
                    assert(self.canvas@.len()==4*crate::frame_work_budget::canvas_area(self.doc.view()));
                    let ghost ca=crate::frame_work_budget::canvas_area(self.doc.view());
                    let ghost sat=iterdata::is_saved_at(self.b@,self.doc.view(),self.pol,job.index as nat);
                    let ghost sf=crate::frame_work_budget::saved_fill(self.b@,self.doc.view(),self.pol,job.index as nat);
                    assert(work.core_steps@==if sat {self.canvas@.len()}else{0nat});
                    assert(self.canvas@.len()==4*ca);
                    assert(sf==if sat {ca}else{0nat});
                    assert(work.core_steps@==if sat {4*ca}else{0nat});
                    assert(work.seg_steps@==0);
                    assert((work.core_steps@+work.seg_steps@) <= (crate::work::C_CALL as nat)*sf) by (nonlinear_arith)
                        requires work.seg_steps@==0,
                            sf==if sat {ca}else{0nat},
                            work.core_steps@==if sat {4*ca}else{0nat},
                            crate::work::C_CALL==1024;
                }
                self.completed_selected(job,Tracked(activity),Ghost(prior_receiver),work)
    }

    #[verifier::spinoff_prover]
    fn completed_selected(&mut self,job: crate::frame_state::FrameJob<'a>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,Ghost(prior_receiver): Ghost<Frames<'a>>,work: &mut crate::work::Work)
        -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires prior_receiver.strict_events_wf(),
            prior_receiver.pixel_wf(),old(self).source_wf(),old(self).buffers_wf(),old(self).allocation_wf(),old(self).state.done(),
            crate::alloc_guard::all_ok(old(self).log_view()),
            prior_receiver.source_wf(),prior_receiver.buffers_wf(),prior_receiver.initial_wf(),prior_receiver.allocation_wf(),prior_receiver.default_data_ok(),prior_receiver.iterator_wf(),
            old(self).doc==prior_receiver.doc,old(self).b==prior_receiver.b,old(self).pol==prior_receiver.pol,old(self).base==prior_receiver.base,
            old(self).raw==prior_receiver.raw,old(self).canvas==prior_receiver.canvas,old(self).snapshot==prior_receiver.snapshot,
            old(self).history==prior_receiver.history,old(self).pixel_history==prior_receiver.pixel_history,
            old(self).log_view()==prior_receiver.log_view()+if prior_receiver.saved_call() && prior_receiver.saved.is_none()
                {seq![(AllocSite::Saved,prior_receiver.canvas@.len(),true)]}else{Seq::<(AllocSite,nat,bool)>::empty()},
            old(self).saved.is_some()==(prior_receiver.saved.is_some() || prior_receiver.saved_call()),
            job.wf(old(self).b@,old(self).doc),prior_receiver.state.index()==Some(job.index as nat),job.previous==prior_receiver.state.previous(),
            old(self).restores_previous(job.previous),crate::frame_state::previous_needs_saved(job.previous) || job.effective_dispose==2 ==> old(self).saved.is_some(),
            old(self).saved.is_some()==crate::frame_transport_model::saved_before(old(self).doc.frame_ranges@,job.index as nat+1),
            job.reader.is_none() ==> old(self).initial_pixels(),
            // Milestone 2: the counter enters carrying ensure_saved's Saved-fill
            // charge (0, or canvas.len() = 4·N on the first dispose==2 frame),
            // bounded by the per-call bound's Saved term C_CALL·N·[SavedAt_p=k].
            old(work).core_steps@+old(work).seg_steps@
                <= (crate::work::C_CALL as nat)*crate::frame_work_budget::saved_fill(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
        ensures prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER_native(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r,final(self).log_view()),
            final(self).strict_events_wf(),
            prior_receiver.model_policy()==STRICT ==> match r {Ok(Some(view))=>!view.is_recovered(),_=>true},
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::native_call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r),
            !matches!(prior_receiver.history_view().phase,iterdata::Phase::Active) ==> final(self).history_view().phase==prior_receiver.history_view().phase,
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r),final(self).log_view()),
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r)),
            final(self).strict_wf(),
            final(self).pixel_wf(),
            match r {
                Ok(Some(view))=>view.pixels()==final(self).canvas_pixels()
                    && canvas_model::step(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view().returned,
                        prior_receiver.canvas_pixels(),canvas_model::reference(prior_receiver.canvas_trace(),prior_receiver.history_view().returned),view.pixels())
                    && final(self).canvas_trace()==canvas_model::append(prior_receiver.model_document(),prior_receiver.canvas_trace(),view.pixels()),
                _=>final(self).canvas_trace()==prior_receiver.canvas_trace(),
            },
            final(self).source_wf(),
            iterdata::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view(),iterdata::kind(r)),
            final(self).model_input()==prior_receiver.model_input(),final(self).model_document()==prior_receiver.model_document(),final(self).model_policy()==prior_receiver.model_policy(),
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().phase==if prior_receiver.model_document().actl.is_some() {iterdata::Phase::Active}else{iterdata::Phase::Iend},
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned,
            matches!(r,Ok(None)) ==> final(self).is_done(),
            r.is_ok() ==> matches!(r,Ok(Some(_))),
            crate::alloc_guard::req_of_log(final(self).log_view())==crate::alloc_guard::req_of_log(prior_receiver.log_view())+iterdata::request_p(prior_receiver.model_input(),prior_receiver.model_policy(),prior_receiver.call_count()),final(self).iterator_wf(),final(self).call_count()==prior_receiver.call_count()+1,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> iterdata::is_oom(final(self).history_view())
                && iterdata::SavedAt_p(prior_receiver.model_input(),prior_receiver.model_policy())==Some(prior_receiver.call_count()),
            !iterdata::is_oom(prior_receiver.history_view()) && !matches!(r,Err(TryError::OutOfMemory(_))) ==> !iterdata::is_oom(final(self).history_view()),
            iterdata::is_oom(prior_receiver.history_view()) ==> iterdata::is_oom(final(self).history_view()) && final(self).history_view().returned==prior_receiver.history_view().returned && matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),
            final(self).doc==prior_receiver.doc,final(self).b==prior_receiver.b,final(self).pol==prior_receiver.pol,final(self).base==prior_receiver.base,
            final(self).log_view().len()<=3,
            prior_receiver.saved.is_some() ==> final(self).saved.is_some() && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() ==> final(self).state.done(),
            matches!(r,Ok(None)) ==> final(self).canvas==prior_receiver.canvas && final(self).saved==prior_receiver.saved,
            prior_receiver.state.done() ==> matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() && matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            final(self).log_view()==prior_receiver.log_view()+if prior_receiver.saved_call() && prior_receiver.saved.is_none()
                {seq![(AllocSite::Saved,prior_receiver.canvas@.len(),final(self).saved.is_some())]}
                else {Seq::<(AllocSite,nat,bool)>::empty()},
            // Phase E (T12): a completed selection only errors via the frame
            // decoder (a format fault), never OutOfMemory (the Saved reservation
            // was already taken in `selected_logged`). Lets the caller discharge
            // its OOM-is-zero-work postcondition on this branch.
            r.is_err() ==> matches!(r,Err(TryError::Format(_))),
            // Phase E (T12) M2 rung 5: record the real per-call bound. The counter
            // entered carrying ensure_saved's Saved term (≤ C_CALL·saved_fill) and
            // finish_iteration advanced it by ≤ finish_budget; per_call_split sums
            // the two into the frozen per_call_bound. last_call_core/seg capture the
            // final core/seg split, so their sum is the whole advance.
            (matches!(r,Ok(Some(_))) || matches!(r,Err(TryError::Format(_)))) ==>
                final(self).last_call_core()+final(self).last_call_seg()
                    <= crate::frame_work_budget::per_call_bound(old(self).b@,old(self).doc.view(),old(self).pol,job.index as nat),
    {
        hide(Frames::buffers_wf);hide(Frames::allocation_wf);hide(iterdata::result_eq);
        hide(iterdata::is_saved_at);hide(iterdata::prefix);hide(iterdata::frame_ok);hide(raster::document_data);
        let ghost prior_history=prior_receiver.history@;
        let f=job.control;
        let ghost prior_pixels=prior_receiver.canvas@;
        let ghost prior_reference=prior_receiver.snapshot@;
        proof {
            prior_receiver.pixel_context();job.canvas_context(self.b@,self.doc,self.pol);
            prior_receiver.execution_context();prior_receiver.request_context();prior_receiver.saved_context();prior_receiver.initial_context();prior_receiver.allocation_context();
            iterdata::history_context(self.b@,self.doc.view(),self.pol,prior_history);
            job.storage_context(self.b@,self.doc);job.reuse_data_context(self.b@,self.doc,self.pol);
        }
                let painted=self.finish_iteration(job,Tracked(activity),work);
                proof {iterdata::result_context(self.b@,self.doc.view(),self.pol,job.index as nat,painted);}
                // Phase E M2 rung 5: the counter entered at ≤ C_CALL·saved_fill and
                // finish_iteration added ≤ finish_budget; per_call_split sums the
                // two into the frozen per_call_bound.
                proof {
                    crate::frame_work_budget::per_call_split(self.b@,self.doc.view(),self.pol,job.index as nat);
                    assert(work.steps()<=crate::frame_work_budget::per_call_bound(self.b@,self.doc.view(),self.pol,job.index as nat));
                }
                let fev=match painted {Ok(ev)=>ev,Err(e)=>{
                    let ghost fault=e.arrow_Format_0();
                    let ghost next_history=iterdata::History {calls:prior_history.calls+1,returned:prior_history.returned,phase:iterdata::Phase::Format(fault)};
                proof {
                    iterdata::history_format(self.b@,self.doc.view(),self.pol,prior_history,fault);
                    let ghost before_history_update=*self;
                    self.history=Ghost(next_history);Frames::history_preserves_state(before_history_update,*self);Frames::compose_call(prior_receiver,*self,iterdata::Call::Format(fault));Frames::pixels_idle(prior_receiver,*self);self.bind_strict();
                    self.complete_call(prior_receiver,crate::frame_equivalence::Call::Format(fault));
                }
                proof {let ghost before_work=*self;self.last_work=Ghost(activity.view());self.last_call_core=Ghost(work.core_steps@);self.last_call_seg=Ghost(work.seg_steps@);Frames::work_preserves(before_work,*self);
                    assert(self.last_call_core@+self.last_call_seg@<=crate::frame_work_budget::per_call_bound(self.b@,self.doc.view(),self.pol,job.index as nat));}
                return Err(e);
                }};
                proof {
                    let z=crate::document_model::frame_stream(self.b@,self.doc.view(),job.index as nat).unwrap();
                    canvas_model::step_intro(self.b@,self.doc.view(),self.pol,job.index as nat,z,prior_pixels,prior_reference,self.canvas@);
                    canvas_model::reference_irrelevant(self.b@,self.doc.view(),self.pol,job.index as nat,prior_pixels,prior_reference,
                        canvas_model::reference(prior_receiver.pixel_history@,job.index as nat),self.canvas@);
                }
                let ghost next_history=iterdata::History {calls:prior_history.calls+1,returned:prior_history.returned+1,phase:iterdata::Phase::Active};
                proof {
                    iterdata::history_success(self.b@,self.doc.view(),self.pol,prior_history,false);
                    let ghost before_history_update=*self;
                    self.history=Ghost(next_history);Frames::history_preserves_state(before_history_update,*self);Frames::compose_call(prior_receiver,*self,iterdata::Call::Frame);
                    let ghost before_pixels_update=*self;
                    self.pixel_history=Ghost(canvas_model::append(self.doc.view(),prior_receiver.pixel_history@,self.canvas@));
                    Frames::history_preserves_state(before_pixels_update,*self);
                    Frames::pixels_preserve_iterator(before_pixels_update,*self);
                    Frames::pixels_returned(prior_receiver,*self);self.bind_strict();
                }
                proof {
                    job.raw_controls(self.b@,self.doc);
                    self.complete_call(prior_receiver,crate::frame_equivalence::Call::Frame(crate::frame_model::Frame {
                        rgba:self.canvas@,rect:composite::rect(f.x,f.y,f.w,f.h),delay:Some((f.delay_num,f.delay_den)),dispose:f.dispose,blend:f.blend}));
                }
                proof {let ghost before_work=*self;self.last_work=Ghost(activity.view());self.last_call_core=Ghost(work.core_steps@);self.last_call_seg=Ghost(work.seg_steps@);Frames::work_preserves(before_work,*self);
                    assert(self.last_call_core@+self.last_call_seg@<=crate::frame_work_budget::per_call_bound(self.b@,self.doc.view(),self.pol,job.index as nat));}
                Ok(Some(FrameView {rgba:&self.canvas,rect:(f.x,f.y,f.w,f.h),delay:Some((f.delay_num,f.delay_den)),
                    dispose:f.dispose,blend:f.blend,recovered:fev.any(),events:fev}))
    }

    #[verifier::spinoff_prover]
    fn terminal_logged(&mut self,single: bool,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,Ghost(prior_receiver): Ghost<Frames<'a>>,work: &mut crate::work::Work)
        -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires old(work).core_steps@==0,old(work).seg_steps@==0,
            prior_receiver.strict_events_wf(),
            prior_receiver.pixel_wf(),old(self).source_wf(),old(self).buffers_wf(),old(self).allocation_wf(),old(self).state.done(),
            prior_receiver.source_wf(),prior_receiver.buffers_wf(),prior_receiver.initial_wf(),prior_receiver.allocation_wf(),prior_receiver.default_data_ok(),prior_receiver.iterator_wf(),
            old(self).doc==prior_receiver.doc,old(self).b==prior_receiver.b,old(self).pol==prior_receiver.pol,old(self).base==prior_receiver.base,
            old(self).raw==prior_receiver.raw,old(self).canvas==prior_receiver.canvas,old(self).saved==prior_receiver.saved,old(self).snapshot==prior_receiver.snapshot,
            old(self).history==prior_receiver.history,old(self).pixel_history==prior_receiver.pixel_history,old(self).log_view()==prior_receiver.log_view(),
            single ==> prior_receiver.state.single(),
            !single ==> prior_receiver.state.done() || prior_receiver.state.index()==Some(prior_receiver.doc.info.frame_count as nat),
        ensures prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER_native(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r,final(self).log_view()),
            final(self).strict_events_wf(),
            prior_receiver.model_policy()==STRICT ==> match r {Ok(Some(view))=>!view.is_recovered(),_=>true},
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::native_call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),r),
            !matches!(prior_receiver.history_view().phase,iterdata::Phase::Active) ==> final(self).history_view().phase==prior_receiver.history_view().phase,
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r),final(self).log_view()),
            final(self).last_work()==old(activity).view(),
            final(self).last_call_core()==0,final(self).last_call_seg()==0,
            prior_receiver.model_policy()==STRICT ==> crate::frame_equivalence::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.history_view(),crate::frame_equivalence::native_call(r)),
            final(self).strict_wf(),
            final(self).pixel_wf(),
            match r {
                Ok(Some(view))=>view.pixels()==final(self).canvas_pixels()
                    && canvas_model::step(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view().returned,
                        prior_receiver.canvas_pixels(),canvas_model::reference(prior_receiver.canvas_trace(),prior_receiver.history_view().returned),view.pixels())
                    && final(self).canvas_trace()==canvas_model::append(prior_receiver.model_document(),prior_receiver.canvas_trace(),view.pixels()),
                _=>final(self).canvas_trace()==prior_receiver.canvas_trace(),
            },
            final(self).source_wf(),
            iterdata::call_eq(prior_receiver.model_input(),prior_receiver.model_document(),prior_receiver.model_policy(),prior_receiver.history_view(),iterdata::kind(r)),
            final(self).model_input()==prior_receiver.model_input(),final(self).model_document()==prior_receiver.model_document(),final(self).model_policy()==prior_receiver.model_policy(),
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().phase==if prior_receiver.model_document().actl.is_some() {iterdata::Phase::Active}else{iterdata::Phase::Iend},
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==prior_receiver.history_view().returned,
            matches!(r,Ok(None)) ==> final(self).is_done(),
            crate::alloc_guard::req_of_log(final(self).log_view())==crate::alloc_guard::req_of_log(prior_receiver.log_view())+iterdata::request_p(prior_receiver.model_input(),prior_receiver.model_policy(),prior_receiver.call_count()),final(self).iterator_wf(),final(self).call_count()==prior_receiver.call_count()+1,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> iterdata::is_oom(final(self).history_view())
                && iterdata::SavedAt_p(prior_receiver.model_input(),prior_receiver.model_policy())==Some(prior_receiver.call_count()),
            !iterdata::is_oom(prior_receiver.history_view()) && !matches!(r,Err(TryError::OutOfMemory(_))) ==> !iterdata::is_oom(final(self).history_view()),
            iterdata::is_oom(prior_receiver.history_view()) ==> iterdata::is_oom(final(self).history_view()) && final(self).history_view().returned==prior_receiver.history_view().returned && matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),
            final(self).doc==prior_receiver.doc,final(self).b==prior_receiver.b,final(self).pol==prior_receiver.pol,final(self).base==prior_receiver.base,
            final(self).log_view().len()<=3,
            prior_receiver.saved.is_some() ==> final(self).saved.is_some() && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() ==> final(self).state.done(),
            matches!(r,Ok(None)) ==> final(self).canvas==prior_receiver.canvas && final(self).saved==prior_receiver.saved,
            prior_receiver.state.done() ==> matches!(r,Ok(None)) && final(self).log_view()==prior_receiver.log_view(),
            r.is_err() && matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            final(self).log_view()==prior_receiver.log_view()+if prior_receiver.saved_call() && prior_receiver.saved.is_none()
                {seq![(AllocSite::Saved,prior_receiver.canvas@.len(),final(self).saved.is_some())]}
                else {Seq::<(AllocSite,nat,bool)>::empty()},
    {
        hide(Frames::buffers_wf);hide(Frames::allocation_wf);
        hide(iterdata::is_saved_at);hide(iterdata::prefix);hide(iterdata::frame_ok);hide(raster::document_data);
        let ghost prior_history=prior_receiver.history@;
        let ghost prior_state=prior_receiver.state;
        let ghost prior_saved=prior_receiver.saved.is_some();
        let ghost wanted=prior_receiver.saved_call();
        let ghost before_log=prior_receiver.log_view();
        proof {
            prior_receiver.pixel_context();
            prior_receiver.execution_context();prior_receiver.request_context();prior_receiver.saved_context();prior_receiver.initial_context();prior_receiver.allocation_context();
            iterdata::history_context(self.b@,self.doc.view(),self.pol,prior_history);
        }
        proof {self.strict_base();}
        let w=self.doc.ihdr.w;let h=self.doc.ihdr.h;
        if single {
                proof {
                    iterdata::static_ready(self.b@,self.doc.view(),self.pol);
                    self.canvas_geometry();
                    canvas_model::static_step(self.b@,self.doc.view(),self.pol,self.canvas@);
                }
                let ghost next_history=iterdata::History {calls:prior_history.calls+1,returned:prior_history.returned+1,phase:iterdata::Phase::Iend};
                proof {
                    iterdata::history_success(self.b@,self.doc.view(),self.pol,prior_history,true);
                    let ghost before_history_update=*self;
                    self.history=Ghost(next_history);Frames::history_preserves_state(before_history_update,*self);Frames::compose_call(prior_receiver,*self,iterdata::Call::Frame);
                    let ghost before_pixels_update=*self;
                    self.pixel_history=Ghost(canvas_model::append(self.doc.view(),prior_receiver.pixel_history@,self.canvas@));
                    Frames::history_preserves_state(before_pixels_update,*self);
                    Frames::pixels_preserve_iterator(before_pixels_update,*self);
                    Frames::pixels_returned(prior_receiver,*self);self.bind_strict();
                }
                proof {
                    self.complete_call(prior_receiver,crate::frame_equivalence::Call::Frame(crate::frame_model::Frame {
                        rgba:self.canvas@,rect:composite::rect(0,0,w,h),delay:None,dispose:0,blend:0}));
                }
                proof {let ghost before_work=*self;self.last_work=Ghost(activity.view());self.last_call_core=Ghost(work.core_steps@);self.last_call_seg=Ghost(work.seg_steps@);Frames::work_preserves(before_work,*self);}
                Ok(Some(FrameView {rgba:&self.canvas,rect:(0,0,w,h),delay:None,dispose:0,blend:0,recovered:self.base.any(),events:self.base}))
        }else{
                let ghost next_history=if matches!(prior_history.phase,iterdata::Phase::Active) {iterdata::History {calls:prior_history.calls+1,returned:prior_history.returned,phase:iterdata::Phase::Iend}}else{iterdata::History {calls:prior_history.calls+1,..prior_history}};
                proof {
                    if matches!(prior_history.phase,iterdata::Phase::Active) {iterdata::history_end(self.b@,self.doc.view(),self.pol,prior_history);}else{iterdata::history_fused(self.b@,self.doc.view(),self.pol,prior_history);}
                    let ghost before_history_update=*self;
                    self.history=Ghost(next_history);Frames::history_preserves_state(before_history_update,*self);Frames::compose_call(prior_receiver,*self,iterdata::Call::End);Frames::pixels_idle(prior_receiver,*self);self.bind_strict();
                    self.complete_call(prior_receiver,crate::frame_equivalence::Call::End);
                }
                proof {let ghost before_work=*self;self.last_work=Ghost(activity.view());self.last_call_core=Ghost(work.core_steps@);self.last_call_seg=Ghost(work.seg_steps@);Frames::work_preserves(before_work,*self);}
                Ok(None)
        }
    }

    #[verifier::spinoff_prover]
    fn next_logged(&mut self) -> (r: Result<Option<FrameView<'_>>,TryError>)
        requires old(self).strict_events_wf(),
            old(self).pixel_wf(),old(self).source_wf(),old(self).iterator_wf(),iterdata::default_success(old(self).b@,old(self).doc.view(),old(self).pol),old(self).buffers_wf(),old(self).initial_wf(),old(self).allocation_wf(),
        ensures old(self).model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER_native(old(self).model_input(),old(self).model_document(),old(self).history_view(),r,final(self).log_view()),
            final(self).strict_events_wf(),
            old(self).model_policy()==STRICT ==> match r {Ok(Some(view))=>!view.is_recovered(),_=>true},
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::native_call_eq(old(self).model_input(),old(self).model_document(),old(self).history_view(),r),
            !matches!(old(self).history_view().phase,iterdata::Phase::Active) ==> final(self).history_view().phase==old(self).history_view().phase,
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::Prog_ITER(old(self).model_input(),old(self).model_document(),old(self).history_view(),crate::frame_equivalence::native_call(r),final(self).log_view()),
            matches!(r,Ok(None)) ==> crate::frame_activity::idle(final(self).last_work()),
            old(self).is_done() ==> crate::frame_activity::idle(final(self).last_work()),
            old(self).model_policy()==STRICT ==> crate::frame_equivalence::call_eq(old(self).model_input(),old(self).model_document(),old(self).history_view(),crate::frame_equivalence::native_call(r)),
            final(self).strict_wf(),
            final(self).pixel_wf(),
            match r {
                Ok(Some(view))=>view.pixels()==final(self).canvas_pixels()
                    && canvas_model::step(old(self).model_input(),old(self).model_document(),old(self).model_policy(),old(self).history_view().returned,
                        old(self).canvas_pixels(),canvas_model::reference(old(self).canvas_trace(),old(self).history_view().returned),view.pixels())
                    && final(self).canvas_trace()==canvas_model::append(old(self).model_document(),old(self).canvas_trace(),view.pixels()),
                _=>final(self).canvas_trace()==old(self).canvas_trace(),
            },
            final(self).source_wf(),
            iterdata::call_eq(old(self).model_input(),old(self).model_document(),old(self).model_policy(),old(self).history_view(),iterdata::kind(r)),
            final(self).model_input()==old(self).model_input(),final(self).model_document()==old(self).model_document(),final(self).model_policy()==old(self).model_policy(),
            matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned+1,
            matches!(r,Ok(Some(_))) ==> final(self).history_view().phase==if old(self).model_document().actl.is_some() {iterdata::Phase::Active}else{iterdata::Phase::Iend},
            !matches!(r,Ok(Some(_))) ==> final(self).history_view().returned==old(self).history_view().returned,
            matches!(r,Ok(None)) ==> final(self).is_done(),
            crate::alloc_guard::req_of_log(final(self).log_view())==crate::alloc_guard::req_of_log(old(self).log_view())+iterdata::request_p(old(self).model_input(),old(self).model_policy(),old(self).call_count()),final(self).iterator_wf(),final(self).call_count()==old(self).call_count()+1,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> iterdata::is_oom(final(self).history_view())
                && iterdata::SavedAt_p(old(self).model_input(),old(self).model_policy())==Some(old(self).call_count()),
            !iterdata::is_oom(old(self).history_view()) && !matches!(r,Err(TryError::OutOfMemory(_))) ==> !iterdata::is_oom(final(self).history_view()),
            iterdata::is_oom(old(self).history_view()) ==> iterdata::is_oom(final(self).history_view()) && final(self).history_view().returned==old(self).history_view().returned && matches!(r,Ok(None)) && final(self).log_view()==old(self).log_view(),
            final(self).buffers_wf(),final(self).initial_wf(),final(self).allocation_wf(),
            final(self).doc==old(self).doc,final(self).b==old(self).b,final(self).pol==old(self).pol,final(self).base==old(self).base,
            final(self).log_view().len()<=3,
            old(self).saved.is_some() ==> final(self).saved.is_some() && final(self).log_view()==old(self).log_view(),
            r.is_err() ==> final(self).state.done(),
            matches!(r,Ok(None)) ==> final(self).canvas==old(self).canvas && final(self).saved==old(self).saved,
            old(self).state.done() ==> matches!(r,Ok(None)) && final(self).log_view()==old(self).log_view(),
            r.is_err() && matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::alloc_guard::sites::log_tied(r,final(self).log_view()),
            final(self).log_view()==old(self).log_view()+if old(self).saved_call() && old(self).saved.is_none()
                {seq![(AllocSite::Saved,old(self).canvas@.len(),final(self).saved.is_some())]}
                else {Seq::<(AllocSite,nat,bool)>::empty()},
            matches!(r,Ok(None)) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            old(self).is_done() ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            matches!(r,Err(TryError::OutOfMemory(_))) ==> final(self).last_call_core()==0 && final(self).last_call_seg()==0,
            // Phase E (T12) rung 7: the per-call numeric work bound reaches the
            // iterator entry, UNCONDITIONALLY over the two work-bearing outcomes.
            // For a produced animation frame (state.index() = Some(n)) on the
            // decode or format-error path the call's recorded work
            // (last_call_core+seg) is at most C_CALL*(Delta_n + A_n), via
            // selected_logged. Gap (b) (M4): for the NON-ANIMATED Single Ok(Some)
            // path state.index()==None, so pending_call_bound()==0 and the bound
            // states counters<=0; terminal_logged proves last_call_core==last_call_seg==0
            // on BOTH its branches, so the None-case bound discharges here and is
            // carried out to public try_next. Done and fused calls carry the
            // zero-work clauses above.
            (matches!(r,Ok(Some(_))) || matches!(r,Err(TryError::Format(_)))) ==>
                final(self).last_call_core()+final(self).last_call_seg() <= old(self).pending_call_bound(),
    {
        let ghost prior_receiver=*self;
        let tracked mut activity=crate::frame_activity::Trace::new();
        // Phase E (T12): a FRESH numeric work counter per call, threaded down
        // the decode chain (no stored charge state). Its two-state delta is the
        // erased per-call observation recorded into `last_call_core/seg`.
        let mut work=crate::work::Work::new();
        match self.begin_source_observed(Tracked(&mut activity)) {
            Step::Done=>self.terminal_logged(false,Tracked(&mut activity),Ghost(prior_receiver),&mut work),
            Step::Single=>self.terminal_logged(true,Tracked(&mut activity),Ghost(prior_receiver),&mut work),
            Step::Frame(job)=>{
                // The produced frame's index is the entry state's index, so
                // selected_logged's job.index bound is next_logged's state.index()
                // bound.
                proof {assert(prior_receiver.frame_index()==Some(job.index as nat));}
                self.selected_logged(job,Tracked(&mut activity),Ghost(prior_receiver),&mut work)
            },
        }
    }

}

/// Forward to the actual M4 decoder once, then compose its existing event
/// contract with the Strict Reject guard. The image algorithm is unchanged.
fn decode_frame_image<S: inflate_verus::Segments>(
    doc: &Doc,b: &[u8],src: &mut S,raw: &mut [u8],w: u32,h: u32,
    pol: &Policy,ev: &mut Events,sink: &mut Sink<'_>,Tracked(activity): Tracked<&mut crate::png::IteratorActivity>,
    work: &mut crate::work::Work,
) -> (result: Result<(),Error>)
    requires doc.wf(b@),doc.ihdr.ct==3 ==> doc.plte.is_some(),doc.ihdr.wf(),1<=w<=doc.ihdr.w,1<=h<=doc.ihdr.h,
        old(src).wf(),old(src).pos()==0,old(sink).wf(w,h),
        crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),w as nat,h as nat)<=old(raw).len(),
    ensures
        // Phase E (T12): forward the per-image numeric work bound of the single
        // `decode_image_work` call up the decode chain. This re-exports
        // `work::image_bound` with setup 128 (the image reader's fixed cost),
        // the first rung of the per-call C_CALL*(Delta_n+A_n) bound.
        crate::work::image_bound(*old(work),*final(work),old(src).concat().len(),
            crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),w as nat,h as nat),
            old(src).seg_count(),128),
        final(src).wf(),final(src).concat()==old(src).concat(),
        final(src).source_frame()==old(src).source_frame(),final(src).seg_count()==old(src).seg_count(),
        final(src).pos()<=final(src).concat().len(),final(raw).len()==old(raw).len(),
        final(sink).shape()==old(sink).shape(),final(sink).wf(w,h),final(sink).loan()==old(sink).loan(),
        composite::drawing_frame(old(sink).pixels(),final(sink).pixels(),old(sink).shape(),w as nat,h as nat),
        result.is_ok() ==> paint::progress(
            raster::inflated(old(src).concat(),crate::image::raster_context(*doc,w,h,*pol),*pol).out,
            crate::image::raster_context(*doc,w,h,*pol),crate::colour_model::from_doc(doc.view(),b@),old(sink).shape(),
            old(sink).pixels(),final(sink).pixels(),raster::count(crate::image::raster_context(*doc,w,h,*pol)),0,
            pol.palette_index==crate::policy::PaletteIndex::Black),
        final(ev).r1==old(ev).r1,final(ev).r4==old(ev).r4,
        *pol==STRICT && result.is_ok() ==> final(ev).view()==old(ev).view(),
        match crate::image::inflate_error(old(src).concat(),crate::layout_model::raw(doc.ihdr.interlace,crate::layout_model::bits(doc.ihdr.view()),w as nat,h as nat),*pol) {
            Some(e)=>result==Err(e),None=>true},
        raster::data(old(src).concat(),crate::image::raster_context(*doc,w,h,*pol),*pol)==Some(result),
        result.is_ok() ==> raster::completed(
            raster::inflated(old(src).concat(),crate::image::raster_context(*doc,w,h,*pol),*pol).out,
            final(raw)@.take(raster::raw(crate::image::raster_context(*doc,w,h,*pol)) as int),
            crate::image::raster_context(*doc,w,h,*pol),raster::count(crate::image::raster_context(*doc,w,h,*pol))),
{
    hide(Doc::wf);hide(inflate_verus::model::Inflate);
    let ghost z=src.concat();
    proof {activity.record(crate::frame_activity::Site::Decode);}
    let result=crate::image::decode_image_work(doc,b,src,raw,w,h,pol,ev,sink,work);
    proof {
        if *pol==STRICT && result.is_ok() {
            crate::still_recovery::reject_inert(raster::inflated(z,crate::image::raster_context(*doc,w,h,*pol),*pol).out,
                crate::image::raster_context(*doc,w,h,*pol));
        }
    }
    result
}

/// Expose only the complete normalization equation to the combined frame query.
// Milestone 1 (paint instrumentation): `normalize_reused` is the reuse path's
// only paint loop. It charges one core step per canvas pixel (`N =
// canvas.len()/4`) — THEOREMS.md:68's per-iteration count for the `zero_alpha`
// pass — and nothing when `blend` is false (no loop runs). The charge is taken
// into a SEPARATE (parallel) `work` from the M0 per-call postcondition counter;
// Milestone 2 forwards it. `charge == loop count` is the ensures below.
fn normalize_reused(canvas: &mut [u8],blend: bool,work: &mut crate::work::Work)
    requires old(canvas).len()<=crate::alloc_guard::MAX_BYTES,
    ensures final(canvas).len()==old(canvas).len(),
        final(canvas)@==if blend {composite::zero_alpha(old(canvas)@)}else{old(canvas)@},
        final(work).core_steps@==old(work).core_steps@+(if blend {old(canvas)@.len()/4}else{0nat}),
        final(work).seg_steps@==old(work).seg_steps@,
{if blend {zero_alpha_rgb(canvas,work);}}

fn zero_alpha_rgb(canvas: &mut [u8],work: &mut crate::work::Work)
    requires old(canvas).len()<=crate::alloc_guard::MAX_BYTES,
    ensures final(canvas)@==composite::zero_alpha(old(canvas)@),
        forall|p: nat| 4*p+4<=old(canvas).len() ==> #[trigger] final(canvas)@.subrange((4*p) as int,(4*p+4) as int)
            ==composite::over(old(canvas)@.subrange((4*p) as int,(4*p+4) as int),seq![0u8,0u8,0u8,0u8]),
        // Milestone 1: one core step per pixel iteration; the loop runs exactly
        // `canvas.len()/4` times (i steps by 4 from 0 to canvas.len()).
        final(work).core_steps@==old(work).core_steps@+old(canvas)@.len()/4,
        final(work).seg_steps@==old(work).seg_steps@,
{
    proof {crate::limits::caps_ok();}
    let ghost before=canvas@;
    let ghost core0=work.core_steps@;
    let n=canvas.len();let mut i=0usize;
    while i+3<n
        invariant i<=n,i%4==0,canvas.len()==n,n<=crate::alloc_guard::MAX_BYTES,before.len()==n,
            work.core_steps@==core0+(i as nat)/4,work.seg_steps@==old(work).seg_steps@,
            forall|j: int| 0<=j<n ==> #[trigger] canvas[j]
                ==if j<i && j%4<3 && before[4*(j/4)+3]==0 {0u8}else{before[j]},
        decreases n-i,
    {
        let ghost prior=canvas@;
        work.core(1);
        proof { assert((i as nat+4)/4==(i as nat)/4+1) by (nonlinear_arith) requires (i as nat)%4==0; }
        if canvas[i+3]==0 {canvas[i]=0;canvas[i+1]=0;canvas[i+2]=0;}
        proof {
            assert forall|j: int| 0<=j<n implies #[trigger] canvas[j]
                ==if j<i+4 && j%4<3 && before[4*(j/4)+3]==0 {0u8}else{before[j]} by {
                if i<=j<i+4 {composite::pixel_block(i as nat,j);}
            }
        }
        i+=4;
    }
    proof {
        // The loop stopped at the first multiple of 4 in [n-3, n], so i/4 == n/4
        // (floor): exactly one iteration per pixel was charged.
        assert((i as nat)/4==(n as nat)/4) by (nonlinear_arith)
            requires (i as nat)%4==0,i<=n,i+3>=n;
        assert forall|j: int| 0<=j<n implies canvas@[j]==composite::zero_alpha(before)[j] by {
            if j>=i {composite::pixel_block(i as nat,j);}
        }
        assert(canvas@=~=composite::zero_alpha(before));
        assert forall|p: nat| 4*p+4<=before.len() implies #[trigger] canvas@.subrange((4*p) as int,(4*p+4) as int)
            ==composite::over(before.subrange((4*p) as int,(4*p+4) as int),seq![0u8,0u8,0u8,0u8]) by {
            composite::zero_alpha_pixel(before,p);
        }
    }
}

/// Convert native cached geometry without importing iterator state into the model.
spec fn previous_regions(previous: crate::frame_state::Previous) -> Option<(composite::Rect,u8)> {
    match previous {Some(((x,y,w,h),op))=>Some((composite::rect(x,y,w,h),op)),None=>None}
}

proof fn rectangle_row(cw: nat,x: nat,y: nat,w: nat,h: nat,row: nat,n: nat)
    requires cw>=1,x+w<=cw,row<h,4*(y+h)*cw<=n<=crate::alloc_guard::MAX_BYTES,
    ensures (y+row)*cw+x<=usize::MAX,4*((y+row)*cw+x)+4*w<=n,
{
    crate::limits::caps_ok();
    assert((y+row)*cw+x+w<=(y+row+1)*cw) by (nonlinear_arith) requires x+w<=cw;
    assert((y+row+1)*cw<=(y+h)*cw) by (nonlinear_arith) requires row<h,cw>=1;
    assert(4*((y+row)*cw+x)+4*w<=4*(y+h)*cw) by (nonlinear_arith)
        requires (y+row)*cw+x+w<=(y+row+1)*cw,(y+row+1)*cw<=(y+h)*cw;
}

// Milestone 1: the per-rectangle paint cost `h + 4*w*h` (one outer row iteration
// plus 4 bytes per pixel). Kept as a named spec so callers that only compose
// several rectangle charges (dispose_and_save) can `hide` it and reason with
// opaque terms, avoiding the nonlinear `4*w*h` product in their query; the leaf
// primitives keep it transparent to discharge it against the loop count.
pub open spec fn rect_cost(w: nat, h: nat) -> nat { h + 4*w*h }

/// Clear precisely the preceding frame's rectangle, including all RGBA channels.
// Milestone 1: charge `h + 4*w*h` core steps — one per outer row iteration plus
// `4*w` per row for the `zero_all` fill of that row's rectangle bytes
// (THEOREMS.md:68: a fill of k elements adds k). `charge == loop count` is the
// work ensures. The charge lands in the caller's (parallel) `work`.
#[verifier::spinoff_prover]
fn clear_rect(canvas: &mut [u8],cw: u32,x: u32,y: u32,w: u32,h: u32,work: &mut crate::work::Work)
    requires cw>=1,x as int+w as int<=cw,y as int+h as int<=u32::MAX,
        4*(y as int+h as int)*(cw as int)<=old(canvas).len()<=crate::alloc_guard::MAX_BYTES,
    ensures final(canvas)@==composite::clear_rect(old(canvas)@,cw as nat,composite::rect(x,y,w,h)),
        final(work).core_steps@==old(work).core_steps@+rect_cost(w as nat,h as nat),
        final(work).seg_steps@==old(work).seg_steps@,
{
    proof {crate::limits::caps_ok();}
    let ghost before=canvas@;
    let ghost core0=work.core_steps@;
    let ghost r=composite::rect(x,y,w,h);
    let n=canvas.len();let mut row=0u32;
    proof {assert(canvas@=~=composite::clear_rows(before,cw as nat,r,0));}
    while row<h
        invariant row<=h,canvas.len()==n,cw>=1,x as int+w as int<=cw,y as int+h as int<=u32::MAX,
            4*(y as int+h as int)*(cw as int)<=n<=crate::alloc_guard::MAX_BYTES,
            before.len()==n,r==composite::rect(x,y,w,h),
            work.core_steps@==core0+(row as nat)+4*(w as nat)*(row as nat),
            work.seg_steps@==old(work).seg_steps@,
            canvas@==composite::clear_rows(before,cw as nat,r,row as nat),
        decreases h-row,
    {
        proof {rectangle_row(cw as nat,x as nat,y as nat,w as nat,h as nat,row as nat,n as nat);}
        let o=4*((y+row) as usize*cw as usize+x as usize);
        let bytes=4*(w as usize);
        let ghost prior=canvas@;
        work.core(1);
        proof { assert(4*(w as nat)*(row as nat+1)==4*(w as nat)*(row as nat)+4*(w as nat)) by (nonlinear_arith); }
        // zero_all charges `bytes` (= 4*w) core steps from its own loop body, so
        // the per-row charge (1 outer + 4*w fill) is machine-tied to iterations.
        zero_all(&mut canvas[o..o+bytes],work);
        proof {composite::clear_row_finished(before,prior,canvas@,cw as nat,r,row as nat);}
        row+=1;
    }
}

/// Copy only rectangle bytes. The access lemma is checked at the actual
/// source load: restore never reads Saved outside the matching rectangle.
// Milestone 1: charge `h + 4*w*h` core steps — one per outer row iteration plus
// one per inner byte copied (`4*w` per row). `charge == loop count` is the work
// ensures; the charge lands in the caller's (parallel) `work`.
fn copy_rect(canvas: &mut [u8],source: &[u8],cw: u32,x: u32,y: u32,w: u32,h: u32,work: &mut crate::work::Work)
    requires cw>=1,x as int+w as int<=cw,y as int+h as int<=u32::MAX,
        source.len()==old(canvas).len(),
        4*(y as int+h as int)*(cw as int)<=old(canvas).len()<=crate::alloc_guard::MAX_BYTES,
    ensures final(canvas)@==composite::copy_rect(old(canvas)@,source@,cw as nat,composite::rect(x,y,w,h)),
        final(work).core_steps@==old(work).core_steps@+rect_cost(w as nat,h as nat),
        final(work).seg_steps@==old(work).seg_steps@,
{
    proof {crate::limits::caps_ok();}
    let ghost before=canvas@;
    let ghost core0=work.core_steps@;
    let ghost r=composite::rect(x,y,w,h);
    let n=canvas.len();let mut row=0u32;
    proof {assert(canvas@=~=composite::copy_rows(before,source@,cw as nat,r,0));}
    while row<h
        invariant row<=h,canvas.len()==n,source.len()==n,
            cw>=1,x as int+w as int<=cw,y as int+h as int<=u32::MAX,
            4*(y as int+h as int)*(cw as int)<=n<=crate::alloc_guard::MAX_BYTES,
            before.len()==n,r==composite::rect(x,y,w,h),
            work.core_steps@==core0+(row as nat)+4*(w as nat)*(row as nat),
            work.seg_steps@==old(work).seg_steps@,
            canvas@==composite::copy_rows(before,source@,cw as nat,r,row as nat),
        decreases h-row,
    {
        proof {rectangle_row(cw as nat,x as nat,y as nat,w as nat,h as nat,row as nat,n as nat);}
        let o=4*((y+row) as usize*cw as usize+x as usize);
        let bytes=4*w as usize;
        work.core(1);
        let ghost core_at_row=work.core_steps@;
        let mut col=0usize;
        while col<bytes
            invariant col<=bytes,bytes==4*w,o==composite::row_base(cw as nat,r,row as nat),
                row<h,row<=h,cw>=1,x as int+w as int<=cw,r==composite::rect(x,y,w,h),
                canvas.len()==n,source.len()==n,before.len()==n,o+bytes<=n,
                work.core_steps@==core_at_row+(col as nat),work.seg_steps@==old(work).seg_steps@,
                forall|j: int| 0<=j<n ==> #[trigger] canvas[j]
                    == if composite::inside_rows(cw as nat,r,row as nat,j) || o<=j<o+col
                        {source@[j]}else{before[j]},
            decreases bytes-col,
        {
            proof {
                composite::rectangle_access(cw as nat,r,row as nat,col as nat);
                assert(composite::inside(cw as nat,r,(o+col) as int));
            }
            work.core(1);
            canvas[o+col]=source[o+col];
            col+=1;
        }
        proof { assert(4*(w as nat)*(row as nat+1)==4*(w as nat)*(row as nat)+4*(w as nat)) by (nonlinear_arith); }
        proof {composite::copy_row_finished(before,source@,canvas@,cw as nat,r,row as nat);}
        row+=1;
    }
}

} // verus!

// ------------------------------------------------------------------ P17 ICC

verus! {

/// Bind the measuring pass to exactly the supplied iCCP stream.
fn measure_profile(bytes: &[u8],ring: &mut [u8]) -> (r: Result<usize,Error>)
    requires bytes.len()<=inflate_verus::limits::SEGMENT_BYTES_MAX,old(ring).len()==WINDOW_MAX,
    ensures final(ring).len()==WINDOW_MAX,
        match r {
            Ok(n)=>n<=MAX_ICC && crate::icc_model::measured(bytes@).status==inflate_verus::model::InflateStatus::Done
                && n==crate::icc_model::measured(bytes@).out.len(),
            Err(e)=>crate::icc_model::data(bytes@)==crate::icc_model::Outcome::Error(e),
        },
{
    hide(inflate_verus::model::Inflate);
    let parts: [&[u8];1]=[bytes];
    proof {
        assert(inflate_verus::segments::parts_prefix(parts@,0)==Seq::<u8>::empty());
        assert(inflate_verus::segments::parts_prefix(parts@,1)==bytes@);
    }
    let mut src=match SegmentSlices::new(&parts) {
        Some(s)=>s,None=>{assert(false);return Err(Error::TruncatedZlib);},
    };
    let result=inflate_zlib_measure(&mut src,ring,MAX_ICC,InflateOptions::STRICT);
    match result.status {
        Status::Done=>{
            proof {crate::limits::caps_ok();}
            Ok(result.produced as usize)
        },
        Status::Full=>Err(Error::IccProfileTooLarge),
        Status::Err(e)=>{
            proof {
                if let inflate_verus::model::InflateStatus::Error(f)=crate::icc_model::measured(bytes@).status {
                    crate::icc_model::fault_agrees(e,f);
                }
            }
            Err(Error::from_inflate(e))
        },
    }
}

/// A successful measurement makes the exact-sized second pass infallible.
fn write_profile(bytes: &[u8],out: &mut [u8]) -> (r: Result<(),Error>)
    requires bytes.len()<=inflate_verus::limits::SEGMENT_BYTES_MAX,
        crate::icc_model::measured(bytes@).status==inflate_verus::model::InflateStatus::Done,
        old(out).len()==crate::icc_model::measured(bytes@).out.len(),old(out).len()<=MAX_ICC,
    ensures r==Ok(()),final(out)@==crate::icc_model::measured(bytes@).out,
{
    hide(inflate_verus::model::Inflate);
    proof {inflate_verus::limit_mono::lemma_limit_mono(bytes@,MAX_ICC as nat,out.len() as nat,true,false);}
    let parts: [&[u8];1]=[bytes];
    proof {
        assert(inflate_verus::segments::parts_prefix(parts@,0)==Seq::<u8>::empty());
        assert(inflate_verus::segments::parts_prefix(parts@,1)==bytes@);
    }
    let mut src=match SegmentSlices::new(&parts) {
        Some(s)=>s,None=>{assert(false);return Err(Error::TruncatedZlib);},
    };
    let result=inflate_zlib_into(&mut src,out,InflateOptions::STRICT);
    match result.status {
        Status::Done=>Ok(()),
        Status::Full=>Err(Error::IccProfileTooLarge),
        Status::Err(e)=>Err(Error::from_inflate(e)),
    }
}

fn icc_impl(b: &[u8], trace: &mut Trace) -> (r: Result<Option<Vec<u8>>, TryError>)
    requires old(trace).wf(),old(trace).n==0,
    ensures final(trace).wf(),crate::icc_model::complete(b@,crate::icc_model::result_view(r),final(trace).log_view()),
{
    hide(inflate_verus::model::Inflate);
    hide(crate::document_model::MW_p);
    proof {crate::limits::caps_ok();}
    let mut ev = Events {r1:false,r3:false,r4:false};
    let (bytes,m)={
        let prepared=prepare_icc(b,&mut ev,trace);
        proof {crate::icc_model::prefix_exit(b@,prepared_icc_view(prepared),ev.view(),trace.log_view());}
        let (doc,mut ring)=match prepared {Err(e)=>return Err(e),Ok(None)=>return Ok(None),Ok(Some(ready))=>ready};
        proof {crate::limits::caps_ok();crate::icc_model::short_log(trace.log_view());}
        let (o,n)=match doc.iccp {Some(r)=>r,None=>return Ok(None)};
        let bytes=&b[o..o+n];
        let m=match measure_profile(bytes,&mut ring) {Ok(n)=>n,Err(e)=>return Err(TryError::Format(e))};
        proof {
            assert(crate::icc_model::MI(b@)==crate::icc_model::Outcome::Profile(crate::icc_model::measured(bytes@).out));
            assert(crate::icc_model::requests(b@)==seq![(AllocSite::IccWindow,WINDOW_MAX as nat),(AllocSite::Icc,m as nat)]);
        }
        (bytes,m)
    }; // The measuring Window leaves scope before the profile reservation.
    let reserved=reserve_icc(m,trace);
    proof {crate::icc_model::short_log(trace.log_view());}
    let mut prof=match reserved {Ok(v)=>v,Err(e)=>return Err(e)};
    let written=write_profile(bytes,&mut prof);
    proof {
        assert(crate::alloc_guard::all_ok(trace.log_view()));
        assert(crate::alloc_guard::req_of_log(trace.log_view())==crate::icc_model::requests(b@));
    }
    match written {Ok(())=>Ok(Some(prof)),Err(e)=>Err(TryError::Format(e))}
}

/// `icc_profile` (P17, Strict): `Ok(None)` without iCCP, otherwise the profile
/// inflated with limit `MAX_ICC`. A damaged profile is an error of this call
/// only; no pixel entry point inflates it.
pub fn try_icc_profile(b: &[u8]) -> (r: Result<Option<Vec<u8>>, TryError>)
    ensures !matches!(r,Err(TryError::OutOfMemory(_))) ==> crate::icc_model::eq(crate::icc_model::result_view(r),crate::icc_model::MI(b@)),
        crate::icc_model::icc_eq(b@,crate::icc_model::result_view(r)),
        crate::still_equivalence::oom_member(crate::icc_model::Req_icc(b@),r),
        crate::icc_model::oom_walk(b@,crate::icc_model::result_view(r)),
        crate::icc_model::profile_oom(b@,crate::icc_model::result_view(r)),
{
    let (result,log)=try_icc_profile_logged(b);
    proof {crate::still_equivalence::failure_member(crate::icc_model::Req_icc(b@),result,log@.view());}
    result
}

/// The public ICC entry and the owned sealed log it actually used.
pub fn try_icc_profile_logged(b: &[u8]) -> (r: (Result<Option<Vec<u8>>,TryError>,Tracked<AllocLog>))
    ensures crate::icc_model::complete(b@,crate::icc_model::result_view(r.0),r.1@.view()),
        crate::icc_model::G(b@,crate::icc_model::result_view(r.0),r.1@.view()),
        crate::icc_model::Prog(b@,crate::icc_model::result_view(r.0),r.1@.view()),
        crate::alloc_guard::sites::log_tied(r.0,r.1@.view()),
        crate::still_equivalence::oom_member(crate::icc_model::Req_icc(b@),r.0),
{
    let mut trace=Trace::new();
    let result=icc_impl(b,&mut trace);
    let log=trace.into_log();
    proof {crate::icc_model::allocation_complete(b@,crate::icc_model::result_view(result),log@.view());}
    (result,log)
}

} // verus!

/// Test-only: `try_icc_profile` with its request trace.
#[cfg(feature = "test-records")]
#[doc(hidden)]
pub fn try_icc_profile_traced(b: &[u8]) -> (Result<Option<Vec<u8>>, TryError>, ([(AllocSite, usize); 3], usize)) {
    let mut trace = Trace::new();
    let r = icc_impl(b, &mut trace);
    (r, trace.list())
}
