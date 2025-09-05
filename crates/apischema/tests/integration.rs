#[cfg(feature = "axum")]
mod axum_tests {
    use apischema::{apischema, collect_endpoints, HandlerParamKind};
    use axum::{Json, extract::{Path, Query}};
    use schemars::JsonSchema;

    #[derive(JsonSchema)]
    struct TestQuery {
        name: String,
    }

    #[derive(JsonSchema)]
    struct TestBody {
        value: i32,
    }

    #[derive(JsonSchema)]
    struct TestResponse {
        result: String,
    }

    #[apischema]
    async fn test_handler(
        _path: Path<String>,
        _query: Query<TestQuery>,
        Json(_body): Json<TestBody>,
    ) -> Json<TestResponse> {
        todo!()
    }

    #[apischema]
    fn simple_handler(_path: Path<String>) -> Json<TestResponse> {
        todo!()
    }

    #[test]
    fn test_endpoint_collection() {
        let endpoints = collect_endpoints();
        
        // Find our test endpoints
        let test_handler_meta = endpoints.iter()
            .find(|e| e.name == "test_handler")
            .expect("test_handler endpoint should be collected");
        
        let simple_handler_meta = endpoints.iter()
            .find(|e| e.name == "simple_handler")
            .expect("simple_handler endpoint should be collected");
        
        // Test multi-parameter handler
        assert_eq!(test_handler_meta.params.len(), 3);
        
        // Check parameter names and kinds
        assert_eq!(test_handler_meta.params[0].name, "_path");
        assert!(matches!(test_handler_meta.params[0].kind, HandlerParamKind::Path));
        
        assert_eq!(test_handler_meta.params[1].name, "_query");
        assert!(matches!(test_handler_meta.params[1].kind, HandlerParamKind::Query));
        
        assert_eq!(test_handler_meta.params[2].name, "_body");
        assert!(matches!(test_handler_meta.params[2].kind, HandlerParamKind::Body));
        
        // Test single parameter handler
        assert_eq!(simple_handler_meta.params.len(), 1);
        assert_eq!(simple_handler_meta.params[0].name, "_path");
        assert!(matches!(simple_handler_meta.params[0].kind, HandlerParamKind::Path));
        
        // Test that schema functions work (don't panic when called)
        let _schema = (test_handler_meta.response)();
        let _param_schema = (test_handler_meta.params[0].schema)();
    }
}