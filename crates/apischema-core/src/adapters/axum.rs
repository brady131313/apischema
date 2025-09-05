use axum::{
    Json,
    extract::{Path, Query},
};
use schemars::JsonSchema;

use crate::{HandlerParamKind, HandlerResponseSchemaExtractor, HandlerSchemaExtractor};

impl<T: JsonSchema> HandlerSchemaExtractor for Query<T> {
    type Inner = T;

    const KIND: HandlerParamKind = HandlerParamKind::Query;
}

impl<T: JsonSchema> HandlerSchemaExtractor for Path<T> {
    type Inner = T;

    const KIND: HandlerParamKind = HandlerParamKind::Path;
}

impl<T: JsonSchema> HandlerSchemaExtractor for Json<T> {
    type Inner = T;

    const KIND: HandlerParamKind = HandlerParamKind::Body;
}

impl<T: JsonSchema> HandlerResponseSchemaExtractor for Json<T> {
    type Inner = T;
}
