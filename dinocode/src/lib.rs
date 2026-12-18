pub use dinocode_compiler::{
    compiler,
    shared,
};
pub mod interpreter;

pub use interpreter::VirtualMachine;
pub use dinocode_macros::dinof;

include!(concat!(env!("OUT_DIR"), "/builtins.rs"));

pub fn init() {
    dinocode_core::native::bytecode::set_bytecode(&BYTECODE);
    dinocode_core::init();
}
