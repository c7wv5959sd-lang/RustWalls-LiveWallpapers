use super::*;
#[test] fn fit_and_fill_center_on_portrait_monitor() {
    let monitor=Rect{l:-1080,t:0,r:0,b:1920};
    let fit=picture::placement((1920,1080),monitor,true);
    let fill=picture::placement((1920,1080),monitor,false);
    assert_eq!((fit.w(),fit.h()),(1080,608));
    assert_eq!((fill.w(),fill.h()),(3413,1920));
    assert_eq!(fit.t,656);
    assert_eq!(fill.l,-2246);
}
#[test] fn local_media_rejects_network_paths(){
    for p in [r"\\server\wallpapers\one.mp4","https://example.invalid/a.png",r"C:\a.mp4:second"]{assert!(local_file(p).is_err());}
}
#[test]
#[ignore="needs a disposable LOCALAPPDATA and RUSTWALLS_FIXTURES with actual media"]
fn native_imports(){
    let dir=std::path::PathBuf::from(std::env::var_os("RUSTWALLS_FIXTURES").expect("fixture directory"));
    std::fs::create_dir_all(files::root()).unwrap();
    unsafe{hr(CoInitializeEx(0,2),"COM").unwrap();
    let runtime=picture::Runtime::new().unwrap();
    for name in ["static.png","static.jpg","poster.bmp","sample.mp4"]{
        let path=dir.join(name).display().to_string();
        files::import(&path).unwrap_or_else(|e|panic!("{name}: {e}"));
        assert!(files::poster(&path).metadata().unwrap().len()>1024);
        assert!(files::entries().contains(&path));
    }
    let bad=dir.join("unsupported.mp4").display().to_string();
    assert!(files::import(&bad).unwrap_err().contains("unsupported codec"));
    drop(runtime);CoUninitialize();}
}

