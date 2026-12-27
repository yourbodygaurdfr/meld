use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/meld.rc");
    println!("cargo:rerun-if-changed=assets/meld.ico");
    println!("cargo:rerun-if-changed=assets/meld.manifest");
    println!("cargo:rerun-if-changed=assets/index.html");
    println!("cargo:rerun-if-changed=assets/app.js.gz");
    println!("cargo:rerun-if-changed=assets/app.css.gz");
    println!("cargo:rerun-if-changed=assets/WebView2Loader.dll.gz");

    let target = env::var("TARGET").unwrap_or_default();
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    if target.contains("windows-gnu") {
        println!("cargo:rustc-link-arg=-Wl,--gc-sections");
        let rc_obj = out_dir.join("libmeld_res.a");
        for tool in ["x86_64-w64-mingw32-windres", "windres"] {
            if let Ok(status) = Command::new(tool)
                .current_dir("assets")
                .args(["meld.rc", "-O", "coff", "-o"])
                .arg(&rc_obj)
                .status()
            {
                if status.success() {
                    println!("cargo:rustc-link-arg={}", rc_obj.display());
                    break;
                }
            }
        }
    } else if target.contains("windows-msvc") {
        let res_file = out_dir.join("meld.res");
        if let Ok(status) = Command::new("rc.exe")
            .current_dir("assets")
            .args(["/nologo", "/fo"])
            .arg(&res_file)
            .arg("meld.rc")
            .status()
        {
            if status.success() {
                println!("cargo:rustc-link-arg={}", res_file.display());
            }
        }
    }
}
