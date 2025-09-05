// Re-export the macro from apischema-macros
pub use apischema_macros::apischema;

// Re-export core functionality
pub use apischema_core::*;

// Re-export inventory for macro usage
#[doc(hidden)]
pub use inventory;

#[doc(hidden)]
pub use schemars;

pub fn collect_endpoints() -> Vec<EndpointMeta> {
    inventory::iter::<EndpointMeta>
        .into_iter()
        .cloned()
        .collect()
}
