#![cfg(feature = "idl")]

use star_frame::prelude::*;

#[test]
fn generate_idl() {
    let idl = carwash::CarWashProgram::program_to_idl().unwrap();
    let codama_idl: ProgramNode = idl.try_into().unwrap();
    let json = codama_idl.to_json_pretty().unwrap();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/idl.json"), &json).unwrap();
    println!("IDL written to idl.json ({} bytes)", json.len());
}
