use crate::{win::*,picture::Monitor};
pub const PROGMAN:&str=if cfg!(feature="fixture-shell"){"RustwallsTestProgman"}else{"Progman"};
pub const ICONS:&str=if cfg!(feature="fixture-shell"){"RustwallsTestIcons"}else{"SHELLDLL_DefView"};
pub const WORKER:&str=if cfg!(feature="fixture-shell"){"RustwallsTestWorker"}else{"WorkerW"};
pub unsafe fn register()->R<()>{class("RustwallsSurface",surface_proc,4)}
#[repr(C)]struct Paint{dc:H,erase:i32,rect:Rect,restore:i32,update:i32,reserved:[u8;32]}
#[repr(C)]struct Bitmap{kind:i32,w:i32,h:i32,stride:i32,planes:u16,bits:u16,data:H}
#[link(name="user32")]extern "system"{fn BeginPaint(h:H,p:*mut Paint)->H;fn EndPaint(h:H,p:*const Paint)->i32;fn SetWindowLongPtrW(h:H,i:i32,v:H)->H;fn GetWindowLongPtrW(h:H,i:i32)->H;}
#[link(name="gdi32")]extern "system"{fn GetObjectW(h:H,n:i32,b:*mut Bitmap)->i32;fn CreateCompatibleDC(d:H)->H;fn DeleteDC(h:H)->i32;fn StretchBlt(d:H,x:i32,y:i32,w:i32,h:i32,src:H,a:i32,b:i32,c:i32,e:i32,op:u32)->i32;fn SetStretchBltMode(d:H,m:i32)->i32;}
struct Poster{bmp:H,fit:bool}
unsafe extern "system" fn surface_proc(hwnd:H,msg:u32,w:usize,l:H)->H{let p=GetWindowLongPtrW(hwnd,-21) as *mut Poster;match msg{
0x84=>-1,0x14=>1,0xf=>{let mut ps=std::mem::zeroed();let dc=BeginPaint(hwnd,&mut ps);let mut r=Rect::default();GetClientRect(hwnd,&mut r);FillRect(dc,&r,4);if let Some(p)=p.as_ref(){let mut b:Bitmap=std::mem::zeroed();if GetObjectW(p.bmp,std::mem::size_of::<Bitmap>() as _,&mut b)!=0{let dest=crate::picture::placement((b.w,b.h),r,p.fit);let src=CreateCompatibleDC(dc);let old=SelectObject(src,p.bmp);SetStretchBltMode(dc,4);StretchBlt(dc,dest.l,dest.t,dest.w(),dest.h(),src,0,0,b.w,b.h,0xcc0020);SelectObject(src,old);DeleteDC(src);}}EndPaint(hwnd,&ps);0},
0x82=>{if !p.is_null(){SetWindowLongPtrW(hwnd,-21,0);let p=Box::from_raw(p);DeleteObject(p.bmp);}DefWindowProcW(hwnd,msg,w,l)},_=>DefWindowProcW(hwnd,msg,w,l)}}
unsafe extern "system" fn locate(hwnd:H,data:H)->i32{if child(hwnd,0,ICONS)!=0{let worker=child(hwnd,0,WORKER);if worker!=0{*(data as *mut H)=worker;return 0}}1}
fn shell()->R<(H,H,bool)>{unsafe{let prog=find(PROGMAN);if prog==0{return Err("Explorer desktop is unavailable.".into())}let mut out=0;SendMessageTimeoutW(prog,0x052c,0xD,0,2,500,&mut out);SendMessageTimeoutW(prog,0x052c,0xD,1,2,500,&mut out);
let icons=child(prog,0,ICONS);if icons!=0&&GetWindowLongW(prog,-20)&0x00200000!=0&&child(prog,0,WORKER)!=0{return Ok((prog,icons,true))}
let mut worker=0;EnumWindows(locate,&mut worker as *mut H as H);if worker==0{return Err("Explorer did not provide a wallpaper layer.".into())}Ok((worker,0,false))}}
pub struct Surface(pub H);
impl Drop for Surface{fn drop(&mut self){unsafe{if IsWindow(self.0)!=0{DestroyWindow(self.0);}}}}
impl Surface{pub unsafe fn attach(m:&Monitor,path:&str,fit:bool)->R<Self>{let (parent,after,layered)=shell()?;let r=m.rect;let mut pt=Point{x:r.l,y:r.t};ScreenToClient(parent,&mut pt);
let h=window(0x20|0x08000000|if layered{0x80000}else{0},"RustwallsSurface","",0x40000000|0x02000000,pt.x,pt.y,r.w(),r.h(),parent,0);if h==0{return Err(last("Attach desktop surface"))}let surface=Self(h);if layered&&SetLayeredWindowAttributes(h,0,255,2)==0{return Err(last("Set wallpaper opacity"))}
let bmp=LoadImageW(0,wide(&crate::files::poster(path).to_string_lossy()).as_ptr(),0,0,0,0x10|0x2000);if bmp!=0{SetWindowLongPtrW(h,-21,Box::into_raw(Box::new(Poster{bmp,fit})) as H);}
if SetWindowPos(h,after,pt.x,pt.y,r.w(),r.h(),0x10|0x40)==0{return Err(last("Position wallpaper"))}Ok(surface)}}
pub unsafe fn covered(r:Rect)->bool{struct Scan{r:Rect,covered:bool}unsafe extern "system" fn inspect(h:H,ctx:H)->i32{if IsWindowVisible(h)==0||IsIconic(h)!=0{return 1}let mut b=Rect::default();GetWindowRect(h,&mut b);let s=&mut *(ctx as *mut Scan);if b.l>=s.r.r||b.r<=s.r.l||b.t>=s.r.b||b.b<=s.r.t{return 1}if matches!(class_name(h).as_str(),"RustwallsTestProgman"|"WorkerW"|"Progman"|"Shell_TrayWnd"|"Shell_SecondaryTrayWnd"){return 1}let mut cloaked=0;DwmGetWindowAttribute(h,14,&mut cloaked,4);if cloaked!=0{return 1}let mut client=Rect::default();GetClientRect(h,&mut client);let mut origin=Point::default();ClientToScreen(h,&mut origin);if origin.x<=s.r.l&&origin.y<=s.r.t&&origin.x+client.w()>=s.r.r&&origin.y+client.h()>=s.r.b{s.covered=true;return 0}1}
let mut scan=Scan{r,covered:false};EnumWindows(inspect,&mut scan as *mut Scan as H);scan.covered}
#[link(name="user32")]extern "system"{fn ClientToScreen(h:H,p:*mut Point)->i32;}
pub unsafe fn render(parent:H,path:&str,fit:bool,fps:u32,probe:bool)->R<u64>{
let mut r=Rect::default();if probe{r.r=1920;r.b=1080}else if IsWindow(parent)==0||GetClientRect(parent,&mut r)==0{return Err("Desktop surface disappeared.".into())}
class("RustwallsVideo",video_proc,0)?;let h=window(0x08000020,"RustwallsVideo","Rustwalls playback test",if probe{0x80000000}else{0x40000000},0,0,r.w(),r.h(),parent,0);if h==0{return Err(last("Create video window"))}let _window=Surface(h);let mut player=crate::media::Player::open(h,path,r,fit)?;
crate::trace("enter playback");let mut metrics=if probe{Some(crate::probe::Probe::new(player.device.0)?)}else{None};let clock=Clock::new()?;let start=std::time::Instant::now();let interval=std::time::Duration::from_secs_f64(1./fps as f64);let mut next=start;let mut m=Msg::default();loop{
while PeekMessageW(&mut m,0,0,0,1)!=0{if m.msg==0x12{return Ok(player.frames)}if m.msg==crate::media::MEDIA_ERROR{return Err(format!("Video decoding failed (event {}, status 0x{:08x}).",m.w,m.l as u32))}TranslateMessage(&m);DispatchMessageW(&m);}
let now=std::time::Instant::now();if now>=next{let old=player.frames;player.tick()?;if old==0&&player.frames>0{crate::trace("first frame");ShowWindow(h,8);}if player.frames==0&&start.elapsed().as_secs()>12{return Err("No video frames arrived within 12 seconds.".into())}if let Some(metrics)=metrics.as_mut(){metrics.sample(start.elapsed().as_secs(),player.frames);}if probe&&start.elapsed().as_secs()>=std::env::var("RUSTWALLS_PROBE_SECONDS").ok().and_then(|s|s.parse().ok()).unwrap_or(65){eprintln!("frames before shutdown: {}",player.frames);return Ok(player.frames)}next+=interval;if next<=now{next=now+interval;}}
clock.wait(next.saturating_duration_since(std::time::Instant::now()))?;}}
unsafe extern "system" fn video_proc(h:H,m:u32,w:usize,l:H)->H{match m{2=>{PostQuitMessage(0);0},0x84=>-1,_=>DefWindowProcW(h,m,w,l)}}
#[link(name="user32")]extern "system"{fn PeekMessageW(m:*mut Msg,h:H,a:u32,b:u32,f:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->H;fn MsgWaitForMultipleObjectsEx(n:u32,p:*const H,ms:u32,mask:u32,f:u32)->u32;}
struct Clock(H);
#[link(name="kernel32")] extern "system" {
    fn CreateWaitableTimerExW(attr:H,name:H,flags:u32,access:u32)->H;
    fn SetWaitableTimer(timer:H,due:*const i64,period:i32,callback:H,arg:H,resume:i32)->i32;
}
impl Clock {
    unsafe fn new()->R<Self> {
        let mut h=CreateWaitableTimerExW(0,0,2,0x100002);
        if h==0 { h=CreateWaitableTimerExW(0,0,0,0x100002); }
        if h==0 {Err(last("Create presentation clock"))} else {Ok(Self(h))}
    }
    unsafe fn wait(&self,delay:std::time::Duration)->R<()> {
        let due=-((delay.as_nanos()/100).max(1) as i64);
        if SetWaitableTimer(self.0,&due,0,0,0,0)==0{return Err(last("Schedule frame"))}
        if MsgWaitForMultipleObjectsEx(1,&self.0,u32::MAX,0x4ff,4)==u32::MAX{return Err(last("Wait for frame"))}
        Ok(())
    }
}
impl Drop for Clock{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}