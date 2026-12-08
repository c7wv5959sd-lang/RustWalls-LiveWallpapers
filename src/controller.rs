use crate::{desktop::{self,Surface},files::{self,Live,Settings},picture::{self,Monitor},win::*};
use std::{collections::HashMap,process::Command,sync::atomic::{AtomicIsize,Ordering},os::windows::io::AsRawHandle};
pub const CLASS:&str="RustwallsController";
pub const RELOAD:u32=0x8010;
const COVER:u32=0x8011;const EXITED:u32=0x8012;const TRAY:u32=0x8013;
static TASKBAR:AtomicIsize=AtomicIsize::new(-1);
static HOST:AtomicIsize=AtomicIsize::new(0);
#[repr(C)]struct Icon{size:u32,h:H,id:u32,flags:u32,msg:u32,icon:H,tip:[u16;128],state:u32,mask:u32,info:[u16;256],ver:u32,title:[u16;64],infoflags:u32,guid:Guid,balloon:H}
#[link(name="shell32")]extern "system"{fn Shell_NotifyIconW(m:u32,d:*const Icon)->i32;}
#[link(name="wtsapi32")]extern "system"{fn WTSRegisterSessionNotification(h:H,f:u32)->i32;fn WTSUnRegisterSessionNotification(h:H)->i32;}
#[link(name="kernel32")]extern "system"{fn DuplicateHandle(p:H,src:H,t:H,dst:*mut H,access:u32,inherit:i32,flags:u32)->i32;fn TerminateProcess(p:H,code:u32)->i32;fn WaitForSingleObject(p:H,ms:u32)->u32;fn CreateJobObjectW(a:H,n:*const u16)->H;fn SetInformationJobObject(j:H,c:u32,p:*const u8,n:u32)->i32;fn AssignProcessToJobObject(j:H,p:H)->i32;}
struct Job(H);impl Job{unsafe fn new()->R<Self>{let j=Self(CreateJobObjectW(0,std::ptr::null()));let mut info=[0u64;18];info[2]=0x2000;if j.0==0||SetInformationJobObject(j.0,9,info.as_ptr().cast(),144)==0{return Err(last("Create renderer lifetime group"))}Ok(j)}}
impl Drop for Job{fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
unsafe fn tray(h:H,mode:u32){let mut n:Icon=std::mem::zeroed();n.size=std::mem::size_of::<Icon>() as _;n.h=h;n.id=1;n.flags=7;n.msg=TRAY;n.icon=load_icon();let tip=wide("Rustwalls");n.tip[..tip.len()].copy_from_slice(&tip);Shell_NotifyIconW(mode,&n);}
unsafe extern "system" fn win_event(_:H,event:u32,h:H,obj:i32,child:i32,_:u32,_:u32){if h!=0&&obj==0&&child==0&&(event==3||GetAncestor(h,2)==h){let host=HOST.load(Ordering::Relaxed);if host!=0&& !PENDING.swap(true,Ordering::Relaxed){PostMessageW(host,COVER,0,0);}}}
static PENDING:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
const DISPLAY:Guid=guid(0x6fe69556_704a_47a0_8f24_c28d936fda47);
const POWER:Guid=guid(0x5d3e9a59_e9d5_4b00_a6bd_ff34ff516548);
#[derive(Default)]struct Gates{manual:bool,locked:bool,off:bool,sleep:bool}
struct Worker{handle:H,pid:u32}
impl Drop for Worker{fn drop(&mut self){unsafe{TerminateProcess(self.handle,0);WaitForSingleObject(self.handle,3000);CloseHandle(self.handle);}}}
struct Slot{config:Live,monitor:Monitor,worker:Option<Worker>,surface:Surface}
struct State{h:H,job:Job,prefs:Settings,gates:Gates,slots:HashMap<String,Slot>,configs:Vec<Live>,monitors:Vec<Monitor>,retry:u8}
impl State{unsafe fn load(&mut self)->R<()> {let prefs=Settings::load();if self.prefs.fps!=prefs.fps{for slot in self.slots.values_mut(){slot.worker.take();}}self.prefs=prefs;self.configs=files::live();if self.configs.is_empty(){PostQuitMessage(0);return Ok(())}self.monitors=picture::monitors()?;self.refresh()}
unsafe fn refresh(&mut self)->R<()> {let mut power=[0;12];let battery=self.prefs.battery&&GetSystemPowerStatus(&mut power)!=0&&power[0]==0;
self.slots.retain(|_,s|IsWindow(s.surface.0)!=0&&self.configs.contains(&s.config)&&self.monitors.iter().any(|m|m.id==s.monitor.id&&m.rect==s.monitor.rect));
for cfg in &self.configs{let Some(m)=self.monitors.iter().find(|m|m.id==cfg.id)else{continue};if !self.slots.contains_key(&m.id){let s=Surface::attach(m,&cfg.path,cfg.fit)?;self.slots.insert(m.id.clone(),Slot{config:cfg.clone(),monitor:m.clone(),surface:s,worker:None});}
let slot=self.slots.get_mut(&m.id).unwrap();if self.gates.manual||self.gates.locked||self.gates.off||self.gates.sleep||battery||desktop::covered(m.rect){slot.worker.take();continue}if slot.worker.is_some(){continue}
let mut child=Command::new(std::env::current_exe().map_err(|e|e.to_string())?).args(["--render",&slot.surface.0.to_string(),&cfg.path,if cfg.fit{"fit"}else{"fill"},&self.prefs.fps.to_string()]).spawn().map_err(|e|e.to_string())?;let pid=child.id();let raw=child.as_raw_handle() as H;let mut copy=0;if AssignProcessToJobObject(self.job.0,raw)==0||DuplicateHandle(-1,raw,-1,&mut copy,0,0,2)==0{let why=last("Supervise wallpaper renderer");let _=child.kill();let _=child.wait();return Err(why)}slot.worker=Some(Worker{handle:copy,pid});let hwnd=self.h;std::thread::spawn(move||{let code=child.wait().ok().and_then(|s|s.code()).unwrap_or(1);PostMessageW(hwnd,EXITED,pid as _,code as H);});}
Ok(())}
unsafe fn stop(&mut self)->R<()>{for c in files::live(){c.remove()?}self.slots.clear();PostQuitMessage(0);Ok(())}
unsafe fn recovery(&mut self,result:R<()>){if let Err(e)=result{crate::trace(&e);self.slots.clear();if self.retry<4{self.retry+=1;SetTimer(self.h,1,500*self.retry as u32,0);}else{let result=self.stop();error(0,&format!("{e}\nThe Windows still wallpaper is visible.{}",result.err().unwrap_or_default()));}}}
}
unsafe extern "system" fn proc(h:H,m:u32,w:usize,l:H)->H{
if m as H==TASKBAR.load(Ordering::Relaxed){PostMessageW(h,0x8023,0,0);return 0}if m==TRAY{PostMessageW(h,0x8024,w,l);return 0}if m==0x218&&w==0x8013&&l!=0{let g=&*(l as *const Guid);let len=*((l+16) as *const u32);if len>=4{let v=*((l+20) as *const u32);if *g==DISPLAY{PostMessageW(h,0x8020,v as _,0);}if *g==POWER{PostMessageW(h,COVER,0,0);}}return 1}
if m==0x218{PostMessageW(h,0x8021,w,0);return 1}if m==0x7e{PostMessageW(h,RELOAD,0,0);return 0}if m==0x2b1{PostMessageW(h,0x8022,w,0);return 0}DefWindowProcW(h,m,w,l)}
pub unsafe fn run()->R<()> {let mutex=CreateMutexW(0,0,wide("Local\\Rustwalls.Controller.1").as_ptr());if mutex==0{return Err(last("Start controller"))}if GetLastError()==183{let h=find(CLASS);if h!=0{PostMessageW(h,RELOAD,0,0);}CloseHandle(mutex);return Ok(())}
if files::live().is_empty(){CloseHandle(mutex);return Ok(())}
class(CLASS,proc,0)?;desktop::register()?;let h=window(0x80,CLASS,"Rustwalls controller",0,0,0,0,0,0,0);if h==0{return Err(last("Create controller"))}let mut state=State{h,job:Job::new()?,prefs:Settings::load(),gates:Gates::default(),slots:HashMap::new(),configs:vec![],monitors:vec![],retry:0};HOST.store(h,Ordering::Relaxed);
let taskbar=RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());TASKBAR.store(taskbar as H,Ordering::Relaxed);let hooks=[(3,3),(0x800b,0x800b),(0x8002,0x8003),(0x16,0x17)].map(|(a,b)|SetWinEventHook(a,b,0,win_event,0,0,2));
let display=RegisterPowerSettingNotification(h,&DISPLAY,0);let power=RegisterPowerSettingNotification(h,&POWER,0);let wts=WTSRegisterSessionNotification(h,0);if hooks.contains(&0)||display==0||power==0||wts==0{return Err(last("Register desktop and power notifications"))}
tray(h,0);PostMessageW(h,RELOAD,0,0);let mut m=Msg::default();while GetMessageW(&mut m,0,0,0)>0{if m.hwnd!=h{dispatch(&m);continue}
match m.msg{
RELOAD=>{let r=state.load();state.recovery(r);},COVER=>{PENDING.store(false,Ordering::Relaxed);if state.retry==0{let r=state.refresh();state.recovery(r);}},0x113 if m.w==1=>{KillTimer(h,1);let result=state.load();if result.is_ok(){state.retry=0;}state.recovery(result);},
0x8020|0x8021|0x8022=>{match (m.msg,m.w){(0x8020,v)=>state.gates.off=v==0,(0x8021,4)=>state.gates.sleep=true,(0x8021,7|18)=>{state.gates.sleep=false;PostMessageW(h,RELOAD,0,0);},(0x8022,7)=>state.gates.locked=true,(0x8022,8)=>state.gates.locked=false,_=>{}}let r=state.refresh();state.recovery(r);},
0x8023=>{tray(h,0);state.slots.clear();state.retry=0;PostMessageW(h,RELOAD,0,0);},
EXITED=>{if let Some(id)=state.slots.iter().find(|(_,s)|s.worker.as_ref().is_some_and(|v|v.pid==m.w as u32)).map(|(k,_)|k.clone()){let slot=state.slots.remove(&id).unwrap();if IsWindow(slot.surface.0)==0{PostMessageW(h,RELOAD,0,0);}else{let _=slot.config.remove();drop(slot);let detail=files::root().join(format!("error-{}.txt",m.w));let message=std::fs::read_to_string(&detail).unwrap_or_else(|_|"The video renderer closed unexpectedly.".into());let _=std::fs::remove_file(detail);let result=state.load();state.recovery(result);error(h,&message);}}},
TRAY|0x8024=>{if m.l==0x203{let _=crate::launch(&[]);}else if matches!(m.l,0x205|0x7b){let menu=CreatePopupMenu();for(id,label)in [(1,"Open"),(2,if state.gates.manual{"Resume"}else{"Pause"}),(3,"Stop and Exit")]{AppendMenuW(menu,0,id,wide(label).as_ptr());}let mut p=Point::default();GetCursorPos(&mut p);SetForegroundWindow(h);let cmd=TrackPopupMenu(menu,0x102,p.x,p.y,0,h,0);DestroyMenu(menu);match cmd{1=>{let _=crate::launch(&[]);},2=>{state.gates.manual=!state.gates.manual;let r=state.refresh();state.recovery(r);},3=>{if let Err(e)=state.stop(){error(h,&e)}},_=>{}}}},_=>dispatch(&m)}}
HOST.store(0,Ordering::Relaxed);drop(state);tray(h,2);for hook in hooks{UnhookWinEvent(hook);}WTSUnRegisterSessionNotification(h);UnregisterPowerSettingNotification(display);UnregisterPowerSettingNotification(power);DestroyWindow(h);CloseHandle(mutex);Ok(())}
unsafe fn dispatch(m:&Msg){#[link(name="user32")]extern "system"{fn DispatchMessageW(m:*const Msg)->H;}DispatchMessageW(m);}
pub unsafe fn notify()->R<()>{let h=find(CLASS);if h!=0{PostMessageW(h,RELOAD,0,0);}else if !files::live().is_empty(){crate::launch(&["--controller"])?;}Ok(())}