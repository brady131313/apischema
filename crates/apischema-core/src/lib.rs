use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub mod adapters;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum HandlerParamKind {
    Query,
    Path,
    Body,
}

#[derive(Clone)]
pub struct HandlerParam {
    pub name: &'static str,
    pub kind: HandlerParamKind,
    pub schema: SchemaGenerator,
}

pub trait HandlerSchemaExtractor {
    type Inner: JsonSchema;
    const KIND: HandlerParamKind;
}

pub trait HandlerResponseSchemaExtractor {
    type Inner: JsonSchema;
}

pub type SchemaGenerator = fn() -> schemars::Schema;

#[derive(Clone)]
pub struct EndpointMeta {
    pub name: &'static str,
    pub params: &'static [HandlerParam],
    pub response: SchemaGenerator,
}

inventory::collect!(EndpointMeta);
