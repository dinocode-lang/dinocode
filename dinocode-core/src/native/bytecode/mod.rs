pub mod registry;
pub mod types;

pub use registry::{
    KEYS,
    fn_count,
    get_bytecode,
    resolve_fn_id,
    set_bytecode,
};
pub use types::BuiltinBytecode;

