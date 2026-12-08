use crate::win::*;
use std::mem::size_of_val;
#[repr(C)]struct Desc{name:[u16;128],vendor:u32,device:u32,subsys:u32,revision:u32,dedicated:usize,system:usize,shared:usize,luid:u64}
#[repr(C)]struct NameInput{physical:u32,index:u32,len:u32,text:*mut u16}
#[link(name="kernel32")]extern "system"{fn GetProcessTimes(h:H,create:*mut u64,exit:*mut u64,kernel:*mut u64,user:*mut u64)->i32;fn K32GetProcessMemoryInfo(h:H,data:*mut u64,bytes:u32)->i32;fn GetActiveProcessorCount(group:u16)->u32;}
struct Engines{adapter:Com,_module:Dll,names:Vec<String>}
unsafe fn detail<I,O>(adapter:H,slot:usize,key:u32,input:&I,out:&mut O)->R<()>{hr(call!(adapter,slot,(u32,usize,*const I,usize,*mut O)->i32,key,size_of_val(input),input,size_of_val(out),out),"Read DXCore statistic")}
impl Engines{
unsafe fn new(luid:u64)->R<Self>{let dll=Dll::load("dxcore.dll")?;let create:unsafe extern "system" fn(*const Guid,*mut H)->i32=dll.function(b"DXCoreCreateAdapterFactory\0")?;let mut f=0;hr(create(&guid(0x78ee5945_c36e_4b13_a669_005dd11c0f06),&mut f),"Open DXCore")?;let f=Com(f);let mut a=0;hr(call!(f.0,4,(*const u64,*const Guid,*mut H)->i32,&luid,&guid(0xa0783366_cfa3_43be_9d79_55b2da97c63c),&mut a),"Select DXCore adapter")?;let adapter=Com(a);let mut count=0u32;detail(a,13,16,&0u32,&mut count)?;let mut names=Vec::new();for index in 0..count.min(64){let mut text=[0u16;256];let input=NameInput{physical:0,index,len:255,text:text.as_mut_ptr()};let mut length=0u32;detail(a,13,17,&input,&mut length)?;names.push(string(text.as_ptr()));}Ok(Self{adapter,_module:dll,names})}
unsafe fn values(&self)->Vec<Option<u64>>{self.names.iter().enumerate().map(|(i,_)|{let mut out=[0u64;2];detail(self.adapter.0,9,5,&[0u32,i as u32,std::process::id()],&mut out).ok()?;(out[1]&255!=0).then_some(out[0])}).collect()}
}
pub struct Probe{adapter:Com,engines:Option<Engines>,baseline:Option<(std::time::Instant,u64,u64,Vec<Option<u64>>)>,next:u64,ram:u64,private:u64,vram:u64,samples:u64}
impl Probe{pub unsafe fn new(device:H)->R<Self>{
let dxgi=query(device,guid(0x54ec77fa_1377_44e6_8c32_88fd5f44c84c))?;let mut a=0;hr(call!(dxgi.0,7,(*mut H)->i32,&mut a),"Get adapter")?;let adapter=Com(a);let mut d:Desc=std::mem::zeroed();hr(call!(a,8,(*mut Desc)->i32,&mut d),"Identify playback GPU")?;println!("Adapter: {}",string(d.name.as_ptr()));
let engines=match Engines::new(d.luid){Ok(e)=>Some(e),Err(e)=>{println!("GPU engine counters unavailable: {e}");None}};
let adapter=query(adapter.0,guid(0x645967a4_1392_4310_a798_8053ce3e93fd))?;
Ok(Self{adapter,engines,baseline:None,next:5,ram:0,private:0,vram:0,samples:0})}
unsafe fn cpu()->u64{let(mut a,mut b,mut k,mut u)=(0,0,0,0);GetProcessTimes(-1,&mut a,&mut b,&mut k,&mut u);k+u}
pub unsafe fn sample(&mut self,elapsed:u64,frames:u64){if elapsed<self.next{return}self.next+=1;
if self.baseline.is_none(){self.baseline=Some((std::time::Instant::now(),Self::cpu(),frames,self.engines.as_ref().map_or(vec![],|e|e.values())));return}
let mut mem=[0u64;12];let bytes=size_of_val(&mem) as u32;mem[0]=bytes as _;let mut budget=[0u64;4];if K32GetProcessMemoryInfo(-1,mem.as_mut_ptr(),bytes)==0||call!(self.adapter.0,14,(u32,u32,*mut u64)->i32,0,0,budget.as_mut_ptr())<0{return}self.ram+=mem[2];self.private+=mem[10];self.vram+=budget[1];self.samples+=1;
if self.samples==60{let (t,c,f,nodes)=self.baseline.as_ref().unwrap();let seconds=t.elapsed().as_secs_f64();let n=GetActiveProcessorCount(0xffff);println!("Sample: {seconds:.3} s, {n} logical CPUs, {} presented frames, {:.2} FPS",frames-f,(frames-f) as f64/seconds);println!("Normalized CPU: {:.3}%",(Self::cpu()-c) as f64/1e5/seconds/n as f64);let divisor=60.*1048576.;println!("Working set: {:.2} MiB; private working set: {:.2} MiB; local GPU memory: {:.2} MiB",self.ram as f64/divisor,self.private as f64/divisor,self.vram as f64/divisor);if let Some(e)=&self.engines{for ((name,start),end) in e.names.iter().zip(nodes).zip(e.values()){if let(Some(a),Some(b))=(start,end){println!("GPU {name}: {:.4}%",b.saturating_sub(*a) as f64/10000./seconds)}else{println!("GPU {name}: unavailable")}}}}}
}

