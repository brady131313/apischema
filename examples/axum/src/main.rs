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

#[derive(JsonSchema)]
pub struct OverrideResponse {
    pub success: bool,
    pub data: Vec<String>,
}

#[derive(JsonSchema)]
pub struct OverrideParamSchema {
    pub custom_field: String,
    pub number: u64,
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

#[allow(dead_code)]
#[apischema(name = "custom_endpoint_name")]
async fn handler_with_custom_name(_path: Path<String>) -> Json<CustomResponse> {
    todo!()
}

#[allow(dead_code)]
#[apischema(response_schema = OverrideResponse)]
async fn handler_with_custom_response_schema(_path: Path<String>) -> Json<CustomResponse> {
    todo!()
}

#[allow(dead_code)]
#[apischema(path_schema = OverrideParamSchema)]
async fn handler_with_custom_path_schema(
    _path: Path<String>,
    _query: Query<QueryParams>,
) -> Json<CustomResponse> {
    todo!()
}

#[allow(dead_code)]
#[apischema(query_schema = OverrideParamSchema)]
async fn handler_with_custom_query_schema(
    _path: Path<String>,
    _query: Query<QueryParams>,
) -> Json<CustomResponse> {
    todo!()
}

#[allow(dead_code)]
#[apischema(body_schema = OverrideParamSchema)]
async fn handler_with_custom_body_schema(
    _path: Path<String>,
    Json(_): Json<Body>,
) -> Json<CustomResponse> {
    todo!()
}

#[allow(dead_code)]
#[apischema(
    name = "fully_customized", 
    response_schema = OverrideResponse,
    path_schema = OverrideParamSchema,
    query_schema = OverrideParamSchema,
    body_schema = OverrideParamSchema
)]
async fn handler_with_all_customizations(
    _path: Path<String>,
    _query: Query<QueryParams>,
    Json(_): Json<Body>,
) -> Json<CustomResponse> {
    todo!()
}
