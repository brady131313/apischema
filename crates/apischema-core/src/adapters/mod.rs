use crate::HandlerResponseSchemaExtractor;

#[cfg(feature = "axum")]
pub mod axum;

impl HandlerResponseSchemaExtractor for String {
    type Inner = Self;
}
