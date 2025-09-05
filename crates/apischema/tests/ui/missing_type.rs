use apischema::apischema;

// Test invalid schema type
#[apischema(response_schema = NonExistentType)]
async fn invalid_schema_type() -> String {
    "test".to_string()
}

fn main() {
    let endpoints = apischema::collect_endpoints();
    for endpoint in endpoints {
        for param in endpoint.params {
            let _schema = (param.schema)(); // This will trigger the error
        }
    }
}
