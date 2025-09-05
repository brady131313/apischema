// Re-export the macro from apischema-macros
pub use apischema_macros::apischema;

// Re-export core functionality
pub use apischema_core::*;

// Re-export inventory for macro usage
#[doc(hidden)]
pub use inventory;

#[doc(hidden)]
pub use schemars;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct HandlerParamDump {
    pub name: &'static str,
    pub kind: HandlerParamKind,
    pub schema: schemars::Schema,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EndpointDump {
    pub name: &'static str,
    pub params: Vec<HandlerParamDump>,
    pub response: schemars::Schema,
}

pub fn collect_endpoints() -> Vec<EndpointDump> {
    let mut endpoints = Vec::new();

    for e in inventory::iter::<EndpointMeta> {
        let params = e
            .params
            .iter()
            .map(|p| HandlerParamDump {
                name: p.name,
                kind: p.kind,
                schema: (p.schema)(),
            })
            .collect();

        let response = (e.response)();

        endpoints.push(EndpointDump {
            name: e.name,
            params,
            response,
        });
    }

    endpoints
}

pub fn dump_endpoints_to_json() -> serde_json::Value {
    let endpoints = collect_endpoints();
    serde_json::to_value(endpoints).unwrap()
}
