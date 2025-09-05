use apischema::apischema;
use axum::{
    Json,
    extract::{Path, Query},
};
use schemars::JsonSchema;

fn main() {
    let endpoints = apischema::collect_endpoints();

    for endpoint in endpoints {
        println!("Endpoint: {}", endpoint.name);
        for param in endpoint.params {
            let schema = (param.schema)();
            println!("  Param: {} ({:?})", param.name, param.kind);
            println!(
                "    Schema: {}",
                serde_json::to_string_pretty(&schema).unwrap()
            );
        }
    }
}

#[derive(JsonSchema)]
pub struct CustomResponse {
    pub code: u16,
    pub message: String,
    pub items: Vec<String>,
}

#[derive(JsonSchema)]
pub struct QueryParams {
    pub filter: Option<String>,
    pub limit: Option<u32>,
}

#[derive(JsonSchema)]
pub enum CustomEnum {
    VariantA,
    VariantB,
    VariantC,
}

#[derive(JsonSchema)]
pub struct Body {
    pub field1: String,
    pub field2: i32,
    pub field3: CustomEnum,
}

#[allow(dead_code)]
#[apischema]
async fn super_custom_name_handler(
    _path: Path<String>,
    _query: Query<QueryParams>,
    Json(_): Json<Body>,
) -> Json<CustomResponse> {
    todo!()
}
