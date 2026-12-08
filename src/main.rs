#![windows_subsystem = "windows"]
mod controller;
mod desktop;
mod display_fallback;
mod files;
mod media;
mod picture;
mod probe;
mod ui;
mod win;
use win::*;
use std::process::Command;
fn trace(s:&str){if std::env::var_os("RUSTWALLS_TRACE").is_some(){eprintln!("{s}")}}
fn launch(args:&[&str])->R<()>{Command::new(std::env::current_exe().map_err(|e|e.to_string())?).args(args).spawn().map(|_|()).map_err(|e|e.to_string())}
unsafe fn run(args:&[String])->R<()>{
match args.first().map(String::as_str){
Some("--controller")=>controller::run(),
Some("--render") if args.len()==5=>desktop::render(args[1].parse().map_err(|_|"Invalid surface")?,&args[2],args[3]=="fit",args[4].parse().ok().filter(|n|matches!(n,15|30|60)).unwrap_or(30),false).map(|_|()),
Some("--probe-video") if args.len()==2=>{media::validate(&args[1])?;let frames=desktop::render(0,&args[1],true,30,true)?;println!("Presented {frames} frames during 65 seconds.");Ok(())},
Some("--apply-still") if args.len()==2=>{let _runtime=picture::Runtime::new()?;let m=picture::monitors()?.into_iter().next().ok_or("No monitor")?;local_file(&args[1])?;picture::apply(&args[1],&m,false)},
Some("--probe-displays")=>{for m in picture::monitors()?{println!("{} {:?}",m.id,m.rect)}Ok(())},
Some("--validate") if args.len()==2=>media::validate(&args[1]),
None=>ui::run(),_=>Err("Unknown Rustwalls command.".into())}}
fn main(){let args=std::env::args().skip(1).collect::<Vec<_>>();unsafe{SetProcessDpiAwarenessContext(-4);let apartment=if matches!(args.first().map(String::as_str),Some("--render"|"--probe-video"|"--validate")){0}else{2};let result=hr(CoInitializeEx(0,apartment),"Initialize Windows").and_then(|_|{let result=std::fs::create_dir_all(files::root()).map_err(|e|format!("Open settings directory: {e}")).and_then(|_|run(&args));CoUninitialize();result});if let Err(e)=result{eprintln!("{e}");match args.first().map(String::as_str){Some("--render")=>{let _=std::fs::write(files::root().join(format!("error-{}.txt",std::process::id())),&e);},None|Some("--controller")=>error(0,&e),_=>{}}std::process::exit(1)}}}


#[cfg(test)] mod tests;
