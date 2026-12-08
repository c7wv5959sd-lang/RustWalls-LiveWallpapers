use crate::{picture::Monitor,win::*};
#[repr(C)]struct Info {size:u32,monitor:Rect,work:Rect,flags:u32,device:[u16;32]}
#[link(name="user32")]extern "system"{
fn EnumDisplayMonitors(dc:H,clip:H,cb:unsafe extern "system" fn(H,H,*const Rect,H)->i32,data:H)->i32;
fn GetMonitorInfoW(m:H,i:*mut Info)->i32;
pub fn SystemParametersInfoW(action:u32,n:u32,p:*mut u16,flags:u32)->i32;
}
pub unsafe fn single()->R<Monitor>{
unsafe extern "system" fn visit(m:H,_:H,_:*const Rect,data:H)->i32{
let mut info:Info=std::mem::zeroed();info.size=std::mem::size_of::<Info>() as _;
if GetMonitorInfoW(m,&mut info)!=0{(*(data as *mut Vec<Monitor>)).push(Monitor{id:format!("screen:{}",string(info.device.as_ptr())),rect:info.monitor});}1}
let mut monitors:Vec<Monitor>=Vec::new();
EnumDisplayMonitors(0,0,visit,&mut monitors as *mut _ as H);
if monitors.len()!=1{return Err("Windows desktop wallpaper service is unavailable. The fallback requires one connected display.".into())}Ok(monitors.remove(0))}
pub unsafe fn apply(m:&Monitor,p:&str)->R<()>{
if single()?.id!=m.id{return Err("The selected display changed.".into())}
if SystemParametersInfoW(20,0,wide(p).as_mut_ptr(),3)==0{return Err(last("Set Windows wallpaper"))}Ok(())}

