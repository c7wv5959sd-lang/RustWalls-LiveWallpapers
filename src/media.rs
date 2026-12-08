use crate::win::*;
use std::{ptr,sync::atomic::{AtomicU32,Ordering}};
type Startup=unsafe extern "system" fn(u32,u32)->i32;
struct Mf{dll:Dll,stop:unsafe extern "system" fn()->i32}
impl Mf{unsafe fn start()->R<Self>{let dll=Dll::load("mfplat.dll")?;let start:Startup=dll.function(b"MFStartup\0")?;let stop=dll.function(b"MFShutdown\0")?;hr(start(0x20070,0),"Start Media Foundation")?;Ok(Self{dll,stop})}}
impl Drop for Mf{fn drop(&mut self){unsafe{crate::trace("MF shutdown");(self.stop)();crate::trace("MF stopped");}}}
unsafe fn stream(m:&Mf,p:&str)->R<Com>{local_file(p)?;let open:unsafe extern "system" fn(u32,u32,u32,*const u16,*mut H)->i32=m.dll.function(b"MFCreateFile\0")?;let mut s=0;hr(open(1,0,0,wide(p).as_ptr(),&mut s),"Open local video")?;Ok(Com(s))}
pub fn validate(p:&str)->R<()> {unsafe{let mf=Mf::start()?;let s=stream(&mf,p)?;let rw=Dll::load("mfreadwrite.dll")?;let create:unsafe extern "system" fn(H,H,*mut H)->i32=rw.function(b"MFCreateSourceReaderFromByteStream\0")?;let mut reader=0;hr(create(s.0,0,&mut reader),"Read MP4 streams")?;let reader=Com(reader);let mut mt=0;hr(call!(reader.0,5,(u32,u32,*mut H)->i32,0xfffffffc,0,&mut mt),"Find video track")?;let mt=Com(mt);let mut subtype=UNKNOWN;hr(call!(mt.0,10,(*const Guid,*mut Guid)->i32,&guid(0xf7e34c9a_42e8_4714_b74b_cb29d72c35e5),&mut subtype),"Read video codec")?;if subtype!=guid(0x34363248_0000_0010_8000_00aa00389b71){return Err("This video uses an unsupported codec. Choose an H.264 MP4.".into())}Ok(())}}
#[repr(C)]struct Notify{vt:&'static NotifyVt,refs:AtomicU32,hwnd:H}
#[repr(C)]struct NotifyVt{query:unsafe extern "system" fn(*mut Notify,*const Guid,*mut H)->i32,add:unsafe extern "system" fn(*mut Notify)->u32,release:unsafe extern "system" fn(*mut Notify)->u32,event:unsafe extern "system" fn(*mut Notify,u32,usize,u32)->i32}
unsafe extern "system" fn qi(p:*mut Notify,i:*const Guid,out:*mut H)->i32{if out.is_null(){return 0x80004003u32 as i32}*out=0;if *i==UNKNOWN||*i==guid(0xfee7c112_e776_42b5_9bbf_0048524e2bd5){add(p);*out=p as H;0}else{0x80004002u32 as i32}}
unsafe extern "system" fn add(p:*mut Notify)->u32{(*p).refs.fetch_add(1,Ordering::Relaxed)+1}
unsafe extern "system" fn release(p:*mut Notify)->u32{let n=(*p).refs.fetch_sub(1,Ordering::AcqRel)-1;if n==0{drop(Box::from_raw(p))}n}
unsafe extern "system" fn event(p:*mut Notify,e:u32,a:usize,b:u32)->i32{match e{1008=>{SetEvent(a as H);},5|1014=>{PostMessageW((*p).hwnd,MEDIA_ERROR,a,b as H);},_=>{}}0}
static VT:NotifyVt=NotifyVt{query:qi,add,release,event};
pub const MEDIA_ERROR:u32=0x800a;
#[repr(C)]struct Mode{w:u32,h:u32,rate:[u32;2],format:u32,scan:u32,scale:u32}
#[repr(C)]struct SwapDesc{mode:Mode,sample:[u32;2],usage:u32,count:u32,hwnd:H,windowed:i32,effect:u32,flags:u32}
#[link(name="oleaut32")]extern "system"{fn SysAllocString(s:*const u16)->*mut u16;fn SysFreeString(s:*mut u16);}
struct Engine(Com);impl Drop for Engine{fn drop(&mut self){unsafe{crate::trace("engine shutdown");call!(self.0.0,42,()->i32);crate::trace("engine stopped");}}}
pub struct Player{engine:Engine,buffer:Com,swap:Com,pub(crate) device:Com,_manager:Com,_stream:Com,_mf:Mf,_d3d:Dll,rect:Rect,fit:bool,pub frames:u64}
impl Player{pub unsafe fn open(hwnd:H,p:&str,rect:Rect,fit:bool)->R<Self>{
crate::trace("let mf");let mf=Mf::start()?;let input=stream(&mf,p)?;let d3d=Dll::load("d3d11.dll")?;let create:unsafe extern "system" fn(H,u32,H,u32,*const u32,u32,u32,*const SwapDesc,*mut H,*mut H,*mut u32,*mut H)->i32=d3d.function(b"D3D11CreateDeviceAndSwapChain\0")?;
crate::trace("let desc");let desc=SwapDesc{mode:Mode{w:rect.w() as _,h:rect.h() as _,rate:[0,1],format:87,scan:0,scale:0},sample:[1,0],usage:32,count:1,hwnd,windowed:1,effect:0,flags:0};let(mut swap,mut device,mut context)=(0,0,0);hr(create(0,1,0,0x820,ptr::null(),0,7,&desc,&mut swap,&mut device,ptr::null_mut(),&mut context),"Create hardware D3D11 video device")?;let(device,swap,context)=(Com(device),Com(swap),Com(context));
crate::trace("let mt");let mt=query(context.0,guid(0x9b7e4e00_342c_4106_a19f_4f2704f689f0))?;call!(mt.0,5,(i32)->i32,1);
crate::trace("let mk:unsafe");let mk:unsafe extern "system" fn(*mut u32,*mut H)->i32=mf.dll.function(b"MFCreateDXGIDeviceManager\0")?;let(mut token,mut mgr)=(0,0);hr(mk(&mut token,&mut mgr),"Create DXGI manager")?;let mgr=Com(mgr);hr(call!(mgr.0,7,(H,u32)->i32,device.0,token),"Bind video device")?;
crate::trace("let alloc:unsafe");let alloc:unsafe extern "system" fn(*mut H,u32)->i32=mf.dll.function(b"MFCreateAttributes\0")?;let mut attrs=0;hr(alloc(&mut attrs,3),"Create media configuration")?;let attrs=Com(attrs);
let cb=Com(Box::into_raw(Box::new(Notify{vt:&VT,refs:AtomicU32::new(1),hwnd})) as H);
for (id,obj) in [(guid(0xc60381b8_83a4_41f8_a3d0_de05076849a9),cb.0),(guid(0x065702da_1094_486d_8617_ee7cc4ee4648),mgr.0)]{hr(call!(attrs.0,27,(*const Guid,H)->i32,&id,obj),"Configure hardware video engine")?}
hr(call!(attrs.0,21,(*const Guid,u32)->i32,&guid(0x5066893c_8cf9_42bc_8b8a_472212e52726),87),"Configure BGRA video output")?;
crate::trace("let factory");let factory=com_new(guid(0xb44392da_499b_446b_a4cb_005fead0e6d5),guid(0x4d645ace_26aa_4688_9be1_df3516990b93))?;let mut e=0;hr(call!(factory.0,3,(u32,H,*mut H)->i32,0,attrs.0,&mut e),"Create Media Engine")?;crate::trace("let engine");let engine=Engine(Com(e));let ex=query(e,guid(0x83015ead_b1e6_40d0_a98a_37145ffe1ad1))?;
hr(call!(e,35,(i32)->i32,1),"Mute video")?;hr(call!(e,31,(i32)->i32,1),"Enable looping")?;let name=SysAllocString(wide("wallpaper.mp4").as_ptr());let result=call!(ex.0,45,(H,*mut u16)->i32,input.0,name);SysFreeString(name);hr(result,"Set local MP4 stream")?;
crate::trace("let mut buffer");let mut buffer=0;hr(call!(swap.0,9,(u32,*const Guid,*mut H)->i32,0,&guid(0x6f15aaf2_d208_4e89_9ab4_489535d34f9c),&mut buffer),"Get GPU back buffer")?;let buffer=Com(buffer);hr(call!(e,32,()->i32),"Start video")?;crate::trace("Ok(Self{engine,buffer");Ok(Self{engine,buffer,swap,device,_manager:mgr,_stream:input,_d3d:d3d,_mf:mf,rect,fit,frames:0})}
pub unsafe fn tick(&mut self)->R<()> {let e=self.engine.0.0;let mut timestamp=0;let ready=call!(e,44,(*mut i64)->i32,&mut timestamp);hr(ready,"Check decoded frame")?;if ready!=0{return Ok(())}let(mut w,mut h)=(0,0);hr(call!(e,41,(*mut u32,*mut u32)->i32,&mut w,&mut h),"Get display aspect ratio")?;if w==0||h==0{return Ok(())}
let dest=self.rect;let sized=crate::picture::placement((w as _,h as _),dest,self.fit);let (src,dst)=if self.fit{([0f32,0.,1.,1.],sized)}else{let x=(sized.w()-dest.w()) as f32/(2.*sized.w() as f32);let y=(sized.h()-dest.h()) as f32/(2.*sized.h() as f32);([x,y,1.-x,1.-y],dest)};
hr(call!(e,43,(H,*const f32,*const Rect,*const u32)->i32,self.buffer.0,src.as_ptr(),&dst,&0xff000000),"Transfer decoded frame")?;
hr(call!(self.swap.0,8,(u32,u32)->i32,0,0),"Present wallpaper")?;self.frames+=1;Ok(())}
}

