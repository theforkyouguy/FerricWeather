use std::{env,path::PathBuf,process::Command};
fn main(){
    println!("cargo:rerun-if-changed=assets/windows.rc");
    println!("cargo:rerun-if-changed=assets/ferricweather.ico");
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-env-changed=WINDRES_PREPROCESSOR");
    println!("cargo:rerun-if-env-changed=RC");
    if env::var("CARGO_CFG_TARGET_OS").as_deref()!=Ok("windows"){return;}
    let out=PathBuf::from(env::var_os("OUT_DIR").expect("Cargo OUT_DIR"));
    let target=env::var("CARGO_CFG_TARGET_ENV").expect("Windows target ABI");
    let (mut cmd,resource)=if target=="msvc"{
        let res=out.join("ferricweather.res");
        let mut c=Command::new(env::var_os("RC").unwrap_or_else(||"rc.exe".into()));
        c.arg("/nologo").arg("/fo").arg(&res).arg("assets/windows.rc");
        (c,res)
    }else{
        let obj=out.join("ferricweather-resource.o");
        let compiler=env::var_os("WINDRES").unwrap_or_else(||if cfg!(windows){"windres.exe".into()}else{"x86_64-w64-mingw32-windres".into()});
        let mut c=Command::new(compiler);
        if let Some(pre)=env::var_os("WINDRES_PREPROCESSOR"){c.arg("--preprocessor").arg(pre);}
        c.args(["--input-format=rc","--output-format=coff","-i","assets/windows.rc","-o"]).arg(&obj);
        (c,obj)
    };
    assert!(cmd.status().expect("Windows resource compiler (rc.exe or windres) is required").success(),"Windows resource compiler failed");
    println!("cargo:rustc-link-arg-bin=ferric-weather={}",resource.display());
}
