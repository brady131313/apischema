use apischema::apischema;

// Test invalid main attribute option
#[apischema(invalid_option = "test")]
async fn invalid_main_attr() -> String {
    "test".to_string()
}

// Test malformed main attribute syntax
#[apischema(name)]
async fn malformed_main_attr() -> String {
    "test".to_string()
}

// Test invalid schema type
#[apischema(path_schema = NonExistentType)]
async fn invalid_schema_type() -> String {
    "test".to_string()
}

fn main() {}
