use apischema::apischema;
use axum::{
    Json,
    extract::{Path, Query},
};
use schemars::JsonSchema;

fn main() {
    let endpoints = apischema::collect_endpoints();

    for endpoint in endpoints {
        println!("Endpoint: {}\n{:?}", endpoint.name, (endpoint.response)());
    }
}

#[derive(JsonSchema)]
pub struct CustomResponse {
    code: u16,
    message: String,
    items: Vec<String>,
}

#[derive(JsonSchema)]
pub struct QueryParams {
    filter: Option<String>,
    limit: Option<u32>,
}

#[derive(JsonSchema)]
pub enum CustomEnum {
    VariantA,
    VariantB,
    VariantC,
}

#[derive(JsonSchema)]
pub struct Body {
    field1: String,
    field2: i32,
    field3: CustomEnum,
}

#[apischema]
async fn super_custom_name_handler(
    Path(path): Path<String>,
    Query(query): Query<QueryParams>,
    Json(body): Json<Body>,
) -> Json<CustomResponse> {
    todo!()
}
