use crate::win::*;
use std::{fs,path::{Path,PathBuf},hash::{Hash,Hasher},io::ErrorKind};
pub fn root()->PathBuf {PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(||".".into())).join("Rustwalls")}
pub fn key(s:&str)->String{let mut h=std::collections::hash_map::DefaultHasher::new();s.hash(&mut h);format!("{:016x}",h.finish())}
pub fn atomic(p:&Path,s:&str)->R<()> {let temp=p.with_extension(format!("{}.tmp",std::process::id()));fs::write(&temp,s).map_err(|e|e.to_string())?;unsafe{if MoveFileExW(wide(&temp.to_string_lossy()).as_ptr(),wide(&p.to_string_lossy()).as_ptr(),9)==0{return Err(last("Save settings"))}}Ok(())}
pub fn entries()->Vec<String>{fs::read_to_string(root().join("collection")).unwrap_or_default().lines().map(str::to_owned).collect()}
pub fn video(p:&str)->bool{Path::new(p).extension().is_some_and(|s|s.eq_ignore_ascii_case("mp4"))}
pub fn poster(p:&str)->PathBuf{root().join(format!("preview-{}.bmp",key(p)))}
pub fn import(p:&str)->R<()> {local_file(p)?;let ext=Path::new(p).extension().unwrap_or_default().to_string_lossy().to_ascii_lowercase();if !matches!(ext.as_str(),"bmp"|"jpg"|"jpeg"|"png"|"mp4"){return Err("Choose a JPEG, PNG, BMP or H.264 MP4 file.".into())}if video(p){crate::media::validate(p)?;}unsafe{crate::picture::preview(p)?;}let mut all=entries();if !all.iter().any(|v|v==p){all.push(p.into());atomic(&root().join("collection"),&all.join("\n"))?}Ok(())}
#[derive(Clone,PartialEq,Debug)]pub struct Live{pub id:String,pub path:String,pub fit:bool}
impl Live{pub fn file(&self)->PathBuf{root().join(format!("live-{}.cfg",key(&self.id)))}pub fn save(&self)->R<()>{atomic(&self.file(),&format!("{}\n{}\n{}",self.id,self.path,self.fit))}pub fn remove(&self)->R<()>{match fs::remove_file(self.file()){Ok(())=>Ok(()),Err(e) if e.kind()==ErrorKind::NotFound=>Ok(()),Err(e)=>Err(e.to_string())}}}
pub fn live()->Vec<Live>{fs::read_dir(root()).into_iter().flatten().flatten().filter(|e|e.file_name().to_string_lossy().starts_with("live-")&&e.path().extension().is_some_and(|s|s=="cfg")).filter_map(|e|{let s=fs::read_to_string(e.path()).ok()?;let mut l=s.lines();Some(Live{id:l.next()?.into(),path:l.next()?.into(),fit:l.next()?=="true"})}).collect()}
#[derive(Clone,Copy,PartialEq)]pub struct Settings{pub fps:u32,pub battery:bool,pub startup:bool}
impl Settings{pub fn load()->Self{let s=fs::read_to_string(root().join("settings")).unwrap_or_default();let mut l=s.lines();Self{fps:l.next().and_then(|n|n.parse().ok()).filter(|n|matches!(n,15|30|60)).unwrap_or(30),battery:l.next()==Some("true"),startup:l.next()==Some("true")}}pub fn save(self)->R<()>{atomic(&root().join("settings"),&format!("{}\n{}\n{}",self.fps,self.battery,self.startup))}}

