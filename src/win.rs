#![allow(non_snake_case, dead_code)]
use std::{mem,ptr};
pub type H=isize;
pub type R<T>=Result<T,String>;
pub fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
pub unsafe fn string(p:*const u16)->String{if p.is_null(){return String::new()} let mut n=0;while *p.add(n)!=0{n+=1}String::from_utf16_lossy(std::slice::from_raw_parts(p,n))}
pub fn hr(code:i32,action:&str)->R<()> {if code<0{Err(format!("{action} failed (0x{:08X}).",code as u32))}else{Ok(())}}
#[repr(C)] #[derive(Clone,Copy,PartialEq)] pub struct Guid(pub u32,pub u16,pub u16,pub [u8;8]);
pub const fn guid(n:u128)->Guid{Guid((n>>96) as _,(n>>80) as _,(n>>64) as _,(n as u64).to_be_bytes())}
pub const UNKNOWN:Guid=guid(0x00000000_0000_0000_c000_000000000046);
pub struct Com(pub H);
impl Drop for Com{fn drop(&mut self){if self.0!=0{unsafe{crate::trace("release COM");call!(self.0,2,()->u32);crate::trace("released COM");}}}}
macro_rules! call {($obj:expr,$slot:expr,($($arg:ty),*)->$ret:ty $(,$val:expr)*)=>{{
let object=$obj;let table=*(object as *const *const usize);
let f:unsafe extern "system" fn(isize,$($arg),*)->$ret=std::mem::transmute(*table.add($slot));
f(object,$($val),*)}}} pub(crate) use call;
pub unsafe fn com_new(class:Guid,iid:Guid)->R<Com>{let mut p=0;hr(CoCreateInstance(&class,0,5,&iid,&mut p),"Create Windows component")?;Ok(Com(p))}
pub unsafe fn query(p:H,iid:Guid)->R<Com>{let mut q=0;hr(call!(p,0,(*const Guid,*mut H)->i32,&iid,&mut q),"Query interface")?;Ok(Com(q))}
#[repr(C)] #[derive(Copy,Clone,Default,Debug,PartialEq)]pub struct Rect{pub l:i32,pub t:i32,pub r:i32,pub b:i32}
impl Rect{pub fn w(self)->i32{self.r-self.l}pub fn h(self)->i32{self.b-self.t}}
#[repr(C)] #[derive(Default,Copy,Clone)]pub struct Point{pub x:i32,pub y:i32}
#[repr(C)] #[derive(Default)]pub struct Msg{pub hwnd:H,pub msg:u32,pub w:usize,pub l:H,pub time:u32,pub pt:Point,pub private:u32}
pub type Proc=unsafe extern "system" fn(H,u32,usize,H)->H;
#[repr(C)]struct Class{style:u32,proc:Proc,ce:i32,we:i32,instance:H,icon:H,cursor:H,brush:H,menu:*const u16,name:*const u16}
pub unsafe fn load_icon()->H{LoadImageW(GetModuleHandleW(ptr::null()),1 as _,1,0,0,0x8000|0x10)}
pub unsafe fn class(name:&str,proc:Proc,brush:H)->R<()> {let n=wide(name);let c=Class{style:0,proc,ce:0,we:0,instance:GetModuleHandleW(ptr::null()),icon:load_icon(),cursor:LoadCursorW(0,32512 as _),brush,menu:ptr::null(),name:n.as_ptr()};if RegisterClassW(&c)==0{Err(last("Register window"))}else{Ok(())}}
#[allow(clippy::too_many_arguments)]
pub unsafe fn window(ex:u32,cls:&str,title:&str,style:u32,x:i32,y:i32,w:i32,h:i32,parent:H,id:H)->H{CreateWindowExW(ex,wide(cls).as_ptr(),wide(title).as_ptr(),style,x,y,w,h,parent,id,GetModuleHandleW(ptr::null()),0)}
pub fn last(s:&str)->String{format!("{s}: {}",std::io::Error::last_os_error())}
pub unsafe fn find(cls:&str)->H{FindWindowW(wide(cls).as_ptr(),ptr::null())}
pub unsafe fn child(p:H,after:H,cls:&str)->H{FindWindowExW(p,after,wide(cls).as_ptr(),ptr::null())}
pub unsafe fn class_name(h:H)->String{let mut b=[0u16;128];GetClassNameW(h,b.as_mut_ptr(),128);string(b.as_ptr())}
pub unsafe fn error(h:H,s:&str){eprintln!("{s}");MessageBoxW(h,wide(s).as_ptr(),wide("Rustwalls").as_ptr(),0x10);}
pub unsafe fn message_loop(dialog:H){let mut m=Msg::default();while GetMessageW(&mut m,0,0,0)>0{if dialog==0||IsDialogMessageW(dialog,&mut m)==0{TranslateMessage(&m);DispatchMessageW(&m);}}}
pub struct Dll(H);
impl Dll{pub unsafe fn load(name:&str)->R<Self>{let h=LoadLibraryExW(wide(name).as_ptr(),0,0x800);if h==0{Err(last(name))}else{Ok(Self(h))}}pub unsafe fn function<T:Copy>(&self,name:&'static [u8])->R<T>{let p=GetProcAddress(self.0,name.as_ptr());if p==0{Err(last("Load Windows function"))}else{Ok(mem::transmute_copy(&p))}}}
impl Drop for Dll{fn drop(&mut self){unsafe{crate::trace("free DLL");FreeLibrary(self.0);crate::trace("freed DLL");}}}
#[link(name="user32")]extern "system"{
fn RegisterClassW(c:*const Class)->u16;pub fn CreateWindowExW(e:u32,c:*const u16,t:*const u16,s:u32,x:i32,y:i32,w:i32,h:i32,p:H,m:H,i:H,a:H)->H;
pub fn DefWindowProcW(h:H,m:u32,w:usize,l:H)->H;pub fn GetMessageW(m:*mut Msg,h:H,min:u32,max:u32)->i32;fn TranslateMessage(m:*const Msg)->i32;fn DispatchMessageW(m:*const Msg)->H;fn IsDialogMessageW(h:H,m:*mut Msg)->i32;
pub fn ShowWindow(h:H,c:i32)->i32;pub fn DestroyWindow(h:H)->i32;pub fn PostQuitMessage(c:i32);pub fn PostMessageW(h:H,m:u32,w:usize,l:H)->i32;pub fn SendMessageW(h:H,m:u32,w:usize,l:H)->H;
fn MessageBoxW(h:H,s:*const u16,t:*const u16,flags:u32)->i32;pub fn LoadIconW(i:H,id:*const u16)->H;fn LoadCursorW(i:H,id:*const u16)->H;pub fn LoadImageW(i:H,p:*const u16,k:u32,w:i32,h:i32,f:u32)->H;
pub fn SetTimer(h:H,id:usize,ms:u32,f:H)->usize;pub fn KillTimer(h:H,id:usize)->i32;pub fn FindWindowW(c:*const u16,n:*const u16)->H;fn FindWindowExW(p:H,a:H,c:*const u16,n:*const u16)->H;
pub fn EnumWindows(f:unsafe extern "system" fn(H,H)->i32,l:H)->i32;pub fn GetForegroundWindow()->H;pub fn GetClassNameW(h:H,b:*mut u16,n:i32)->i32;pub fn GetWindowRect(h:H,r:*mut Rect)->i32;pub fn GetClientRect(h:H,r:*mut Rect)->i32;pub fn GetAncestor(h:H,f:u32)->H;
pub fn ScreenToClient(h:H,p:*mut Point)->i32;pub fn SetWindowPos(h:H,a:H,x:i32,y:i32,w:i32,b:i32,f:u32)->i32;pub fn IsWindow(h:H)->i32;pub fn IsWindowVisible(h:H)->i32;pub fn IsIconic(h:H)->i32;pub fn SetLayeredWindowAttributes(h:H,c:u32,a:u8,f:u32)->i32;pub fn GetWindowLongW(h:H,i:i32)->i32;
pub fn SendMessageTimeoutW(h:H,m:u32,w:usize,l:H,f:u32,t:u32,r:*mut usize)->H;pub fn SetForegroundWindow(h:H)->i32;pub fn SetFocus(h:H)->H;pub fn GetDlgItem(h:H,id:i32)->H;pub fn SetWindowTextW(h:H,s:*const u16)->i32;
pub fn CreatePopupMenu()->H;pub fn AppendMenuW(h:H,f:u32,id:usize,t:*const u16)->i32;pub fn TrackPopupMenu(h:H,f:u32,x:i32,y:i32,r:i32,p:H,rect:H)->i32;pub fn GetCursorPos(p:*mut Point)->i32;pub fn DestroyMenu(h:H)->i32;pub fn RegisterWindowMessageW(s:*const u16)->u32;
pub fn RegisterPowerSettingNotification(h:H,g:*const Guid,f:u32)->H;pub fn UnregisterPowerSettingNotification(h:H)->i32;
pub fn SetWinEventHook(a:u32,b:u32,m:H,cb:unsafe extern "system" fn(H,u32,H,i32,i32,u32,u32),p:u32,t:u32,f:u32)->H;pub fn UnhookWinEvent(h:H)->i32;
pub fn GetDC(h:H)->H;pub fn ReleaseDC(h:H,d:H)->i32;pub fn SetProcessDpiAwarenessContext(c:H)->i32;pub fn GetDpiForWindow(h:H)->u32;
pub fn InvalidateRect(h:H,r:*const Rect,e:i32)->i32;pub fn FillRect(dc:H,r:*const Rect,b:H)->i32;pub fn DrawTextW(dc:H,s:*const u16,n:i32,r:*mut Rect,f:u32)->i32;pub fn DrawFocusRect(dc:H,r:*const Rect)->i32;
}
#[link(name="kernel32")]extern "system"{pub fn GetModuleHandleW(s:*const u16)->H;fn LoadLibraryExW(s:*const u16,f:H,flags:u32)->H;fn FreeLibrary(h:H)->i32;fn GetProcAddress(h:H,s:*const u8)->H;pub fn GetSystemPowerStatus(s:*mut [u8;12])->i32;pub fn GetDriveTypeW(p:*const u16)->u32;pub fn SetEvent(h:H)->i32;pub fn MoveFileExW(a:*const u16,b:*const u16,flags:u32)->i32;pub fn CreateMutexW(a:H,owner:i32,n:*const u16)->H;pub fn GetLastError()->u32;pub fn CloseHandle(h:H)->i32;}
#[link(name="ole32")]extern "system"{pub fn CoInitializeEx(r:H,f:u32)->i32;pub fn CoUninitialize();pub fn CoCreateInstance(c:*const Guid,o:H,ctx:u32,i:*const Guid,p:*mut H)->i32;pub fn CoTaskMemFree(p:H);}
#[link(name="gdi32")]extern "system"{pub fn DeleteObject(h:H)->i32;pub fn CreateSolidBrush(c:u32)->H;pub fn SetBkColor(d:H,c:u32)->u32;pub fn SetTextColor(d:H,c:u32)->u32;pub fn SetBkMode(d:H,m:i32)->i32;pub fn CreateFontW(h:i32,w:i32,e:i32,o:i32,weight:i32,i:u32,u:u32,s:u32,ch:u32,out:u32,clip:u32,q:u32,p:u32,n:*const u16)->H;pub fn SelectObject(d:H,h:H)->H;}
#[link(name="dwmapi")]extern "system"{pub fn DwmGetWindowAttribute(h:H,a:u32,v:*mut i32,n:u32)->i32;pub fn DwmSetWindowAttribute(h:H,a:u32,v:*const i32,n:u32)->i32;}
pub fn local_file(path:&str)->R<String>{let p=std::path::Path::new(path);let s=path.as_bytes();if s.len()<3 || !s[0].is_ascii_alphabetic() || s[1]!=b':' || !matches!(s[2],b'\\'|b'/') || s[2..].contains(&b':') || path.chars().any(char::is_control){return Err("Choose a file on a local drive.".into())}if unsafe{GetDriveTypeW(wide(&format!("{}:\\",&path[..1])).as_ptr())}==4{return Err("Network drives are unsupported.".into())} if !p.is_file(){return Err(format!("File unavailable: {path}"))}Ok(path.into())}

