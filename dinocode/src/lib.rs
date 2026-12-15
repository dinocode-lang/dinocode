pub use dinocode_compiler::{
    compiler,
    shared,
};
pub mod interpreter;

pub use interpreter::VirtualMachine;
pub use dinocode_macros::dinof;
pub use dinocode_core::init;
