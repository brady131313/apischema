use axum::{
    Json,
    extract::{Path, Query},
};
use schemars::JsonSchema;

use crate::{ExtractorKind, HandlerSchemaExtractor};

impl<T: JsonSchema> HandlerSchemaExtractor for Query<T> {
    type Inner = T;

    const KIND: ExtractorKind = ExtractorKind::Query;
}

impl<T: JsonSchema> HandlerSchemaExtractor for Path<T> {
    type Inner = T;

    const KIND: ExtractorKind = ExtractorKind::Path;
}

impl<T: JsonSchema> HandlerSchemaExtractor for Json<T> {
    type Inner = T;

    const KIND: ExtractorKind = ExtractorKind::Body;
}
