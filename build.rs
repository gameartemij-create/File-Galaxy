// The only platform build requirement is the Direct3D compiler shipped with Windows.
use std::{
    env,
    ffi::{CString, c_void},
    fs,
    path::PathBuf,
    ptr::null,
};

#[repr(C)]
struct Blob {
    vtable: *const BlobVtable,
}
#[repr(C)]
struct BlobVtable {
    query: usize,
    retain: usize,
    release: unsafe extern "system" fn(*mut Blob) -> u32,
    data: unsafe extern "system" fn(*mut Blob) -> *const u8,
    len: unsafe extern "system" fn(*mut Blob) -> usize,
}
#[link(name = "d3dcompiler_47", kind = "raw-dylib")]
unsafe extern "system" {
    fn D3DCompile(
        src: *const u8,
        len: usize,
        file: *const u8,
        defines: *const c_void,
        inc: *const c_void,
        entry: *const i8,
        profile: *const i8,
        flags: u32,
        flags2: u32,
        out: *mut *mut Blob,
        error: *mut *mut Blob,
    ) -> i32;
}
unsafe fn contents(blob: *mut Blob) -> Vec<u8> {
    if blob.is_null() {
        return Vec::new();
    }
    unsafe {
        let vt = &*(*blob).vtable;
        let v = std::slice::from_raw_parts((vt.data)(blob), (vt.len)(blob)).to_vec();
        (vt.release)(blob);
        v
    }
}
fn compile(source: &[u8], entry: &str) -> Vec<u8> {
    let profile = if entry.starts_with("vs") {
        c"vs_5_0"
    } else {
        c"ps_5_0"
    };
    let name = CString::new(entry).unwrap();
    let mut code = std::ptr::null_mut();
    let mut log = std::ptr::null_mut();
    unsafe {
        let hr = D3DCompile(
            source.as_ptr(),
            source.len(),
            null(),
            null(),
            null(),
            name.as_ptr(),
            profile.as_ptr(),
            1 << 15,
            0,
            &mut code,
            &mut log,
        );
        let message = contents(log);
        assert!(
            hr >= 0,
            "{entry} failed: {}",
            String::from_utf8_lossy(&message)
        );
        contents(code)
    }
}
fn hash(mut k: u32) -> f32 {
    k = (k ^ (k >> 16)).wrapping_mul(0x7feb352d);
    k = (k ^ (k >> 15)).wrapping_mul(0x846ca68b);
    (k ^ (k >> 16)) as f32 / u32::MAX as f32
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn noise(u: f32, v: f32, n: u32, k: u32) -> f32 {
    let (x, y) = (u * n as f32, v * n as f32);
    let (i, j) = (x as u32, y as u32);
    let s = |t: f32| t * t * (3. - 2. * t);
    let sample = |i: u32, j: u32| hash((i % n) * 1024 + (j % n) + k * 1000000);
    let (a, b) = (s(x.fract()), s(y.fract()));
    mix(
        mix(sample(i, j), sample(i + 1, j), a),
        mix(sample(i, j + 1), sample(i + 1, j + 1), a),
        b,
    )
}
#[path = "src/terrain.rs"]
mod terrain;
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/cosmos.hlsl");
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src/journey.hlsl");
    println!("cargo:rerun-if-changed=src/terrain.rs");
    let mut src = fs::read("src/cosmos.hlsl").unwrap();
    src.extend_from_slice(b"\n");
    src.extend(fs::read("src/journey.hlsl").unwrap());
    for entry in [
        "vsSky",
        "psSky",
        "vsStars",
        "psStars",
        "vsBody",
        "psBody",
        "vsRing",
        "psRing",
        "vsHalo",
        "psHalo",
        "vsOrbit",
        "psOrbit",
        "vsJourney",
    ] {
        fs::write(dir.join(entry), compile(&src, entry)).unwrap();
    }
    // Seamless scalar fields. Neither planet colors nor the sky are images on disk.
    let mut data = Vec::with_capacity(512 * 512 * 4);
    for i in 0..512 * 512 {
        let (u, v) = ((i % 512) as f32 / 512., (i / 512) as f32 / 512.);
        let fbm = |seed: u32| {
            let mut f = 0.;
            let mut w = 0.46;
            for b in 0..7 {
                f += noise(u, v, 8 << b, seed + b) * w;
                w *= 0.55
            }
            ((f - 0.5) * 1.45 + 0.5) * 255.
        };
        data.extend([
            fbm(3) as u8,
            fbm(19) as u8,
            (noise(u, v, 64, 28) * 255.) as u8,
            (hash(i) * 255.) as u8,
        ])
    }
    fs::write(dir.join("noise"), &data).unwrap();
    fs::write(dir.join("terrain"), terrain::generate(&data)).unwrap();
}
