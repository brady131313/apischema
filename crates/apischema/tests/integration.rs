#[cfg(feature = "axum")]
#[allow(dead_code)]
mod axum_tests {
    use apischema::{HandlerParamKind, apischema, collect_endpoints};
    use axum::{
        Json,
        extract::{Path, Query},
    };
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
        let test_handler_meta = endpoints
            .iter()
            .find(|e| e.name == "test_handler")
            .expect("test_handler endpoint should be collected");

        let simple_handler_meta = endpoints
            .iter()
            .find(|e| e.name == "simple_handler")
            .expect("simple_handler endpoint should be collected");

        // Test multi-parameter handler
        assert_eq!(test_handler_meta.params.len(), 3);

        // Check parameter names and kinds
        assert_eq!(test_handler_meta.params[0].name, "_path");
        assert!(matches!(
            test_handler_meta.params[0].kind,
            HandlerParamKind::Path
        ));

        assert_eq!(test_handler_meta.params[1].name, "_query");
        assert!(matches!(
            test_handler_meta.params[1].kind,
            HandlerParamKind::Query
        ));

        assert_eq!(test_handler_meta.params[2].name, "_body");
        assert!(matches!(
            test_handler_meta.params[2].kind,
            HandlerParamKind::Body
        ));

        // Test single parameter handler
        assert_eq!(simple_handler_meta.params.len(), 1);
        assert_eq!(simple_handler_meta.params[0].name, "_path");
        assert!(matches!(
            simple_handler_meta.params[0].kind,
            HandlerParamKind::Path
        ));

        // Test that schema functions work (don't panic when called)
        let _schema = (test_handler_meta.response)();
        let _param_schema = (test_handler_meta.params[0].schema)();
    }

    // Configuration tests
    #[derive(JsonSchema)]
    struct CustomResponse {
        success: bool,
        data: Vec<String>,
    }

    #[derive(JsonSchema)]
    struct OverrideSchema {
        custom_field: String,
        number: u64,
    }

    #[apischema(name = "custom_endpoint_name")]
    async fn handler_with_custom_name() -> Json<TestResponse> {
        todo!()
    }

    #[apischema(response_schema = CustomResponse)]
    async fn handler_with_custom_response() -> Json<TestResponse> {
        todo!()
    }

    #[apischema(path_schema = OverrideSchema)]
    async fn handler_with_custom_path_schema(_param: Path<String>) -> Json<TestResponse> {
        todo!()
    }

    #[apischema(query_schema = OverrideSchema)]
    async fn handler_with_custom_query_schema(_param: Query<TestQuery>) -> Json<TestResponse> {
        todo!()
    }

    #[apischema(
        name = "fully_custom_endpoint", 
        response_schema = CustomResponse,
        path_schema = OverrideSchema,
        query_schema = OverrideSchema
    )]
    async fn handler_with_all_custom_options(
        _path_param: Path<String>,
        _query_param: Query<TestQuery>,
    ) -> Json<TestResponse> {
        todo!()
    }

    #[test]
    fn test_custom_configurations_are_collected() {
        let endpoints = collect_endpoints();

        // Find endpoints by name
        let custom_name_endpoint = endpoints
            .iter()
            .find(|e| e.name == "custom_endpoint_name")
            .expect("Should find endpoint with custom name");

        let custom_path_schema_endpoint = endpoints
            .iter()
            .find(|e| e.name == "handler_with_custom_path_schema")
            .expect("Should find endpoint with custom path schema");

        let fully_custom_endpoint = endpoints
            .iter()
            .find(|e| e.name == "fully_custom_endpoint")
            .expect("Should find fully custom endpoint");

        // Test parameter names use function parameter names
        assert_eq!(custom_path_schema_endpoint.params[0].name, "_param");
        assert_eq!(fully_custom_endpoint.params[0].name, "_path_param");
        assert_eq!(fully_custom_endpoint.params[1].name, "_query_param");

        // Test that custom schemas are generated (basic smoke test)
        let _schema = (custom_name_endpoint.response)();
        let _path_schema = (custom_path_schema_endpoint.params[0].schema)();
        let _query_schema = (fully_custom_endpoint.params[1].schema)();
    }
}
