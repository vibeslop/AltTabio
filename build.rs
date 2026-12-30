use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=ALTTABIO_RELEASE");
    if !cfg!(feature = "desktop") || std::env::var("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }
    if std::env::var("CARGO_CFG_TARGET_ENV")? == "msvc"
        && std::env::var("CARGO_CFG_TARGET_FEATURE")?
            .split(',')
            .any(|feature| feature == "crt-static")
    {
        println!("cargo:rustc-link-arg-bin=AltTabio=/NODEFAULTLIB:libucrt.lib");
        println!("cargo:rustc-link-arg-bin=AltTabio=ucrt.lib");
    }
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=app.dev.manifest");
    println!("cargo:rerun-if-changed=assets/icons");
    let development = cfg!(feature = "dev-manifest") || std::env::var("PROFILE")? != "release";
    if std::env::var("TARGET")? == "x86_64-pc-windows-gnullvm" {
        return compile_mingw_resources(development);
    }
    #[cfg(all(windows, feature = "desktop"))]
    {
        #[cfg(target_env = "msvc")]
        compile_resources(development)?;
        #[cfg(not(target_env = "msvc"))]
        embed_resource::compile_for(
            "app.rc",
            ["AltTabio"],
            development.then_some("DEVELOPMENT_BUILD"),
        )
        .manifest_required()?;
    }
    Ok(())
}

#[cfg(all(windows, target_env = "msvc", feature = "desktop"))]
fn compile_resources(development: bool) -> Result<(), Box<dyn Error>> {
    use std::{env, path::PathBuf, process::Command};

    let target = env::var("TARGET")?;
    let output = PathBuf::from(env::var("OUT_DIR")?).join("app.res");
    let overrides = [
        format!("RC_{target}"),
        format!("RC_{}", target.replace('-', "_")),
        "RC".to_owned(),
    ];
    for key in &overrides {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let mut rc = overrides
        .into_iter()
        .find_map(env::var_os)
        .map(Command::new)
        .or_else(|| find_msvc_tools::find(&target, "rc.exe"))
        .unwrap_or_else(|| Command::new("rc.exe"));
    if development {
        rc.args(["/D", "DEVELOPMENT_BUILD"]);
    }
    if !rc.arg("/fo").arg(&output).arg("app.rc").status()?.success() {
        return Err("Failed to compile AltTabio Windows resources".into());
    }
    println!("cargo:rustc-link-arg-bin=AltTabio={}", output.display());
    Ok(())
}

fn compile_mingw_resources(development: bool) -> Result<(), Box<dyn Error>> {
    use std::{env, path::PathBuf, process::Command};

    let output = PathBuf::from(env::var("OUT_DIR")?).join("app.o");
    let mut rc = Command::new("x86_64-w64-mingw32-windres");
    if development {
        rc.args(["-D", "DEVELOPMENT_BUILD"]);
    }
    if !rc
        .args(["-i", "app.rc", "-o"])
        .arg(&output)
        .status()?
        .success()
    {
        return Err("Failed to compile AltTabio Windows resources".into());
    }
    println!("cargo:rustc-link-arg-bin=AltTabio={}", output.display());
    Ok(())
}
