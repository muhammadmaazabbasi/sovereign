fn main() {
    uniffi::generate_scaffolding("hardware.udl").expect("Building the UDL file failed");
}
