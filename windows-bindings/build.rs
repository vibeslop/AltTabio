use std::env;
use std::error::Error;

#[cfg(not(feature = "generate"))]
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=ALTTABIO_WINDOWS_BINDINGS");
    let source = env::var("ALTTABIO_WINDOWS_BINDINGS")?;
    println!("cargo:rerun-if-changed={source}");
    std::fs::copy(source, format!("{}/bindings.rs", env::var("OUT_DIR")?))?;
    Ok(())
}

#[cfg(feature = "generate")]
fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=bindings.txt");
    let output = format!("{}/bindings.rs", env::var("OUT_DIR")?);
    let warnings =
        windows_bindgen::bindgen(["--out", &output, "--no-allow", "--etc", "bindings.txt"]);
    // The generator reports unused COM methods whose parameter types we did not request.
    for warning in warnings.iter().filter(|w| !w.starts_with("skipping ")) {
        println!("cargo:warning={warning}");
    }
    // windows-core 0.101 moved interface conversion from Type to imp.
    let body = std::fs::read_to_string(&output)?;
    std::fs::write(
        &output,
        body.replace(
            "windows_core::Type::from_abi",
            "windows_core::imp::from_abi",
        ),
    )?;
    Ok(())
}
