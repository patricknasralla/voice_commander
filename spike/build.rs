// sherpa-onnx-sys copies its .so files next to the binary, but its rpath link-arg doesn't reach us.
fn main() {
    println!("cargo:rustc-link-arg=-Wl,-rpath,$ORIGIN");
}
