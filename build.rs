use std::{collections::{BTreeMap,BTreeSet},env,fs,path::PathBuf,process::Command};
mod build_manifest;
fn main() {
    build_manifest::embed(&PathBuf::from(env::var_os("OUT_DIR").unwrap()));
    // Compile Windows resource file with icon (MSVC only, windres not available in GNU toolchain)
    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
        let res_file = out_dir.join("resources.res");
        let rc_path = PathBuf::from("resources.rc");
        let status = Command::new("rc.exe")
            .args(["/fo", res_file.to_str().unwrap(), rc_path.to_str().unwrap()])
            .status()
            .expect("Failed to run rc.exe");
        assert!(status.success(), "rc.exe failed");
        println!("cargo:rustc-link-arg={}", res_file.display());
        println!("cargo:rerun-if-changed=resources.rc");
        println!("cargo:rerun-if-changed=rustwalls.ico");
    }
    if env::var("CARGO_CFG_TARGET_ENV").as_deref()!=Ok("gnu"){return}
    // The self-contained GNU Rust toolchain ships LLD but only a subset of SDK import libraries.
    // Generate the remaining import metadata from our Windows ABI declarations.
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sysroot=Command::new(env::var_os("RUSTC").unwrap()).args(["--print","sysroot"]).output().unwrap();
    let root=PathBuf::from(String::from_utf8(sysroot.stdout).unwrap().trim());
    let host=env::var("HOST").unwrap();
    let linker=root.join("lib/rustlib").join(&host).join("bin/rust-lld.exe");
    let mut libs=BTreeMap::<String,BTreeSet<String>>::new();
    for entry in fs::read_dir("src").unwrap().flatten(){
        let path=entry.path();
        if path.extension().is_none_or(|s|s!="rs"){continue}
        println!("cargo:rerun-if-changed={}",path.display());
        let source=fs::read_to_string(path).unwrap();
        for block in source.split("#[link(").skip(1){
            let dll=block.split('"').nth(1).unwrap();
            let body=block.split_once('{').unwrap().1.split_once('}').unwrap().0;
            for decl in body.split("fn ").skip(1){
                let name=decl.split('(').next().unwrap().trim();
                libs.entry(dll.into()).or_default().insert(name.into());
            }
        }
    }
    for (dll,names) in libs{
        let supplied=root.join("lib/rustlib").join(&host).join("lib/self-contained").join(format!("lib{dll}.a")); if supplied.exists(){fs::copy(supplied,out.join(format!("lib{dll}.a"))).unwrap();continue} let def=out.join(format!("{dll}.def"));
        fs::write(&def,format!("LIBRARY {dll}.dll\nEXPORTS\n{}\n",names.into_iter().collect::<Vec<_>>().join("\n"))).unwrap();
        let result=Command::new(&linker).args(["-flavor","link","/lib","/machine:x64"]).arg(format!("/def:{}",def.display())).arg(format!("/out:{}",out.join(format!("lib{dll}.a")).display())).status().unwrap();
        assert!(result.success(),"Unable to generate {dll} import library");
    }
    println!("cargo:rustc-link-search=native={}",out.display());
}

