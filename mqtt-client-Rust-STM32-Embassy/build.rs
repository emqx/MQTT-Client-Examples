fn main() {
    println!("cargo:rustc-link-arg-bins=--nmagic");
    // The STM32H5 vector table ends on a 4-byte boundary, but the code after it
    // needs 8. Start the code at the next multiple of 8.
    println!("cargo:rustc-link-arg-bins=--defsym=_stext=0x8000250");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");
}
