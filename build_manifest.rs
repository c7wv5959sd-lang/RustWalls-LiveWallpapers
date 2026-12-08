// A single RT_MANIFEST resource in an x64 COFF object. This keeps the GNU
// toolchain build independent of a separately installed resource compiler.
pub fn embed(out: &std::path::Path) {
    let xml = include_bytes!("windows.manifest");
    let mut data = vec![0u8; 88];
    for (offset, id, next) in [(0, 24u32, 0x80000018u32), (24, 1, 0x80000030), (48, 1033, 72)] {
        data[offset+14..offset+16].copy_from_slice(&1u16.to_le_bytes());
        data[offset+16..offset+20].copy_from_slice(&id.to_le_bytes());
        data[offset+20..offset+24].copy_from_slice(&next.to_le_bytes());
    }
    data[72..76].copy_from_slice(&88u32.to_le_bytes());
    data[76..80].copy_from_slice(&(xml.len() as u32).to_le_bytes());
    data.extend_from_slice(xml);
    while data.len()%4!=0 {data.push(0);}
    let reloc=60+data.len() as u32;
    let mut obj=vec![0u8;60];
    obj[..2].copy_from_slice(&0x8664u16.to_le_bytes());
    obj[2..4].copy_from_slice(&1u16.to_le_bytes());
    obj[8..12].copy_from_slice(&(reloc+10).to_le_bytes());
    obj[12..16].copy_from_slice(&1u32.to_le_bytes());
    obj[20..25].copy_from_slice(b".rsrc");
    obj[36..40].copy_from_slice(&(data.len() as u32).to_le_bytes());
    obj[40..44].copy_from_slice(&60u32.to_le_bytes());
    obj[44..48].copy_from_slice(&reloc.to_le_bytes());
    obj[52..54].copy_from_slice(&1u16.to_le_bytes());
    obj[56..60].copy_from_slice(&0x40300040u32.to_le_bytes());
    obj.extend(data);
    obj.extend(72u32.to_le_bytes()); // data RVA
    obj.extend(0u32.to_le_bytes());  // section symbol index
    obj.extend(3u16.to_le_bytes());  // IMAGE_REL_AMD64_ADDR32NB
    obj.extend(b".rsrc\0\0\0");
    obj.extend(0u32.to_le_bytes());
    obj.extend(1u16.to_le_bytes());
    obj.extend([0,0,3,0]);
    obj.extend(4u32.to_le_bytes());
    let path=out.join("wallpaper-manifest.obj");
    std::fs::write(&path,obj).unwrap();
    println!("cargo:rustc-link-arg={}",path.display());
    println!("cargo:rerun-if-changed=windows.manifest");
}

