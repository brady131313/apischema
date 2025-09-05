use schemars::JsonSchema;

pub mod adapters;

pub enum ExtractorKind {
    Query,
    Path,
    Body,
    Response,
}

pub trait HandlerSchemaExtractor {
    type Inner: JsonSchema;
    const KIND: ExtractorKind;
}

pub type SchemaGenerator = fn() -> schemars::Schema;

#[derive(Clone)]
pub struct EndpointMeta {
    pub name: &'static str,
    pub query: Option<SchemaGenerator>,
    pub path: Option<SchemaGenerator>,
    pub body: Option<SchemaGenerator>,
    pub response: SchemaGenerator,
}

inventory::collect!(EndpointMeta);
